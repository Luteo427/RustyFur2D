# Записи 247001–248000

[По модулям](README.md) · [Предыдущий том](symbols-0247.md) · [Следующий том](symbols-0249.md)

<a id="sym-247001"></a>

## FTargetingDebugInfo::FTargetingDebugInfo

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/TargetingSystem/TargetingSubsystem.h, строка 30 · function

```
FTargetingDebugInfo::FTargetingDebugInfo()
```

Передаёт управление FMemory::Memzero с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 30–33

```
32 Вызывает FMemory::Memzero(*this)
```

<a id="sym-247002"></a>

## UTargetingSubsystem::Get

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/TargetingSystem/TargetingSubsystem.h, строка 85 · prototype

```
UTargetingSubsystem * UTargetingSubsystem::Get(const UWorld * World)
```

[Разбор связанной реализации](symbols-0247.md#sym-246841)

Комментарий исходника

```
Method to get the mesh network events subsystem
```

<a id="sym-247003"></a>

## UTargetingSubsystem::GetTargetingSubsystem

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/TargetingSystem/TargetingSubsystem.h, строка 86 · prototype

```
UTargetingSubsystem * UTargetingSubsystem::GetTargetingSubsystem(const UObject * WorldContextObject)
```

[Разбор связанной реализации](symbols-0247.md#sym-246842)

<a id="sym-247004"></a>

## UTargetingSubsystem::AddReferencedObjects

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/TargetingSystem/TargetingSubsystem.h, строка 89 · prototype

```
void UTargetingSubsystem::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0247.md#sym-246843)

Комментарий исходника

```
Implemented to emit references from the global data stores
```

<a id="sym-247005"></a>

## UTargetingSubsystem::UTargetingSubsystem

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/TargetingSystem/TargetingSubsystem.h, строка 92 · prototype

```
UTargetingSubsystem::UTargetingSubsystem()
```

[Разбор связанной реализации](symbols-0247.md#sym-246840)

<a id="sym-247006"></a>

## UTargetingSubsystem::Initialize

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/TargetingSystem/TargetingSubsystem.h, строка 95 · prototype

```
void UTargetingSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0247.md#sym-246844)

Комментарий исходника

```
Begin USubsystem
```

<a id="sym-247007"></a>

## UTargetingSubsystem::Deinitialize

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/TargetingSystem/TargetingSubsystem.h, строка 96 · prototype

```
void UTargetingSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-0247.md#sym-246845)

<a id="sym-247008"></a>

## UTargetingSubsystem::Exec_Runtime

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/TargetingSystem/TargetingSubsystem.h, строка 100 · prototype

```
bool UTargetingSubsystem::Exec_Runtime(UWorld * Inworld,const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-0247.md#sym-246846)

Комментарий исходника

```
FSelfRegisteringExec implementation
```

<a id="sym-247009"></a>

## UTargetingSubsystem::Tick

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/TargetingSystem/TargetingSubsystem.h, строка 104 · prototype

```
void UTargetingSubsystem::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0247.md#sym-246847)

Комментарий исходника

```
FTickableGameObject interface
```

<a id="sym-247010"></a>

## UTargetingSubsystem::IsTickable

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/TargetingSystem/TargetingSubsystem.h, строка 105 · prototype

```
bool UTargetingSubsystem::IsTickable() const
```

[Разбор связанной реализации](symbols-0247.md#sym-246849)

<a id="sym-247011"></a>

## UTargetingSubsystem::GetTickableTickType

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/TargetingSystem/TargetingSubsystem.h, строка 106 · function

```
ETickableTickType UTargetingSubsystem::GetTickableTickType() const
```

AST · строки 106–106

```
106 Возвращает (HasAnyFlags(RF_ClassDefaultObject) ? ETickableTickType::Never : ETickableTickType::Conditional)
```

<a id="sym-247012"></a>

## UTargetingSubsystem::GetStatId

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/TargetingSystem/TargetingSubsystem.h, строка 107 · function

```
TStatId UTargetingSubsystem::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами UTargetingSubsystem, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 107–107

```
107 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(UTargetingSubsystem, STATGROUP_Tickables)
```

<a id="sym-247013"></a>

## UTargetingSubsystem::GetTickableGameObjectWorld

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/TargetingSystem/TargetingSubsystem.h, строка 108 · function

```
UWorld * UTargetingSubsystem::GetTickableGameObjectWorld() const
```

Возвращает результат GetWorld без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–108

```
108 Возвращает GetWorld()
```

<a id="sym-247014"></a>

## UTargetingSubsystem::CreateTargetRequestHandle

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/TargetingSystem/TargetingSubsystem.h, строка 117 · prototype

```
FTargetingRequestHandle UTargetingSubsystem::CreateTargetRequestHandle()
```

[Разбор связанной реализации](symbols-0247.md#sym-246850)

Комментарий исходника

```
Method to create a basic target request handle (nothing will be setup for any targeting requests)
The request data store, task set data store, and source context data store will have to be setup
manually by caller.
```

<a id="sym-247015"></a>

## UTargetingSubsystem::MakeTargetRequestHandle

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/TargetingSystem/TargetingSubsystem.h, строка 120 · prototype

```
FTargetingRequestHandle UTargetingSubsystem::MakeTargetRequestHandle(const UTargetingPreset * TargetingPreset,const FTargetingSourceContext & InSourceContext)
```

[Разбор связанной реализации](symbols-0247.md#sym-246851)

Комментарий исходника

```
Method to create and setup a target request handle given a targeting preset and source context
```

<a id="sym-247016"></a>

## UTargetingSubsystem::ReleaseTargetRequestHandle

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/TargetingSystem/TargetingSubsystem.h, строка 123 · prototype

```
void UTargetingSubsystem::ReleaseTargetRequestHandle(FTargetingRequestHandle & Handle)
```

[Разбор связанной реализации](symbols-0247.md#sym-246852)

Комментарий исходника

```
Method to release a target handle (Note: Unless flagged via AsyncTaskData or ImmediateTaskData this will not release implicitly)
```

<a id="sym-247017"></a>

## UTargetingSubsystem::ExecuteTargetingRequestWithHandle

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/TargetingSystem/TargetingSubsystem.h, строка 129 · prototype

```
void UTargetingSubsystem::ExecuteTargetingRequestWithHandle(FTargetingRequestHandle TargetingHandle,FTargetingRequestDelegate CompletionDelegate=FTargetingRequestDelegate (),FTargetingRequestDynamicDelegate CompletionDynamicDelegate=FTargetingRequestDynamicDelegate ())
```

[Разбор связанной реализации](symbols-0247.md#sym-246853)

Комментарий исходника

```
Method to execute an immediate targeting request with a given targeting handle.
```

<a id="sym-247018"></a>

## UTargetingSubsystem::ExecuteTargetingRequest

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/TargetingSystem/TargetingSubsystem.h, строка 133 · prototype

```
void UTargetingSubsystem::ExecuteTargetingRequest(const UTargetingPreset * TargetingPreset,const FTargetingSourceContext & InSourceContext,FTargetingRequestDynamicDelegate CompletionDynamicDelegate)
```

[Разбор связанной реализации](symbols-0247.md#sym-246854)

Комментарий исходника

```
Method to execute an immediate targeting request based on a gameplay targeting preset.
```

<a id="sym-247019"></a>

## UTargetingSubsystem::StartAsyncTargetingRequestWithHandle

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/TargetingSystem/TargetingSubsystem.h, строка 136 · prototype

```
void UTargetingSubsystem::StartAsyncTargetingRequestWithHandle(FTargetingRequestHandle TargetingHandle,FTargetingRequestDelegate CompletionDelegate=FTargetingRequestDelegate (),FTargetingRequestDynamicDelegate CompletionDynamicDelegate=FTargetingRequestDynamicDelegate ())
```

[Разбор связанной реализации](symbols-0247.md#sym-246855)

Комментарий исходника

```
Method to queue an async targeting request with a given targeting handle.
```

<a id="sym-247020"></a>

## UTargetingSubsystem::RemoveAsyncTargetingRequestWithHandle

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/TargetingSystem/TargetingSubsystem.h, строка 140 · prototype

```
void UTargetingSubsystem::RemoveAsyncTargetingRequestWithHandle(FTargetingRequestHandle & TargetingHandle)
```

[Разбор связанной реализации](symbols-0247.md#sym-246856)

Комментарий исходника

```
Method to remove an async targeting request with a given targeting handle
```

<a id="sym-247021"></a>

## UTargetingSubsystem::StartAsyncTargetingRequest

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/TargetingSystem/TargetingSubsystem.h, строка 144 · prototype

```
FTargetingRequestHandle UTargetingSubsystem::StartAsyncTargetingRequest(const UTargetingPreset * TargetingPreset,const FTargetingSourceContext & InSourceContext,FTargetingRequestDynamicDelegate CompletionDynamicDelegate)
```

[Разбор связанной реализации](symbols-0247.md#sym-246858)

Комментарий исходника

```
Method to queue an async targeting request based on a gameplay targeting preset.
```

<a id="sym-247022"></a>

## UTargetingSubsystem::ExecuteTargetingRequestWithHandleInternal

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/TargetingSystem/TargetingSubsystem.h, строка 148 · prototype

```
void UTargetingSubsystem::ExecuteTargetingRequestWithHandleInternal(FTargetingRequestHandle TargetingHandle,FTargetingRequestDelegate CompletionDelegate,FTargetingRequestDynamicDelegate CompletionDynamicDelegate)
```

[Разбор связанной реализации](symbols-0247.md#sym-246859)

Комментарий исходника

```
Internal method to handle running an immediate targeting request
```

<a id="sym-247023"></a>

## UTargetingSubsystem::StartAsyncTargetingRequestWithHandleInternal

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/TargetingSystem/TargetingSubsystem.h, строка 151 · prototype

```
void UTargetingSubsystem::StartAsyncTargetingRequestWithHandleInternal(FTargetingRequestHandle TargetingHandle,FTargetingRequestDelegate CompletionDelegate,FTargetingRequestDynamicDelegate CompletionDynamicDelegate)
```

[Разбор связанной реализации](symbols-0247.md#sym-246860)

Комментарий исходника

```
Internal method to hanlde queuing up an async targeting request
```

<a id="sym-247024"></a>

## UTargetingSubsystem::ProcessTargetingRequestTasks

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/TargetingSystem/TargetingSubsystem.h, строка 154 · prototype

```
void UTargetingSubsystem::ProcessTargetingRequestTasks(FTargetingRequestHandle & TargetingHandle,float & TimeLeft)
```

[Разбор связанной реализации](symbols-0247.md#sym-246861)

Комментарий исходника

```
Internal method to process the tasks for a given targeting request
```

<a id="sym-247025"></a>

## UTargetingSubsystem::FindCurrentExecutingTask

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/TargetingSystem/TargetingSubsystem.h, строка 157 · prototype

```
UTargetingTask * UTargetingSubsystem::FindCurrentExecutingTask(FTargetingRequestHandle Handle) const
```

[Разбор связанной реализации](symbols-0247.md#sym-246866)

Комментарий исходника

```
Method to find the currect executing task for the given handle
```

<a id="sym-247026"></a>

## UTargetingSubsystem::OnFinishedTickingAsyncRequests

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/TargetingSystem/TargetingSubsystem.h, строка 160 · prototype

```
void UTargetingSubsystem::OnFinishedTickingAsyncRequests()
```

[Разбор связанной реализации](symbols-0247.md#sym-246848)

Комментарий исходника

```
Called when we set bTickingAsyncRequests to false, at this point it's safe to perform any queued operations on the Async Requests Array
```

<a id="sym-247027"></a>

## UTargetingSubsystem::ClearAsyncRequests

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/TargetingSystem/TargetingSubsystem.h, строка 163 · prototype

```
void UTargetingSubsystem::ClearAsyncRequests()
```

[Разбор связанной реализации](symbols-0247.md#sym-246868)

Комментарий исходника

```
Internal method to clear all async requests and release all references
```

<a id="sym-247028"></a>

## UTargetingSubsystem::HandlePreLoadMap

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/TargetingSystem/TargetingSubsystem.h, строка 166 · prototype

```
void UTargetingSubsystem::HandlePreLoadMap(const FString & MapName)
```

[Разбор связанной реализации](symbols-0247.md#sym-246867)

Комментарий исходника

```
Called when switching maps. Allows to release references that would otherwise prevent cleaning up an old world
```

<a id="sym-247029"></a>

## UTargetingSubsystem::GetTargetingSourceContext

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/TargetingSystem/TargetingSubsystem.h, строка 188 · prototype

```
FTargetingSourceContext UTargetingSubsystem::GetTargetingSourceContext(FTargetingRequestHandle TargetingHandle) const
```

[Разбор связанной реализации](symbols-0247.md#sym-246862)

Комментарий исходника

```
Returns the targeting source context for the targeting request handle
```

<a id="sym-247030"></a>

## UTargetingSubsystem::GetTargetingResultsActors

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/TargetingSystem/TargetingSubsystem.h, строка 192 · prototype

```
void UTargetingSubsystem::GetTargetingResultsActors(FTargetingRequestHandle TargetingHandle,TArray<AActor * > & Targets) const
```

[Разбор связанной реализации](symbols-0247.md#sym-246863)

Комментарий исходника

```
Method to get the actor targets from a given targeting request handle
```

<a id="sym-247031"></a>

## UTargetingSubsystem::GetTargetingResults

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/TargetingSystem/TargetingSubsystem.h, строка 196 · prototype

```
void UTargetingSubsystem::GetTargetingResults(FTargetingRequestHandle TargetingHandle,TArray<FHitResult> & OutTargets) const
```

[Разбор связанной реализации](symbols-0247.md#sym-246864)

Комментарий исходника

```
Helper method to get the set of hit results for a given targeting handle
```

<a id="sym-247032"></a>

## UTargetingSubsystem::OverrideCollisionQueryTaskData

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/TargetingSystem/TargetingSubsystem.h, строка 200 · prototype

```
void UTargetingSubsystem::OverrideCollisionQueryTaskData(FTargetingRequestHandle TargetingHandle,const FCollisionQueryTaskData & CollisionQueryDataOverride)
```

[Разбор связанной реализации](symbols-0247.md#sym-246865)

Комментарий исходника

```
Function that lets you set a data store from a certain Targeting Handle to add some Collision Query Param Overrides
```

<a id="sym-247033"></a>

## UTargetingSubsystem::IsTargetingDebugEnabled

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/TargetingSystem/TargetingSubsystem.h, строка 209 · prototype

```
bool UTargetingSubsystem::IsTargetingDebugEnabled()
```

[Разбор связанной реализации](symbols-0247.md#sym-246869)

Комментарий исходника

```
Helper method to indicate if the debugging feature is enabled
```

<a id="sym-247034"></a>

## UTargetingSubsystem::GetOverrideTargetingLifeTime

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/TargetingSystem/TargetingSubsystem.h, строка 212 · prototype

```
float UTargetingSubsystem::GetOverrideTargetingLifeTime()
```

[Разбор связанной реализации](symbols-0247.md#sym-246870)

Комментарий исходника

```
Helper method to overrides the life time of the shapes drawn
```

<a id="sym-247035"></a>

## UTargetingSubsystem::OnShowDebugInfo

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/TargetingSystem/TargetingSubsystem.h, строка 215 · prototype

```
void UTargetingSubsystem::OnShowDebugInfo(AHUD * HUD,UCanvas * Canvas,const FDebugDisplayInfo & DisplayInfo,float & YL,float & YPos)
```

[Разбор связанной реализации](symbols-0247.md#sym-246871)

Комментарий исходника

```
Callback to handle OnShowDebugInfo to check if the TargetingSystem has been enabled
```

<a id="sym-247036"></a>

## UTargetingSubsystem::DebugLine

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/TargetingSystem/TargetingSubsystem.h, строка 218 · prototype

```
void UTargetingSubsystem::DebugLine(struct FTargetingDebugInfo & Info,FString Str,float XOffset,float YOffset,int32 MinTextRowsToAdvance=0)
```

[Разбор связанной реализации](symbols-0247.md#sym-246876)

Комментарий исходника

```
Helper methd to write a debug line when the ShowDebug TargetingSystem is active
```

<a id="sym-247037"></a>

## UTargetingSubsystem::DisplayDebug

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/TargetingSystem/TargetingSubsystem.h, строка 221 · prototype

```
void UTargetingSubsystem::DisplayDebug(class UCanvas * Canvas,const class FDebugDisplayInfo & DebugDisplay,float & YL,float & YPos)
```

[Разбор связанной реализации](symbols-0247.md#sym-246872)

<a id="sym-247038"></a>

## UTargetingSubsystem::Debug_Internal

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/TargetingSystem/TargetingSubsystem.h, строка 222 · prototype

```
void UTargetingSubsystem::Debug_Internal(struct FTargetingDebugInfo & Info)
```

[Разбор связанной реализации](symbols-0247.md#sym-246873)

<a id="sym-247039"></a>

## UTargetingSubsystem::DebugForHandle_Internal

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/TargetingSystem/TargetingSubsystem.h, строка 223 · prototype

```
void UTargetingSubsystem::DebugForHandle_Internal(FTargetingRequestHandle & Handle,struct FTargetingDebugInfo & Info)
```

[Разбор связанной реализации](symbols-0247.md#sym-246874)

<a id="sym-247040"></a>

## UTargetingSubsystem::AccumulateScreenPos

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/TargetingSystem/TargetingSubsystem.h, строка 224 · prototype

```
void UTargetingSubsystem::AccumulateScreenPos(FTargetingDebugInfo & Info)
```

[Разбор связанной реализации](symbols-0247.md#sym-246875)

<a id="sym-247041"></a>

## UTargetingSubsystem::AddDebugTrackedImmediateTargetRequests

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/TargetingSystem/TargetingSubsystem.h, строка 226 · prototype

```
void UTargetingSubsystem::AddDebugTrackedImmediateTargetRequests(FTargetingRequestHandle TargetingHandle) const
```

[Разбор связанной реализации](symbols-0247.md#sym-246877)

<a id="sym-247042"></a>

## UTargetingSubsystem::AddDebugTrackedAsyncTargetRequests

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/TargetingSystem/TargetingSubsystem.h, строка 227 · prototype

```
void UTargetingSubsystem::AddDebugTrackedAsyncTargetRequests(FTargetingRequestHandle TargetingHandle) const
```

[Разбор связанной реализации](symbols-0247.md#sym-246878)

<a id="sym-247043"></a>

## FTargetingSystemModule::StartupModule

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/TargetingSystemModule.h, строка 14 · prototype

```
void FTargetingSystemModule::StartupModule()
```

[Разбор связанной реализации](symbols-0247.md#sym-246880)

<a id="sym-247044"></a>

## FTargetingSystemModule::ShutdownModule

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/TargetingSystemModule.h, строка 15 · prototype

```
void FTargetingSystemModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0247.md#sym-246881)

<a id="sym-247045"></a>

## FCollisionQueryTaskData::FCollisionQueryTaskData

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Tasks/CollisionQueryTaskData.h, строка 15 · function

```
FCollisionQueryTaskData::FCollisionQueryTaskData()
```

AST · строки 15–15

```
15 Пустое тело функции.
```

<a id="sym-247046"></a>

## FCollisionQueryTaskData::AddStructReferencedObjects

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Tasks/CollisionQueryTaskData.h, строка 22 · prototype

```
void FCollisionQueryTaskData::AddStructReferencedObjects(class FReferenceCollector & Collector)
```

Комментарий исходника

```
Called by the Targeting Subsystem to manually hang onto reference to object pointers in this struct given that it's globally-owned
```

<a id="sym-247047"></a>

## USimpleTargetingFilterTask::ShouldFilterTarget

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Tasks/SimpleTargetingFilterTask.h, строка 27 · prototype

```
UE_API bool USimpleTargetingFilterTask::ShouldFilterTarget(const FTargetingRequestHandle & TargetingHandle,const FTargetingDefaultResultData & TargetData) const
```

[Разбор связанной реализации](symbols-0247.md#sym-246883)

Комментарий исходника

```
~ Begin UTargetingFilterTask_BasicFilterTemplate Interface
```

<a id="sym-247048"></a>

## USimpleTargetingFilterTask::BP_ShouldFilterTarget

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Tasks/SimpleTargetingFilterTask.h, строка 32 · prototype

```
UE_API bool USimpleTargetingFilterTask::BP_ShouldFilterTarget(const FTargetingRequestHandle & TargetingHandle,const FTargetingDefaultResultData & TargetData) const
```

Явное объявление · строки 32–32

```
32 Объявляет событие USimpleTargetingFilterTask::BP_ShouldFilterTarget для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-247049"></a>

## USimpleTargetingSelectionTask::Execute

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Tasks/SimpleTargetingSelectionTask.h, строка 28 · prototype

```
UE_API void USimpleTargetingSelectionTask::Execute(const FTargetingRequestHandle & TargetingHandle) const
```

[Разбор связанной реализации](symbols-0247.md#sym-246884)

Комментарий исходника

```
Evaluation function called by derived classes to process the targeting request
```

<a id="sym-247050"></a>

## USimpleTargetingSelectionTask::SelectTargets

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Tasks/SimpleTargetingSelectionTask.h, строка 31 · prototype

```
UE_API void USimpleTargetingSelectionTask::SelectTargets(const FTargetingRequestHandle & TargetingHandle,const FTargetingSourceContext & SourceContext) const
```

Явное объявление · строки 31–31

```
31 Событие USimpleTargetingSelectionTask::SelectTargets допускает переопределение в Blueprint. Нативная точка реализации — SelectTargets_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0248.md#sym-247051)

<a id="sym-247051"></a>

## USimpleTargetingSelectionTask::SelectTargets_Implementation

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Tasks/SimpleTargetingSelectionTask.h, строка 33 · function

```
void USimpleTargetingSelectionTask::SelectTargets_Implementation(const FTargetingRequestHandle & TargetingHandle,const FTargetingSourceContext & SourceContext) const
```

Границы Ctags · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-247052"></a>

## USimpleTargetingSelectionTask::AddTargetActor

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Tasks/SimpleTargetingSelectionTask.h, строка 43 · prototype

```
UE_API bool USimpleTargetingSelectionTask::AddTargetActor(const FTargetingRequestHandle & TargetingHandle,AActor * Actor) const
```

[Разбор связанной реализации](symbols-0247.md#sym-246885)

Комментарий исходника

```
Adds a single Actor to the Targeting Results for a given TargetingRequestHandle.
Returns false when the Actor was already in the list.

NOTE: If you have a HitResult associated with this selection, please use AddHitResult instead.
```

<a id="sym-247053"></a>

## USimpleTargetingSelectionTask::AddHitResult

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Tasks/SimpleTargetingSelectionTask.h, строка 50 · prototype

```
UE_API bool USimpleTargetingSelectionTask::AddHitResult(const FTargetingRequestHandle & TargetingHandle,const FHitResult & HitResult) const
```

[Разбор связанной реализации](symbols-0247.md#sym-246887)

Комментарий исходника

```
Adds a HitResult to the Targeting Results for a given TargetingRequestHandle.
Returns False when the Actor that was hit was already in the list
```

<a id="sym-247054"></a>

## USimpleTargetingSortTask::GetScoreForTarget

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Tasks/SimpleTargetingSortTask.h, строка 27 · prototype

```
UE_API float USimpleTargetingSortTask::GetScoreForTarget(const FTargetingRequestHandle & TargetingHandle,const FTargetingDefaultResultData & TargetData) const
```

[Разбор связанной реализации](symbols-0247.md#sym-246889)

Комментарий исходника

```
Called on every target to get a Score for sorting. This score will be added to the Score float in FTargetingDefaultResultData
```

<a id="sym-247055"></a>

## USimpleTargetingSortTask::BP_GetScoreForTarget

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Tasks/SimpleTargetingSortTask.h, строка 31 · prototype

```
UE_API float USimpleTargetingSortTask::BP_GetScoreForTarget(const FTargetingRequestHandle & TargetingHandle,const FTargetingDefaultResultData & TargetData) const
```

Явное объявление · строки 31–31

```
31 Объявляет событие USimpleTargetingSortTask::BP_GetScoreForTarget для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-247056"></a>

## UTargetingFilterTask_ActorClass::UTargetingFilterTask_ActorClass

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Tasks/TargetingFilterTask_ActorClass.h, строка 22 · prototype

```
UTargetingFilterTask_ActorClass::UTargetingFilterTask_ActorClass(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0247.md#sym-246890)

<a id="sym-247057"></a>

## UTargetingFilterTask_ActorClass::ShouldFilterTarget

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Tasks/TargetingFilterTask_ActorClass.h, строка 25 · prototype

```
bool UTargetingFilterTask_ActorClass::ShouldFilterTarget(const FTargetingRequestHandle & TargetingHandle,const FTargetingDefaultResultData & TargetData) const
```

[Разбор связанной реализации](symbols-0247.md#sym-246891)

Комментарий исходника

```
Evaluation function called by derived classes to process the targeting request
```

<a id="sym-247058"></a>

## UTargetingFilterTask_BasicFilterTemplate::UTargetingFilterTask_BasicFilterTemplate

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Tasks/TargetingFilterTask_BasicFilterTemplate.h, строка 30 · prototype

```
UE_API UTargetingFilterTask_BasicFilterTemplate::UTargetingFilterTask_BasicFilterTemplate(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0247.md#sym-246892)

<a id="sym-247059"></a>

## UTargetingFilterTask_BasicFilterTemplate::Execute

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Tasks/TargetingFilterTask_BasicFilterTemplate.h, строка 34 · prototype

```
UE_API void UTargetingFilterTask_BasicFilterTemplate::Execute(const FTargetingRequestHandle & TargetingHandle) const
```

[Разбор связанной реализации](symbols-0247.md#sym-246893)

Комментарий исходника

```
Evaluation function called by derived classes to process the targeting request
```

<a id="sym-247060"></a>

## UTargetingFilterTask_BasicFilterTemplate::ShouldFilterTarget

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Tasks/TargetingFilterTask_BasicFilterTemplate.h, строка 38 · prototype

```
UE_API bool UTargetingFilterTask_BasicFilterTemplate::ShouldFilterTarget(const FTargetingRequestHandle & TargetingHandle,const FTargetingDefaultResultData & TargetData) const
```

[Разбор связанной реализации](symbols-0247.md#sym-246894)

Комментарий исходника

```
Called against every target data to determine if the target should be filtered out
```

<a id="sym-247061"></a>

## UTargetingFilterTask_BasicFilterTemplate::DrawDebug

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Tasks/TargetingFilterTask_BasicFilterTemplate.h, строка 43 · prototype

```
UE_API void UTargetingFilterTask_BasicFilterTemplate::DrawDebug(UTargetingSubsystem * TargetingSubsystem,FTargetingDebugInfo & Info,const FTargetingRequestHandle & TargetingHandle,float XOffset,float YOffset,int32 MinTextRowsToAdvance) const
```

[Разбор связанной реализации](symbols-0247.md#sym-246895)

<a id="sym-247062"></a>

## UTargetingFilterTask_BasicFilterTemplate::AddFilteredTarget

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Tasks/TargetingFilterTask_BasicFilterTemplate.h, строка 44 · prototype

```
void UTargetingFilterTask_BasicFilterTemplate::AddFilteredTarget(const FTargetingRequestHandle & TargetingHandle,const FTargetingDefaultResultData & TargetData) const
```

[Разбор связанной реализации](symbols-0247.md#sym-246896)

<a id="sym-247063"></a>

## UTargetingFilterTask_BasicFilterTemplate::ResetFilteredTarget

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Tasks/TargetingFilterTask_BasicFilterTemplate.h, строка 45 · prototype

```
void UTargetingFilterTask_BasicFilterTemplate::ResetFilteredTarget(const FTargetingRequestHandle & TargetingHandle) const
```

[Разбор связанной реализации](symbols-0247.md#sym-246897)

<a id="sym-247064"></a>

## UTargetingFilterTask_SortByDistance::GetScoreForTarget

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Tasks/TargetingFilterTask_SortByDistance.h, строка 31 · prototype

```
float UTargetingFilterTask_SortByDistance::GetScoreForTarget(const FTargetingRequestHandle & TargetingHandle,const FTargetingDefaultResultData & TargetData) const
```

[Разбор связанной реализации](symbols-0247.md#sym-246898)

<a id="sym-247065"></a>

## UTargetingFilterTask_SortByDistance::GetSourceLocation

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Tasks/TargetingFilterTask_SortByDistance.h, строка 46 · prototype

```
FVector UTargetingFilterTask_SortByDistance::GetSourceLocation(const FTargetingRequestHandle & TargetingHandle) const
```

[Разбор связанной реализации](symbols-0247.md#sym-246899)

Комментарий исходника

```
Returns the Source location, whether that comes from the source actor or the Source location in the Source Context
```

<a id="sym-247066"></a>

## UTargetingSelectionTask_AOE::UTargetingSelectionTask_AOE

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Tasks/TargetingSelectionTask_AOE.h, строка 54 · prototype

```
UE_API UTargetingSelectionTask_AOE::UTargetingSelectionTask_AOE(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0247.md#sym-246900)

<a id="sym-247067"></a>

## UTargetingSelectionTask_AOE::Execute

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Tasks/TargetingSelectionTask_AOE.h, строка 57 · prototype

```
UE_API void UTargetingSelectionTask_AOE::Execute(const FTargetingRequestHandle & TargetingHandle) const
```

[Разбор связанной реализации](symbols-0247.md#sym-246901)

Комментарий исходника

```
Evaluation function called by derived classes to process the targeting request
```

<a id="sym-247068"></a>

## UTargetingSelectionTask_AOE::DebugDrawBoundingVolume

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Tasks/TargetingSelectionTask_AOE.h, строка 60 · prototype

```
UE_API void UTargetingSelectionTask_AOE::DebugDrawBoundingVolume(const FTargetingRequestHandle & TargetingHandle,const FColor & Color,const FOverlapDatum * OverlapDatum=nullptr) const
```

[Разбор связанной реализации](symbols-0247.md#sym-246903)

Комментарий исходника

```
Debug draws the outlines of the set shape type.
```

<a id="sym-247069"></a>

## UTargetingSelectionTask_AOE::GetShapeType

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Tasks/TargetingSelectionTask_AOE.h, строка 62 · function

```
ETargetingAOEShape UTargetingSelectionTask_AOE::GetShapeType() const
```

AST · строки 62–62

```
62 Возвращает ShapeType
```

<a id="sym-247070"></a>

## UTargetingSelectionTask_AOE::SetShapeType

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Tasks/TargetingSelectionTask_AOE.h, строка 63 · prototype

```
UE_API void UTargetingSelectionTask_AOE::SetShapeType(ETargetingAOEShape InShapeType)
```

[Разбор связанной реализации](symbols-0247.md#sym-246904)

<a id="sym-247071"></a>

## UTargetingSelectionTask_AOE::SetHalfExtent

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Tasks/TargetingSelectionTask_AOE.h, строка 64 · prototype

```
UE_API void UTargetingSelectionTask_AOE::SetHalfExtent(FVector InHalfExtent)
```

[Разбор связанной реализации](symbols-0247.md#sym-246905)

<a id="sym-247072"></a>

## UTargetingSelectionTask_AOE::SetRadius

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Tasks/TargetingSelectionTask_AOE.h, строка 65 · prototype

```
UE_API void UTargetingSelectionTask_AOE::SetRadius(FScalableFloat InRadius)
```

[Разбор связанной реализации](symbols-0247.md#sym-246906)

<a id="sym-247073"></a>

## UTargetingSelectionTask_AOE::SetHalfHeight

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Tasks/TargetingSelectionTask_AOE.h, строка 66 · prototype

```
UE_API void UTargetingSelectionTask_AOE::SetHalfHeight(FScalableFloat InHalfHeight)
```

[Разбор связанной реализации](symbols-0247.md#sym-246907)

<a id="sym-247074"></a>

## UTargetingSelectionTask_AOE::GetSourceLocation

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Tasks/TargetingSelectionTask_AOE.h, строка 70 · prototype

```
UE_API FVector UTargetingSelectionTask_AOE::GetSourceLocation(const FTargetingRequestHandle & TargetingHandle) const
```

Явное объявление · строки 70–70

```
70 Событие UTargetingSelectionTask_AOE::GetSourceLocation допускает переопределение в Blueprint. Нативная точка реализации — GetSourceLocation_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0247.md#sym-246911)

<a id="sym-247075"></a>

## UTargetingSelectionTask_AOE::GetSourceOffset

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Tasks/TargetingSelectionTask_AOE.h, строка 74 · prototype

```
UE_API FVector UTargetingSelectionTask_AOE::GetSourceOffset(const FTargetingRequestHandle & TargetingHandle) const
```

Явное объявление · строки 74–74

```
74 Событие UTargetingSelectionTask_AOE::GetSourceOffset допускает переопределение в Blueprint. Нативная точка реализации — GetSourceOffset_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0247.md#sym-246912)

<a id="sym-247076"></a>

## UTargetingSelectionTask_AOE::GetSourceRotation

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Tasks/TargetingSelectionTask_AOE.h, строка 78 · prototype

```
UE_API FQuat UTargetingSelectionTask_AOE::GetSourceRotation(const FTargetingRequestHandle & TargetingHandle) const
```

Явное объявление · строки 78–78

```
78 Событие UTargetingSelectionTask_AOE::GetSourceRotation допускает переопределение в Blueprint. Нативная точка реализации — GetSourceRotation_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0247.md#sym-246913)

<a id="sym-247077"></a>

## UTargetingSelectionTask_AOE::GetSourceRotationOffset

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Tasks/TargetingSelectionTask_AOE.h, строка 82 · prototype

```
UE_API FRotator UTargetingSelectionTask_AOE::GetSourceRotationOffset(const FTargetingRequestHandle & TargetingHandle) const
```

Явное объявление · строки 82–82

```
82 Событие UTargetingSelectionTask_AOE::GetSourceRotationOffset допускает переопределение в Blueprint. Нативная точка реализации — GetSourceRotationOffset_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0247.md#sym-246914)

<a id="sym-247078"></a>

## UTargetingSelectionTask_AOE::GetCollisionShape

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Tasks/TargetingSelectionTask_AOE.h, строка 85 · prototype

```
UE_API FCollisionShape UTargetingSelectionTask_AOE::GetCollisionShape() const
```

[Разбор связанной реализации](symbols-0247.md#sym-246915)

Комментарий исходника

```
Helper method to build the Collision Shape
```

<a id="sym-247079"></a>

## UTargetingSelectionTask_AOE::GetUseRelativeOffset

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Tasks/TargetingSelectionTask_AOE.h, строка 87 · function

```
bool UTargetingSelectionTask_AOE::GetUseRelativeOffset() const
```

AST · строки 87–87

```
87 Возвращает bUseRelativeOffset
```

<a id="sym-247080"></a>

## UTargetingSelectionTask_AOE::ExecuteImmediateTrace

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Tasks/TargetingSelectionTask_AOE.h, строка 91 · prototype

```
void UTargetingSelectionTask_AOE::ExecuteImmediateTrace(const FTargetingRequestHandle & TargetingHandle) const
```

[Разбор связанной реализации](symbols-0247.md#sym-246902)

Комментарий исходника

```
Method to process the trace task immediately
```

<a id="sym-247081"></a>

## UTargetingSelectionTask_AOE::ExecuteAsyncTrace

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Tasks/TargetingSelectionTask_AOE.h, строка 94 · prototype

```
void UTargetingSelectionTask_AOE::ExecuteAsyncTrace(const FTargetingRequestHandle & TargetingHandle) const
```

[Разбор связанной реализации](symbols-0247.md#sym-246908)

Комментарий исходника

```
Method to process the trace task asynchronously
```

<a id="sym-247082"></a>

## UTargetingSelectionTask_AOE::HandleAsyncOverlapComplete

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Tasks/TargetingSelectionTask_AOE.h, строка 97 · prototype

```
void UTargetingSelectionTask_AOE::HandleAsyncOverlapComplete(const FTraceHandle & InTraceHandle,FOverlapDatum & InOverlapDatum,FTargetingRequestHandle TargetingHandle) const
```

[Разбор связанной реализации](symbols-0247.md#sym-246909)

Комментарий исходника

```
Callback for an async overlap
```

<a id="sym-247083"></a>

## UTargetingSelectionTask_AOE::ProcessOverlapResults

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Tasks/TargetingSelectionTask_AOE.h, строка 100 · prototype

```
void UTargetingSelectionTask_AOE::ProcessOverlapResults(const FTargetingRequestHandle & TargetingHandle,const TArray<FOverlapResult> & Overlaps) const
```

[Разбор связанной реализации](symbols-0247.md#sym-246910)

Комментарий исходника

```
Method to take the overlap results and store them in the targeting result data
```

<a id="sym-247084"></a>

## UTargetingSelectionTask_AOE::GetCollisionComponent

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Tasks/TargetingSelectionTask_AOE.h, строка 104 · prototype

```
const UPrimitiveComponent * UTargetingSelectionTask_AOE::GetCollisionComponent(const FTargetingRequestHandle & TargetingHandle) const
```

[Разбор связанной реализации](symbols-0247.md#sym-246916)

Комментарий исходника

```
Helper method to find the custom component defined on the source actor
```

<a id="sym-247085"></a>

## UTargetingSelectionTask_AOE::InitCollisionParams

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Tasks/TargetingSelectionTask_AOE.h, строка 107 · prototype

```
void UTargetingSelectionTask_AOE::InitCollisionParams(const FTargetingRequestHandle & TargetingHandle,FCollisionQueryParams & OutParams) const
```

[Разбор связанной реализации](symbols-0247.md#sym-246917)

Комментарий исходника

```
Setup CollisionQueryParams for the AOE
```

<a id="sym-247086"></a>

## UTargetingSelectionTask_AOE::CanEditChange

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Tasks/TargetingSelectionTask_AOE.h, строка 171 · prototype

```
UE_API bool UTargetingSelectionTask_AOE::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0247.md#sym-246918)

<a id="sym-247087"></a>

## UTargetingSelectionTask_AOE::PostEditChangeProperty

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Tasks/TargetingSelectionTask_AOE.h, строка 172 · prototype

```
UE_API void UTargetingSelectionTask_AOE::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0247.md#sym-246919)

<a id="sym-247088"></a>

## UTargetingSelectionTask_AOE::DrawDebug

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Tasks/TargetingSelectionTask_AOE.h, строка 178 · prototype

```
UE_API void UTargetingSelectionTask_AOE::DrawDebug(UTargetingSubsystem * TargetingSubsystem,FTargetingDebugInfo & Info,const FTargetingRequestHandle & TargetingHandle,float XOffset,float YOffset,int32 MinTextRowsToAdvance) const
```

[Разбор связанной реализации](symbols-0247.md#sym-246920)

<a id="sym-247089"></a>

## UTargetingSelectionTask_AOE::BuildDebugString

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Tasks/TargetingSelectionTask_AOE.h, строка 179 · prototype

```
void UTargetingSelectionTask_AOE::BuildDebugString(const FTargetingRequestHandle & TargetingHandle,const TArray<FTargetingDefaultResultData> & TargetResults) const
```

[Разбор связанной реализации](symbols-0247.md#sym-246921)

<a id="sym-247090"></a>

## UTargetingSelectionTask_AOE::ResetDebugString

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Tasks/TargetingSelectionTask_AOE.h, строка 180 · prototype

```
void UTargetingSelectionTask_AOE::ResetDebugString(const FTargetingRequestHandle & TargetingHandle) const
```

[Разбор связанной реализации](symbols-0247.md#sym-246922)

<a id="sym-247091"></a>

## UTargetingSelectionTask_SourceActor::UTargetingSelectionTask_SourceActor

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Tasks/TargetingSelectionTask_SourceActor.h, строка 28 · prototype

```
UTargetingSelectionTask_SourceActor::UTargetingSelectionTask_SourceActor(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0247.md#sym-246923)

<a id="sym-247092"></a>

## UTargetingSelectionTask_SourceActor::Execute

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Tasks/TargetingSelectionTask_SourceActor.h, строка 31 · prototype

```
void UTargetingSelectionTask_SourceActor::Execute(const FTargetingRequestHandle & TargetingHandle) const
```

[Разбор связанной реализации](symbols-0247.md#sym-246924)

Комментарий исходника

```
Evaluation function called by derived classes to process the targeting request
```

<a id="sym-247093"></a>

## UTargetingSelectionTask_SourceActor::DrawDebug

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Tasks/TargetingSelectionTask_SourceActor.h, строка 36 · prototype

```
void UTargetingSelectionTask_SourceActor::DrawDebug(UTargetingSubsystem * TargetingSubsystem,FTargetingDebugInfo & Info,const FTargetingRequestHandle & TargetingHandle,float XOffset,float YOffset,int32 MinTextRowsToAdvance) const
```

[Разбор связанной реализации](symbols-0247.md#sym-246925)

<a id="sym-247094"></a>

## UTargetingSelectionTask_SourceActor::AddSourceActorDebugString

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Tasks/TargetingSelectionTask_SourceActor.h, строка 37 · prototype

```
void UTargetingSelectionTask_SourceActor::AddSourceActorDebugString(const FTargetingRequestHandle & TargetingHandle,const AActor * SourceActor) const
```

[Разбор связанной реализации](symbols-0247.md#sym-246926)

<a id="sym-247095"></a>

## UTargetingSelectionTask_SourceActor::ResetSourceActorDebugString

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Tasks/TargetingSelectionTask_SourceActor.h, строка 38 · prototype

```
void UTargetingSelectionTask_SourceActor::ResetSourceActorDebugString(const FTargetingRequestHandle & TargetingHandle) const
```

[Разбор связанной реализации](symbols-0247.md#sym-246927)

<a id="sym-247096"></a>

## UTargetingSelectionTask_Trace::UTargetingSelectionTask_Trace

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Tasks/TargetingSelectionTask_Trace.h, строка 48 · prototype

```
UE_API UTargetingSelectionTask_Trace::UTargetingSelectionTask_Trace(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0247.md#sym-246928)

<a id="sym-247097"></a>

## UTargetingSelectionTask_Trace::Execute

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Tasks/TargetingSelectionTask_Trace.h, строка 51 · prototype

```
UE_API void UTargetingSelectionTask_Trace::Execute(const FTargetingRequestHandle & TargetingHandle) const
```

[Разбор связанной реализации](symbols-0247.md#sym-246929)

Комментарий исходника

```
Evaluation function called by derived classes to process the targeting request
```

<a id="sym-247098"></a>

## UTargetingSelectionTask_Trace::GetSourceLocation

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Tasks/TargetingSelectionTask_Trace.h, строка 56 · prototype

```
UE_API FVector UTargetingSelectionTask_Trace::GetSourceLocation(const FTargetingRequestHandle & TargetingHandle) const
```

Явное объявление · строки 56–56

```
56 Событие UTargetingSelectionTask_Trace::GetSourceLocation допускает переопределение в Blueprint. Нативная точка реализации — GetSourceLocation_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0247.md#sym-246930)

<a id="sym-247099"></a>

## UTargetingSelectionTask_Trace::GetSourceOffset

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Tasks/TargetingSelectionTask_Trace.h, строка 60 · prototype

```
UE_API FVector UTargetingSelectionTask_Trace::GetSourceOffset(const FTargetingRequestHandle & TargetingHandle) const
```

Явное объявление · строки 60–60

```
60 Событие UTargetingSelectionTask_Trace::GetSourceOffset допускает переопределение в Blueprint. Нативная точка реализации — GetSourceOffset_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0247.md#sym-246931)

<a id="sym-247100"></a>

## UTargetingSelectionTask_Trace::GetTraceDirection

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Tasks/TargetingSelectionTask_Trace.h, строка 64 · prototype

```
UE_API FVector UTargetingSelectionTask_Trace::GetTraceDirection(const FTargetingRequestHandle & TargetingHandle) const
```

Явное объявление · строки 64–64

```
64 Событие UTargetingSelectionTask_Trace::GetTraceDirection допускает переопределение в Blueprint. Нативная точка реализации — GetTraceDirection_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0247.md#sym-246932)

<a id="sym-247101"></a>

## UTargetingSelectionTask_Trace::GetTraceLength

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Tasks/TargetingSelectionTask_Trace.h, строка 68 · prototype

```
UE_API float UTargetingSelectionTask_Trace::GetTraceLength(const FTargetingRequestHandle & TargetingHandle) const
```

Явное объявление · строки 68–68

```
68 Событие UTargetingSelectionTask_Trace::GetTraceLength допускает переопределение в Blueprint. Нативная точка реализации — GetTraceLength_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0247.md#sym-246933)

<a id="sym-247102"></a>

## UTargetingSelectionTask_Trace::GetSweptTraceRadius

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Tasks/TargetingSelectionTask_Trace.h, строка 72 · prototype

```
UE_API float UTargetingSelectionTask_Trace::GetSweptTraceRadius(const FTargetingRequestHandle & TargetingHandle) const
```

Явное объявление · строки 72–72

```
72 Событие UTargetingSelectionTask_Trace::GetSweptTraceRadius допускает переопределение в Blueprint. Нативная точка реализации — GetSweptTraceRadius_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0247.md#sym-246934)

<a id="sym-247103"></a>

## UTargetingSelectionTask_Trace::GetSweptTraceCapsuleHalfHeight

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Tasks/TargetingSelectionTask_Trace.h, строка 76 · prototype

```
UE_API float UTargetingSelectionTask_Trace::GetSweptTraceCapsuleHalfHeight(const FTargetingRequestHandle & TargetingHandle) const
```

Явное объявление · строки 76–76

```
76 Событие UTargetingSelectionTask_Trace::GetSweptTraceCapsuleHalfHeight допускает переопределение в Blueprint. Нативная точка реализации — GetSweptTraceCapsuleHalfHeight_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0247.md#sym-246935)

<a id="sym-247104"></a>

## UTargetingSelectionTask_Trace::GetSweptTraceBoxHalfExtents

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Tasks/TargetingSelectionTask_Trace.h, строка 80 · prototype

```
UE_API FVector UTargetingSelectionTask_Trace::GetSweptTraceBoxHalfExtents(const FTargetingRequestHandle & TargetingHandle) const
```

Явное объявление · строки 80–80

```
80 Событие UTargetingSelectionTask_Trace::GetSweptTraceBoxHalfExtents допускает переопределение в Blueprint. Нативная точка реализации — GetSweptTraceBoxHalfExtents_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0247.md#sym-246936)

<a id="sym-247105"></a>

## UTargetingSelectionTask_Trace::GetSweptTraceRotation

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Tasks/TargetingSelectionTask_Trace.h, строка 85 · prototype

```
UE_API FRotator UTargetingSelectionTask_Trace::GetSweptTraceRotation(const FTargetingRequestHandle & TargetingHandle) const
```

Явное объявление · строки 85–85

```
85 Событие UTargetingSelectionTask_Trace::GetSweptTraceRotation допускает переопределение в Blueprint. Нативная точка реализации — GetSweptTraceRotation_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0247.md#sym-246937)

<a id="sym-247106"></a>

## UTargetingSelectionTask_Trace::GetAdditionalActorsToIgnore

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Tasks/TargetingSelectionTask_Trace.h, строка 89 · prototype

```
UE_API void UTargetingSelectionTask_Trace::GetAdditionalActorsToIgnore(const FTargetingRequestHandle & TargetingHandle,TArray<AActor * > & OutAdditionalActorsToIgnore) const
```

Явное объявление · строки 89–89

```
89 Событие UTargetingSelectionTask_Trace::GetAdditionalActorsToIgnore допускает переопределение в Blueprint. Нативная точка реализации — GetAdditionalActorsToIgnore_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0247.md#sym-246938)

<a id="sym-247107"></a>

## UTargetingSelectionTask_Trace::ExecuteImmediateTrace

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Tasks/TargetingSelectionTask_Trace.h, строка 93 · prototype

```
void UTargetingSelectionTask_Trace::ExecuteImmediateTrace(const FTargetingRequestHandle & TargetingHandle) const
```

[Разбор связанной реализации](symbols-0247.md#sym-246940)

Комментарий исходника

```
Method to process the trace task immediately
```

<a id="sym-247108"></a>

## UTargetingSelectionTask_Trace::ExecuteAsyncTrace

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Tasks/TargetingSelectionTask_Trace.h, строка 96 · prototype

```
void UTargetingSelectionTask_Trace::ExecuteAsyncTrace(const FTargetingRequestHandle & TargetingHandle) const
```

[Разбор связанной реализации](symbols-0247.md#sym-246941)

Комментарий исходника

```
Method to process the trace task asynchronously
```

<a id="sym-247109"></a>

## UTargetingSelectionTask_Trace::HandleAsyncTraceComplete

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Tasks/TargetingSelectionTask_Trace.h, строка 99 · prototype

```
void UTargetingSelectionTask_Trace::HandleAsyncTraceComplete(const FTraceHandle & InTraceHandle,FTraceDatum & InTraceDatum,FTargetingRequestHandle TargetingHandle) const
```

[Разбор связанной реализации](symbols-0247.md#sym-246942)

Комментарий исходника

```
Callback for an async trace
```

<a id="sym-247110"></a>

## UTargetingSelectionTask_Trace::ProcessHitResults

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Tasks/TargetingSelectionTask_Trace.h, строка 102 · prototype

```
void UTargetingSelectionTask_Trace::ProcessHitResults(const FTargetingRequestHandle & TargetingHandle,const TArray<FHitResult> & Hits) const
```

[Разбор связанной реализации](symbols-0247.md#sym-246943)

Комментарий исходника

```
Method to take the hit results and store them in the targeting result data
```

<a id="sym-247111"></a>

## UTargetingSelectionTask_Trace::InitCollisionParams

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Tasks/TargetingSelectionTask_Trace.h, строка 105 · prototype

```
void UTargetingSelectionTask_Trace::InitCollisionParams(const FTargetingRequestHandle & TargetingHandle,FCollisionQueryParams & OutParams) const
```

[Разбор связанной реализации](symbols-0247.md#sym-246944)

Комментарий исходника

```
Setup CollisionQueryParams for the trace
```

<a id="sym-247112"></a>

## UTargetingSelectionTask_Trace::GetSweptTraceQuat

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Tasks/TargetingSelectionTask_Trace.h, строка 108 · prototype

```
FQuat UTargetingSelectionTask_Trace::GetSweptTraceQuat(const FVector & TraceDirection,const FTargetingRequestHandle & TargetingHandle) const
```

[Разбор связанной реализации](symbols-0247.md#sym-246939)

Комментарий исходника

```
For non-sphere shape traces, calculates the world rotation for that trace.
```

<a id="sym-247113"></a>

## UTargetingSelectionTask_Trace::CanEditChange

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Tasks/TargetingSelectionTask_Trace.h, строка 177 · prototype

```
UE_API bool UTargetingSelectionTask_Trace::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0247.md#sym-246945)

<a id="sym-247114"></a>

## UTargetingSelectionTask_Trace::DrawDebug

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Tasks/TargetingSelectionTask_Trace.h, строка 183 · prototype

```
UE_API void UTargetingSelectionTask_Trace::DrawDebug(UTargetingSubsystem * TargetingSubsystem,FTargetingDebugInfo & Info,const FTargetingRequestHandle & TargetingHandle,float XOffset,float YOffset,int32 MinTextRowsToAdvance) const
```

[Разбор связанной реализации](symbols-0247.md#sym-246946)

<a id="sym-247115"></a>

## UTargetingSelectionTask_Trace::DrawDebugTrace

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Tasks/TargetingSelectionTask_Trace.h, строка 186 · prototype

```
UE_API void UTargetingSelectionTask_Trace::DrawDebugTrace(const FTargetingRequestHandle TargetingHandle,const FVector & StartLocation,const FVector & EndLocation,const FQuat & OrientationQuat,const bool bHit,const TArray<FHitResult> & Hits) const
```

[Разбор связанной реализации](symbols-0247.md#sym-246947)

Комментарий исходника

```
Draw debug info showing the results of the shape trace used for targeting.
```

<a id="sym-247116"></a>

## UTargetingSelectionTask_Trace::BuildTraceResultsDebugString

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Tasks/TargetingSelectionTask_Trace.h, строка 187 · prototype

```
void UTargetingSelectionTask_Trace::BuildTraceResultsDebugString(const FTargetingRequestHandle & TargetingHandle,const TArray<FTargetingDefaultResultData> & TargetResults) const
```

[Разбор связанной реализации](symbols-0247.md#sym-246948)

<a id="sym-247117"></a>

## UTargetingSelectionTask_Trace::ResetTraceResultsDebugString

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Tasks/TargetingSelectionTask_Trace.h, строка 188 · prototype

```
void UTargetingSelectionTask_Trace::ResetTraceResultsDebugString(const FTargetingRequestHandle & TargetingHandle) const
```

[Разбор связанной реализации](symbols-0247.md#sym-246949)

<a id="sym-247118"></a>

## UTargetingSortTask_Base::UTargetingSortTask_Base

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Tasks/TargetingSortTask_Base.h, строка 22 · prototype

```
UE_API UTargetingSortTask_Base::UTargetingSortTask_Base(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0247.md#sym-246950)

<a id="sym-247119"></a>

## UTargetingSortTask_Base::GetScoreForTarget

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Tasks/TargetingSortTask_Base.h, строка 26 · prototype

```
UE_API float UTargetingSortTask_Base::GetScoreForTarget(const FTargetingRequestHandle & TargetingHandle,const FTargetingDefaultResultData & TargetData) const
```

[Разбор связанной реализации](symbols-0247.md#sym-246951)

Комментарий исходника

```
Called on every target to get a Score for sorting. This score will be added to the Score float in FTargetingDefaultResultData
```

<a id="sym-247120"></a>

## UTargetingSortTask_Base::Execute

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Tasks/TargetingSortTask_Base.h, строка 30 · prototype

```
UE_API void UTargetingSortTask_Base::Execute(const FTargetingRequestHandle & TargetingHandle) const
```

[Разбор связанной реализации](symbols-0247.md#sym-246952)

Комментарий исходника

```
Evaluation function called by derived classes to process the targeting request
```

<a id="sym-247121"></a>

## UTargetingSortTask_Base::DrawDebug

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Tasks/TargetingSortTask_Base.h, строка 43 · prototype

```
UE_API void UTargetingSortTask_Base::DrawDebug(UTargetingSubsystem * TargetingSubsystem,FTargetingDebugInfo & Info,const FTargetingRequestHandle & TargetingHandle,float XOffset,float YOffset,int32 MinTextRowsToAdvance) const
```

[Разбор связанной реализации](symbols-0247.md#sym-246954)

<a id="sym-247122"></a>

## UTargetingSortTask_Base::BuildPreSortDebugString

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Tasks/TargetingSortTask_Base.h, строка 44 · prototype

```
void UTargetingSortTask_Base::BuildPreSortDebugString(const FTargetingRequestHandle & TargetingHandle,const TArray<FTargetingDefaultResultData> & TargetResults) const
```

[Разбор связанной реализации](symbols-0247.md#sym-246955)

<a id="sym-247123"></a>

## UTargetingSortTask_Base::BuildPostSortDebugString

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Tasks/TargetingSortTask_Base.h, строка 45 · prototype

```
void UTargetingSortTask_Base::BuildPostSortDebugString(const FTargetingRequestHandle & TargetingHandle,const TArray<FTargetingDefaultResultData> & TargetResults) const
```

[Разбор связанной реализации](symbols-0247.md#sym-246956)

<a id="sym-247124"></a>

## UTargetingSortTask_Base::ResetSortDebugStrings

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Tasks/TargetingSortTask_Base.h, строка 46 · prototype

```
void UTargetingSortTask_Base::ResetSortDebugStrings(const FTargetingRequestHandle & TargetingHandle) const
```

[Разбор связанной реализации](symbols-0247.md#sym-246957)

<a id="sym-247125"></a>

## UTargetingTask::UTargetingTask

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Tasks/TargetingTask.h, строка 51 · prototype

```
UE_API UTargetingTask::UTargetingTask(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0247.md#sym-246958)

<a id="sym-247126"></a>

## UTargetingTask::Init

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Tasks/TargetingTask.h, строка 54 · prototype

```
UE_API void UTargetingTask::Init(const FTargetingRequestHandle & TargetingHandle) const
```

[Разбор связанной реализации](symbols-0247.md#sym-246959)

Комментарий исходника

```
Lifecycle function called when the task first begins
```

<a id="sym-247127"></a>

## UTargetingTask::Execute

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Tasks/TargetingTask.h, строка 57 · prototype

```
UE_API void UTargetingTask::Execute(const FTargetingRequestHandle & TargetingHandle) const
```

[Разбор связанной реализации](symbols-0247.md#sym-246960)

Комментарий исходника

```
Evaluation function called by derived classes to process the targeting request
```

<a id="sym-247128"></a>

## UTargetingTask::CancelAsync

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Tasks/TargetingTask.h, строка 60 · prototype

```
UE_API void UTargetingTask::CancelAsync() const
```

[Разбор связанной реализации](symbols-0247.md#sym-246961)

Комментарий исходника

```
Lifecycle function called when the task was cancelled while in the Executing Async state
```

<a id="sym-247129"></a>

## UTargetingTask::IsAsyncTargetingRequest

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Tasks/TargetingTask.h, строка 64 · prototype

```
UE_API bool UTargetingTask::IsAsyncTargetingRequest(const FTargetingRequestHandle & TargetingHandle) const
```

[Разбор связанной реализации](symbols-0247.md#sym-246962)

Комментарий исходника

```
Helper method to check if this task is running in an async targeting request
```

<a id="sym-247130"></a>

## UTargetingTask::SetTaskAsyncState

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Tasks/TargetingTask.h, строка 67 · prototype

```
UE_API void UTargetingTask::SetTaskAsyncState(const FTargetingRequestHandle & TargetingHandle,ETargetingTaskAsyncState AsyncState) const
```

[Разбор связанной реализации](symbols-0247.md#sym-246963)

Комментарий исходника

```
Helper method to set the async state for the task (as long as it is the currently running one)
```

<a id="sym-247131"></a>

## UTargetingTask::GetTaskAsyncState

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Tasks/TargetingTask.h, строка 70 · prototype

```
UE_API ETargetingTaskAsyncState UTargetingTask::GetTaskAsyncState(const FTargetingRequestHandle & TargetingHandle) const
```

[Разбор связанной реализации](symbols-0247.md#sym-246964)

Комментарий исходника

```
Helper method to check if a task is currently executing an async operation
```

<a id="sym-247132"></a>

## UTargetingTask::GetSourceContextWorld

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Tasks/TargetingTask.h, строка 73 · prototype

```
UE_API UWorld * UTargetingTask::GetSourceContextWorld(const FTargetingRequestHandle & TargetingHandle) const
```

[Разбор связанной реализации](symbols-0247.md#sym-246965)

Комментарий исходника

```
Helper method to get the world from the source context (if possible, returns nullptr if one cannot be found)
```

<a id="sym-247133"></a>

## UTargetingTask::GetTargetingSubsystem

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Tasks/TargetingTask.h, строка 77 · prototype

```
UE_API UTargetingSubsystem * UTargetingTask::GetTargetingSubsystem(const FTargetingRequestHandle & TargetingHandle) const
```

[Разбор связанной реализации](symbols-0247.md#sym-246966)

Комментарий исходника

```
Helper method to get the Targeting Subsystem in TargetingTask Blueprint Types
```

<a id="sym-247134"></a>

## UTargetingTask::DrawDebug

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Tasks/TargetingTask.h, строка 82 · function

```
void UTargetingTask::DrawDebug(UTargetingSubsystem * TargetingSubsystem,FTargetingDebugInfo & Info,const FTargetingRequestHandle & TargetingHandle,float XOffset,float YOffset,int32 MinTextRowsToAdvance=0) const
```

AST · строки 82–82

```
82 Пустое тело функции.
```

<a id="sym-247135"></a>

## UE::TargetingSystem::TTargetingDataStore::TTargetingDataStore

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Types/TargetingSystemDataStores.h, строка 28 · function

```
UE::TargetingSystem::TTargetingDataStore::TTargetingDataStore()
```

AST · строки 28–31

```
30 Записывает в ReleaseDelegateHandle значение FTargetingRequestHandle::GetReleaseHandleDelegate().AddStatic(&TTargetingDataStore::OnTargetingRequestHandleReleased)
```

<a id="sym-247136"></a>

## UE::TargetingSystem::TTargetingDataStore::~TTargetingDataStore

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Types/TargetingSystemDataStores.h, строка 33 · function

```
UE::TargetingSystem::TTargetingDataStore::~TTargetingDataStore()
```

AST · строки 33–39

```
35 Если (ReleaseDelegateHandle.IsValid())
37   Вызывает FTargetingRequestHandle::GetReleaseHandleDelegate().Remove(ReleaseDelegateHandle)
```

<a id="sym-247137"></a>

## UE::TargetingSystem::TTargetingDataStore::FindOrAdd

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Types/TargetingSystemDataStores.h, строка 41 · prototype

```
Type & UE::TargetingSystem::TTargetingDataStore::FindOrAdd(FTargetingRequestHandle Handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-247138"></a>

## UE::TargetingSystem::TTargetingDataStore::Find

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Types/TargetingSystemDataStores.h, строка 42 · prototype

```
Type * UE::TargetingSystem::TTargetingDataStore::Find(FTargetingRequestHandle Handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-247139"></a>

## UE::TargetingSystem::TTargetingDataStore::OnTargetingRequestHandleReleased

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Types/TargetingSystemDataStores.h, строка 43 · prototype

```
void UE::TargetingSystem::TTargetingDataStore::OnTargetingRequestHandleReleased(FTargetingRequestHandle Handle)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0248.md#sym-247142) · [вариант 2](symbols-0248.md#sym-247145) · [вариант 3](symbols-0248.md#sym-247148) · [вариант 4](symbols-0248.md#sym-247151) · [вариант 5](symbols-0248.md#sym-247154) · [вариант 6](symbols-0248.md#sym-247157) · [вариант 7](symbols-0248.md#sym-247160)

<a id="sym-247140"></a>

## UE::TargetingSystem::TTargetingDataStore::FindOrAdd

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Types/TargetingSystemDataStores.h, строка 64 · function

```
FTargetingRequestData & UE::TargetingSystem::TTargetingDataStore::FindOrAdd(FTargetingRequestHandle Handle)
```

Возвращает результат GTargetingRequestDataStore.Items.FindOrAdd с аргументами Handle. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 64–67

```
66 Возвращает GTargetingRequestDataStore.Items.FindOrAdd(Handle)
```

<a id="sym-247141"></a>

## UE::TargetingSystem::TTargetingDataStore::Find

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Types/TargetingSystemDataStores.h, строка 70 · function

```
FTargetingRequestData * UE::TargetingSystem::TTargetingDataStore::Find(FTargetingRequestHandle Handle)
```

Возвращает результат GTargetingRequestDataStore.Items.Find с аргументами Handle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–73

```
72 Возвращает GTargetingRequestDataStore.Items.Find(Handle)
```

<a id="sym-247142"></a>

## UE::TargetingSystem::TTargetingDataStore::OnTargetingRequestHandleReleased

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Types/TargetingSystemDataStores.h, строка 76 · function

```
void UE::TargetingSystem::TTargetingDataStore::OnTargetingRequestHandleReleased(FTargetingRequestHandle Handle)
```

Передаёт управление GTargetingRequestDataStore.Items.Remove с аргументами Handle. Сам вызов записан как отдельная инструкция.

AST · строки 76–79

```
78 Вызывает GTargetingRequestDataStore.Items.Remove(Handle)
```

<a id="sym-247143"></a>

## UE::TargetingSystem::TTargetingDataStore::FindOrAdd

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Types/TargetingSystemDataStores.h, строка 86 · function

```
const FTargetingTaskSet * & UE::TargetingSystem::TTargetingDataStore::FindOrAdd(FTargetingRequestHandle Handle)
```

Возвращает результат GTargetingTaskSetDataStore.Items.FindOrAdd с аргументами Handle. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 86–89

```
88 Возвращает GTargetingTaskSetDataStore.Items.FindOrAdd(Handle)
```

<a id="sym-247144"></a>

## UE::TargetingSystem::TTargetingDataStore::Find

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Types/TargetingSystemDataStores.h, строка 92 · function

```
const FTargetingTaskSet ** UE::TargetingSystem::TTargetingDataStore::Find(FTargetingRequestHandle Handle)
```

Возвращает результат GTargetingTaskSetDataStore.Items.Find с аргументами Handle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–95

```
94 Возвращает GTargetingTaskSetDataStore.Items.Find(Handle)
```

<a id="sym-247145"></a>

## UE::TargetingSystem::TTargetingDataStore::OnTargetingRequestHandleReleased

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Types/TargetingSystemDataStores.h, строка 98 · function

```
void UE::TargetingSystem::TTargetingDataStore::OnTargetingRequestHandleReleased(FTargetingRequestHandle Handle)
```

Передаёт управление GTargetingTaskSetDataStore.Items.Remove с аргументами Handle. Сам вызов записан как отдельная инструкция.

AST · строки 98–101

```
100 Вызывает GTargetingTaskSetDataStore.Items.Remove(Handle)
```

<a id="sym-247146"></a>

## UE::TargetingSystem::TTargetingDataStore::FindOrAdd

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Types/TargetingSystemDataStores.h, строка 108 · function

```
FTargetingSourceContext & UE::TargetingSystem::TTargetingDataStore::FindOrAdd(FTargetingRequestHandle Handle)
```

Возвращает результат GTargetingSourceDataStore.Items.FindOrAdd с аргументами Handle. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 108–111

```
110 Возвращает GTargetingSourceDataStore.Items.FindOrAdd(Handle)
```

<a id="sym-247147"></a>

## UE::TargetingSystem::TTargetingDataStore::Find

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Types/TargetingSystemDataStores.h, строка 114 · function

```
FTargetingSourceContext * UE::TargetingSystem::TTargetingDataStore::Find(FTargetingRequestHandle Handle)
```

Возвращает результат GTargetingSourceDataStore.Items.Find с аргументами Handle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–117

```
116 Возвращает GTargetingSourceDataStore.Items.Find(Handle)
```

<a id="sym-247148"></a>

## UE::TargetingSystem::TTargetingDataStore::OnTargetingRequestHandleReleased

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Types/TargetingSystemDataStores.h, строка 120 · function

```
void UE::TargetingSystem::TTargetingDataStore::OnTargetingRequestHandleReleased(FTargetingRequestHandle Handle)
```

Передаёт управление GTargetingSourceDataStore.Items.Remove с аргументами Handle. Сам вызов записан как отдельная инструкция.

AST · строки 120–123

```
122 Вызывает GTargetingSourceDataStore.Items.Remove(Handle)
```

<a id="sym-247149"></a>

## UE::TargetingSystem::TTargetingDataStore::FindOrAdd

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Types/TargetingSystemDataStores.h, строка 130 · function

```
FTargetingDefaultResultsSet & UE::TargetingSystem::TTargetingDataStore::FindOrAdd(FTargetingRequestHandle Handle)
```

Возвращает результат GTargetingResultsDataStore.Items.FindOrAdd с аргументами Handle. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 130–133

```
132 Возвращает GTargetingResultsDataStore.Items.FindOrAdd(Handle)
```

<a id="sym-247150"></a>

## UE::TargetingSystem::TTargetingDataStore::Find

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Types/TargetingSystemDataStores.h, строка 136 · function

```
FTargetingDefaultResultsSet * UE::TargetingSystem::TTargetingDataStore::Find(FTargetingRequestHandle Handle)
```

Возвращает результат GTargetingResultsDataStore.Items.Find с аргументами Handle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 136–139

```
138 Возвращает GTargetingResultsDataStore.Items.Find(Handle)
```

<a id="sym-247151"></a>

## UE::TargetingSystem::TTargetingDataStore::OnTargetingRequestHandleReleased

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Types/TargetingSystemDataStores.h, строка 142 · function

```
void UE::TargetingSystem::TTargetingDataStore::OnTargetingRequestHandleReleased(FTargetingRequestHandle Handle)
```

Передаёт управление GTargetingResultsDataStore.Items.Remove с аргументами Handle. Сам вызов записан как отдельная инструкция.

AST · строки 142–145

```
144 Вызывает GTargetingResultsDataStore.Items.Remove(Handle)
```

<a id="sym-247152"></a>

## UE::TargetingSystem::TTargetingDataStore::FindOrAdd

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Types/TargetingSystemDataStores.h, строка 152 · function

```
FTargetingAsyncTaskData & UE::TargetingSystem::TTargetingDataStore::FindOrAdd(FTargetingRequestHandle Handle)
```

Возвращает результат GTargetingAsyncTaskDataStore.Items.FindOrAdd с аргументами Handle. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 152–155

```
154 Возвращает GTargetingAsyncTaskDataStore.Items.FindOrAdd(Handle)
```

<a id="sym-247153"></a>

## UE::TargetingSystem::TTargetingDataStore::Find

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Types/TargetingSystemDataStores.h, строка 158 · function

```
FTargetingAsyncTaskData * UE::TargetingSystem::TTargetingDataStore::Find(FTargetingRequestHandle Handle)
```

Возвращает результат GTargetingAsyncTaskDataStore.Items.Find с аргументами Handle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 158–161

```
160 Возвращает GTargetingAsyncTaskDataStore.Items.Find(Handle)
```

<a id="sym-247154"></a>

## UE::TargetingSystem::TTargetingDataStore::OnTargetingRequestHandleReleased

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Types/TargetingSystemDataStores.h, строка 164 · function

```
void UE::TargetingSystem::TTargetingDataStore::OnTargetingRequestHandleReleased(FTargetingRequestHandle Handle)
```

Передаёт управление GTargetingAsyncTaskDataStore.Items.Remove с аргументами Handle. Сам вызов записан как отдельная инструкция.

AST · строки 164–167

```
166 Вызывает GTargetingAsyncTaskDataStore.Items.Remove(Handle)
```

<a id="sym-247155"></a>

## UE::TargetingSystem::TTargetingDataStore::FindOrAdd

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Types/TargetingSystemDataStores.h, строка 173 · function

```
FTargetingImmediateTaskData & UE::TargetingSystem::TTargetingDataStore::FindOrAdd(FTargetingRequestHandle Handle)
```

Возвращает результат GTargetingImmediateTaskDataStore.Items.FindOrAdd с аргументами Handle. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 173–176

```
175 Возвращает GTargetingImmediateTaskDataStore.Items.FindOrAdd(Handle)
```

<a id="sym-247156"></a>

## UE::TargetingSystem::TTargetingDataStore::Find

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Types/TargetingSystemDataStores.h, строка 179 · function

```
FTargetingImmediateTaskData * UE::TargetingSystem::TTargetingDataStore::Find(FTargetingRequestHandle Handle)
```

Возвращает результат GTargetingImmediateTaskDataStore.Items.Find с аргументами Handle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 179–182

```
181 Возвращает GTargetingImmediateTaskDataStore.Items.Find(Handle)
```

<a id="sym-247157"></a>

## UE::TargetingSystem::TTargetingDataStore::OnTargetingRequestHandleReleased

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Types/TargetingSystemDataStores.h, строка 185 · function

```
void UE::TargetingSystem::TTargetingDataStore::OnTargetingRequestHandleReleased(FTargetingRequestHandle Handle)
```

Передаёт управление GTargetingImmediateTaskDataStore.Items.Remove с аргументами Handle. Сам вызов записан как отдельная инструкция.

AST · строки 185–188

```
187 Вызывает GTargetingImmediateTaskDataStore.Items.Remove(Handle)
```

<a id="sym-247158"></a>

## UE::TargetingSystem::TTargetingDataStore::FindOrAdd

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Types/TargetingSystemDataStores.h, строка 196 · function

```
FTargetingDebugData & UE::TargetingSystem::TTargetingDataStore::FindOrAdd(FTargetingRequestHandle Handle)
```

Возвращает результат GTargetingDebugDataStore.Items.FindOrAdd с аргументами Handle. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 196–199

```
198 Возвращает GTargetingDebugDataStore.Items.FindOrAdd(Handle)
```

<a id="sym-247159"></a>

## UE::TargetingSystem::TTargetingDataStore::Find

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Types/TargetingSystemDataStores.h, строка 202 · function

```
FTargetingDebugData * UE::TargetingSystem::TTargetingDataStore::Find(FTargetingRequestHandle Handle)
```

Возвращает результат GTargetingDebugDataStore.Items.Find с аргументами Handle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 202–205

```
204 Возвращает GTargetingDebugDataStore.Items.Find(Handle)
```

<a id="sym-247160"></a>

## UE::TargetingSystem::TTargetingDataStore::OnTargetingRequestHandleReleased

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Types/TargetingSystemDataStores.h, строка 208 · function

```
void UE::TargetingSystem::TTargetingDataStore::OnTargetingRequestHandleReleased(FTargetingRequestHandle Handle)
```

Внешние ветви препроцессора по исходному тексту

```
#if ENABLE_DRAW_DEBUG
```

Передаёт управление GTargetingDebugDataStore.Items.Remove с аргументами Handle. Сам вызов записан как отдельная инструкция.

AST · строки 208–211

```
210 Вызывает GTargetingDebugDataStore.Items.Remove(Handle)
```

<a id="sym-247161"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Types/TargetingSystemLogs.h, строка 9 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogTargetingSystem,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-247162"></a>

## FTargetingRequestHandle::FTargetingRequestHandle

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Types/TargetingSystemTypes.h, строка 34 · function

```
FTargetingRequestHandle::FTargetingRequestHandle()
```

AST · строки 34–36

```
35 Инициализирует — : Handle(0)
36 Пустое тело функции.
```

<a id="sym-247163"></a>

## FTargetingRequestHandle::FTargetingRequestHandle

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Types/TargetingSystemTypes.h, строка 38 · function

```
FTargetingRequestHandle::FTargetingRequestHandle(const int32 InHandle)
```

AST · строки 38–40

```
39 Инициализирует — : Handle(InHandle)
40 Пустое тело функции.
```

<a id="sym-247164"></a>

## FTargetingRequestHandle::IsValid

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Types/TargetingSystemTypes.h, строка 45 · function

```
bool FTargetingRequestHandle::IsValid() const
```

AST · строки 45–45

```
45 Возвращает (Handle != 0)
```

<a id="sym-247165"></a>

## FTargetingRequestHandle::Reset

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Types/TargetingSystemTypes.h, строка 48 · prototype

```
void FTargetingRequestHandle::Reset()
```

[Разбор связанной реализации](symbols-0247.md#sym-246967)

Комментарий исходника

```
Method to reset the handle
```

<a id="sym-247166"></a>

## FTargetingRequestHandle::NetSerialize

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Types/TargetingSystemTypes.h, строка 51 · prototype

```
bool FTargetingRequestHandle::NetSerialize(FArchive & Ar,class UPackageMap * Map,bool & bOutSuccess)
```

[Разбор связанной реализации](symbols-0247.md#sym-246968)

Комментарий исходника

```
We override NetSeralize because we should never be network serializing this handle
```

<a id="sym-247167"></a>

## FTargetingRequestHandle::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Types/TargetingSystemTypes.h, строка 54 · prototype

```
FTargetingRequestHandle::DECLARE_MULTICAST_DELEGATE_OneParam(FOnTargetingRequestHandleReleased,FTargetingRequestHandle)
```

Явное объявление · строки 54–54

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnTargetingRequestHandleReleased,FTargetingRequestHandle). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-247168"></a>

## FTargetingRequestHandle::operator ==

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Types/TargetingSystemTypes.h, строка 58 · function

```
bool FTargetingRequestHandle::operator ==(const FTargetingRequestHandle & InHandle) const
```

Результат определяет оператор == для левого операнда Handle и правого операнда InHandle.Handle.

AST · строки 58–58

```
58 Возвращает Handle == InHandle.Handle
```

<a id="sym-247169"></a>

## FTargetingRequestHandle::operator !=

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Types/TargetingSystemTypes.h, строка 59 · function

```
bool FTargetingRequestHandle::operator !=(const FTargetingRequestHandle & InHandle) const
```

AST с фрагментами · строки 59–59

```
59 Возвращает !this->operator==(InHandle)
```

<a id="sym-247170"></a>

## operator <

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Types/TargetingSystemTypes.h, строка 60 · function

```
bool operator <(const FTargetingRequestHandle & Lhs,const FTargetingRequestHandle & Rhs)
```

Результат определяет оператор < для левого операнда Lhs.Handle и правого операнда Rhs.Handle.

AST · строки 60–63

```
62 Возвращает Lhs.Handle < Rhs.Handle
```

<a id="sym-247171"></a>

## FTargetingTaskSet::FindOrAdd

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Types/TargetingSystemTypes.h, строка 90 · prototype

```
const FTargetingTaskSet * & FTargetingTaskSet::FindOrAdd(FTargetingRequestHandle Handle)
```

[Разбор связанной реализации](symbols-0247.md#sym-246970)

Комментарий исходника

```
Convenience method to make using the global data store easier
```

<a id="sym-247172"></a>

## FTargetingTaskSet::Find

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Types/TargetingSystemTypes.h, строка 91 · prototype

```
const FTargetingTaskSet ** FTargetingTaskSet::Find(FTargetingRequestHandle Handle)
```

[Разбор связанной реализации](symbols-0247.md#sym-246971)

<a id="sym-247173"></a>

## FTargetingDefaultResultData::FTargetingDefaultResultData

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Types/TargetingSystemTypes.h, строка 108 · function

```
FTargetingDefaultResultData::FTargetingDefaultResultData()
```

AST · строки 108–109

```
109 Пустое тело функции.
```

<a id="sym-247174"></a>

## FTargetingDefaultResultsSet::FTargetingDefaultResultsSet

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Types/TargetingSystemTypes.h, строка 133 · function

```
FTargetingDefaultResultsSet::FTargetingDefaultResultsSet()
```

AST · строки 133–134

```
134 Пустое тело функции.
```

<a id="sym-247175"></a>

## FTargetingDefaultResultsSet::FindOrAdd

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Types/TargetingSystemTypes.h, строка 137 · prototype

```
FTargetingDefaultResultsSet & FTargetingDefaultResultsSet::FindOrAdd(FTargetingRequestHandle Handle)
```

[Разбор связанной реализации](symbols-0247.md#sym-246972)

Комментарий исходника

```
Convenience method to make using the global data store easier
```

<a id="sym-247176"></a>

## FTargetingDefaultResultsSet::Find

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Types/TargetingSystemTypes.h, строка 138 · prototype

```
FTargetingDefaultResultsSet * FTargetingDefaultResultsSet::Find(FTargetingRequestHandle Handle)
```

[Разбор связанной реализации](symbols-0247.md#sym-246973)

<a id="sym-247177"></a>

## FTargetingSourceContext::FindOrAdd

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Types/TargetingSystemTypes.h, строка 158 · prototype

```
FTargetingSourceContext & FTargetingSourceContext::FindOrAdd(FTargetingRequestHandle Handle)
```

[Разбор связанной реализации](symbols-0247.md#sym-246974)

Комментарий исходника

```
Convenience method to make using the global data store easier
```

<a id="sym-247178"></a>

## FTargetingSourceContext::Find

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Types/TargetingSystemTypes.h, строка 159 · prototype

```
FTargetingSourceContext * FTargetingSourceContext::Find(FTargetingRequestHandle Handle)
```

[Разбор связанной реализации](symbols-0247.md#sym-246975)

<a id="sym-247179"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Types/TargetingSystemTypes.h, строка 184 · prototype

```
DECLARE_DELEGATE_OneParam(FTargetingRequestDelegate,FTargetingRequestHandle)
```

Явное объявление · строки 184–184

```
Объявляет одноадресный делегат. Аргументы объявления — (FTargetingRequestDelegate,FTargetingRequestHandle). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-247180"></a>

## DECLARE_DYNAMIC_DELEGATE_OneParam

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Types/TargetingSystemTypes.h, строка 185 · prototype

```
DECLARE_DYNAMIC_DELEGATE_OneParam(FTargetingRequestDynamicDelegate,FTargetingRequestHandle,TargetingRequestHandle)
```

Явное объявление · строки 185–185

```
Объявляет одноадресный делегат. Аргументы объявления — (FTargetingRequestDynamicDelegate,FTargetingRequestHandle,TargetingRequestHandle). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:52  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-247181"></a>

## FTargetingRequestData::FTargetingRequestData

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Types/TargetingSystemTypes.h, строка 199 · function

```
FTargetingRequestData::FTargetingRequestData()
```

AST · строки 199–201

```
200 Инициализирует — : bComplete(false)
201 Пустое тело функции.
```

<a id="sym-247182"></a>

## FTargetingRequestData::FindOrAdd

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Types/TargetingSystemTypes.h, строка 204 · prototype

```
FTargetingRequestData & FTargetingRequestData::FindOrAdd(FTargetingRequestHandle Handle)
```

[Разбор связанной реализации](symbols-0247.md#sym-246976)

Комментарий исходника

```
Convenience method to make using the global data store easier
```

<a id="sym-247183"></a>

## FTargetingRequestData::Find

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Types/TargetingSystemTypes.h, строка 205 · prototype

```
FTargetingRequestData * FTargetingRequestData::Find(FTargetingRequestHandle Handle)
```

[Разбор связанной реализации](symbols-0247.md#sym-246977)

<a id="sym-247184"></a>

## FTargetingRequestData::Initialize

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Types/TargetingSystemTypes.h, строка 208 · prototype

```
void FTargetingRequestData::Initialize(FTargetingRequestDelegate CompletionDelegate,FTargetingRequestDynamicDelegate CompletionDynamicDelegate,UTargetingSubsystem * Subsystem)
```

[Разбор связанной реализации](symbols-0247.md#sym-246978)

Комментарий исходника

```
Initializes the targeting request data for async processing
```

<a id="sym-247185"></a>

## FTargetingRequestData::BroadcastTargetingRequestDelegate

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Types/TargetingSystemTypes.h, строка 211 · prototype

```
void FTargetingRequestData::BroadcastTargetingRequestDelegate(FTargetingRequestHandle TargetingRequestHandle)
```

[Разбор связанной реализации](symbols-0247.md#sym-246979)

Комментарий исходника

```
Broadcasts the targeting request delegate
```

<a id="sym-247186"></a>

## FTargetingAsyncTaskData::FTargetingAsyncTaskData

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Types/TargetingSystemTypes.h, строка 248 · function

```
FTargetingAsyncTaskData::FTargetingAsyncTaskData()
```

AST · строки 248–252

```
249 Инициализирует — : bAsyncRequest(false) , bReleaseOnCompletion(false) , bRequeueOnCompletion(false)
252 Пустое тело функции.
```

<a id="sym-247187"></a>

## FTargetingAsyncTaskData::FindOrAdd

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Types/TargetingSystemTypes.h, строка 255 · prototype

```
FTargetingAsyncTaskData & FTargetingAsyncTaskData::FindOrAdd(FTargetingRequestHandle Handle)
```

[Разбор связанной реализации](symbols-0247.md#sym-246980)

Комментарий исходника

```
Convenience method to make using the global data store easier
```

<a id="sym-247188"></a>

## FTargetingAsyncTaskData::Find

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Types/TargetingSystemTypes.h, строка 256 · prototype

```
FTargetingAsyncTaskData * FTargetingAsyncTaskData::Find(FTargetingRequestHandle Handle)
```

[Разбор связанной реализации](symbols-0247.md#sym-246981)

<a id="sym-247189"></a>

## FTargetingAsyncTaskData::InitializeForAsyncProcessing

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Types/TargetingSystemTypes.h, строка 259 · prototype

```
void FTargetingAsyncTaskData::InitializeForAsyncProcessing()
```

[Разбор связанной реализации](symbols-0247.md#sym-246982)

Комментарий исходника

```
Initializes the targeting request data for async processing
```

<a id="sym-247190"></a>

## FTargetingImmediateTaskData::FTargetingImmediateTaskData

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Types/TargetingSystemTypes.h, строка 288 · function

```
FTargetingImmediateTaskData::FTargetingImmediateTaskData()
```

AST · строки 288–290

```
289 Инициализирует — : bReleaseOnCompletion(false)
290 Пустое тело функции.
```

<a id="sym-247191"></a>

## FTargetingImmediateTaskData::FindOrAdd

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Types/TargetingSystemTypes.h, строка 293 · prototype

```
FTargetingImmediateTaskData & FTargetingImmediateTaskData::FindOrAdd(FTargetingRequestHandle Handle)
```

[Разбор связанной реализации](symbols-0247.md#sym-246983)

Комментарий исходника

```
Convenience method to make using the global data store easier
```

<a id="sym-247192"></a>

## FTargetingImmediateTaskData::Find

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Types/TargetingSystemTypes.h, строка 294 · prototype

```
FTargetingImmediateTaskData * FTargetingImmediateTaskData::Find(FTargetingRequestHandle Handle)
```

[Разбор связанной реализации](symbols-0247.md#sym-246984)

<a id="sym-247193"></a>

## FTargetingDebugData::FTargetingDebugData

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Types/TargetingSystemTypes.h, строка 313 · function

```
FTargetingDebugData::FTargetingDebugData()
```

AST · строки 313–314

```
314 Пустое тело функции.
```

<a id="sym-247194"></a>

## FTargetingDebugData::FindOrAdd

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Types/TargetingSystemTypes.h, строка 318 · prototype

```
FTargetingDebugData & FTargetingDebugData::FindOrAdd(FTargetingRequestHandle Handle)
```

[Разбор связанной реализации](symbols-0247.md#sym-246985)

Комментарий исходника

```
Convenience method to make using the global data store easier
```

<a id="sym-247195"></a>

## FTargetingDebugData::Find

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Types/TargetingSystemTypes.h, строка 319 · prototype

```
FTargetingDebugData * FTargetingDebugData::Find(FTargetingRequestHandle Handle)
```

[Разбор связанной реализации](symbols-0247.md#sym-246986)

<a id="sym-247196"></a>

## FGauntletModuleImpl::StartupModule

Plugins/Experimental/Gauntlet/Source/Gauntlet/Private/GauntletModule.cpp, строка 25 · prototype

```
void FGauntletModuleImpl::StartupModule()
```

[Разбор связанной реализации](symbols-0248.md#sym-247217)

Комментарий исходника

```
IModuleInterface interface
```

<a id="sym-247197"></a>

## FGauntletModuleImpl::ShutdownModule

Plugins/Experimental/Gauntlet/Source/Gauntlet/Private/GauntletModule.cpp, строка 26 · prototype

```
void FGauntletModuleImpl::ShutdownModule()
```

[Разбор связанной реализации](symbols-0248.md#sym-247221)

<a id="sym-247198"></a>

## FGauntletModuleImpl::SetGameStateToTestStateMapping

Plugins/Experimental/Gauntlet/Source/Gauntlet/Private/GauntletModule.cpp, строка 29 · prototype

```
void FGauntletModuleImpl::SetGameStateToTestStateMapping(const TMap<UClass *,FName> & Mapping)
```

[Разбор связанной реализации](symbols-0248.md#sym-247223)

Комментарий исходника

```
GauntletModule interface
```

<a id="sym-247199"></a>

## FGauntletModuleImpl::SetWorldToTestStateMapping

Plugins/Experimental/Gauntlet/Source/Gauntlet/Private/GauntletModule.cpp, строка 30 · prototype

```
void FGauntletModuleImpl::SetWorldToTestStateMapping(const TMap<FString,FName> & Mapping)
```

[Разбор связанной реализации](symbols-0248.md#sym-247224)

<a id="sym-247200"></a>

## FGauntletModuleImpl::BroadcastStateChange

Plugins/Experimental/Gauntlet/Source/Gauntlet/Private/GauntletModule.cpp, строка 31 · prototype

```
void FGauntletModuleImpl::BroadcastStateChange(FName NewState)
```

[Разбор связанной реализации](symbols-0248.md#sym-247226)

<a id="sym-247201"></a>

## FGauntletModuleImpl::GetCurrentState

Plugins/Experimental/Gauntlet/Source/Gauntlet/Private/GauntletModule.cpp, строка 32 · function

```
FName FGauntletModuleImpl::GetCurrentState() const
```

AST · строки 32–32

```
32 Возвращает CurrentState
```

<a id="sym-247202"></a>

## FGauntletModuleImpl::GetTimeInCurrentState

Plugins/Experimental/Gauntlet/Source/Gauntlet/Private/GauntletModule.cpp, строка 33 · function

```
double FGauntletModuleImpl::GetTimeInCurrentState() const
```

AST · строки 33–33

```
33 Возвращает TimeInCurrentState
```

<a id="sym-247203"></a>

## FGauntletModuleImpl::GetCurrentMap

Plugins/Experimental/Gauntlet/Source/Gauntlet/Private/GauntletModule.cpp, строка 35 · function

```
FString FGauntletModuleImpl::GetCurrentMap() const
```

AST · строки 35–35

```
35 Возвращает CurrentMap
```

<a id="sym-247204"></a>

## FGauntletModuleImpl::SetScreenshotPeriod

Plugins/Experimental/Gauntlet/Source/Gauntlet/Private/GauntletModule.cpp, строка 37 · function

```
void FGauntletModuleImpl::SetScreenshotPeriod(float Period)
```

Выполняет присваивание ScreenshotPeriod из Period. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 37–37

```
37 Записывает в ScreenshotPeriod значение Period
```

<a id="sym-247205"></a>

## FGauntletModuleImpl::MarkHeartbeatActive

Plugins/Experimental/Gauntlet/Source/Gauntlet/Private/GauntletModule.cpp, строка 39 · prototype

```
void FGauntletModuleImpl::MarkHeartbeatActive(const FString & OptionalStatusMessage=FString ())
```

[Разбор связанной реализации](symbols-0248.md#sym-247232)

<a id="sym-247206"></a>

## FGauntletModuleImpl::GetTestController

Plugins/Experimental/Gauntlet/Source/Gauntlet/Private/GauntletModule.cpp, строка 41 · prototype

```
UGauntletTestController * FGauntletModuleImpl::GetTestController(UClass * ControllerClass)
```

[Разбор связанной реализации](symbols-0248.md#sym-247233)

<a id="sym-247207"></a>

## FGauntletModuleImpl::AddReferencedObjects

Plugins/Experimental/Gauntlet/Source/Gauntlet/Private/GauntletModule.cpp, строка 49 · prototype

```
void FGauntletModuleImpl::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0248.md#sym-247225)

Комментарий исходника

```
FGCObject interface - add references to our UObject-inherited controllers to prevent
them being collected
```

<a id="sym-247208"></a>

## FGauntletModuleImpl::GetReferencerName

Plugins/Experimental/Gauntlet/Source/Gauntlet/Private/GauntletModule.cpp, строка 50 · function

```
FString FGauntletModuleImpl::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FGauntletModuleImpl". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–53

```
52 Возвращает TEXT("FGauntletModuleImpl")
```

<a id="sym-247209"></a>

## FGauntletModuleImpl::InnerPostMapChange

Plugins/Experimental/Gauntlet/Source/Gauntlet/Private/GauntletModule.cpp, строка 56 · prototype

```
void FGauntletModuleImpl::InnerPostMapChange(UWorld * World)
```

[Разбор связанной реализации](symbols-0248.md#sym-247228)

Комментарий исходника

```
Handler for PostMapChange delegate
```

<a id="sym-247210"></a>

## FGauntletModuleImpl::InnerPreMapChange

Plugins/Experimental/Gauntlet/Source/Gauntlet/Private/GauntletModule.cpp, строка 59 · prototype

```
void FGauntletModuleImpl::InnerPreMapChange(const FString & MapName)
```

[Разбор связанной реализации](symbols-0248.md#sym-247227)

Комментарий исходника

```
Handler for PreMapChange delegate
```

<a id="sym-247211"></a>

## FGauntletModuleImpl::InnerTick

Plugins/Experimental/Gauntlet/Source/Gauntlet/Private/GauntletModule.cpp, строка 62 · prototype

```
void FGauntletModuleImpl::InnerTick(const float TimeDelta)
```

[Разбор связанной реализации](symbols-0248.md#sym-247229)

Комментарий исходника

```
Tick callback
```

<a id="sym-247212"></a>

## FGauntletModuleImpl::PerformInitialization

Plugins/Experimental/Gauntlet/Source/Gauntlet/Private/GauntletModule.cpp, строка 65 · prototype

```
void FGauntletModuleImpl::PerformInitialization()
```

[Разбор связанной реализации](symbols-0248.md#sym-247219)

Комментарий исходника

```
Performs actual initialization
```

<a id="sym-247213"></a>

## FGauntletModuleImpl::LoadControllers

Plugins/Experimental/Gauntlet/Source/Gauntlet/Private/GauntletModule.cpp, строка 68 · prototype

```
void FGauntletModuleImpl::LoadControllers()
```

[Разбор связанной реализации](symbols-0248.md#sym-247222)

Комментарий исходника

```
Loads all controllers based on command line arts
```

<a id="sym-247214"></a>

## FGauntletModuleImpl::TakeScreenshot

Plugins/Experimental/Gauntlet/Source/Gauntlet/Private/GauntletModule.cpp, строка 70 · prototype

```
void FGauntletModuleImpl::TakeScreenshot()
```

[Разбор связанной реализации](symbols-0248.md#sym-247230)

<a id="sym-247215"></a>

## FGauntletModuleImpl::LogHeartbeat

Plugins/Experimental/Gauntlet/Source/Gauntlet/Private/GauntletModule.cpp, строка 73 · prototype

```
void FGauntletModuleImpl::LogHeartbeat()
```

[Разбор связанной реализации](symbols-0248.md#sym-247231)

Комментарий исходника

```
Prints a heartbeat message to the log
```

<a id="sym-247216"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/Gauntlet/Source/Gauntlet/Private/GauntletModule.cpp, строка 111 · prototype

```
IMPLEMENT_MODULE(FGauntletModuleImpl,Gauntlet)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-247217"></a>

## FGauntletModuleImpl::StartupModule

Plugins/Experimental/Gauntlet/Source/Gauntlet/Private/GauntletModule.cpp, строка 118 · function

```
void FGauntletModuleImpl::StartupModule()
```

AST с фрагментами · строки 118–141

```
120 Записывает в StateSet значение false
121 Записывает в CurrentGameStateClass значение nullptr
122 Записывает в TimeInCurrentState значение 0
123 Записывает в LastScreenshotTime значение 0.0f
124 Записывает в ScreenshotPeriod значение 0.0f
125 Записывает в bHeartbeatActive значение false
126 Записывает в HeartbeatPeriod значение 0.0f
127 Записывает в LastHeartbeatTime значение 0.f
128 Записывает в HeartbeatStatus значение FString()
130 Если (IsRunningGame() || IsRunningDedicatedServer())
132   Вызывает UE_LOGF(LogGauntlet, Display, "Gauntlet Initialized")
133   Вызывает FCoreDelegates::GetOnPostEngineInit().AddRaw(this, &FGauntletModuleImpl::PerformInitialization)
135 Ветка препроцессора — #if WITH_EDITOR
136   Операция — else { FEditorDelegates::PreBeginPIE.AddLambda([this](bool bIsSimulating){ this->PerformInitialization(); }); }
```

<a id="sym-247218"></a>

## FGauntletModuleImpl::StartupModule::__anone133505e0102

Plugins/Experimental/Gauntlet/Source/Gauntlet/Private/GauntletModule.cpp, строка 138 · function

```
FGauntletModuleImpl::StartupModule::__anone133505e0102(bool bIsSimulating)
```

Лямбда AST · строки 138–138

```
138 Захват лямбды — [this]
138 Вызывает this->PerformInitialization()
```

<a id="sym-247219"></a>

## FGauntletModuleImpl::PerformInitialization

Plugins/Experimental/Gauntlet/Source/Gauntlet/Private/GauntletModule.cpp, строка 143 · function

```
void FGauntletModuleImpl::PerformInitialization()
```

AST · строки 143–167

```
145 Если (Controllers.Num() == 0)
147   Вызывает FCoreUObjectDelegates::PostLoadMapWithWorld.AddRaw(this, &FGauntletModuleImpl::InnerPostMapChange)
148   Вызывает FCoreUObjectDelegates::PreLoadMap.AddRaw(this, &FGauntletModuleImpl::InnerPreMapChange)
150   Вызывает FParse::Value(FCommandLine::Get(), TEXT("gauntlet.screenshotperiod="), ScreenshotPeriod)
151   Вызывает FParse::Value(FCommandLine::Get(), TEXT("gauntlet.heartbeatperiod="), HeartbeatPeriod)
153   Вызывает LoadControllers()
155   Объявляет — float kTickRate = 1.0f;
156   Вызывает FParse::Value(FCommandLine::Get(), TEXT("gauntlet.tickrate="), kTickRate)
159   Записывает в TickHandle значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda([this, kTickRate](float TimeDelta) { // ticker passes in frame-delta, not tick delta... InnerTick(kTickRate); return true; }), kTickRate)
```

<a id="sym-247220"></a>

## FGauntletModuleImpl::PerformInitialization::__anone133505e0202

Plugins/Experimental/Gauntlet/Source/Gauntlet/Private/GauntletModule.cpp, строка 160 · function

```
FGauntletModuleImpl::PerformInitialization::__anone133505e0202(float TimeDelta)
```

Лямбда AST · строки 160–164

```
159 Захват лямбды — [this, kTickRate]
162 Вызывает InnerTick(kTickRate)
163 Возвращает true
```

<a id="sym-247221"></a>

## FGauntletModuleImpl::ShutdownModule

Plugins/Experimental/Gauntlet/Source/Gauntlet/Private/GauntletModule.cpp, строка 169 · function

```
void FGauntletModuleImpl::ShutdownModule()
```

AST · строки 169–183

```
171 Вызывает FCoreDelegates::GetOnPostEngineInit().RemoveAll(this)
172 Вызывает FCoreUObjectDelegates::PreLoadMap.RemoveAll(this)
173 Вызывает FCoreUObjectDelegates::PostLoadMapWithWorld.RemoveAll(this)
175 Если (TickHandle.IsValid())
177   Вызывает FTSTicker::RemoveTicker(TickHandle)
178   Вызывает TickHandle.Reset()
181 Вызывает UE_LOGF(LogGauntlet, Log, "Gauntlet Shutdown")
```

<a id="sym-247222"></a>

## FGauntletModuleImpl::LoadControllers

Plugins/Experimental/Gauntlet/Source/Gauntlet/Private/GauntletModule.cpp, строка 185 · function

```
void FGauntletModuleImpl::LoadControllers()
```

AST · строки 185–251

```
187 Объявляет — FString ControllerString;
189 Вызывает FParse::Value(FCommandLine::Get(), TEXT("gauntlet="), ControllerString, false)
191 Если (ControllerString.Len())
193   Объявляет — TArray<FString> ControllerNames;
195   Вызывает ControllerString.ParseIntoArrayWS(ControllerNames, TEXT(","))
197   Объявляет — TSet<FString> ControllersToCreate;
199   Перебор — for (const FString& Name : ControllerNames)
201     Объявляет — UClass* TestClass = nullptr;
203     Цикл — for (TObjectIterator<UClass> It; It; ++It)
205       Объявляет — UClass* Class = *It;
207       Объявляет — FString FullName = Name;
210       Объявляет — FString PartialName1 = Name + TEXT("Controller");
211       Объявляет — FString PartialName2 = FString(TEXT("Controller")) + Name;
213       Если (Class->IsChildOf<UGauntletTestController>())
215         Объявляет — FString ClassName = Class->GetName();
216         Если (ClassName == FullName || ClassName.EndsWith(PartialName1) || ClassName.EndsWith(PartialName2))
220           Объявляет — bool GauntletDefault = ClassName.StartsWith(TEXT("Gauntlet"));
222           Записывает в TestClass значение Class
225           Если (!GauntletDefault)
227             Выходит из ближайшего цикла или switch — break;
233     Вызывает checkf(TestClass, TEXT("Could not find class for controller %s"), *Name)
235     Объявляет — UGauntletTestController* NewController = NewObject<UGauntletTestController>(GetTransientPackage(), TestClass);
237     Вызывает check(NewController)
239     Вызывает UE_LOGF(LogGauntlet, Display, "Added Gauntlet controller %ls", *Name)
243     Вызывает Controllers.Add(NewController)
247 Перебор — for (auto Controller : Controllers)
249   Вызывает Controller->OnInit()
```

<a id="sym-247223"></a>

## FGauntletModuleImpl::SetGameStateToTestStateMapping

Plugins/Experimental/Gauntlet/Source/Gauntlet/Private/GauntletModule.cpp, строка 254 · function

```
void FGauntletModuleImpl::SetGameStateToTestStateMapping(const TMap<UClass *,FName> & Mapping)
```

Выполняет присваивание GameStateStateMap из Mapping. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 254–257

```
256 Записывает в GameStateStateMap значение Mapping
```

<a id="sym-247224"></a>

## FGauntletModuleImpl::SetWorldToTestStateMapping

Plugins/Experimental/Gauntlet/Source/Gauntlet/Private/GauntletModule.cpp, строка 259 · function

```
void FGauntletModuleImpl::SetWorldToTestStateMapping(const TMap<FString,FName> & Mapping)
```

Выполняет присваивание MapGameStateMap из Mapping. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 259–262

```
261 Записывает в MapGameStateMap значение Mapping
```

<a id="sym-247225"></a>

## FGauntletModuleImpl::AddReferencedObjects

Plugins/Experimental/Gauntlet/Source/Gauntlet/Private/GauntletModule.cpp, строка 264 · function

```
void FGauntletModuleImpl::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 264–270

```
266 Перебор — for (auto& Controller : Controllers)
268   Вызывает Collector.AddReferencedObject(Controller)
```

<a id="sym-247226"></a>

## FGauntletModuleImpl::BroadcastStateChange

Plugins/Experimental/Gauntlet/Source/Gauntlet/Private/GauntletModule.cpp, строка 272 · function

```
void FGauntletModuleImpl::BroadcastStateChange(FName NewState)
```

AST · строки 272–289

```
274 Если (NewState == CurrentState && StateSet)
276   Завершает вызов без значения
279 Перебор — for (auto Controller : Controllers)
281   Вызывает Controller->OnStateChange(CurrentState, NewState)
284 Записывает в CurrentState значение NewState
285 Записывает в StateSet значение true
286 Записывает в TimeInCurrentState значение 0.0
288 Вызывает UE_LOGF(LogGauntlet, Display, "Changed state to %ls", *NewState.ToString())
```

<a id="sym-247227"></a>

## FGauntletModuleImpl::InnerPreMapChange

Plugins/Experimental/Gauntlet/Source/Gauntlet/Private/GauntletModule.cpp, строка 291 · function

```
void FGauntletModuleImpl::InnerPreMapChange(const FString & MapName)
```

AST · строки 291–297

```
293 Перебор — for (auto Controller : Controllers)
295   Вызывает Controller->OnPreMapChange()
```

<a id="sym-247228"></a>

## FGauntletModuleImpl::InnerPostMapChange

Plugins/Experimental/Gauntlet/Source/Gauntlet/Private/GauntletModule.cpp, строка 299 · function

```
void FGauntletModuleImpl::InnerPostMapChange(UWorld * World)
```

AST · строки 299–324

```
301 Если (!World)
304   Перебор — for (auto Controller : Controllers)
306     Вызывает Controller->OnPostMapChange(World)
309   Завершает вызов без значения
312 Записывает в CurrentMap значение World->GetMapName()
314 Перебор — for (auto Controller : Controllers)
316   Вызывает Controller->OnPostMapChange(World)
320 Если (MapGameStateMap.Contains(CurrentMap))
322   Вызывает BroadcastStateChange(MapGameStateMap[CurrentMap])
```

<a id="sym-247229"></a>

## FGauntletModuleImpl::InnerTick

Plugins/Experimental/Gauntlet/Source/Gauntlet/Private/GauntletModule.cpp, строка 327 · function

```
void FGauntletModuleImpl::InnerTick(const float TimeDelta)
```

AST · строки 327–392

```
329 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FGauntletModuleImpl_InnerTick)
331 Объявляет — UWorld* World = GWorld;
333 Ветка препроцессора — #if WITH_EDITOR
334   Объявляет — UEditorEngine* EditorEngine = Cast<UEditorEngine>(GEngine);
335   Если (GIsEditor && EditorEngine != nullptr && EditorEngine->PlayWorld != nullptr)
338     Записывает в World значение EditorEngine->PlayWorld
342 Если (!World)
344   Завершает вызов без значения
347 Если (AGameStateBase* GameState = World->GetGameState())
349   Если (GameState->GetClass() != CurrentGameStateClass)
351     Записывает в CurrentGameStateClass значение GameState->GetClass()
353     Объявляет — FName NextState;
355     Перебор — for (const auto& KP : GameStateStateMap)
357       Если (CurrentGameStateClass->IsChildOf(KP.Key))
359         Записывает в NextState значение KP.Value
361         Если (CurrentGameStateClass == KP.Key)
363           Выходит из ближайшего цикла или switch — break;
368     Если (!NextState.IsNone())
370       Вызывает BroadcastStateChange(NextState)
374   Если (ScreenshotPeriod > 0.0f && (FPlatformTime::Seconds() - LastScreenshotTime) > ScreenshotPeriod)
376     Вызывает TakeScreenshot()
377     Записывает в LastScreenshotTime значение FPlatformTime::Seconds()
380   Если (HeartbeatPeriod > 0.0f && (FPlatformTime::Seconds() - LastHeartbeatTime) > HeartbeatPeriod)
382     Вызывает LogHeartbeat()
386 Обновляет TimeInCurrentState операцией += с TimeDelta
388 Перебор — for (auto Controller : Controllers)
390   Вызывает Controller->OnTick(TimeDelta)
```

<a id="sym-247230"></a>

## FGauntletModuleImpl::TakeScreenshot

Plugins/Experimental/Gauntlet/Source/Gauntlet/Private/GauntletModule.cpp, строка 394 · function

```
void FGauntletModuleImpl::TakeScreenshot()
```

Передаёт управление FScreenshotRequest::RequestScreenshot с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 394–397

```
396 Вызывает FScreenshotRequest::RequestScreenshot(true)
```

<a id="sym-247231"></a>

## FGauntletModuleImpl::LogHeartbeat

Plugins/Experimental/Gauntlet/Source/Gauntlet/Private/GauntletModule.cpp, строка 399 · function

```
void FGauntletModuleImpl::LogHeartbeat()
```

AST · строки 399–406

```
401 Объявляет — FString HeartbeatMessage = bHeartbeatActive ? FString("GauntletHeartbeat: Active") : FString("GauntletHeartbeat: Idle");
402 Вызывает UE_LOGF(LogGauntlet, Display, "%ls %ls", *HeartbeatMessage, *HeartbeatStatus)
403 Записывает в bHeartbeatActive значение false
404 Вызывает HeartbeatStatus.Empty()
405 Записывает в LastHeartbeatTime значение FPlatformTime::Seconds()
```

<a id="sym-247232"></a>

## FGauntletModuleImpl::MarkHeartbeatActive

Plugins/Experimental/Gauntlet/Source/Gauntlet/Private/GauntletModule.cpp, строка 408 · function

```
void FGauntletModuleImpl::MarkHeartbeatActive(const FString & OptionalStatusMessage)
```

AST · строки 408–417

```
410 Записывает в bHeartbeatActive значение true
412 Если (!OptionalStatusMessage.IsEmpty())
414   Записывает в HeartbeatStatus значение OptionalStatusMessage
415   Вызывает LogHeartbeat()
```

<a id="sym-247233"></a>

## FGauntletModuleImpl::GetTestController

Plugins/Experimental/Gauntlet/Source/Gauntlet/Private/GauntletModule.cpp, строка 419 · function

```
UGauntletTestController * FGauntletModuleImpl::GetTestController(UClass * ControllerClass)
```

AST · строки 419–430

```
421 Перебор — for (auto Controller : Controllers)
423   Если (Controller->IsA(ControllerClass))
425     Возвращает Controller
429 Возвращает nullptr
```

<a id="sym-247234"></a>

## UGauntletTestController::UGauntletTestController

Plugins/Experimental/Gauntlet/Source/Gauntlet/Private/GauntletTestController.cpp, строка 14 · function

```
UGauntletTestController::UGauntletTestController(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–20

```
16 Если (!HasAnyFlags(RF_ClassDefaultObject))
18   Записывает в ParentModule значение &FModuleManager::Get().GetModuleChecked<FGauntletModule>(TEXT("Gauntlet"))
```

<a id="sym-247235"></a>

## UGauntletTestController::~UGauntletTestController

Plugins/Experimental/Gauntlet/Source/Gauntlet/Private/GauntletTestController.cpp, строка 22 · function

```
UGauntletTestController::~UGauntletTestController()
```

AST · строки 22–25

```
23 Пустое тело функции.
```

<a id="sym-247236"></a>

## UGauntletTestController::GetCurrentState

Plugins/Experimental/Gauntlet/Source/Gauntlet/Private/GauntletTestController.cpp, строка 27 · function

```
FName UGauntletTestController::GetCurrentState() const
```

AST · строки 27–31

```
29 Вызывает check(ParentModule)
30 Возвращает ParentModule->GetCurrentState()
```

<a id="sym-247237"></a>

## UGauntletTestController::GetTimeInCurrentState

Plugins/Experimental/Gauntlet/Source/Gauntlet/Private/GauntletTestController.cpp, строка 33 · function

```
double UGauntletTestController::GetTimeInCurrentState() const
```

AST · строки 33–37

```
35 Вызывает check(ParentModule)
36 Возвращает ParentModule->GetTimeInCurrentState()
```

<a id="sym-247238"></a>

## UGauntletTestController::GetCurrentMap

Plugins/Experimental/Gauntlet/Source/Gauntlet/Private/GauntletTestController.cpp, строка 39 · function

```
FString UGauntletTestController::GetCurrentMap() const
```

AST · строки 39–42

```
41 Возвращает GetWorld()->GetName()
```

<a id="sym-247239"></a>

## UGauntletTestController::GetGauntlet

Plugins/Experimental/Gauntlet/Source/Gauntlet/Private/GauntletTestController.cpp, строка 47 · function

```
FGauntletModule * UGauntletTestController::GetGauntlet()
```

AST · строки 47–50

```
49 Возвращает ParentModule
```

<a id="sym-247240"></a>

## UGauntletTestController::MarkHeartbeatActive

Plugins/Experimental/Gauntlet/Source/Gauntlet/Private/GauntletTestController.cpp, строка 52 · function

```
void UGauntletTestController::MarkHeartbeatActive(const FString & OptionalStatusMessage)
```

AST · строки 52–61

```
54 Объявляет — FString StatusMessage = OptionalStatusMessage;
55 Если (!StatusMessage.IsEmpty())
57   Записывает в StatusMessage значение FString::Printf(TEXT("[%s] %s"), *GetName(), *StatusMessage)
60 Вызывает GetGauntlet()->MarkHeartbeatActive(StatusMessage)
```

<a id="sym-247241"></a>

## UGauntletTestController::GetWorld

Plugins/Experimental/Gauntlet/Source/Gauntlet/Private/GauntletTestController.cpp, строка 63 · function

```
UWorld * UGauntletTestController::GetWorld() const
```

AST · строки 63–74

```
65 Ветка препроцессора — #if WITH_EDITOR
66   Объявляет — UEditorEngine* EditorEngine = Cast<UEditorEngine>(GEngine);
67   Если (GIsEditor && EditorEngine != nullptr && EditorEngine->PlayWorld != nullptr)
70     Возвращает EditorEngine->PlayWorld
73 Возвращает GWorld
```

<a id="sym-247242"></a>

## UGauntletTestController::GetFirstPlayerController

Plugins/Experimental/Gauntlet/Source/Gauntlet/Private/GauntletTestController.cpp, строка 76 · function

```
APlayerController * UGauntletTestController::GetFirstPlayerController() const
```

AST · строки 76–79

```
78 Возвращает GetWorld() ? GetWorld()->GetFirstPlayerController() : nullptr
```

<a id="sym-247243"></a>

## UGauntletTestController::EndTest

Plugins/Experimental/Gauntlet/Source/Gauntlet/Private/GauntletTestController.cpp, строка 81 · function

```
void UGauntletTestController::EndTest(int32 ExitCode)
```

AST · строки 81–95

```
83 Вызывает UE_LOGF(LogGauntlet, Display, "**** TEST COMPLETE. EXIT CODE: %d ****", ExitCode)
85 Вызывает GLog->FlushThreadedLogs()
86 Ветка препроцессора — #if WITH_EDITOR
87   Если (GIsEditor)
89     Вызывает GEngine->DeferredCommands.Add(TEXT("QUIT_EDITOR"))
90     Завершает вызов без значения
94 Вызывает FPlatformMisc::RequestExitWithStatus(!FPlatformProperties::SupportsQuit(), static_cast<uint8>(ExitCode))
```

<a id="sym-247244"></a>

## UGauntletTestControllerBootTest::OnTick

Plugins/Experimental/Gauntlet/Source/Gauntlet/Private/GauntletTestControllerBootTest.cpp, строка 9 · function

```
void UGauntletTestControllerBootTest::OnTick(float TimeDelta)
```

AST · строки 9–15

```
11 Если (IsBootProcessComplete())
13   Вызывает EndTest(0)
```

<a id="sym-247245"></a>

## UGauntletTestControllerErrorTest::OnInit

Plugins/Experimental/Gauntlet/Source/Gauntlet/Private/GauntletTestControllerErrorTest.cpp, строка 10 · function

```
void UGauntletTestControllerErrorTest::OnInit()
```

AST · строки 10–17

```
12 Записывает в ErrorDelay значение 0
13 Записывает в ErrorType значение TEXT("check")
15 Вызывает FParse::Value(FCommandLine::Get(), TEXT("errortest.delay="), ErrorDelay)
16 Вызывает FParse::Value(FCommandLine::Get(), TEXT("errortest.type="), ErrorType)
```

<a id="sym-247246"></a>

## UGauntletTestControllerErrorTest::OnTick

Plugins/Experimental/Gauntlet/Source/Gauntlet/Private/GauntletTestControllerErrorTest.cpp, строка 19 · function

```
void UGauntletTestControllerErrorTest::OnTick(float TimeDelta)
```

AST · строки 19–51

```
21 Если (GetTimeInCurrentState() > ErrorDelay)
23   Если (ErrorType == TEXT("ensure"))
25     Вызывает UE_LOGF(LogGauntlet, Display, "Issuing ensure as requested")
26     Вызывает ensureMsgf(false, TEXT("Ensuring false...."))
27     Вызывает EndTest(-1)
29   Иначе
29     Если (ErrorType == TEXT("check"))
31       Вызывает UE_LOGF(LogGauntlet, Display, "Issuing failed check as requested")
32       Вызывает checkf(false, TEXT("Asserting as requested"))
34     Иначе
34       Если (ErrorType == TEXT("fatal"))
36         Вызывает UE_LOGF(LogGauntlet, Fatal, "Issuing fatal error as requested")
38       Иначе
38         Если (ErrorType == TEXT("gpf"))
40           Вызывает UE_LOGF(LogGauntlet, Display, "Issuing GPF as requested")
41           Объявляет — int* Ptr = (int*)0;
42           Вызывает CA_SUPPRESS(6011)
43           Записывает в *Ptr значение 42
45         Иначе
47           Вызывает UE_LOGF(LogGauntlet, Error, "No recognized error request. Failing test")
48           Вызывает EndTest(-1)
```

<a id="sym-247247"></a>

## FGauntletModule::SetGameStateToTestStateMapping

Plugins/Experimental/Gauntlet/Source/Gauntlet/Public/GauntletModule.h, строка 44 · prototype

```
void FGauntletModule::SetGameStateToTestStateMapping(const TMap<UClass *,FName> & Mapping)
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-247248"></a>

## FGauntletModule::SetWorldToTestStateMapping

Plugins/Experimental/Gauntlet/Source/Gauntlet/Public/GauntletModule.h, строка 55 · prototype

```
void FGauntletModule::SetWorldToTestStateMapping(const TMap<FString,FName> & Mapping)
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-247249"></a>

## FGauntletModule::BroadcastStateChange

Plugins/Experimental/Gauntlet/Source/Gauntlet/Public/GauntletModule.h, строка 64 · prototype

```
void FGauntletModule::BroadcastStateChange(FName NewState)
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-247250"></a>

## FGauntletModule::GetCurrentState

Plugins/Experimental/Gauntlet/Source/Gauntlet/Public/GauntletModule.h, строка 71 · prototype

```
FName FGauntletModule::GetCurrentState() const
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-247251"></a>

## FGauntletModule::GetTimeInCurrentState

Plugins/Experimental/Gauntlet/Source/Gauntlet/Public/GauntletModule.h, строка 78 · prototype

```
double FGauntletModule::GetTimeInCurrentState() const
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-247252"></a>

## FGauntletModule::SetScreenshotPeriod

Plugins/Experimental/Gauntlet/Source/Gauntlet/Public/GauntletModule.h, строка 83 · prototype

```
void FGauntletModule::SetScreenshotPeriod(float Period)
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-247253"></a>

## FGauntletModule::MarkHeartbeatActive

Plugins/Experimental/Gauntlet/Source/Gauntlet/Public/GauntletModule.h, строка 88 · prototype

```
void FGauntletModule::MarkHeartbeatActive(const FString & OptionalStatusMessage=FString ())
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-247254"></a>

## FGauntletModule::GetTestController

Plugins/Experimental/Gauntlet/Source/Gauntlet/Public/GauntletModule.h, строка 93 · prototype

```
UGauntletTestController * FGauntletModule::GetTestController(UClass * ControllerClass)
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-247255"></a>

## FGauntletModule::GetTestController

Plugins/Experimental/Gauntlet/Source/Gauntlet/Public/GauntletModule.h, строка 99 · function

```
T * FGauntletModule::GetTestController()
```

AST · строки 99–102

```
101 Возвращает static_cast<T*>(GetTestController(T::StaticClass()))
```

<a id="sym-247256"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/Gauntlet/Source/Gauntlet/Public/GauntletModule.h, строка 108 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogGauntlet,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

Комментарий исходника

```
Logging category
```

<a id="sym-247257"></a>

## UGauntletTestController::UGauntletTestController

Plugins/Experimental/Gauntlet/Source/Gauntlet/Public/GauntletTestController.h, строка 32 · prototype

```
UE_API UGauntletTestController::UGauntletTestController(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0248.md#sym-247234)

Комментарий исходника

```
Default constructur
```

<a id="sym-247258"></a>

## UGauntletTestController::~UGauntletTestController

Plugins/Experimental/Gauntlet/Source/Gauntlet/Public/GauntletTestController.h, строка 33 · prototype

```
UE_API UGauntletTestController::~UGauntletTestController()
```

[Разбор связанной реализации](symbols-0248.md#sym-247235)

<a id="sym-247259"></a>

## UGauntletTestController::OnInit

Plugins/Experimental/Gauntlet/Source/Gauntlet/Public/GauntletTestController.h, строка 40 · function

```
void UGauntletTestController::OnInit()
```

AST · строки 40–40

```
40 Пустое тело функции.
```

<a id="sym-247260"></a>

## UGauntletTestController::OnPreMapChange

Plugins/Experimental/Gauntlet/Source/Gauntlet/Public/GauntletTestController.h, строка 45 · function

```
void UGauntletTestController::OnPreMapChange()
```

AST · строки 45–45

```
45 Пустое тело функции.
```

<a id="sym-247261"></a>

## UGauntletTestController::OnPostMapChange

Plugins/Experimental/Gauntlet/Source/Gauntlet/Public/GauntletTestController.h, строка 50 · function

```
void UGauntletTestController::OnPostMapChange(UWorld * World)
```

AST · строки 50–50

```
50 Пустое тело функции.
```

<a id="sym-247262"></a>

## UGauntletTestController::OnTick

Plugins/Experimental/Gauntlet/Source/Gauntlet/Public/GauntletTestController.h, строка 55 · function

```
void UGauntletTestController::OnTick(float TimeDelta)
```

AST · строки 55–55

```
55 Пустое тело функции.
```

<a id="sym-247263"></a>

## UGauntletTestController::OnStateChange

Plugins/Experimental/Gauntlet/Source/Gauntlet/Public/GauntletTestController.h, строка 61 · function

```
void UGauntletTestController::OnStateChange(FName OldState,FName NewState)
```

AST · строки 61–61

```
61 Пустое тело функции.
```

<a id="sym-247264"></a>

## UGauntletTestController::GetWorld

Plugins/Experimental/Gauntlet/Source/Gauntlet/Public/GauntletTestController.h, строка 66 · prototype

```
UE_API UWorld * UGauntletTestController::GetWorld() const
```

[Разбор связанной реализации](symbols-0248.md#sym-247241)

Комментарий исходника

```
Return the current world
```

<a id="sym-247265"></a>

## UGauntletTestController::GetFirstPlayerController

Plugins/Experimental/Gauntlet/Source/Gauntlet/Public/GauntletTestController.h, строка 71 · prototype

```
UE_API APlayerController * UGauntletTestController::GetFirstPlayerController() const
```

[Разбор связанной реализации](symbols-0248.md#sym-247242)

Комментарий исходника

```
Helper function that returns the first player controller in the world (may be null depending on when called).
```

<a id="sym-247266"></a>

## UGauntletTestController::GetCurrentState

Plugins/Experimental/Gauntlet/Source/Gauntlet/Public/GauntletTestController.h, строка 78 · prototype

```
UE_API FName UGauntletTestController::GetCurrentState() const
```

[Разбор связанной реализации](symbols-0248.md#sym-247236)

Комментарий исходника

```
Returns the current state applied to Gauntlet
```

<a id="sym-247267"></a>

## UGauntletTestController::GetTimeInCurrentState

Plugins/Experimental/Gauntlet/Source/Gauntlet/Public/GauntletTestController.h, строка 83 · prototype

```
UE_API double UGauntletTestController::GetTimeInCurrentState() const
```

[Разбор связанной реализации](symbols-0248.md#sym-247237)

Комментарий исходника

```
Return the time since OnStateChange was called with the current state
```

<a id="sym-247268"></a>

## UGauntletTestController::GetCurrentMap

Plugins/Experimental/Gauntlet/Source/Gauntlet/Public/GauntletTestController.h, строка 88 · prototype

```
UE_API FString UGauntletTestController::GetCurrentMap() const
```

[Разбор связанной реализации](symbols-0248.md#sym-247238)

Комментарий исходника

```
Return the name of the current persistent map
```

<a id="sym-247269"></a>

## UGauntletTestController::EndTest

Plugins/Experimental/Gauntlet/Source/Gauntlet/Public/GauntletTestController.h, строка 93 · prototype

```
UE_API void UGauntletTestController::EndTest(int32 ExitCode=0)
```

[Разбор связанной реализации](symbols-0248.md#sym-247243)

Комментарий исходника

```
Called to end testing and exit the app with provided code, static to avoid test instance state/lifetime dependency
```

<a id="sym-247270"></a>

## UGauntletTestController::GetGauntlet

Plugins/Experimental/Gauntlet/Source/Gauntlet/Public/GauntletTestController.h, строка 98 · prototype

```
UE_API FGauntletModule * UGauntletTestController::GetGauntlet()
```

[Разбор связанной реализации](symbols-0248.md#sym-247239)

Комментарий исходника

```
Returns the gauntlet module running this test
```

<a id="sym-247271"></a>

## UGauntletTestController::MarkHeartbeatActive

Plugins/Experimental/Gauntlet/Source/Gauntlet/Public/GauntletTestController.h, строка 104 · prototype

```
UE_API void UGauntletTestController::MarkHeartbeatActive(const FString & OptionalStatusMessage=FString ())
```

[Разбор связанной реализации](symbols-0248.md#sym-247240)

Комментарий исходника

```
Marks the next heartbeat as active and immediately forces a heartbeat with the given status message if one is specified.
Test controllers should call this regularly as purposeful actions happens or meaningful states are achieved within the test.
```

<a id="sym-247272"></a>

## UGauntletTestControllerBootTest::IsBootProcessComplete

Plugins/Experimental/Gauntlet/Source/Gauntlet/Public/GauntletTestControllerBootTest.h, строка 17 · function

```
bool UGauntletTestControllerBootTest::IsBootProcessComplete() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 17–17

```
17 Возвращает false
```

<a id="sym-247273"></a>

## UGauntletTestControllerBootTest::OnTick

Plugins/Experimental/Gauntlet/Source/Gauntlet/Public/GauntletTestControllerBootTest.h, строка 18 · prototype

```
UE_API void UGauntletTestControllerBootTest::OnTick(float TimeDelta)
```

[Разбор связанной реализации](symbols-0248.md#sym-247244)

<a id="sym-247274"></a>

## UGauntletTestControllerErrorTest::OnInit

Plugins/Experimental/Gauntlet/Source/Gauntlet/Public/GauntletTestControllerErrorTest.h, строка 21 · prototype

```
UE_API void UGauntletTestControllerErrorTest::OnInit()
```

[Разбор связанной реализации](symbols-0248.md#sym-247245)

<a id="sym-247275"></a>

## UGauntletTestControllerErrorTest::OnTick

Plugins/Experimental/Gauntlet/Source/Gauntlet/Public/GauntletTestControllerErrorTest.h, строка 22 · prototype

```
UE_API void UGauntletTestControllerErrorTest::OnTick(float TimeDelta)
```

[Разбор связанной реализации](symbols-0248.md#sym-247246)

<a id="sym-247276"></a>

## UActorFactoryGeometryCacheAbcFile::UActorFactoryGeometryCacheAbcFile

Plugins/Experimental/GeometryCacheAbcFile/Source/GeometryCacheAbcFile/Private/ActorFactoryGeometryCacheAbcFile.cpp, строка 6 · function

```
UActorFactoryGeometryCacheAbcFile::UActorFactoryGeometryCacheAbcFile()
```

AST · строки 6–11

```
8 Записывает в DisplayName значение FText::FromString( "Geometry Cache Abc File" )
9 Записывает в NewActorClass значение AGeometryCacheAbcFileActor::StaticClass()
10 Записывает в bUseSurfaceOrientation значение true
```

<a id="sym-247277"></a>

## UActorFactoryGeometryCacheAbcFile::UActorFactoryGeometryCacheAbcFile

Plugins/Experimental/GeometryCacheAbcFile/Source/GeometryCacheAbcFile/Private/ActorFactoryGeometryCacheAbcFile.h, строка 14 · prototype

```
UActorFactoryGeometryCacheAbcFile::UActorFactoryGeometryCacheAbcFile()
```

[Разбор связанной реализации](symbols-0248.md#sym-247276)

<a id="sym-247278"></a>

## AGeometryCacheAbcFileActor::AGeometryCacheAbcFileActor

Plugins/Experimental/GeometryCacheAbcFile/Source/GeometryCacheAbcFile/Private/GeometryCacheAbcFileActor.cpp, строка 6 · function

```
AGeometryCacheAbcFileActor::AGeometryCacheAbcFileActor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 6–11

```
7 Инициализирует — : Super(ObjectInitializer)
9 Записывает в GeometryCacheAbcFileComponent значение CreateDefaultSubobject<UGeometryCacheAbcFileComponent>(TEXT("GeometryCacheAbcFileComponent"))
10 Записывает в RootComponent значение GeometryCacheAbcFileComponent
```

<a id="sym-247279"></a>

## UGeometryCacheAbcFileComponent::UGeometryCacheAbcFileComponent

Plugins/Experimental/GeometryCacheAbcFile/Source/GeometryCacheAbcFile/Private/GeometryCacheAbcFileComponent.cpp, строка 11 · function

```
UGeometryCacheAbcFileComponent::UGeometryCacheAbcFileComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–16

```
13 Записывает в AbcSettings значение ObjectInitializer.CreateDefaultSubobject<UAbcImportSettings>(this, TEXT("AbcSettings"))
14 Записывает в SamplingSettings.bSkipEmpty значение true
15 Записывает в NormalGenerationSettings.bForceOneSmoothingGroupPerObject значение true
```

<a id="sym-247280"></a>

## UGeometryCacheAbcFileComponent::PostEditChangeProperty

Plugins/Experimental/GeometryCacheAbcFile/Source/GeometryCacheAbcFile/Private/GeometryCacheAbcFileComponent.cpp, строка 19 · function

```
void UGeometryCacheAbcFileComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 19–46

```
21 Объявляет — FProperty* PropertyThatChanged = PropertyChangedEvent.MemberProperty;
22 Объявляет — const FName PropertyName = PropertyThatChanged ? PropertyThatChanged->GetFName() : NAME_None;
24 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UGeometryCacheAbcFileComponent, AlembicFilePath))
26   Если (!AlembicFilePath.FilePath.IsEmpty())
28     Вызывает InitializeGeometryCache()
30   Иначе
32     Если (GeometryCache && GeometryCache->Tracks.Num() != 0)
35       Объявляет — UGeometryCacheTrackAbcFile* AbcFileTrack = Cast<UGeometryCacheTrackAbcFile>(GeometryCache->Tracks[0]);
36       Вызывает AbcFileTrack->SetSourceFile(FString(), nullptr)
39     Записывает в GeometryCache значение nullptr
40     Вызывает MarkRenderStateDirty()
42   Вызывает InvalidateTrackSampleIndices()
45 Вызывает UMeshComponent::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-247281"></a>

## UGeometryCacheAbcFileComponent::ReloadAbcFile

Plugins/Experimental/GeometryCacheAbcFile/Source/GeometryCacheAbcFile/Private/GeometryCacheAbcFileComponent.cpp, строка 49 · function

```
void UGeometryCacheAbcFileComponent::ReloadAbcFile()
```

AST · строки 49–93

```
51 Если (!GeometryCache || GeometryCache->Tracks.Num() == 0 || AlembicFilePath.FilePath.IsEmpty())
53   Завершает вызов без значения
56 Объявляет — UGeometryCacheTrackAbcFile* AbcFileTrack = Cast<UGeometryCacheTrackAbcFile>(GeometryCache->Tracks[0]);
58 Записывает в AbcSettings->ImportType значение EAlembicImportType::GeometryCache
59 Записывает в AbcSettings->SamplingSettings значение SamplingSettings
60 Записывает в AbcSettings->MaterialSettings значение MaterialSettings
61 Записывает в AbcSettings->ConversionSettings значение ConversionSettings
62 Записывает в AbcSettings->NormalGenerationSettings значение NormalGenerationSettings
63 Записывает в AbcSettings->GeometryCacheSettings значение GeometryCacheSettings
65 Объявляет — FString FilePath(AlembicFilePath.FilePath);
66 Если (FPaths::IsRelative(FilePath))
68   Записывает в FilePath значение FPaths::Combine(FPaths::ProjectDir(), FilePath)
71 Объявляет — bool bIsValid = AbcFileTrack->SetSourceFile(FilePath, AbcSettings, GetAnimationTime(), bLooping);
72 Если (bIsValid)
75   Записывает в SamplingSettings значение AbcSettings->SamplingSettings
78   Вызывает GeometryCache->SetFrameStartEnd(SamplingSettings.FrameStart, SamplingSettings.FrameEnd)
81   Вызывает AbcFileTrack->SetupGeometryCacheMaterials(GeometryCache)
83 Иначе
85   Записывает в GeometryCache значение nullptr
86   Вызывает AlembicFilePath.FilePath.Empty()
89 Вызывает ClearTrackData()
90 Вызывает SetupTrackData()
92 Вызывает MarkRenderStateDirty()
```

<a id="sym-247282"></a>

## UGeometryCacheAbcFileComponent::InitializeGeometryCache

Plugins/Experimental/GeometryCacheAbcFile/Source/GeometryCacheAbcFile/Private/GeometryCacheAbcFileComponent.cpp, строка 95 · function

```
void UGeometryCacheAbcFileComponent::InitializeGeometryCache()
```

AST · строки 95–117

```
97 Если (!AlembicFilePath.FilePath.IsEmpty())
99   Объявляет — UGeometryCacheTrackAbcFile* AbcFileTrack = nullptr;
100   Если (!GeometryCache)
103     Записывает в GeometryCache значение NewObject<UGeometryCache>()
104     Записывает в AbcFileTrack значение NewObject<UGeometryCacheTrackAbcFile>(GeometryCache)
105     Вызывает GeometryCache->AddTrack(AbcFileTrack)
107   Иначе
109     Записывает в AbcFileTrack значение Cast<UGeometryCacheTrackAbcFile>(GeometryCache->Tracks[0])
112   Если (AlembicFilePath.FilePath != AbcFileTrack->GetSourceFile())
114     Вызывает ReloadAbcFile()
```

<a id="sym-247283"></a>

## UGeometryCacheAbcFileComponent::PostLoad

Plugins/Experimental/GeometryCacheAbcFile/Source/GeometryCacheAbcFile/Private/GeometryCacheAbcFileComponent.cpp, строка 119 · function

```
void UGeometryCacheAbcFileComponent::PostLoad()
```

AST · строки 119–124

```
121 Вызывает Super::PostLoad()
123 Вызывает InitializeGeometryCache()
```

<a id="sym-247284"></a>

## UGeometryCacheAbcFileComponent::CreateSceneProxy

Plugins/Experimental/GeometryCacheAbcFile/Source/GeometryCacheAbcFile/Private/GeometryCacheAbcFileComponent.cpp, строка 126 · function

```
FPrimitiveSceneProxy * UGeometryCacheAbcFileComponent::CreateSceneProxy()
```

AST · строки 126–129

```
128 Возвращает new FGeometryCacheAbcFileSceneProxy(this)
```

<a id="sym-247285"></a>

## FGeometryCacheAbcFileComponentCustomization::MakeInstance

Plugins/Experimental/GeometryCacheAbcFile/Source/GeometryCacheAbcFile/Private/GeometryCacheAbcFileComponentCustomization.cpp, строка 12 · function

```
TSharedRef<IDetailCustomization> FGeometryCacheAbcFileComponentCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FGeometryCacheAbcFileComponentCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–15

```
14 Возвращает MakeShareable(new FGeometryCacheAbcFileComponentCustomization)
```

<a id="sym-247286"></a>

## FGeometryCacheAbcFileComponentCustomization::CustomizeDetails

Plugins/Experimental/GeometryCacheAbcFile/Source/GeometryCacheAbcFile/Private/GeometryCacheAbcFileComponentCustomization.cpp, строка 17 · function

```
void FGeometryCacheAbcFileComponentCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 17–63

```
19 Объявляет — TArray<TWeakObjectPtr<UObject>> Objects;
20 Вызывает DetailBuilder.GetObjectsBeingCustomized(Objects)
21 Если (Objects.Num() != 1)
23   Завершает вызов без значения
26 Записывает в GeometryCacheAbcFileComponent значение Cast<UGeometryCacheAbcFileComponent>(Objects[0].Get())
27 Если (!GeometryCacheAbcFileComponent.Get())
29   Завершает вызов без значения
33 Вызывает DetailBuilder.HideProperty("SamplingSettings.SamplingType")
34 Вызывает DetailBuilder.HideProperty("SamplingSettings.FrameSteps")
35 Вызывает DetailBuilder.HideProperty("SamplingSettings.TimeSteps")
38 Вызывает DetailBuilder.HideProperty("GeometryCacheSettings.bApplyConstantTopologyOptimizations")
39 Вызывает DetailBuilder.HideProperty("GeometryCacheSettings.bOptimizeIndexBuffers")
40 Вызывает DetailBuilder.HideProperty("GeometryCacheSettings.CompressedPositionPrecision")
41 Вызывает DetailBuilder.HideProperty("GeometryCacheSettings.CompressedTextureCoordinatesNumberOfBits")
44 Объявляет — IDetailCategoryBuilder& Category = DetailBuilder.EditCategory("Alembic");
46 Операция — Category.AddCustomRow(LOCTEXT("AlembicSearchText", "Alembic")) .ValueContent() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f, 0.0f) .VAlign(VAlign_Center) .HAlign(HAlign_Left) [ SNew(SButton) .Text(LOCTEXT("ReloadAbcFile", "Reload")) .ToolTipText(LOCTEXT("ReloadAbcFile_Tooltip", "Reload the Alembic file and apply the settings")) .OnClicked(this, &FGeometryCacheAbcFileComponentCustomization::ReloadAbcFile) .IsEnabled(this, &FGeometryCacheAbcFileComponentCustomization::IsReloadEnabled) ] ]
```

<a id="sym-247287"></a>

## FGeometryCacheAbcFileComponentCustomization::ReloadAbcFile

Plugins/Experimental/GeometryCacheAbcFile/Source/GeometryCacheAbcFile/Private/GeometryCacheAbcFileComponentCustomization.cpp, строка 65 · function

```
FReply FGeometryCacheAbcFileComponentCustomization::ReloadAbcFile()
```

AST · строки 65–73

```
67 Если (GeometryCacheAbcFileComponent.Get())
69   Вызывает GeometryCacheAbcFileComponent->ReloadAbcFile()
72 Возвращает FReply::Handled()
```

<a id="sym-247288"></a>

## FGeometryCacheAbcFileComponentCustomization::IsReloadEnabled

Plugins/Experimental/GeometryCacheAbcFile/Source/GeometryCacheAbcFile/Private/GeometryCacheAbcFileComponentCustomization.cpp, строка 75 · function

```
bool FGeometryCacheAbcFileComponentCustomization::IsReloadEnabled() const
```

AST · строки 75–82

```
77 Если (GeometryCacheAbcFileComponent.Get())
79   Возвращает !GeometryCacheAbcFileComponent->AlembicFilePath.FilePath.IsEmpty()
81 Возвращает false
```

<a id="sym-247289"></a>

## FGeometryCacheAbcFileComponentCustomization::MakeInstance

Plugins/Experimental/GeometryCacheAbcFile/Source/GeometryCacheAbcFile/Private/GeometryCacheAbcFileComponentCustomization.h, строка 15 · prototype

```
TSharedRef<IDetailCustomization> FGeometryCacheAbcFileComponentCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0248.md#sym-247285)

<a id="sym-247290"></a>

## FGeometryCacheAbcFileComponentCustomization::CustomizeDetails

Plugins/Experimental/GeometryCacheAbcFile/Source/GeometryCacheAbcFile/Private/GeometryCacheAbcFileComponentCustomization.h, строка 18 · prototype

```
void FGeometryCacheAbcFileComponentCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-0248.md#sym-247286)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-247291"></a>

## FGeometryCacheAbcFileComponentCustomization::ReloadAbcFile

Plugins/Experimental/GeometryCacheAbcFile/Source/GeometryCacheAbcFile/Private/GeometryCacheAbcFileComponentCustomization.h, строка 22 · prototype

```
FReply FGeometryCacheAbcFileComponentCustomization::ReloadAbcFile()
```

[Разбор связанной реализации](symbols-0248.md#sym-247287)

<a id="sym-247292"></a>

## FGeometryCacheAbcFileComponentCustomization::IsReloadEnabled

Plugins/Experimental/GeometryCacheAbcFile/Source/GeometryCacheAbcFile/Private/GeometryCacheAbcFileComponentCustomization.h, строка 23 · prototype

```
bool FGeometryCacheAbcFileComponentCustomization::IsReloadEnabled() const
```

[Разбор связанной реализации](symbols-0248.md#sym-247288)

<a id="sym-247293"></a>

## FGeometryCacheAbcFileModule::StartupModule

Plugins/Experimental/GeometryCacheAbcFile/Source/GeometryCacheAbcFile/Private/GeometryCacheAbcFileModule.cpp, строка 11 · function

```
void FGeometryCacheAbcFileModule::StartupModule()
```

AST · строки 11–15

```
13 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
14 Вызывает PropertyModule.RegisterCustomClassLayout(UGeometryCacheAbcFileComponent::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FGeometryCacheAbcFileComponentCustomization::MakeInstance))
```

<a id="sym-247294"></a>

## FGeometryCacheAbcFileModule::ShutdownModule

Plugins/Experimental/GeometryCacheAbcFile/Source/GeometryCacheAbcFile/Private/GeometryCacheAbcFileModule.cpp, строка 17 · function

```
void FGeometryCacheAbcFileModule::ShutdownModule()
```

AST · строки 17–27

```
19 Если (UObjectInitialized() && !IsEngineExitRequested())
21   Объявляет — FPropertyEditorModule* PropertyModule = FModuleManager::GetModulePtr<FPropertyEditorModule>("PropertyEditor");
22   Если (PropertyModule)
24     Вызывает PropertyModule->UnregisterCustomClassLayout(UGeometryCacheAbcFileComponent::StaticClass()->GetFName())
```

<a id="sym-247295"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/GeometryCacheAbcFile/Source/GeometryCacheAbcFile/Private/GeometryCacheAbcFileModule.cpp, строка 30 · prototype

```
IMPLEMENT_MODULE(FGeometryCacheAbcFileModule,GeometryCacheAbcFile)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-247296"></a>

## __anondc5665ce0102

Plugins/Experimental/GeometryCacheAbcFile/Source/GeometryCacheAbcFile/Private/GeometryCacheAbcFileSceneProxy.cpp, строка 11 · function

```
__anondc5665ce0102()
```

Лямбда AST · строки 11–11

```
11 Захват лямбды — [this]
11 Возвращает new FGeomCacheTrackAbcFileProxy(GetScene().GetFeatureLevel())
```

<a id="sym-247297"></a>

## FGeometryCacheAbcFileSceneProxy::FGeometryCacheAbcFileSceneProxy

Plugins/Experimental/GeometryCacheAbcFile/Source/GeometryCacheAbcFile/Private/GeometryCacheAbcFileSceneProxy.cpp, строка 10 · function

```
FGeometryCacheAbcFileSceneProxy::FGeometryCacheAbcFileSceneProxy(UGeometryCacheAbcFileComponent * Component)
```

AST · строки 10–13

```
11 Инициализирует — : FGeometryCacheSceneProxy(Component, [this]() { return new FGeomCacheTrackAbcFileProxy(GetScene().GetFeatureLevel()); })
12 Пустое тело функции.
```

<a id="sym-247298"></a>

## FGeomCacheTrackAbcFileProxy::UpdateMeshData

Plugins/Experimental/GeometryCacheAbcFile/Source/GeometryCacheAbcFile/Private/GeometryCacheAbcFileSceneProxy.cpp, строка 15 · function

```
bool FGeomCacheTrackAbcFileProxy::UpdateMeshData(float Time,bool bLooping,int32 & InOutMeshSampleIndex,FGeometryCacheMeshData & OutMeshData)
```

AST · строки 15–28

```
17 Если (UGeometryCacheTrackAbcFile* AbcTrack = Cast<UGeometryCacheTrackAbcFile>(Track))
19   Объявляет — FGeometryCacheMeshData* PtrMeshData = nullptr;
20   Объявляет — bool bResult = AbcTrack->UpdateMeshData(Time, bLooping, InOutMeshSampleIndex, PtrMeshData);
21   Если (bResult)
23     Записывает в OutMeshData значение *PtrMeshData
25   Возвращает bResult
27 Возвращает false
```

<a id="sym-247299"></a>

## FGeomCacheTrackAbcFileProxy::GetMeshData

Plugins/Experimental/GeometryCacheAbcFile/Source/GeometryCacheAbcFile/Private/GeometryCacheAbcFileSceneProxy.cpp, строка 30 · function

```
bool FGeomCacheTrackAbcFileProxy::GetMeshData(int32 SampleIndex,FGeometryCacheMeshData & OutMeshData)
```

AST · строки 30–37

```
32 Если (UGeometryCacheTrackAbcFile* AbcTrack = Cast<UGeometryCacheTrackAbcFile>(Track))
34   Возвращает AbcTrack->GetMeshData(SampleIndex, OutMeshData)
36 Возвращает false
```

<a id="sym-247300"></a>

## FGeomCacheTrackAbcFileProxy::IsTopologyCompatible

Plugins/Experimental/GeometryCacheAbcFile/Source/GeometryCacheAbcFile/Private/GeometryCacheAbcFileSceneProxy.cpp, строка 39 · function

```
bool FGeomCacheTrackAbcFileProxy::IsTopologyCompatible(int32 SampleIndexA,int32 SampleIndexB)
```

AST · строки 39–46

```
41 Если (UGeometryCacheTrackAbcFile* AbcTrack = Cast<UGeometryCacheTrackAbcFile>(Track))
43   Возвращает AbcTrack->IsTopologyCompatible(SampleIndexA, SampleIndexB)
45 Возвращает false
```

<a id="sym-247301"></a>

## FGeomCacheTrackAbcFileProxy::GetVisibilitySample

Plugins/Experimental/GeometryCacheAbcFile/Source/GeometryCacheAbcFile/Private/GeometryCacheAbcFileSceneProxy.cpp, строка 48 · function

```
const FVisibilitySample & FGeomCacheTrackAbcFileProxy::GetVisibilitySample(float Time,const bool bLooping) const
```

Границы Ctags · строки 48–52

```
51 Возвращает FVisibilitySample::VisibleSample
```

<a id="sym-247302"></a>

## FGeomCacheTrackAbcFileProxy::FindSampleIndexesFromTime

Plugins/Experimental/GeometryCacheAbcFile/Source/GeometryCacheAbcFile/Private/GeometryCacheAbcFileSceneProxy.cpp, строка 54 · function

```
void FGeomCacheTrackAbcFileProxy::FindSampleIndexesFromTime(float Time,bool bLooping,bool bIsPlayingBackwards,int32 & OutFrameIndex,int32 & OutNextFrameIndex,float & InInterpolationFactor)
```

AST · строки 54–80

```
56 Если (UGeometryCacheTrackAbcFile* AbcTrack = Cast<UGeometryCacheTrackAbcFile>(Track))
58   Объявляет — int32 ThisFrameIndex = AbcTrack->FindSampleIndexFromTime(Time, bLooping);
59   Объявляет — int32 LastFrameIndex = AbcTrack->GetEndFrameIndex();
60   Записывает в OutFrameIndex значение ThisFrameIndex
61   Записывает в OutNextFrameIndex значение OutFrameIndex + 1
63   Объявляет — float AdjustedTime = Time;
64   Если (bLooping)
66     Записывает в AdjustedTime значение GeometyCacheHelpers::WrapAnimationTime(Time, AbcTrack->GetDuration())
70   Объявляет — const float FrameIndexTime = (ThisFrameIndex - AbcTrack->GetAbcFile().GetStartFrameIndex()) * AbcTrack->GetAbcFile().GetSecondsPerFrame();
71   Записывает в InInterpolationFactor значение (AdjustedTime - FrameIndexTime) / AbcTrack->GetAbcFile().GetSecondsPerFrame()
74   Если (bIsPlayingBackwards)
76     Вызывает Swap(OutFrameIndex, OutNextFrameIndex)
77     Записывает в InInterpolationFactor значение 1.0f - InInterpolationFactor
```

<a id="sym-247303"></a>

## FAbcStreamDDCUtils::GetAbcStreamDerivedDataVersion

Plugins/Experimental/GeometryCacheAbcFile/Source/GeometryCacheAbcFile/Private/GeometryCacheAbcStream.cpp, строка 46 · function

```
FStringView FAbcStreamDDCUtils::GetAbcStreamDerivedDataVersion()
```

AST · строки 46–49

```
48 Возвращает ABCSTREAM_DERIVED_DATA_VERSION
```

<a id="sym-247304"></a>

## FAbcStreamDDCUtils::BuildDerivedDataKey

Plugins/Experimental/GeometryCacheAbcFile/Source/GeometryCacheAbcFile/Private/GeometryCacheAbcStream.cpp, строка 51 · function

```
UE::DerivedData::FCacheKey FAbcStreamDDCUtils::BuildDerivedDataKey(FStringView KeySuffix)
```

AST · строки 51–54

```
53 Возвращает UE::DerivedData::BuildLegacyCacheKey(TEXTVIEW("ABCSTREAM_"), GetAbcStreamDerivedDataVersion(), KeySuffix)
```

<a id="sym-247305"></a>

## FAbcStreamDDCUtils::BuildAbcStreamDerivedDataKeySuffix

Plugins/Experimental/GeometryCacheAbcFile/Source/GeometryCacheAbcFile/Private/GeometryCacheAbcStream.cpp, строка 56 · function

```
FString FAbcStreamDDCUtils::BuildAbcStreamDerivedDataKeySuffix(UGeometryCacheTrackAbcFile * AbcTrack,int32 FrameIndex)
```

AST · строки 56–59

```
58 Возвращает AbcTrack->GetAbcTrackHash() + TEXT("_") + LexToString(FrameIndex)
```

<a id="sym-247306"></a>

## FAbcStreamDDCUtils::GetAbcStreamDDCKey

Plugins/Experimental/GeometryCacheAbcFile/Source/GeometryCacheAbcFile/Private/GeometryCacheAbcStream.cpp, строка 62 · function

```
UE::DerivedData::FCacheKey FAbcStreamDDCUtils::GetAbcStreamDDCKey(UGeometryCacheTrackAbcFile * AbcTrack,int32 FrameIndex)
```

AST · строки 62–65

```
64 Возвращает BuildDerivedDataKey(BuildAbcStreamDerivedDataKeySuffix(AbcTrack, FrameIndex))
```

<a id="sym-247307"></a>

## FGeometryCacheAbcStream::FGeometryCacheAbcStream

Plugins/Experimental/GeometryCacheAbcFile/Source/GeometryCacheAbcFile/Private/GeometryCacheAbcStream.cpp, строка 68 · function

```
FGeometryCacheAbcStream::FGeometryCacheAbcStream(UGeometryCacheTrackAbcFile * InAbcTrack)
```

AST · строки 68–80

```
69 Инициализирует — : FGeometryCacheStreamBase( kAbcReadConcurrency, FGeometryCacheStreamDetails{ InAbcTrack->GetAbcFile().GetImportNumFrames(), InAbcTrack->GetAbcFile().GetImportLength(), InAbcTrack->GetAbcFile().GetSecondsPerFrame(), InAbcTrack->GetAbcFile().GetStartFrameIndex(), InAbcTrack->GetAbcFile().GetEndFrameIndex()}) , AbcTrack(InAbcTrack) , Hash(InAbcTrack->GetAbcTrackHash())
79 Пустое тело функции.
```

<a id="sym-247308"></a>

## FGeometryCacheAbcStream::GetMeshData

Plugins/Experimental/GeometryCacheAbcFile/Source/GeometryCacheAbcFile/Private/GeometryCacheAbcStream.cpp, строка 82 · function

```
void FGeometryCacheAbcStream::GetMeshData(int32 FrameIndex,int32 ConcurrencyIndex,FGeometryCacheMeshData & MeshData)
```

AST · строки 82–126

```
85 Если (GAbcStreamCacheInDDC)
87   Объявляет — using namespace UE;
88   Объявляет — using namespace UE::DerivedData;
90   Объявляет — const FCacheKey DerivedDataKey = FAbcStreamDDCUtils::GetAbcStreamDDCKey(AbcTrack, FrameIndex);
91   Объявляет — const FSharedString AbcFile(AbcTrack->GetSourceFile());
93   Объявляет — FRequestOwner BlockingOwner(EPriority::Blocking);
94   Вызывает GetCache().GetValue({{AbcFile, DerivedDataKey}}, BlockingOwner, [this, FrameIndex, ConcurrencyIndex, &MeshData](FCacheGetValueResponse&& Response) { if (Response.Status == EStatus::Ok) { FSharedBuffer DerivedData = Response.Value.GetData().Decompress(); FMemoryReaderView Ar(DerivedData, /*bIsPersistent=*/ true); Ar << MeshData; } else { FAbcUtilities::GetFrameMeshData(AbcTrack->GetAbcFile(), FrameIndex, MeshData, ConcurrencyIndex); FValue Value; { TArray<uint8> DerivedData; FMemoryWriter Ar(DerivedData, true); Ar << MeshData; Value = FValue::Compress(MakeSharedBufferFromArray(MoveTemp(DerivedData))); } FRequestOwner AsyncOwner(EPriority::Normal); GetCache().PutValue({{Response.Name, Response.Key, Value}}, AsyncOwner); AsyncOwner.KeepAlive(); } })
119   Вызывает BlockingOwner.Wait()
121 Иначе
124   Вызывает FAbcUtilities::GetFrameMeshData(AbcTrack->GetAbcFile(), FrameIndex, MeshData, ConcurrencyIndex)
```

<a id="sym-247309"></a>

## FGeometryCacheAbcStream::GetMeshData::__anon2a7be7ca0102

Plugins/Experimental/GeometryCacheAbcFile/Source/GeometryCacheAbcFile/Private/GeometryCacheAbcStream.cpp, строка 95 · function

```
FGeometryCacheAbcStream::GetMeshData::__anon2a7be7ca0102(FCacheGetValueResponse&& Response)
```

Лямбда AST · строки 95–118

```
94 Захват лямбды — [this, FrameIndex, ConcurrencyIndex, &MeshData]
96 Если (Response.Status == EStatus::Ok)
98   Объявляет — FSharedBuffer DerivedData = Response.Value.GetData().Decompress();
99   Объявляет — FMemoryReaderView Ar(DerivedData, /*bIsPersistent=*/ true);
100   Операция — Ar << MeshData
102 Иначе
104   Вызывает FAbcUtilities::GetFrameMeshData(AbcTrack->GetAbcFile(), FrameIndex, MeshData, ConcurrencyIndex)
106   Объявляет — FValue Value;
108   Объявляет — TArray<uint8> DerivedData;
109   Объявляет — FMemoryWriter Ar(DerivedData, true);
110   Операция — Ar << MeshData
111   Записывает в Value значение FValue::Compress(MakeSharedBufferFromArray(MoveTemp(DerivedData)))
114   Объявляет — FRequestOwner AsyncOwner(EPriority::Normal);
115   Вызывает GetCache().PutValue({{Response.Name, Response.Key, Value}}, AsyncOwner)
116   Вызывает AsyncOwner.KeepAlive()
```

<a id="sym-247310"></a>

## FGeometryCacheAbcStream::FGeometryCacheAbcStream

Plugins/Experimental/GeometryCacheAbcFile/Source/GeometryCacheAbcFile/Private/GeometryCacheAbcStream.h, строка 14 · prototype

```
FGeometryCacheAbcStream::FGeometryCacheAbcStream(UGeometryCacheTrackAbcFile * InAbcTrack)
```

[Разбор связанной реализации](symbols-0248.md#sym-247307)

<a id="sym-247311"></a>

## FGeometryCacheAbcStream::GetMeshData

Plugins/Experimental/GeometryCacheAbcFile/Source/GeometryCacheAbcFile/Private/GeometryCacheAbcStream.h, строка 18 · prototype

```
void FGeometryCacheAbcStream::GetMeshData(int32 FrameIndex,int32 ConcurrencyIndex,FGeometryCacheMeshData & OutMeshData)
```

[Разбор связанной реализации](symbols-0248.md#sym-247308)

Комментарий исходника

```
~ Begin IGeometryCacheStream Interface
```

<a id="sym-247312"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Experimental/GeometryCacheAbcFile/Source/GeometryCacheAbcFile/Private/GeometryCacheTrackAbcFile.cpp, строка 24 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogGeometryCacheAbcFile,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-247313"></a>

## UE::GeometryCacheTrackAbcFile::Private::SerializeSettingsForDDC

Plugins/Experimental/GeometryCacheAbcFile/Source/GeometryCacheAbcFile/Private/GeometryCacheTrackAbcFile.cpp, строка 30 · function

```
void UE::GeometryCacheTrackAbcFile::Private::SerializeSettingsForDDC(FArchive & Ar,UAbcImportSettings * Settings)
```

AST · строки 30–47

```
33 Операция — Ar << Settings->ConversionSettings.bFlipU
34 Операция — Ar << Settings->ConversionSettings.bFlipV
35 Операция — Ar << Settings->ConversionSettings.Rotation
36 Операция — Ar << Settings->ConversionSettings.Scale
38 Операция — Ar << Settings->GeometryCacheSettings.bFlattenTracks
39 Операция — Ar << Settings->GeometryCacheSettings.bStoreImportedVertexNumbers
40 Операция — Ar << Settings->GeometryCacheSettings.MotionVectors
42 Операция — Ar << Settings->NormalGenerationSettings.bForceOneSmoothingGroupPerObject
43 Операция — Ar << Settings->NormalGenerationSettings.HardEdgeAngleThreshold
44 Операция — Ar << Settings->NormalGenerationSettings.bRecomputeNormals
45 Операция — Ar << Settings->NormalGenerationSettings.bIgnoreDegenerateTriangles
46 Операция — Ar << Settings->NormalGenerationSettings.bSkipComputingTangents
```

<a id="sym-247314"></a>

## UE::GeometryCacheTrackAbcFile::Private::ComputeSettingsHash

Plugins/Experimental/GeometryCacheAbcFile/Source/GeometryCacheAbcFile/Private/GeometryCacheTrackAbcFile.cpp, строка 49 · function

```
FString UE::GeometryCacheTrackAbcFile::Private::ComputeSettingsHash(UAbcImportSettings * Settings)
```

AST · строки 49–63

```
51 Если (!Settings)
53   Возвращает {}
56 Объявляет — FArchiveMD5 ArMD5;
57 Вызывает SerializeSettingsForDDC(ArMD5, Settings)
59 Объявляет — FMD5Hash MD5Hash;
60 Вызывает ArMD5.GetHash(MD5Hash)
62 Возвращает BytesToHex(MD5Hash.GetBytes(), MD5Hash.GetSize())
```

<a id="sym-247315"></a>

## UGeometryCacheTrackAbcFile::UGeometryCacheTrackAbcFile

Plugins/Experimental/GeometryCacheAbcFile/Source/GeometryCacheAbcFile/Private/GeometryCacheTrackAbcFile.cpp, строка 66 · function

```
UGeometryCacheTrackAbcFile::UGeometryCacheTrackAbcFile()
```

AST · строки 66–70

```
67 Инициализирует — : StartFrameIndex(0) , EndFrameIndex(0)
69 Пустое тело функции.
```

<a id="sym-247316"></a>

## UGeometryCacheTrackAbcFile::~UGeometryCacheTrackAbcFile

Plugins/Experimental/GeometryCacheAbcFile/Source/GeometryCacheAbcFile/Private/GeometryCacheTrackAbcFile.cpp, строка 72 · function

```
UGeometryCacheTrackAbcFile::~UGeometryCacheTrackAbcFile()
```

AST · строки 72–75

```
74 Вызывает IGeometryCacheStreamer::Get().UnregisterTrack(this)
```

<a id="sym-247317"></a>

## UGeometryCacheTrackAbcFile::UpdateMatrixData

Plugins/Experimental/GeometryCacheAbcFile/Source/GeometryCacheAbcFile/Private/GeometryCacheTrackAbcFile.cpp, строка 77 · function

```
const bool UGeometryCacheTrackAbcFile::UpdateMatrixData(const float Time,const bool bLooping,int32 & InOutMatrixSampleIndex,FMatrix & OutWorldMatrix)
```

AST · строки 77–84

```
79 Если (AbcFile)
81   Возвращает Super::UpdateMatrixData(Time, bLooping, InOutMatrixSampleIndex, OutWorldMatrix)
83 Возвращает false
```

<a id="sym-247318"></a>

## UGeometryCacheTrackAbcFile::UpdateMeshData

Plugins/Experimental/GeometryCacheAbcFile/Source/GeometryCacheAbcFile/Private/GeometryCacheTrackAbcFile.cpp, строка 86 · function

```
const bool UGeometryCacheTrackAbcFile::UpdateMeshData(const float Time,const bool bLooping,int32 & InOutMeshSampleIndex,FGeometryCacheMeshData * & OutMeshData)
```

AST · строки 86–102

```
88 Объявляет — const int32 SampleIndex = FindSampleIndexFromTime(Time, bLooping);
92 Если (InOutMeshSampleIndex == -1 || SampleIndex != InOutMeshSampleIndex)
94   Если (GetMeshData(SampleIndex, MeshData))
96     Записывает в OutMeshData значение &MeshData
97     Записывает в InOutMeshSampleIndex значение SampleIndex
98     Возвращает true
101 Возвращает false
```

<a id="sym-247319"></a>

## UGeometryCacheTrackAbcFile::UpdateBoundsData

Plugins/Experimental/GeometryCacheAbcFile/Source/GeometryCacheAbcFile/Private/GeometryCacheTrackAbcFile.cpp, строка 104 · function

```
const bool UGeometryCacheTrackAbcFile::UpdateBoundsData(const float Time,const bool bLooping,const bool bIsPlayingBackward,int32 & InOutBoundsSampleIndex,FBox & OutBounds)
```

AST · строки 104–116

```
106 Объявляет — const int32 SampleIndex = FindSampleIndexFromTime(Time, bLooping);
108 Объявляет — FGeometryCacheTrackSampleInfo SampledInfo = GetSampleInfo(Time, bLooping);
109 Если (InOutBoundsSampleIndex != SampleIndex)
111   Записывает в OutBounds значение SampledInfo.BoundingBox
112   Записывает в InOutBoundsSampleIndex значение SampleIndex
113   Возвращает true
115 Возвращает false
```

<a id="sym-247320"></a>

## UGeometryCacheTrackAbcFile::Reset

Plugins/Experimental/GeometryCacheAbcFile/Source/GeometryCacheAbcFile/Private/GeometryCacheTrackAbcFile.cpp, строка 118 · function

```
void UGeometryCacheTrackAbcFile::Reset()
```

AST · строки 118–133

```
120 Вызывает AbcFile.Reset()
121 Вызывает Hash.Empty()
122 Вызывает AbcStream.Reset()
123 Вызывает SampleInfos.Reset()
125 Записывает в EndFrameIndex значение 0
126 Записывает в Duration значение 0.f
128 Вызывает MatrixSamples.Reset()
129 Вызывает MatrixSampleTimes.Reset()
131 Записывает в MeshData значение FGeometryCacheMeshData()
132 Записывает в MeshData.BoundingBox значение FBox3f(ForceInit)
```

<a id="sym-247321"></a>

## UGeometryCacheTrackAbcFile::ShowNotification

Plugins/Experimental/GeometryCacheAbcFile/Source/GeometryCacheAbcFile/Private/GeometryCacheTrackAbcFile.cpp, строка 135 · function

```
void UGeometryCacheTrackAbcFile::ShowNotification(const FText & Text)
```

AST · строки 135–144

```
137 Объявляет — FNotificationInfo Info(Text);
138 Записывает в Info.bFireAndForget значение true
139 Записывает в Info.bUseLargeFont значение false
140 Записывает в Info.FadeOutDuration значение 3.0f
141 Записывает в Info.ExpireDuration значение 7.0f
143 Вызывает FSlateNotificationManager::Get().AddNotification(Info)
```

<a id="sym-247322"></a>

## UGeometryCacheTrackAbcFile::SetSourceFile

Plugins/Experimental/GeometryCacheAbcFile/Source/GeometryCacheAbcFile/Private/GeometryCacheTrackAbcFile.cpp, строка 146 · function

```
bool UGeometryCacheTrackAbcFile::SetSourceFile(const FString & FilePath,UAbcImportSettings * AbcSettings,float InitialTime,bool bIsLooping)
```

AST · строки 146–253

```
148 Объявляет — IGeometryCacheStreamer& Streamer = IGeometryCacheStreamer::Get();
149 Вызывает Streamer.UnregisterTrack(this)
150 Вызывает Reset()
152 Если (!FilePath.IsEmpty())
154   Записывает в AbcFile значение MakeUnique<FAbcFile>(FilePath)
155   Объявляет — EAbcImportError Result = AbcFile->Open();
157   Объявляет — const FString Filename = FPaths::GetCleanFilename(FilePath);
159   Если (Result != EAbcImportError::AbcImportError_NoError)
161     Вызывает Reset()
163     Объявляет — FText FailureMessage = LOCTEXT("OpenFailureReason_Unknown", "Unknown open failure");
164     Выбор ветви — switch (Result)
166       Ветка EAbcImportError::AbcImportError_InvalidArchive
167         Записывает в FailureMessage значение LOCTEXT("OpenFailureReason_InvalidArchive", "Not a valid Alembic file")
168         Выходит из ближайшего цикла или switch — break;
169       Ветка EAbcImportError::AbcImportError_NoValidTopObject
170         Записывает в FailureMessage значение LOCTEXT("OpenFailureReason_InvalidRoot", "Alembic file has no valid root node")
171         Выходит из ближайшего цикла или switch — break;
173     Вызывает UE_LOGF(LogGeometryCacheAbcFile, Warning, "Failed to open %ls: %ls", *Filename, *FailureMessage.ToString())
175     Возвращает false
179   Если (AbcSettings->SamplingSettings.FrameEnd == 0)
181     Записывает в AbcSettings->SamplingSettings.FrameEnd значение FMath::Max(AbcFile->GetMaxFrameIndex() - 1, 1)
184   Записывает в Result значение AbcFile->Import(AbcSettings)
187   Объявляет — FString AbcHash;
188   Перебор — for (const FAbcFile::FMetaData& MetaData : AbcFile->GetArchiveMetaData())
190     Если (MetaData.Key == TEXT("Abc.Hash"))
192       Записывает в AbcHash значение MetaData.Value
193       Выходит из ближайшего цикла или switch — break;
197   Объявляет — FString SettingsHash = UE::GeometryCacheTrackAbcFile::Private::ComputeSettingsHash(AbcSettings);
198   Записывает в Hash значение AbcHash + TEXT("_") + SettingsHash
201   Записывает в StartFrameIndex значение AbcSettings->SamplingSettings.FrameStart
202   Записывает в EndFrameIndex значение AbcSettings->SamplingSettings.FrameEnd
204   Если (Result != EAbcImportError::AbcImportError_NoError)
206     Вызывает Reset()
208     Объявляет — FText FailureMessage = LOCTEXT("LoadFailureReason_Unknown", "Unknown load failure");
209     Объявляет — TArray<TSharedRef<FTokenizedMessage>> Messages = FAbcImportLogger::RetrieveMessages();
210     Если (Messages.Num() > 0)
212       Записывает в FailureMessage значение Messages[0]->ToText()
214     Вызывает UE_LOGF(LogGeometryCacheAbcFile, Warning, "Failed to load %ls: %ls", *Filename, *FailureMessage.ToString())
216     Вызывает ShowNotification(FText::Format(LOCTEXT("LoadErrorNotification", "{0} could not be loaded. See Output Log for details."), FText::FromString(Filename)))
218     Возвращает false
221   Объявляет — TArray<FMatrix> Mats;
222   Вызывает Mats.Add(FMatrix::Identity)
223   Вызывает Mats.Add(FMatrix::Identity)
225   Объявляет — TArray<float> MatTimes;
226   Вызывает MatTimes.Add(0.0f)
227   Вызывает MatTimes.Add(AbcFile->GetImportLength() + AbcFile->GetImportTimeOffset())
228   Вызывает SetMatrixSamples(Mats, MatTimes)
230   Записывает в Duration значение AbcFile->GetImportLength()
234   Вызывает AbcStream.Reset(new FGeometryCacheAbcStream(this))
235   Вызывает Streamer.RegisterTrack(this, AbcStream.Get())
237   Объявляет — const int32 InitialFrameIndex = FindSampleIndexFromTime(InitialTime, bIsLooping);
238   Объявляет — const float LookAhead = GetDefault<UGeometryCacheStreamerSettings>()->LookAheadBuffer;
239   Объявляет — const int32 NumFrames = FMath::CeilToInt(LookAhead / AbcFile->GetSecondsPerFrame());
241   Вызывает AbcStream->Prefetch(InitialFrameIndex, NumFrames)
242   Вызывает GetMeshData(InitialFrameIndex, MeshData)
244   Если (MeshData.Positions.Num() == 0)
247     Вызывает ShowNotification(FText::Format(LOCTEXT("NoVisibleGeometry", "Warning: {0} has no visible geometry."), FText::FromString(Filename)))
251 Записывает в SourceFile значение FilePath
252 Возвращает true
```

<a id="sym-247323"></a>

## UGeometryCacheTrackAbcFile::FindSampleIndexFromTime

Plugins/Experimental/GeometryCacheAbcFile/Source/GeometryCacheAbcFile/Private/GeometryCacheTrackAbcFile.cpp, строка 255 · function

```
const int32 UGeometryCacheTrackAbcFile::FindSampleIndexFromTime(const float Time,const bool bLooping) const
```

AST · строки 255–267

```
257 Если (AbcFile)
259   Объявляет — float SampleTime = Time;
260   Если (bLooping)
262     Записывает в SampleTime значение GeometyCacheHelpers::WrapAnimationTime(Time, Duration)
264   Возвращает AbcFile->GetFrameIndex(SampleTime)
266 Возвращает 0
```

<a id="sym-247324"></a>

## UGeometryCacheTrackAbcFile::GetSampleInfo

Plugins/Experimental/GeometryCacheAbcFile/Source/GeometryCacheAbcFile/Private/GeometryCacheTrackAbcFile.cpp, строка 269 · function

```
const FGeometryCacheTrackSampleInfo & UGeometryCacheTrackAbcFile::GetSampleInfo(float Time,bool bLooping)
```

Границы Ctags · строки 269–304

```
271 Если (SampleInfos.Num() == 0)
273   Если (EndFrameIndex > StartFrameIndex)
276     Вызывает SampleInfos.SetNum(EndFrameIndex - StartFrameIndex + 1)
278   Иначе
280     Возвращает FGeometryCacheTrackSampleInfo::EmptySampleInfo
285 Объявляет — const int32 SampleIndex = FindSampleIndexFromTime(Time, bLooping);
286 Объявляет — const int32 SampleInfoIndex = SampleIndex - StartFrameIndex;
288 Объявляет — FGeometryCacheTrackSampleInfo& CurrentSampleInfo = SampleInfos[SampleInfoIndex];
290 Если (CurrentSampleInfo.SampleTime == 0.0f && CurrentSampleInfo.NumVertices == 0 && CurrentSampleInfo.NumIndices == 0)
292   Если (GetMeshData(SampleIndex, MeshData))
294     Записывает в CurrentSampleInfo значение FGeometryCacheTrackSampleInfo( Time, (FBox) MeshData.BoundingBox, MeshData.Positions.Num(), MeshData.Indices.Num() )
303 Возвращает CurrentSampleInfo
```

<a id="sym-247325"></a>

## UGeometryCacheTrackAbcFile::GetSampleInfo

Plugins/Experimental/GeometryCacheAbcFile/Source/GeometryCacheAbcFile/Private/GeometryCacheTrackAbcFile.cpp, строка 306 · function

```
const FGeometryCacheTrackSampleInfo & UGeometryCacheTrackAbcFile::GetSampleInfo(int32 FrameIndex)
```

Границы Ctags · строки 306–314

```
308 Если (AbcFile)
311   Возвращает GetSampleInfo((FrameIndex - StartFrameIndex) * AbcFile->GetSecondsPerFrame(), false)
313 Возвращает FGeometryCacheTrackSampleInfo::EmptySampleInfo
```

<a id="sym-247326"></a>

## UGeometryCacheTrackAbcFile::IsTopologyCompatible

Plugins/Experimental/GeometryCacheAbcFile/Source/GeometryCacheAbcFile/Private/GeometryCacheTrackAbcFile.cpp, строка 316 · function

```
bool UGeometryCacheTrackAbcFile::IsTopologyCompatible(int32 FrameA,int32 FrameB)
```

AST · строки 316–324

```
319 Если (SampleInfos.Num() > 0 && FrameA >= 0 && FrameB >= 0)
321   Возвращает GetSampleInfo(FrameA).NumVertices == GetSampleInfo(FrameB).NumVertices
323 Возвращает false
```

<a id="sym-247327"></a>

## UGeometryCacheTrackAbcFile::GetMeshDataAtTime

Plugins/Experimental/GeometryCacheAbcFile/Source/GeometryCacheAbcFile/Private/GeometryCacheTrackAbcFile.cpp, строка 326 · function

```
bool UGeometryCacheTrackAbcFile::GetMeshDataAtTime(float Time,FGeometryCacheMeshData & OutMeshData)
```

AST · строки 326–331

```
328 Объявляет — const bool bLooping = true;
329 Объявляет — const int32 SampleIndex = FindSampleIndexFromTime(Time, bLooping);
330 Возвращает GetMeshData(SampleIndex, OutMeshData)
```

<a id="sym-247328"></a>

## UGeometryCacheTrackAbcFile::GetMeshDataAtSampleIndex

Plugins/Experimental/GeometryCacheAbcFile/Source/GeometryCacheAbcFile/Private/GeometryCacheTrackAbcFile.cpp, строка 333 · function

```
bool UGeometryCacheTrackAbcFile::GetMeshDataAtSampleIndex(int32 SampleIndex,FGeometryCacheMeshData & OutMeshData)
```

Возвращает результат GetMeshData с аргументами SampleIndex, OutMeshData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 333–336

```
335 Возвращает GetMeshData(SampleIndex, OutMeshData)
```

<a id="sym-247329"></a>

## UGeometryCacheTrackAbcFile::GetMeshData

Plugins/Experimental/GeometryCacheAbcFile/Source/GeometryCacheAbcFile/Private/GeometryCacheTrackAbcFile.cpp, строка 338 · function

```
bool UGeometryCacheTrackAbcFile::GetMeshData(int32 SampleIndex,FGeometryCacheMeshData & OutMeshData)
```

AST · строки 338–348

```
340 Если (AbcFile)
342   Если (IGeometryCacheStreamer::Get().IsTrackRegistered(this))
344     Возвращает IGeometryCacheStreamer::Get().TryGetFrameData(this, SampleIndex, OutMeshData)
347 Возвращает false
```

<a id="sym-247330"></a>

## UGeometryCacheTrackAbcFile::SetupGeometryCacheMaterials

Plugins/Experimental/GeometryCacheAbcFile/Source/GeometryCacheAbcFile/Private/GeometryCacheTrackAbcFile.cpp, строка 350 · function

```
void UGeometryCacheTrackAbcFile::SetupGeometryCacheMaterials(UGeometryCache * GeometryCache)
```

AST · строки 350–364

```
352 Если (AbcFile)
355   Объявляет — static const FString DestinationPath(TEXT("/Game/GeometryCacheAbcFile/Materials"));
356   Объявляет — FString Name = FPaths::GetBaseFilename(SourceFile);
357   Объявляет — FString PackageName = UPackageTools::SanitizePackageName(FPaths::Combine(*DestinationPath, *Name, *Name));
359   Объявляет — UPackage* Package = CreatePackage(*PackageName);
360   Вызывает Package->FullyLoad()
362   Вызывает FAbcUtilities::SetupGeometryCacheMaterials(*AbcFile, GeometryCache, Package)
```

<a id="sym-247331"></a>

## UGeometryCacheTrackAbcFile::GetAbcFile

Plugins/Experimental/GeometryCacheAbcFile/Source/GeometryCacheAbcFile/Private/GeometryCacheTrackAbcFile.cpp, строка 366 · function

```
FAbcFile & UGeometryCacheTrackAbcFile::GetAbcFile()
```

Границы Ctags · строки 366–369

```
368 Возвращает *AbcFile.Get()
```

<a id="sym-247332"></a>

## UGeometryCacheTrackAbcFile::UpdateTime

Plugins/Experimental/GeometryCacheAbcFile/Source/GeometryCacheAbcFile/Private/GeometryCacheTrackAbcFile.cpp, строка 371 · function

```
void UGeometryCacheTrackAbcFile::UpdateTime(float Time,bool bLooping)
```

AST · строки 371–378

```
373 Если (AbcStream)
375   Объявляет — int32 FrameIndex = FindSampleIndexFromTime(Time, bLooping);
376   Вызывает AbcStream->UpdateCurrentFrameIndex(FrameIndex)
```

<a id="sym-247333"></a>

## UGeometryCacheAbcFileComponent::UGeometryCacheAbcFileComponent

Plugins/Experimental/GeometryCacheAbcFile/Source/GeometryCacheAbcFile/Public/GeometryCacheAbcFileComponent.h, строка 19 · prototype

```
UGeometryCacheAbcFileComponent::UGeometryCacheAbcFileComponent(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0248.md#sym-247279)

<a id="sym-247334"></a>

## UGeometryCacheAbcFileComponent::PostEditChangeProperty

Plugins/Experimental/GeometryCacheAbcFile/Source/GeometryCacheAbcFile/Public/GeometryCacheAbcFileComponent.h, строка 43 · prototype

```
void UGeometryCacheAbcFileComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0248.md#sym-247280)

<a id="sym-247335"></a>

## UGeometryCacheAbcFileComponent::PostLoad

Plugins/Experimental/GeometryCacheAbcFile/Source/GeometryCacheAbcFile/Public/GeometryCacheAbcFileComponent.h, строка 47 · prototype

```
void UGeometryCacheAbcFileComponent::PostLoad()
```

[Разбор связанной реализации](symbols-0248.md#sym-247283)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-247336"></a>

## UGeometryCacheAbcFileComponent::CreateSceneProxy

Plugins/Experimental/GeometryCacheAbcFile/Source/GeometryCacheAbcFile/Public/GeometryCacheAbcFileComponent.h, строка 51 · prototype

```
FPrimitiveSceneProxy * UGeometryCacheAbcFileComponent::CreateSceneProxy()
```

[Разбор связанной реализации](symbols-0248.md#sym-247284)

Комментарий исходника

```
~ Begin UPrimitiveComponent Interface.
```

<a id="sym-247337"></a>

## UGeometryCacheAbcFileComponent::ReloadAbcFile

Plugins/Experimental/GeometryCacheAbcFile/Source/GeometryCacheAbcFile/Public/GeometryCacheAbcFileComponent.h, строка 54 · prototype

```
void UGeometryCacheAbcFileComponent::ReloadAbcFile()
```

[Разбор связанной реализации](symbols-0248.md#sym-247281)

<a id="sym-247338"></a>

## UGeometryCacheAbcFileComponent::InitializeGeometryCache

Plugins/Experimental/GeometryCacheAbcFile/Source/GeometryCacheAbcFile/Public/GeometryCacheAbcFileComponent.h, строка 57 · prototype

```
void UGeometryCacheAbcFileComponent::InitializeGeometryCache()
```

[Разбор связанной реализации](symbols-0248.md#sym-247282)

<a id="sym-247339"></a>

## FGeometryCacheAbcFileSceneProxy::FGeometryCacheAbcFileSceneProxy

Plugins/Experimental/GeometryCacheAbcFile/Source/GeometryCacheAbcFile/Public/GeometryCacheAbcFileSceneProxy.h, строка 12 · prototype

```
FGeometryCacheAbcFileSceneProxy::FGeometryCacheAbcFileSceneProxy(class UGeometryCacheAbcFileComponent * Component)
```

[Разбор связанной реализации](symbols-0248.md#sym-247297)

<a id="sym-247340"></a>

## FGeomCacheTrackAbcFileProxy::FGeomCacheTrackAbcFileProxy

Plugins/Experimental/GeometryCacheAbcFile/Source/GeometryCacheAbcFile/Public/GeometryCacheAbcFileSceneProxy.h, строка 19 · function

```
FGeomCacheTrackAbcFileProxy::FGeomCacheTrackAbcFileProxy(ERHIFeatureLevel::Type InFeatureLevel)
```

AST · строки 19–21

```
20 Инициализирует — : FGeomCacheTrackProxy(InFeatureLevel)
21 Пустое тело функции.
```

<a id="sym-247341"></a>

## FGeomCacheTrackAbcFileProxy::UpdateMeshData

Plugins/Experimental/GeometryCacheAbcFile/Source/GeometryCacheAbcFile/Public/GeometryCacheAbcFileSceneProxy.h, строка 24 · prototype

```
bool FGeomCacheTrackAbcFileProxy::UpdateMeshData(float Time,bool bLooping,int32 & InOutMeshSampleIndex,FGeometryCacheMeshData & OutMeshData)
```

[Разбор связанной реализации](symbols-0248.md#sym-247298)

Комментарий исходника

```
~ Begin FGeomCacheTrackProxy Interface
```

<a id="sym-247342"></a>

## FGeomCacheTrackAbcFileProxy::GetMeshData

Plugins/Experimental/GeometryCacheAbcFile/Source/GeometryCacheAbcFile/Public/GeometryCacheAbcFileSceneProxy.h, строка 25 · prototype

```
bool FGeomCacheTrackAbcFileProxy::GetMeshData(int32 SampleIndex,FGeometryCacheMeshData & OutMeshData)
```

[Разбор связанной реализации](symbols-0248.md#sym-247299)

<a id="sym-247343"></a>

## FGeomCacheTrackAbcFileProxy::IsTopologyCompatible

Plugins/Experimental/GeometryCacheAbcFile/Source/GeometryCacheAbcFile/Public/GeometryCacheAbcFileSceneProxy.h, строка 26 · prototype

```
bool FGeomCacheTrackAbcFileProxy::IsTopologyCompatible(int32 SampleIndexA,int32 SampleIndexB)
```

[Разбор связанной реализации](symbols-0248.md#sym-247300)

<a id="sym-247344"></a>

## FGeomCacheTrackAbcFileProxy::GetVisibilitySample

Plugins/Experimental/GeometryCacheAbcFile/Source/GeometryCacheAbcFile/Public/GeometryCacheAbcFileSceneProxy.h, строка 27 · prototype

```
const FVisibilitySample & FGeomCacheTrackAbcFileProxy::GetVisibilitySample(float Time,const bool bLooping) const
```

[Разбор связанной реализации](symbols-0248.md#sym-247301)

<a id="sym-247345"></a>

## FGeomCacheTrackAbcFileProxy::FindSampleIndexesFromTime

Plugins/Experimental/GeometryCacheAbcFile/Source/GeometryCacheAbcFile/Public/GeometryCacheAbcFileSceneProxy.h, строка 28 · prototype

```
void FGeomCacheTrackAbcFileProxy::FindSampleIndexesFromTime(float Time,bool bLooping,bool bIsPlayingBackwards,int32 & OutFrameIndex,int32 & OutNextFrameIndex,float & InterpolationFactor)
```

[Разбор связанной реализации](symbols-0248.md#sym-247302)

<a id="sym-247346"></a>

## UGeometryCacheTrackAbcFile::UGeometryCacheTrackAbcFile

Plugins/Experimental/GeometryCacheAbcFile/Source/GeometryCacheAbcFile/Public/GeometryCacheTrackAbcFile.h, строка 19 · prototype

```
UGeometryCacheTrackAbcFile::UGeometryCacheTrackAbcFile()
```

[Разбор связанной реализации](symbols-0248.md#sym-247315)

<a id="sym-247347"></a>

## UGeometryCacheTrackAbcFile::~UGeometryCacheTrackAbcFile

Plugins/Experimental/GeometryCacheAbcFile/Source/GeometryCacheAbcFile/Public/GeometryCacheTrackAbcFile.h, строка 20 · prototype

```
UGeometryCacheTrackAbcFile::~UGeometryCacheTrackAbcFile()
```

[Разбор связанной реализации](symbols-0248.md#sym-247316)

<a id="sym-247348"></a>

## UGeometryCacheTrackAbcFile::UpdateMatrixData

Plugins/Experimental/GeometryCacheAbcFile/Source/GeometryCacheAbcFile/Public/GeometryCacheTrackAbcFile.h, строка 25 · prototype

```
const bool UGeometryCacheTrackAbcFile::UpdateMatrixData(const float Time,const bool bLooping,int32 & InOutMatrixSampleIndex,FMatrix & OutWorldMatrix)
```

[Разбор связанной реализации](symbols-0248.md#sym-247317)

Комментарий исходника

```
~ Begin UGeometryCacheTrack Interface.
```

<a id="sym-247349"></a>

## UGeometryCacheTrackAbcFile::UpdateMeshData

Plugins/Experimental/GeometryCacheAbcFile/Source/GeometryCacheAbcFile/Public/GeometryCacheTrackAbcFile.h, строка 26 · prototype

```
const bool UGeometryCacheTrackAbcFile::UpdateMeshData(const float Time,const bool bLooping,int32 & InOutMeshSampleIndex,FGeometryCacheMeshData * & OutMeshData)
```

[Разбор связанной реализации](symbols-0248.md#sym-247318)

<a id="sym-247350"></a>

## UGeometryCacheTrackAbcFile::UpdateBoundsData

Plugins/Experimental/GeometryCacheAbcFile/Source/GeometryCacheAbcFile/Public/GeometryCacheTrackAbcFile.h, строка 27 · prototype

```
const bool UGeometryCacheTrackAbcFile::UpdateBoundsData(const float Time,const bool bLooping,const bool bIsPlayingBackward,int32 & InOutBoundsSampleIndex,FBox & OutBounds)
```

[Разбор связанной реализации](symbols-0248.md#sym-247319)

<a id="sym-247351"></a>

## UGeometryCacheTrackAbcFile::GetSampleInfo

Plugins/Experimental/GeometryCacheAbcFile/Source/GeometryCacheAbcFile/Public/GeometryCacheTrackAbcFile.h, строка 28 · prototype

```
const FGeometryCacheTrackSampleInfo & UGeometryCacheTrackAbcFile::GetSampleInfo(float Time,const bool bLooping)
```

[Разбор связанной реализации](symbols-0248.md#sym-247324)

<a id="sym-247352"></a>

## UGeometryCacheTrackAbcFile::GetMeshDataAtTime

Plugins/Experimental/GeometryCacheAbcFile/Source/GeometryCacheAbcFile/Public/GeometryCacheTrackAbcFile.h, строка 29 · prototype

```
bool UGeometryCacheTrackAbcFile::GetMeshDataAtTime(float Time,FGeometryCacheMeshData & OutMeshData)
```

[Разбор связанной реализации](symbols-0248.md#sym-247327)

<a id="sym-247353"></a>

## UGeometryCacheTrackAbcFile::GetMeshDataAtSampleIndex

Plugins/Experimental/GeometryCacheAbcFile/Source/GeometryCacheAbcFile/Public/GeometryCacheTrackAbcFile.h, строка 30 · prototype

```
bool UGeometryCacheTrackAbcFile::GetMeshDataAtSampleIndex(int32 SampleIndex,FGeometryCacheMeshData & OutMeshData)
```

[Разбор связанной реализации](symbols-0248.md#sym-247328)

<a id="sym-247354"></a>

## UGeometryCacheTrackAbcFile::UpdateTime

Plugins/Experimental/GeometryCacheAbcFile/Source/GeometryCacheAbcFile/Public/GeometryCacheTrackAbcFile.h, строка 31 · prototype

```
void UGeometryCacheTrackAbcFile::UpdateTime(float Time,bool bLooping)
```

[Разбор связанной реализации](symbols-0248.md#sym-247332)

<a id="sym-247355"></a>

## UGeometryCacheTrackAbcFile::SetSourceFile

Plugins/Experimental/GeometryCacheAbcFile/Source/GeometryCacheAbcFile/Public/GeometryCacheTrackAbcFile.h, строка 34 · prototype

```
bool UGeometryCacheTrackAbcFile::SetSourceFile(const FString & FilePath,class UAbcImportSettings * AbcSettings,float InitialTime=0.f,bool bIsLooping=true)
```

[Разбор связанной реализации](symbols-0248.md#sym-247322)

<a id="sym-247356"></a>

## UGeometryCacheTrackAbcFile::GetSourceFile

Plugins/Experimental/GeometryCacheAbcFile/Source/GeometryCacheAbcFile/Public/GeometryCacheTrackAbcFile.h, строка 35 · function

```
const FString & UGeometryCacheTrackAbcFile::GetSourceFile() const
```

Границы Ctags · строки 35–35

```
35 Возвращает SourceFile
```

<a id="sym-247357"></a>

## UGeometryCacheTrackAbcFile::FindSampleIndexFromTime

Plugins/Experimental/GeometryCacheAbcFile/Source/GeometryCacheAbcFile/Public/GeometryCacheTrackAbcFile.h, строка 37 · prototype

```
const int32 UGeometryCacheTrackAbcFile::FindSampleIndexFromTime(const float Time,const bool bLooping) const
```

[Разбор связанной реализации](symbols-0248.md#sym-247323)

<a id="sym-247358"></a>

## UGeometryCacheTrackAbcFile::GetEndFrameIndex

Plugins/Experimental/GeometryCacheAbcFile/Source/GeometryCacheAbcFile/Public/GeometryCacheTrackAbcFile.h, строка 39 · function

```
int32 UGeometryCacheTrackAbcFile::GetEndFrameIndex() const
```

AST · строки 39–39

```
39 Возвращает EndFrameIndex
```

<a id="sym-247359"></a>

## UGeometryCacheTrackAbcFile::GetMeshData

Plugins/Experimental/GeometryCacheAbcFile/Source/GeometryCacheAbcFile/Public/GeometryCacheTrackAbcFile.h, строка 41 · prototype

```
bool UGeometryCacheTrackAbcFile::GetMeshData(int32 SampleIndex,FGeometryCacheMeshData & OutMeshData)
```

[Разбор связанной реализации](symbols-0248.md#sym-247329)

<a id="sym-247360"></a>

## UGeometryCacheTrackAbcFile::SetupGeometryCacheMaterials

Plugins/Experimental/GeometryCacheAbcFile/Source/GeometryCacheAbcFile/Public/GeometryCacheTrackAbcFile.h, строка 43 · prototype

```
void UGeometryCacheTrackAbcFile::SetupGeometryCacheMaterials(class UGeometryCache * GeometryCache)
```

[Разбор связанной реализации](symbols-0248.md#sym-247330)

<a id="sym-247361"></a>

## UGeometryCacheTrackAbcFile::GetAbcFile

Plugins/Experimental/GeometryCacheAbcFile/Source/GeometryCacheAbcFile/Public/GeometryCacheTrackAbcFile.h, строка 45 · prototype

```
FAbcFile & UGeometryCacheTrackAbcFile::GetAbcFile()
```

[Разбор связанной реализации](symbols-0248.md#sym-247331)

<a id="sym-247362"></a>

## UGeometryCacheTrackAbcFile::GetAbcTrackHash

Plugins/Experimental/GeometryCacheAbcFile/Source/GeometryCacheAbcFile/Public/GeometryCacheTrackAbcFile.h, строка 47 · function

```
const FString & UGeometryCacheTrackAbcFile::GetAbcTrackHash() const
```

Границы Ctags · строки 47–47

```
47 Возвращает Hash
```

<a id="sym-247363"></a>

## UGeometryCacheTrackAbcFile::IsTopologyCompatible

Plugins/Experimental/GeometryCacheAbcFile/Source/GeometryCacheAbcFile/Public/GeometryCacheTrackAbcFile.h, строка 49 · prototype

```
bool UGeometryCacheTrackAbcFile::IsTopologyCompatible(int32 FrameA,int32 FrameB)
```

[Разбор связанной реализации](symbols-0248.md#sym-247326)

<a id="sym-247364"></a>

## UGeometryCacheTrackAbcFile::GetSampleInfo

Plugins/Experimental/GeometryCacheAbcFile/Source/GeometryCacheAbcFile/Public/GeometryCacheTrackAbcFile.h, строка 52 · prototype

```
const FGeometryCacheTrackSampleInfo & UGeometryCacheTrackAbcFile::GetSampleInfo(int32 FrameIndex)
```

[Разбор связанной реализации](symbols-0248.md#sym-247325)

<a id="sym-247365"></a>

## UGeometryCacheTrackAbcFile::Reset

Plugins/Experimental/GeometryCacheAbcFile/Source/GeometryCacheAbcFile/Public/GeometryCacheTrackAbcFile.h, строка 54 · prototype

```
void UGeometryCacheTrackAbcFile::Reset()
```

[Разбор связанной реализации](symbols-0248.md#sym-247320)

<a id="sym-247366"></a>

## UGeometryCacheTrackAbcFile::ShowNotification

Plugins/Experimental/GeometryCacheAbcFile/Source/GeometryCacheAbcFile/Public/GeometryCacheTrackAbcFile.h, строка 55 · prototype

```
void UGeometryCacheTrackAbcFile::ShowNotification(const FText & Text)
```

[Разбор связанной реализации](symbols-0248.md#sym-247321)

<a id="sym-247367"></a>

## FGeometryCacheLevelSequenceBakerCustomization::RegisterSequencerCustomization

Plugins/Experimental/GeometryCacheLevelSequenceBaker/Source/GeometryCacheLevelSequenceBaker/Private/FGeometryCacheLevelSequenceBakerCustomization.cpp, строка 12 · function

```
void FGeometryCacheLevelSequenceBakerCustomization::RegisterSequencerCustomization(FSequencerCustomizationBuilder & Builder)
```

AST · строки 12–33

```
14 Записывает в WeakSequencer значение Builder.GetSequencer().AsShared()
16 Объявляет — ISequencerModule& SequencerModule = FModuleManager::Get().LoadModuleChecked<ISequencerModule>("Sequencer");
18 Объявляет — const FGeometryCacheLevelSequenceBakerCommands& Commands = FGeometryCacheLevelSequenceBakerCommands::Get();
21 Записывает в ActionsMenuCommandList значение MakeShared<FUICommandList>().ToSharedPtr()
22 Вызывает ActionsMenuCommandList->MapAction( Commands.BakeGeometryCache, FExecuteAction::CreateRaw( this, &FGeometryCacheLevelSequenceBakerCustomization::BakeGeometryCache), FCanExecuteAction::CreateLambda( [] { return true; } ) )
27 Записывает в ActionsMenuExtender значение MakeShared<FExtender>()
28 Вызывает ActionsMenuExtender->AddMenuExtension( "SequenceOptions", EExtensionHook::First, nullptr, FMenuExtensionDelegate::CreateRaw(this, &FGeometryCacheLevelSequenceBakerCustomization::ExtendActionsMenu))
32 Вызывает SequencerModule.GetActionsMenuExtensibilityManager()->AddExtender(ActionsMenuExtender)
```

<a id="sym-247368"></a>

## FGeometryCacheLevelSequenceBakerCustomization::RegisterSequencerCustomization::__anon039e1ccd0102

Plugins/Experimental/GeometryCacheLevelSequenceBaker/Source/GeometryCacheLevelSequenceBaker/Private/FGeometryCacheLevelSequenceBakerCustomization.cpp, строка 25 · function

```
FGeometryCacheLevelSequenceBakerCustomization::RegisterSequencerCustomization::__anon039e1ccd0102
```

Лямбда AST · строки 25–25

```
25 Захват лямбды — []
25 Возвращает true
```

<a id="sym-247369"></a>

## FGeometryCacheLevelSequenceBakerCustomization::UnregisterSequencerCustomization

Plugins/Experimental/GeometryCacheLevelSequenceBaker/Source/GeometryCacheLevelSequenceBaker/Private/FGeometryCacheLevelSequenceBakerCustomization.cpp, строка 35 · function

```
void FGeometryCacheLevelSequenceBakerCustomization::UnregisterSequencerCustomization()
```

AST · строки 35–42

```
37 Объявляет — ISequencerModule& SequencerModule = FModuleManager::LoadModuleChecked<ISequencerModule>("Sequencer");
38 Вызывает SequencerModule.GetActionsMenuExtensibilityManager()->RemoveExtender(ActionsMenuExtender)
40 Записывает в ActionsMenuCommandList значение nullptr
41 Записывает в WeakSequencer значение nullptr
```

<a id="sym-247370"></a>

## FGeometryCacheLevelSequenceBakerCustomization::ExtendActionsMenu

Plugins/Experimental/GeometryCacheLevelSequenceBaker/Source/GeometryCacheLevelSequenceBaker/Private/FGeometryCacheLevelSequenceBakerCustomization.cpp, строка 44 · function

```
void FGeometryCacheLevelSequenceBakerCustomization::ExtendActionsMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 44–53

```
46 Вызывает MenuBuilder.PushCommandList(ActionsMenuCommandList.ToSharedRef())
48 Объявляет — const FGeometryCacheLevelSequenceBakerCommands& Commands = FGeometryCacheLevelSequenceBakerCommands::Get();
50 Вызывает MenuBuilder.AddMenuEntry(Commands.BakeGeometryCache)
52 Вызывает MenuBuilder.PopCommandList()
```

<a id="sym-247371"></a>

## FGeometryCacheLevelSequenceBakerCustomization::BakeGeometryCache

Plugins/Experimental/GeometryCacheLevelSequenceBaker/Source/GeometryCacheLevelSequenceBaker/Private/FGeometryCacheLevelSequenceBakerCustomization.cpp, строка 55 · function

```
void FGeometryCacheLevelSequenceBakerCustomization::BakeGeometryCache()
```

AST · строки 55–58

```
57 Вызывает FGeometryCacheLevelSequenceBaker::Bake(WeakSequencer.Pin().ToSharedRef())
```

<a id="sym-247372"></a>

## FGeometryCacheLevelSequenceBakerCustomization::RegisterSequencerCustomization

Plugins/Experimental/GeometryCacheLevelSequenceBaker/Source/GeometryCacheLevelSequenceBaker/Private/FGeometryCacheLevelSequenceBakerCustomization.h, строка 8 · prototype

```
void FGeometryCacheLevelSequenceBakerCustomization::RegisterSequencerCustomization(FSequencerCustomizationBuilder & Builder)
```

[Разбор связанной реализации](symbols-0248.md#sym-247367)

<a id="sym-247373"></a>

## FGeometryCacheLevelSequenceBakerCustomization::UnregisterSequencerCustomization

Plugins/Experimental/GeometryCacheLevelSequenceBaker/Source/GeometryCacheLevelSequenceBaker/Private/FGeometryCacheLevelSequenceBakerCustomization.h, строка 9 · prototype

```
void FGeometryCacheLevelSequenceBakerCustomization::UnregisterSequencerCustomization()
```

[Разбор связанной реализации](symbols-0248.md#sym-247369)

<a id="sym-247374"></a>

## FGeometryCacheLevelSequenceBakerCustomization::ExtendActionsMenu

Plugins/Experimental/GeometryCacheLevelSequenceBaker/Source/GeometryCacheLevelSequenceBaker/Private/FGeometryCacheLevelSequenceBakerCustomization.h, строка 11 · prototype

```
void FGeometryCacheLevelSequenceBakerCustomization::ExtendActionsMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0248.md#sym-247370)

<a id="sym-247375"></a>

## FGeometryCacheLevelSequenceBakerCustomization::BakeGeometryCache

Plugins/Experimental/GeometryCacheLevelSequenceBaker/Source/GeometryCacheLevelSequenceBaker/Private/FGeometryCacheLevelSequenceBakerCustomization.h, строка 12 · prototype

```
void FGeometryCacheLevelSequenceBakerCustomization::BakeGeometryCache()
```

[Разбор связанной реализации](symbols-0248.md#sym-247371)

<a id="sym-247376"></a>

## SLevelSequenceGeometryCacheBakerOptionWindow::SLATE_BEGIN_ARGS

Plugins/Experimental/GeometryCacheLevelSequenceBaker/Source/GeometryCacheLevelSequenceBaker/Private/GeometryCacheLevelSequenceBaker.cpp, строка 49 · function

```
SLevelSequenceGeometryCacheBakerOptionWindow::SLATE_BEGIN_ARGS(SLevelSequenceGeometryCacheBakerOptionWindow)
```

AST · строки 49–49

```
49 Пустое тело функции.
```

<a id="sym-247377"></a>

## SLevelSequenceGeometryCacheBakerOptionWindow::SLATE_ARGUMENT

Plugins/Experimental/GeometryCacheLevelSequenceBaker/Source/GeometryCacheLevelSequenceBaker/Private/GeometryCacheLevelSequenceBaker.cpp, строка 50 · function

```
SLevelSequenceGeometryCacheBakerOptionWindow::SLATE_ARGUMENT(TSharedPtr<SWindow>,WidgetWindow)
```

Границы Ctags · строки 50–95

```
56 Записывает в WidgetWindow значение InArgs._WidgetWindow
57 Записывает в Option значение InArgs._Option
60 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
61 Объявляет — FDetailsViewArgs DetailsViewArgs;
62 Записывает в DetailsViewArgs.bAllowSearch значение false
63 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
64 Записывает в DetailsView значение PropertyEditorModule.CreateDetailView(DetailsViewArgs)
65 Вызывает DetailsView->SetObject(Option)
67 Операция — this->ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .FillHeight(1.0f) [ DetailsView.ToSharedRef() ] +SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() [ SAssignNew(BakeButton, SButton) .HAlign(HAlign_Center) .Text(LOCTEXT("LevelSequenceGeometryCacheBakerOptionsWindow_Bake", "Bake")) .OnClicked(this, &SLevelSequenceGeometryCacheBakerOptionWindow::OnBake) ] +SHorizontalBox::Slot() [ SAssignNew(CancelButton, SButton) .HAlign(HAlign_Center) .Text(LOCTEXT("LevelSequenceGeometryCacheBakerOptionsWindow_Cancel", "Cancel")) .OnClicked(this, &SLevelSequenceGeometryCacheBakerOptionWindow::OnCancel) ] ] ]
```

<a id="sym-247378"></a>

## SLevelSequenceGeometryCacheBakerOptionWindow::SupportsKeyboardFocus

Plugins/Experimental/GeometryCacheLevelSequenceBaker/Source/GeometryCacheLevelSequenceBaker/Private/GeometryCacheLevelSequenceBaker.cpp, строка 97 · function

```
bool SLevelSequenceGeometryCacheBakerOptionWindow::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 97–97

```
97 Возвращает true
```

<a id="sym-247379"></a>

## SLevelSequenceGeometryCacheBakerOptionWindow::OnBake

Plugins/Experimental/GeometryCacheLevelSequenceBaker/Source/GeometryCacheLevelSequenceBaker/Private/GeometryCacheLevelSequenceBaker.cpp, строка 99 · function

```
FReply SLevelSequenceGeometryCacheBakerOptionWindow::OnBake()
```

AST · строки 99–107

```
101 Записывает в Option->bShouldBake значение true
102 Если ( WidgetWindow.IsValid() )
104   Вызывает WidgetWindow.Pin()->RequestDestroyWindow()
106 Возвращает FReply::Handled()
```

<a id="sym-247380"></a>

## SLevelSequenceGeometryCacheBakerOptionWindow::OnCancel

Plugins/Experimental/GeometryCacheLevelSequenceBaker/Source/GeometryCacheLevelSequenceBaker/Private/GeometryCacheLevelSequenceBaker.cpp, строка 109 · function

```
FReply SLevelSequenceGeometryCacheBakerOptionWindow::OnCancel()
```

AST · строки 109–116

```
111 Если ( WidgetWindow.IsValid() )
113   Вызывает WidgetWindow.Pin()->RequestDestroyWindow()
115 Возвращает FReply::Handled()
```

<a id="sym-247381"></a>

## SLevelSequenceGeometryCacheBakerOptionWindow::OnKeyDown

Plugins/Experimental/GeometryCacheLevelSequenceBaker/Source/GeometryCacheLevelSequenceBaker/Private/GeometryCacheLevelSequenceBaker.cpp, строка 118 · function

```
FReply SLevelSequenceGeometryCacheBakerOptionWindow::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 118–126

```
120 Если ( InKeyEvent.GetKey() == EKeys::Escape )
122   Возвращает OnCancel()
125 Возвращает FReply::Unhandled()
```

<a id="sym-247382"></a>

## FGeometryCacheLevelSequenceBaker::Bake

Plugins/Experimental/GeometryCacheLevelSequenceBaker/Source/GeometryCacheLevelSequenceBaker/Private/GeometryCacheLevelSequenceBaker.cpp, строка 137 · function

```
void FGeometryCacheLevelSequenceBaker::Bake(TSharedRef<ISequencer> InSequencer)
```

AST · строки 137–220

```
139 Объявляет — TSharedPtr<ISequencer> Sequencer = InSequencer;
140 Объявляет — UMovieSceneSequence* MovieSceneSequence = Sequencer->GetFocusedMovieSceneSequence();
141 Объявляет — UMovieScene* MovieScene = MovieSceneSequence->GetMovieScene();
143 Объявляет — TArray<FGuid> Bindings = GetBindingsToBake(InSequencer);
144 Если (Bindings.Num() == 0 )
146   Завершает вызов без значения
149 Объявляет — FString PackageName;
150 Объявляет — FString AssetName;
152 Если (!GetGeometryCacheAssetPathFromUser(PackageName, AssetName))
154   Завершает вызов без значения
157 Объявляет — TSharedRef<SWindow> Window = SNew(SWindow) .Title(LOCTEXT("LevelSequenceGeometryCacheBakerOptionTitle", "Bake Geometry Cache Options")) .SizingRule(ESizingRule::Autosized);
161 Объявляет — ULevelSequenceGeometryCacheBakerOption* Option = NewObject<ULevelSequenceGeometryCacheBakerOption>();
163 Объявляет — TSharedPtr<SLevelSequenceGeometryCacheBakerOptionWindow> OptionWindow;
164 Вызывает Window->SetContent ( SAssignNew(OptionWindow, SLevelSequenceGeometryCacheBakerOptionWindow) .WidgetWindow(Window) .Option(Option) )
171 Вызывает GEditor->EditorAddModalWindow(Window)
173 Если (Option->bShouldBake == false)
175   Завершает вызов без значения
178 Объявляет — const TRange<FFrameNumber> PlaybackRange = MovieScene->GetPlaybackRange();
179 Объявляет — const FFrameRate Resolution = MovieScene->GetTickResolution();
180 Объявляет — const FFrameRate DisplayRate = MovieScene->GetDisplayRate();
182 Объявляет — const FFrameTime Interval = FFrameRate::TransformTime(1, DisplayRate, Resolution);
183 Объявляет — FFrameTime StartFrame = UE::MovieScene::DiscreteInclusiveLower(PlaybackRange);
184 Объявляет — FFrameTime EndFrame = UE::MovieScene::DiscreteExclusiveUpper(PlaybackRange);
186 Объявляет — int32 NumFrames = FMath::FloorToInt32((EndFrame.AsDecimal() - StartFrame.AsDecimal()) / Interval.AsDecimal());
187 Объявляет — int32 NumSamplesPerFrame = Option->NumSamplesPerFrame;
188 Объявляет — int32 TotalSamples = NumFrames * NumSamplesPerFrame;
190 Обновляет TotalSamples операцией += с 1
195 Объявляет — FGeometryCacheLevelSequenceBaker& Baker = Get();
196 Вызывает check(Baker.CurrentBakeTask == nullptr)
197 Записывает в Baker.CurrentBakeTask значение MakeUnique<FBakeTask>()
199 Объявляет — TUniquePtr<FBakeTask>& BakeTask = Baker.CurrentBakeTask;
200 Записывает в BakeTask->PackageName значение PackageName
201 Записывает в BakeTask->AssetName значение AssetName
203 Записывает в BakeTask->Sequencer значение Sequencer
204 Записывает в BakeTask->Bindings значение Bindings
205 Записывает в BakeTask->StartFrame значение StartFrame
206 Записывает в BakeTask->EndFrame значение EndFrame
208 Записывает в BakeTask->NumSamples значение TotalSamples
209 Записывает в BakeTask->CurrentSampleIndex значение 0
210 Записывает в BakeTask->SamplesPerSecond значение static_cast<float>(NumSamplesPerFrame * DisplayRate.AsDecimal())
212 Записывает в BakeTask->SlowTask значение MakeUnique<FScopedSlowTask>(1.0f, LOCTEXT("BakeGeometryCacheSlowTask", "Baking Geometry Cache..."))
213 Вызывает BakeTask->SlowTask->MakeDialog(true)
215 Объявляет — double DeltaTime = DisplayRate.AsInterval() / NumSamplesPerFrame;
216 Записывает в BakeTask->FixedDeltaTimeScope значение MakeUnique<FEngineFixedDeltaTimeScope>(DeltaTime)
217 Записывает в BakeTask->SequencerStateScope значение MakeUnique<FSequencerSettingScope>(Sequencer)
218 Записывает в BakeTask->ConsoleVariableOverrideScope значение MakeUnique<FConsoleVariableOverrideScope>()
219 Записывает в BakeTask->WorldTickEndDelegateScope значение MakeUnique<FWorldTickEndDelegateScope>()
```

<a id="sym-247383"></a>

## FGeometryCacheLevelSequenceBaker::GetBindingsToBake

Plugins/Experimental/GeometryCacheLevelSequenceBaker/Source/GeometryCacheLevelSequenceBaker/Private/GeometryCacheLevelSequenceBaker.cpp, строка 222 · function

```
TArray<FGuid> FGeometryCacheLevelSequenceBaker::GetBindingsToBake(TSharedRef<ISequencer> InSequencer)
```

AST · строки 222–321

```
224 Объявляет — TSharedPtr<ISequencer> Sequencer = InSequencer;
225 Объявляет — UMovieSceneSequence* MovieSceneSequence = Sequencer->GetFocusedMovieSceneSequence();
226 Объявляет — UMovieScene* MovieScene = MovieSceneSequence->GetMovieScene();
228 Объявляет — using namespace UE::Sequencer;
231 Объявляет — TArray<FGuid> SelectedBindings;
232 Объявляет — TSharedPtr<FSequencerEditorViewModel> EditorViewModel = Sequencer->GetViewModel();
233 Перебор — for (FViewModelPtr Node : EditorViewModel->GetSelection()->Outliner)
235   Если (TViewModelPtr<IObjectBindingExtension> ObjectBindingNode = Node.ImplicitCast())
237     Вызывает SelectedBindings.Add(ObjectBindingNode->GetObjectGuid())
241 Объявляет — TArray<FGuid> CandidateBindings;
242 Перебор — for (const FMovieSceneBinding& MovieSceneBinding : ((const UMovieScene*)MovieScene)->GetBindings())
245   Если (SelectedBindings.Num() != 0 && !SelectedBindings.Contains(MovieSceneBinding.GetObjectGuid()))
247     Переходит к следующей итерации — continue;
250   Вызывает CandidateBindings.Add(MovieSceneBinding.GetObjectGuid())
254 Объявляет — TArray<FMovieScenePossessable*> Possessables;
255 Объявляет — TArray<FMovieSceneSpawnable*> Spawnables;
256 Перебор — for (FGuid Binding : CandidateBindings)
258   Если (FMovieScenePossessable* Possessable = MovieScene->FindPossessable(Binding))
260     Вызывает Possessables.Add(Possessable)
262   Иначе
262     Если (FMovieSceneSpawnable* Spawnable = MovieScene->FindSpawnable(Binding))
264       Вызывает Spawnables.Add(Spawnable)
268 Объявляет — TArray<FGuid> FinalizedBindings;
269 Перебор — for (FMovieSceneSpawnable* Spawnable : Spawnables)
271   Вызывает FinalizedBindings.Add(Spawnable->GetGuid())
274 Перебор — for (FMovieScenePossessable* Possessable : Possessables)
276   Вызывает check(Possessable)
278   Перебор — for (FMovieSceneSpawnable* Spawnable : Spawnables)
280     Вызывает check(Spawnable)
282     Если (Spawnable->GetChildPossessables().Contains(Possessable->GetGuid()))
284       Переходит к следующей итерации — continue;
289   Объявляет — TArray<FMovieScenePossessable*> PossessableParents;
290   Объявляет — FMovieScenePossessable* WorkItem = Possessable;
291   Цикл с условием — while (WorkItem)
293     Записывает в WorkItem значение MovieScene->FindPossessable(WorkItem->GetParent())
294     Если (WorkItem)
296       Вызывает PossessableParents.Add(WorkItem)
300   Объявляет — bool bSkip = false;
301   Перебор — for (FMovieScenePossessable* Parent : PossessableParents)
303     Если (Possessables.Contains(Parent))
305       Записывает в bSkip значение true
306       Выходит из ближайшего цикла или switch — break;
310   Если (bSkip)
312     Переходит к следующей итерации — continue;
316   Вызывает FinalizedBindings.Add(Possessable->GetGuid())
320 Возвращает FinalizedBindings
```

<a id="sym-247384"></a>

## FGeometryCacheLevelSequenceBaker::GetGeometryCacheAssetPathFromUser

Plugins/Experimental/GeometryCacheLevelSequenceBaker/Source/GeometryCacheLevelSequenceBaker/Private/GeometryCacheLevelSequenceBaker.cpp, строка 324 · function

```
bool FGeometryCacheLevelSequenceBaker::GetGeometryCacheAssetPathFromUser(FString & OutPackageName,FString & OutAssetName)
```

AST · строки 324–365

```
326 Объявляет — FString NewNameSuggestion = FString(TEXT("NewGeometryCache"));
327 Объявляет — FString DefaultPath;
328 Объявляет — const FString DefaultDirectory = FEditorDirectories::Get().GetLastDirectory(ELastDirectory::NEW_ASSET);
329 Вызывает FPackageName::TryConvertFilenameToLongPackageName(DefaultDirectory, DefaultPath)
331 Если (DefaultPath.IsEmpty())
333   Записывает в DefaultPath значение TEXT("/Game/GeometryCaches")
336 Объявляет — FString PackageNameSuggestion = DefaultPath / NewNameSuggestion;
337 Объявляет — FString Name;
338 Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools");
339 Вызывает AssetToolsModule.Get().CreateUniqueAssetName(PackageNameSuggestion, TEXT(""), PackageNameSuggestion, Name)
342 Объявляет — TSharedPtr<SDlgPickAssetPath> PickAssetPathWidget = SNew(SDlgPickAssetPath) .Title(LOCTEXT("BakeGeometryCachePickName", "Choose New Geometry Cache Location")) .DefaultAssetPath(FText::FromString(PackageNameSuggestion));
347 Если (PickAssetPathWidget->ShowModal() == EAppReturnType::Ok)
350   Записывает в OutPackageName значение PickAssetPathWidget->GetFullAssetPath().ToString()
351   Записывает в OutAssetName значение FPackageName::GetLongPackageAssetName(OutPackageName)
354   Если (OutAssetName.IsEmpty())
357     Записывает в OutPackageName значение PackageNameSuggestion
358     Записывает в OutAssetName значение *Name
361   Возвращает true
364 Возвращает false
```

<a id="sym-247385"></a>

## FGeometryCacheLevelSequenceBaker::Tick

Plugins/Experimental/GeometryCacheLevelSequenceBaker/Source/GeometryCacheLevelSequenceBaker/Private/GeometryCacheLevelSequenceBaker.cpp, строка 368 · function

```
void FGeometryCacheLevelSequenceBaker::Tick(float DeltaTime)
```

AST · строки 368–428

```
370 Если (CurrentBakeTask->Stage == EStage::Gather)
372   Если (CurrentBakeTask->CurrentSampleIndex == 0)
374     Вызывает CurrentBakeTask->PlaySequencer()
375     Завершает вызов без значения
378   Если (!CurrentBakeTask->IsSequencerPlaying())
380     Если (CurrentBakeTask->CurrentSampleIndex < CurrentBakeTask->NumSamples)
382       Завершает вызов без значения
385     Записывает в CurrentBakeTask->CurrentSampleIndex значение 0
386     Вызывает CurrentBakeTask->GatherStageComponentSettingScopes.Reset()
387     Вызывает SetupComponentBakeTasks()
389     Записывает в CurrentBakeTask->Stage значение EStage::RequestReadback
395 Если (CurrentBakeTask->Stage == EStage::RequestReadback)
397   Если (CurrentBakeTask->CurrentSampleIndex == 0)
399     Вызывает CurrentBakeTask->PlaySequencer()
400     Завершает вызов без значения
403   Если (!CurrentBakeTask->IsSequencerPlaying())
405     Если (CurrentBakeTask->CurrentSampleIndex < CurrentBakeTask->NumSamples)
407       Завершает вызов без значения
410     Записывает в CurrentBakeTask->Stage значение EStage::WriteToAsset
414 Если (CurrentBakeTask->Stage == EStage::WriteToAsset)
416   Если (!CurrentBakeTask->SlowTask->ShouldCancel())
418     Если (CurrentBakeTask->NumComponentTasksPending > 0)
420       Завершает вызов без значения
423     Вызывает WriteToAsset()
426   Вызывает EndTask()
```

<a id="sym-247386"></a>

## FGeometryCacheLevelSequenceBaker::OnWorldTickEnd

Plugins/Experimental/GeometryCacheLevelSequenceBaker/Source/GeometryCacheLevelSequenceBaker/Private/GeometryCacheLevelSequenceBaker.cpp, строка 431 · function

```
void FGeometryCacheLevelSequenceBaker::OnWorldTickEnd(UWorld *,ELevelTick,float)
```

AST · строки 431–453

```
433 Если (CurrentBakeTask->Stage == EStage::Gather)
435   Если (CurrentBakeTask->CurrentSampleIndex < CurrentBakeTask->NumSamples)
437     Вызывает Gather()
438     Операция — CurrentBakeTask->CurrentSampleIndex++
440   Завершает вызов без значения
443 Если (CurrentBakeTask->Stage == EStage::RequestReadback)
445   Если (CurrentBakeTask->CurrentSampleIndex < CurrentBakeTask->NumSamples)
447     Вызывает RequestReadback()
448     Операция — CurrentBakeTask->CurrentSampleIndex++
451   Завершает вызов без значения
```

<a id="sym-247387"></a>

## FGeometryCacheLevelSequenceBaker::IsTickable

Plugins/Experimental/GeometryCacheLevelSequenceBaker/Source/GeometryCacheLevelSequenceBaker/Private/GeometryCacheLevelSequenceBaker.cpp, строка 455 · function

```
bool FGeometryCacheLevelSequenceBaker::IsTickable() const
```

Возвращает результат CurrentBakeTask.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 455–458

```
457 Возвращает CurrentBakeTask.IsValid()
```

<a id="sym-247388"></a>

## FGeometryCacheLevelSequenceBaker::Get

Plugins/Experimental/GeometryCacheLevelSequenceBaker/Source/GeometryCacheLevelSequenceBaker/Private/GeometryCacheLevelSequenceBaker.cpp, строка 460 · function

```
FGeometryCacheLevelSequenceBaker & FGeometryCacheLevelSequenceBaker::Get()
```

Границы Ctags · строки 460–464

```
462 Объявляет — static FGeometryCacheLevelSequenceBaker Instance;
463 Возвращает Instance
```

<a id="sym-247389"></a>

## FGeometryCacheLevelSequenceBaker::SetupComponentBakeTasks

Plugins/Experimental/GeometryCacheLevelSequenceBaker/Source/GeometryCacheLevelSequenceBaker/Private/GeometryCacheLevelSequenceBaker.cpp, строка 466 · function

```
void FGeometryCacheLevelSequenceBaker::SetupComponentBakeTasks()
```

AST · строки 466–485

```
469 Объявляет — TArray<FComponentTask>& ComponentTasks = CurrentBakeTask->ComponentTasks;
471 Перебор — for (const TPair<FGuid, TMap<FName, FComponentInfo>>& BindingToComponentInfo : CurrentBakeTask->BindingToComponentInfoMap)
473   Перебор — for (const TPair<FName, FComponentInfo>& ComponentInfo : BindingToComponentInfo.Value)
475     Объявляет — FComponentTask& ComponentTask = ComponentTasks.AddDefaulted_GetRef();
476     Записывает в ComponentTask.Binding значение BindingToComponentInfo.Key
477     Записывает в ComponentTask.ComponentInfo значение ComponentInfo.Value
478     Записывает в ComponentTask.NumSamplesPending значение CurrentBakeTask->NumSamples
479     Вызывает ComponentTask.GeometrySamples.Init({}, ComponentTask.NumSamplesPending)
480     Вызывает ComponentTask.VisibilitySamples.Init({}, ComponentTask.NumSamplesPending)
484 Записывает в CurrentBakeTask->NumComponentTasksPending значение CurrentBakeTask->ComponentTasks.Num()
```

<a id="sym-247390"></a>

## FGeometryCacheLevelSequenceBaker::Gather

Plugins/Experimental/GeometryCacheLevelSequenceBaker/Source/GeometryCacheLevelSequenceBaker/Private/GeometryCacheLevelSequenceBaker.cpp, строка 487 · function

```
void FGeometryCacheLevelSequenceBaker::Gather()
```

AST · строки 487–580

```
489 Объявляет — TSharedPtr<ISequencer> Sequencer = CurrentBakeTask->Sequencer.Pin();
490 Объявляет — IMovieScenePlayer* MovieScenePlayer = Sequencer.Get();
491 Объявляет — FMovieSceneSequenceIDRef SequenceID = Sequencer->GetFocusedTemplateID();
493 Перебор — for (FGuid Binding : CurrentBakeTask->Bindings)
495   Объявляет — TMap<FName, FComponentInfo>& ComponentInfosRef = CurrentBakeTask->BindingToComponentInfoMap.FindOrAdd(Binding);
496   Объявляет — TArrayView<TWeakObjectPtr<>> RuntimeObjects = MovieScenePlayer->FindBoundObjects(Binding, SequenceID);
497   Если (RuntimeObjects.Num() > 0)
500     Объявляет — TWeakObjectPtr<UObject> RuntimeObject = RuntimeObjects[0];
502     Объявляет — TArray<USkeletalMeshComponent*> SkeletalMeshComponents;
503     Если (RuntimeObject.IsValid())
505       Если (AActor* Actor = Cast<AActor>(RuntimeObject.Get()))
508         Объявляет — TArray<USkeletalMeshComponent*> ActorSkeletalMeshComponents;
509         Вызывает Actor->GetComponents(ActorSkeletalMeshComponents)
510         Перебор — for (USkeletalMeshComponent* SkeletalMeshComponent : ActorSkeletalMeshComponents)
512           Вызывает SkeletalMeshComponents.Add(SkeletalMeshComponent)
515       Иначе
515         Если (USkeletalMeshComponent* SkeletalMeshComponent = Cast<USkeletalMeshComponent>(RuntimeObject.Get()))
517           Вызывает SkeletalMeshComponents.Add(SkeletalMeshComponent)
521     Перебор — for (USkeletalMeshComponent* SkeletalMeshComponent : SkeletalMeshComponents)
523       Если (USkeletalMesh* SkeletalMesh = SkeletalMeshComponent->GetSkeletalMeshAsset())
525         Объявляет — FName Name = SkeletalMeshComponent->GetFName();
526         Если (FComponentInfo* ComponentInfo = ComponentInfosRef.Find(Name))
529           Если (!ensure(ComponentInfo->SkeletalMeshAsset == SkeletalMesh))
531             Объявляет — FNotificationInfo ErrorToast( LOCTEXT("FailToBakeGeometryCache_Title", "Bake to Geometry Cache failed"));
534             Записывает в ErrorToast.ExpireDuration значение 10.0f
535             Записывает в ErrorToast.bFireAndForget значение true
536             Записывает в ErrorToast.Image значение FCoreStyle::Get().GetBrush(TEXT("MessageLog.Error"))
537             Записывает в ErrorToast.SubText значение LOCTEXT("FailToBakeGeometryCache_MismatchedMeshAsset", "Changing Skeletal Mesh Asset during Playback is not Supported")
539             Вызывает FSlateNotificationManager::Get().AddNotification(ErrorToast)
542             Вызывает EndTask()
543             Завершает вызов без значения
548         Объявляет — FComponentInfo Info;
549         Записывает в Info.Name значение Name
550         Записывает в Info.SkeletalMeshAsset значение SkeletalMesh
552         Перебор — for (UMaterialInterface* MaterialInterface : SkeletalMeshComponent->GetMaterials())
554           Объявляет — UMaterialInterface* MaterialAsset = MaterialInterface;
555           Если (UMaterialInstanceDynamic* AsDynamic = Cast<UMaterialInstanceDynamic>(MaterialInterface))
557             Записывает в MaterialAsset значение AsDynamic->Parent
560           Вызывает check(MaterialAsset == nullptr || MaterialAsset->IsAsset())
562           Вызывает Info.Materials.Add(MaterialAsset)
564         Вызывает ComponentInfosRef.Add(Name, MoveTemp(Info))
568         Объявляет — TUniquePtr<FSkeletalMeshComponentSettingScope>& ComponentSettingScope = CurrentBakeTask->GatherStageComponentSettingScopes. FindOrAdd(SkeletalMeshComponent);
570         Если (!ComponentSettingScope.IsValid())
572           Записывает в ComponentSettingScope значение MakeUnique<FSkeletalMeshComponentSettingScope>(SkeletalMeshComponent)
579 Вызывает CurrentBakeTask->UpdateGatherProgress()
```

<a id="sym-247391"></a>

## FGeometryCacheLevelSequenceBaker::RequestReadback

Plugins/Experimental/GeometryCacheLevelSequenceBaker/Source/GeometryCacheLevelSequenceBaker/Private/GeometryCacheLevelSequenceBaker.cpp, строка 582 · function

```
void FGeometryCacheLevelSequenceBaker::RequestReadback()
```

AST · строки 582–704

```
584 Объявляет — TSharedPtr<ISequencer> Sequencer = CurrentBakeTask->Sequencer.Pin();
585 Объявляет — IMovieScenePlayer* MovieScenePlayer = Sequencer.Get();
586 Объявляет — FMovieSceneSequenceIDRef SequenceID = Sequencer->GetFocusedTemplateID();
588 Цикл — for (int32 TaskIndex = 0; TaskIndex < CurrentBakeTask->ComponentTasks.Num(); ++TaskIndex)
590   Объявляет — FComponentTask& ComponentTask = CurrentBakeTask->ComponentTasks[TaskIndex];
592   Объявляет — bool bReadbackRequested = false;
594   Объявляет — USkeletalMeshComponent* Component = nullptr;
596   Объявляет — TArrayView<TWeakObjectPtr<>> RuntimeObjects = MovieScenePlayer->FindBoundObjects(ComponentTask.Binding, SequenceID);
597   Если (RuntimeObjects.Num() > 0 && RuntimeObjects[0].IsValid())
600     Объявляет — TWeakObjectPtr<UObject> RuntimeObject = RuntimeObjects[0];
602     Если (AActor* Actor = Cast<AActor>(RuntimeObject.Get()))
605       Объявляет — TArray<USkeletalMeshComponent*> ActorSkeletalMeshComponents;
606       Вызывает Actor->GetComponents(ActorSkeletalMeshComponents)
608       Перебор — for (USkeletalMeshComponent* SkeletalMeshComponent : ActorSkeletalMeshComponents)
610         Если (SkeletalMeshComponent->GetFName() == ComponentTask.ComponentInfo.Name)
612           Записывает в Component значение SkeletalMeshComponent
616     Иначе
616       Если (USkeletalMeshComponent* SkeletalMeshComponent = Cast<USkeletalMeshComponent>(RuntimeObject.Get()))
618         Если (SkeletalMeshComponent->GetFName() == ComponentTask.ComponentInfo.Name)
620           Записывает в Component значение SkeletalMeshComponent
625   Если (Component)
627     Если (ComponentTask.ComponentSettingScope == nullptr || ComponentTask.ComponentSettingScope->Component != Component)
629       Записывает в ComponentTask.ComponentSettingScope значение MakeUnique<FSkeletalMeshComponentSettingScope>(Component)
632     Объявляет — FTransform Transform = Component->GetComponentTransform();
633     Объявляет — TUniquePtr<FMeshDeformerGeometryReadbackRequest> Request = MakeUnique<FMeshDeformerGeometryReadbackRequest>();
635     Записывает в Request->VertexDataArraysCallback_AnyThread значение [ Transform, SampleIndex = CurrentBakeTask->CurrentSampleIndex, TaskIndex ](const FMeshDeformerGeometryReadbackVertexDataArrays& VertexDataArrays) { // Making sure current bake task is alive when this callback is invoked on a worker thread FScopeLock BakeTaskLifeTimeLock(&Get().CurrentBakeTaskLifeTimeCriticalSection); TUniquePtr<FBakeTask>& BakeTask = Get().CurrentBakeTask; if (BakeTask == nullptr) { return; } int32 NumVertices = VertexDataArrays.Positions.Num(); FComponentTask& ComponentTask = BakeTask->ComponentTasks[TaskIndex]; FFrameData& FrameData = ComponentTask.GeometrySamples[SampleIndex]; bool bMeshAvailable = true; if (VertexDataArrays.LODIndex == INDEX_NONE || NumVertices == 0) { bMeshAvailable = false; } else if (ComponentTask.ActualLODIndexBaked != INDEX_NONE && ComponentTask.ActualLODIndexBaked != VertexDataArrays.LODIndex) // LOD changed during bake, not supported { bMeshAvailable = false; } if (bMeshAvailable) { if (ComponentTask.ActualLODIndexBaked == INDEX_NONE) { ComponentTask.ActualLODIndexBaked = VertexDataArrays.LODIndex; } FrameData.Positions.Init({}, NumVertices); FrameData.Normals.Init({}, NumVertices); FrameData.TangentsX.Init({}, NumVertices); for (int32 Index = 0; Index < NumVertices; Index++) { FrameData.Positions[Index] = FVector3f(Transform.TransformPosition(FVector(VertexDataArrays.Positions[Index]))); if (VertexDataArrays.Normals.IsValidIndex(Index)) { FrameData.Normals[Index] = FVector3f(Transform.TransformVector(FVector(VertexDataArrays.Normals[Index]))); } if (VertexDataArrays.Tangents.IsValidIndex(Index)) { FrameData.TangentsX[Index] = FVector3f(Transform.TransformVector(FVector(VertexDataArrays.Tangents[Index]))); } } } OnReadbackResultConfirmed(ComponentTask, SampleIndex, bMeshAvailable); }
693     Вызывает Component->RequestReadbackRenderGeometry(MoveTemp(Request))
695     Записывает в bReadbackRequested значение true
698   Если (!bReadbackRequested)
700     Объявляет — constexpr bool bMeshAvailable = false;
701     Вызывает OnReadbackResultConfirmed(ComponentTask, CurrentBakeTask->CurrentSampleIndex, bMeshAvailable)
```

<a id="sym-247392"></a>

## FGeometryCacheLevelSequenceBaker::RequestReadback::__anonb248996e0102

Plugins/Experimental/GeometryCacheLevelSequenceBaker/Source/GeometryCacheLevelSequenceBaker/Private/GeometryCacheLevelSequenceBaker.cpp, строка 641 · function

```
FGeometryCacheLevelSequenceBaker::RequestReadback::__anonb248996e0102(const FMeshDeformerGeometryReadbackVertexDataArrays& VertexDataArrays)
```

Лямбда AST · строки 641–691

```
636 Захват лямбды — [ Transform, SampleIndex = CurrentBakeTask->CurrentSampleIndex, TaskIndex ]
643 Объявляет — FScopeLock BakeTaskLifeTimeLock(&Get().CurrentBakeTaskLifeTimeCriticalSection);
644 Объявляет — TUniquePtr<FBakeTask>& BakeTask = Get().CurrentBakeTask;
645 Если (BakeTask == nullptr)
647   Завершает вызов без значения
650 Объявляет — int32 NumVertices = VertexDataArrays.Positions.Num();
652 Объявляет — FComponentTask& ComponentTask = BakeTask->ComponentTasks[TaskIndex];
653 Объявляет — FFrameData& FrameData = ComponentTask.GeometrySamples[SampleIndex];
655 Объявляет — bool bMeshAvailable = true;
656 Если (VertexDataArrays.LODIndex == INDEX_NONE || NumVertices == 0)
658   Записывает в bMeshAvailable значение false
660 Иначе
660   Если (ComponentTask.ActualLODIndexBaked != INDEX_NONE && ComponentTask.ActualLODIndexBaked != VertexDataArrays.LODIndex)
662     Записывает в bMeshAvailable значение false
665 Если (bMeshAvailable)
667   Если (ComponentTask.ActualLODIndexBaked == INDEX_NONE)
669     Записывает в ComponentTask.ActualLODIndexBaked значение VertexDataArrays.LODIndex
672   Вызывает FrameData.Positions.Init({}, NumVertices)
673   Вызывает FrameData.Normals.Init({}, NumVertices)
674   Вызывает FrameData.TangentsX.Init({}, NumVertices)
676   Цикл — for (int32 Index = 0; Index < NumVertices; Index++)
678     Записывает в FrameData.Positions[Index] значение FVector3f(Transform.TransformPosition(FVector(VertexDataArrays.Positions[Index])))
679     Если (VertexDataArrays.Normals.IsValidIndex(Index))
681       Записывает в FrameData.Normals[Index] значение FVector3f(Transform.TransformVector(FVector(VertexDataArrays.Normals[Index])))
683     Если (VertexDataArrays.Tangents.IsValidIndex(Index))
685       Записывает в FrameData.TangentsX[Index] значение FVector3f(Transform.TransformVector(FVector(VertexDataArrays.Tangents[Index])))
690 Вызывает OnReadbackResultConfirmed(ComponentTask, SampleIndex, bMeshAvailable)
```

<a id="sym-247393"></a>

## FGeometryCacheLevelSequenceBaker::WriteToAsset

Plugins/Experimental/GeometryCacheLevelSequenceBaker/Source/GeometryCacheLevelSequenceBaker/Private/GeometryCacheLevelSequenceBaker.cpp, строка 706 · function

```
void FGeometryCacheLevelSequenceBaker::WriteToAsset()
```

AST · строки 706–812

```
708 Объявляет — UPackage* Package = CreatePackage(*CurrentBakeTask->PackageName);
709 Вызывает check(Package)
710 Объявляет — UGeometryCache* GeometryCache = NewObject<UGeometryCache>(Package, *CurrentBakeTask->AssetName, RF_Public | RF_Standalone);
712 Объявляет — using UE::GeometryCacheHelpers::FGeometryCacheConstantTopologyWriter;
713 Объявляет — using UE::GeometryCacheHelpers::AddTrackWriterFromSkinnedAsset;
714 Операция — using FTrackWriter = FGeometryCacheConstantTopologyWriter::FTrackWriter;
715 Объявляет — FGeometryCacheConstantTopologyWriter::FConfig Config;
716 Записывает в Config.FPS значение CurrentBakeTask->SamplesPerSecond
717 Объявляет — FGeometryCacheConstantTopologyWriter Writer(*GeometryCache, Config);
719 Перебор — for (FComponentTask& Task : CurrentBakeTask->ComponentTasks)
722   Объявляет — int32 FirstVisibleFrameIndex = INDEX_NONE;
723   Перебор — for (const FVisibilitySample& VisibilitySample : Task.VisibilitySamples)
725     Если (VisibilitySample.bVisible && FirstVisibleFrameIndex == INDEX_NONE)
727       Записывает в FirstVisibleFrameIndex значение VisibilitySample.FrameIndex
731   Если (FirstVisibleFrameIndex == INDEX_NONE)
733     Переходит к следующей итерации — continue;
736   Объявляет — int32 NumVertices = Task.GeometrySamples[FirstVisibleFrameIndex].Positions.Num();
739   Перебор — for (const FVisibilitySample& VisibilitySample : Task.VisibilitySamples)
741     Если (!VisibilitySample.bVisible)
743       Объявляет — const int32 Previous = VisibilitySample.FrameIndex-1 ;
744       Объявляет — const int32 Next = VisibilitySample.FrameIndex+1 ;
746       Если (Task.VisibilitySamples.IsValidIndex(Next) && Task.VisibilitySamples[Next].bVisible)
749         Записывает в Task.GeometrySamples[VisibilitySample.FrameIndex] значение Task.GeometrySamples[Next]
752       Иначе
752         Если (Task.VisibilitySamples.IsValidIndex(Previous) && Task.VisibilitySamples[Previous].bVisible)
755           Записывает в Task.GeometrySamples[VisibilitySample.FrameIndex] значение Task.GeometrySamples[Previous]
761   Если (!Task.VisibilitySamples[0].bVisible)
763     Записывает в Task.GeometrySamples[0] значение Task.GeometrySamples[Task.VisibilitySamples[FirstVisibleFrameIndex].FrameIndex]
766   Цикл — for (int32 Frame = 0; Frame < Task.GeometrySamples.Num(); ++Frame)
768     Объявляет — FFrameData& FrameData = Task.GeometrySamples[Frame];
770     Если (FrameData.Positions.Num() != Task.GeometrySamples[0].Positions.Num())
772       Если (ensure(FrameData.Positions.Num() == 0))
774         Вызывает FrameData.Positions.Init({}, NumVertices)
775         Вызывает FrameData.Normals.Init({}, NumVertices)
776         Вызывает FrameData.TangentsX.Init({}, NumVertices)
781   Объявляет — int32 TrackIndex = AddTrackWriterFromSkinnedAssetAndMaterials(Writer, *(Task.ComponentInfo.SkeletalMeshAsset), Task.ActualLODIndexBaked, Task.ComponentInfo.Materials);
783   Объявляет — FTrackWriter& TrackWriter = Writer.GetTrackWriter(TrackIndex);
785   Вызывает TrackWriter.WriteAndClose(Task.GeometrySamples, Task.VisibilitySamples)
786   Вызывает Task.GeometrySamples.Reset()
789 Вызывает GeometryCache->MarkPackageDirty()
792 Вызывает FAssetRegistryModule::AssetCreated(GeometryCache)
795 Если (GIsEditor)
797   Объявляет — FNotificationInfo Info(FText::Format( LOCTEXT("GeometryCacheBaked", "Successfully Baked to Geometry Cache"), FText::FromString(GeometryCache->GetName())));
799   Записывает в Info.ExpireDuration значение 15.0f
800   Записывает в Info.bUseLargeFont значение false
801   Записывает в Info.Hyperlink значение FSimpleDelegate::CreateLambda([=]() { GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAssets(TArray<UObject*>({GeometryCache})); })
805   Записывает в Info.HyperlinkText значение FText::Format(LOCTEXT("OpenNewGeometryCacheHyperlink", "Open {0}"), FText::FromString(GeometryCache->GetName()))
806   Объявляет — TSharedPtr<SNotificationItem> Notification = FSlateNotificationManager::Get().AddNotification(Info);
807   Если (Notification.IsValid())
809     Вызывает Notification->SetCompletionState(SNotificationItem::CS_Success)
```

<a id="sym-247394"></a>

## FGeometryCacheLevelSequenceBaker::WriteToAsset::__anonb248996e0202

Plugins/Experimental/GeometryCacheLevelSequenceBaker/Source/GeometryCacheLevelSequenceBaker/Private/GeometryCacheLevelSequenceBaker.cpp, строка 802 · function

```
FGeometryCacheLevelSequenceBaker::WriteToAsset::__anonb248996e0202()
```

Лямбда AST · строки 802–804

```
801 Захват лямбды — [=]
803 Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAssets(TArray<UObject*>({GeometryCache}))
```

<a id="sym-247395"></a>

## FGeometryCacheLevelSequenceBaker::FSkeletalMeshComponentSettingScope::FSkeletalMeshComponentSettingScope

Plugins/Experimental/GeometryCacheLevelSequenceBaker/Source/GeometryCacheLevelSequenceBaker/Private/GeometryCacheLevelSequenceBaker.cpp, строка 814 · function

```
FGeometryCacheLevelSequenceBaker::FSkeletalMeshComponentSettingScope::FSkeletalMeshComponentSettingScope(USkeletalMeshComponent * InComponent)
```

Границы Ctags · строки 814–826

```
818 Записывает в bPreviousAlwaysUseMeshDeformer значение Component->GetAlwaysUseMeshDeformer()
819 Вызывает Component->SetAlwaysUseMeshDeformer(true)
821 Записывает в bPreviousUpdateAnimationInEditor значение Component->GetUpdateAnimationInEditor()
822 Вызывает Component->SetUpdateAnimationInEditor(true)
824 Записывает в PreviousForcedLOD значение Component->GetForcedLOD()
825 Вызывает Component->SetForcedLOD(LODIndexToBake+1)
```

<a id="sym-247396"></a>

## FGeometryCacheLevelSequenceBaker::FSkeletalMeshComponentSettingScope::~FSkeletalMeshComponentSettingScope

Plugins/Experimental/GeometryCacheLevelSequenceBaker/Source/GeometryCacheLevelSequenceBaker/Private/GeometryCacheLevelSequenceBaker.cpp, строка 828 · function

```
FGeometryCacheLevelSequenceBaker::FSkeletalMeshComponentSettingScope::~FSkeletalMeshComponentSettingScope()
```

Границы Ctags · строки 828–836

```
830 Если (Component.IsValid())
832   Вызывает Component->SetAlwaysUseMeshDeformer(bPreviousAlwaysUseMeshDeformer)
833   Вызывает Component->SetUpdateAnimationInEditor(bPreviousUpdateAnimationInEditor)
834   Вызывает Component->SetForcedLOD(PreviousForcedLOD)
```

<a id="sym-247397"></a>

## FGeometryCacheLevelSequenceBaker::OnReadbackResultConfirmed

Plugins/Experimental/GeometryCacheLevelSequenceBaker/Source/GeometryCacheLevelSequenceBaker/Private/GeometryCacheLevelSequenceBaker.cpp, строка 838 · function

```
void FGeometryCacheLevelSequenceBaker::OnReadbackResultConfirmed(FComponentTask & ComponentTask,int32 SampleIndex,bool bMeshAvailable)
```

AST · строки 838–862

```
840 Записывает в ComponentTask.VisibilitySamples[SampleIndex].FrameIndex значение SampleIndex
841 Записывает в ComponentTask.VisibilitySamples[SampleIndex].bVisible значение bMeshAvailable
843 Если (IsInGameThread())
845   Вызывает Get().CurrentBakeTask->UpdateBakeProgress()
847 Иначе
849   Вызывает FFunctionGraphTask::CreateAndDispatchWhenReady([]() { if (Get().CurrentBakeTask) { Get().CurrentBakeTask->UpdateBakeProgress(); } }, TStatId(), NULL, ENamedThreads::GameThread)
858 Если (--ComponentTask.NumSamplesPending == 0)
860   Операция — --Get().CurrentBakeTask->NumComponentTasksPending
```

<a id="sym-247398"></a>

## FGeometryCacheLevelSequenceBaker::OnReadbackResultConfirmed::__anonb248996e0302

Plugins/Experimental/GeometryCacheLevelSequenceBaker/Source/GeometryCacheLevelSequenceBaker/Private/GeometryCacheLevelSequenceBaker.cpp, строка 850 · function

```
FGeometryCacheLevelSequenceBaker::OnReadbackResultConfirmed::__anonb248996e0302()
```

Лямбда AST · строки 850–855

```
849 Захват лямбды — []
851 Если (Get().CurrentBakeTask)
853   Вызывает Get().CurrentBakeTask->UpdateBakeProgress()
```

<a id="sym-247399"></a>

## FGeometryCacheLevelSequenceBaker::FEngineFixedDeltaTimeScope::FEngineFixedDeltaTimeScope

Plugins/Experimental/GeometryCacheLevelSequenceBaker/Source/GeometryCacheLevelSequenceBaker/Private/GeometryCacheLevelSequenceBaker.cpp, строка 864 · function

```
FGeometryCacheLevelSequenceBaker::FEngineFixedDeltaTimeScope::FEngineFixedDeltaTimeScope(double NewFixedDeltaTime)
```

Границы Ctags · строки 864–871

```
866 Записывает в bPreviousUseFixedDeltaTime значение FApp::UseFixedTimeStep()
867 Вызывает FApp::SetUseFixedTimeStep(true)
869 Записывает в PreviousFixedDeltaTime значение FApp::GetFixedDeltaTime()
870 Вызывает FApp::SetFixedDeltaTime(NewFixedDeltaTime)
```

<a id="sym-247400"></a>

## FGeometryCacheLevelSequenceBaker::FEngineFixedDeltaTimeScope::~FEngineFixedDeltaTimeScope

Plugins/Experimental/GeometryCacheLevelSequenceBaker/Source/GeometryCacheLevelSequenceBaker/Private/GeometryCacheLevelSequenceBaker.cpp, строка 873 · function

```
FGeometryCacheLevelSequenceBaker::FEngineFixedDeltaTimeScope::~FEngineFixedDeltaTimeScope()
```

Границы Ctags · строки 873–877

```
875 Вызывает FApp::SetUseFixedTimeStep(bPreviousUseFixedDeltaTime)
876 Вызывает FApp::SetFixedDeltaTime(PreviousFixedDeltaTime)
```

<a id="sym-247401"></a>

## FGeometryCacheLevelSequenceBaker::FSequencerSettingScope::FSequencerSettingScope

Plugins/Experimental/GeometryCacheLevelSequenceBaker/Source/GeometryCacheLevelSequenceBaker/Private/GeometryCacheLevelSequenceBaker.cpp, строка 879 · function

```
FGeometryCacheLevelSequenceBaker::FSequencerSettingScope::FSequencerSettingScope(TSharedPtr<ISequencer> InSequencer)
```

Границы Ctags · строки 879–893

```
881 Записывает в Sequencer значение InSequencer
882 Записывает в PreviousLocalTime значение InSequencer->GetLocalTime()
883 Записывает в PreviousLoopMode значение InSequencer->GetSequencerSettings()->GetLoopMode()
884 Вызывает InSequencer->GetSequencerSettings()->SetLoopMode(ESequencerLoopMode::SLM_NoLoop)
886 Объявляет — UMovieSceneSequence* MovieSceneSequence = InSequencer->GetFocusedMovieSceneSequence();
887 Объявляет — UMovieScene* MovieScene = MovieSceneSequence->GetMovieScene();
890 Записывает в PreviousClockSource значение MovieScene->GetClockSource()
891 Вызывает MovieScene->SetClockSource(EUpdateClockSource::Tick)
892 Вызывает InSequencer->ResetTimeController()
```

<a id="sym-247402"></a>

## FGeometryCacheLevelSequenceBaker::FSequencerSettingScope::~FSequencerSettingScope

Plugins/Experimental/GeometryCacheLevelSequenceBaker/Source/GeometryCacheLevelSequenceBaker/Private/GeometryCacheLevelSequenceBaker.cpp, строка 895 · function

```
FGeometryCacheLevelSequenceBaker::FSequencerSettingScope::~FSequencerSettingScope()
```

Границы Ctags · строки 895–907

```
897 Если (ensure(Sequencer.Pin()))
899   Объявляет — UMovieSceneSequence* MovieSceneSequence = Sequencer.Pin()->GetFocusedMovieSceneSequence();
900   Объявляет — UMovieScene* MovieScene = MovieSceneSequence->GetMovieScene();
901   Вызывает MovieScene->SetClockSource(PreviousClockSource)
902   Вызывает Sequencer.Pin()->ResetTimeController()
904   Вызывает Sequencer.Pin()->GetSequencerSettings()->SetLoopMode(PreviousLoopMode)
905   Вызывает Sequencer.Pin()->SetLocalTime(PreviousLocalTime.Time)
```

<a id="sym-247403"></a>

## FGeometryCacheLevelSequenceBaker::FConsoleVariableOverrideScope::FConsoleVariableOverrideScope

Plugins/Experimental/GeometryCacheLevelSequenceBaker/Source/GeometryCacheLevelSequenceBaker/Private/GeometryCacheLevelSequenceBaker.cpp, строка 909 · function

```
FGeometryCacheLevelSequenceBaker::FConsoleVariableOverrideScope::FConsoleVariableOverrideScope()
```

Границы Ctags · строки 909–924

```
912 Если (IConsoleVariable* CVarForceLOD = IConsoleManager::Get().FindConsoleVariable(TEXT("r.ForceLOD")))
914   Записывает в PreviousForceLOD значение CVarForceLOD->GetInt()
915   Вызывает CVarForceLOD->Set(0)
919 Если (IConsoleVariable* CVarSkeletalMeshLODBias = IConsoleManager::Get().FindConsoleVariable(TEXT("r.SkeletalMeshLODBias")))
921   Записывает в PreviousSkeletalMeshLODBias значение CVarSkeletalMeshLODBias->GetInt()
922   Вызывает CVarSkeletalMeshLODBias->Set(-10)
```

<a id="sym-247404"></a>

## FGeometryCacheLevelSequenceBaker::FConsoleVariableOverrideScope::~FConsoleVariableOverrideScope

Plugins/Experimental/GeometryCacheLevelSequenceBaker/Source/GeometryCacheLevelSequenceBaker/Private/GeometryCacheLevelSequenceBaker.cpp, строка 926 · function

```
FGeometryCacheLevelSequenceBaker::FConsoleVariableOverrideScope::~FConsoleVariableOverrideScope()
```

Границы Ctags · строки 926–937

```
928 Если (IConsoleVariable* CVarForceLOD = IConsoleManager::Get().FindConsoleVariable(TEXT("r.ForceLOD")))
930   Вызывает CVarForceLOD->Set(PreviousForceLOD)
933 Если (IConsoleVariable* CVarSkeletalMeshLODBias = IConsoleManager::Get().FindConsoleVariable(TEXT("r.SkeletalMeshLODBias")))
935   Вызывает CVarSkeletalMeshLODBias->Set(PreviousSkeletalMeshLODBias)
```

<a id="sym-247405"></a>

## FGeometryCacheLevelSequenceBaker::FWorldTickEndDelegateScope::FWorldTickEndDelegateScope

Plugins/Experimental/GeometryCacheLevelSequenceBaker/Source/GeometryCacheLevelSequenceBaker/Private/GeometryCacheLevelSequenceBaker.cpp, строка 939 · function

```
FGeometryCacheLevelSequenceBaker::FWorldTickEndDelegateScope::FWorldTickEndDelegateScope()
```

Границы Ctags · строки 939–942

```
941 Записывает в OnWorldTickEndDelegate значение FWorldDelegates::OnWorldTickEnd.AddRaw(&Get(), &FGeometryCacheLevelSequenceBaker::OnWorldTickEnd)
```

<a id="sym-247406"></a>

## FGeometryCacheLevelSequenceBaker::FWorldTickEndDelegateScope::~FWorldTickEndDelegateScope

Plugins/Experimental/GeometryCacheLevelSequenceBaker/Source/GeometryCacheLevelSequenceBaker/Private/GeometryCacheLevelSequenceBaker.cpp, строка 944 · function

```
FGeometryCacheLevelSequenceBaker::FWorldTickEndDelegateScope::~FWorldTickEndDelegateScope()
```

Передаёт управление FWorldDelegates::OnWorldTickEnd.Remove с аргументами OnWorldTickEndDelegate. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 944–947

```
946 Вызывает FWorldDelegates::OnWorldTickEnd.Remove(OnWorldTickEndDelegate)
```

<a id="sym-247407"></a>

## FGeometryCacheLevelSequenceBaker::FBakeTask::IsSequencerPlaying

Plugins/Experimental/GeometryCacheLevelSequenceBaker/Source/GeometryCacheLevelSequenceBaker/Private/GeometryCacheLevelSequenceBaker.cpp, строка 949 · function

```
bool FGeometryCacheLevelSequenceBaker::FBakeTask::IsSequencerPlaying()
```

Границы Ctags · строки 949–952

```
951 Возвращает Sequencer.Pin()->GetPlaybackStatus() == EMovieScenePlayerStatus::Playing
```

<a id="sym-247408"></a>

## FGeometryCacheLevelSequenceBaker::FBakeTask::PlaySequencer

Plugins/Experimental/GeometryCacheLevelSequenceBaker/Source/GeometryCacheLevelSequenceBaker/Private/GeometryCacheLevelSequenceBaker.cpp, строка 954 · function

```
void FGeometryCacheLevelSequenceBaker::FBakeTask::PlaySequencer()
```

Границы Ctags · строки 954–958

```
956 Вызывает Sequencer.Pin()->SetLocalTime(StartFrame)
957 Вызывает Sequencer.Pin()->PlayTo({EndFrame, EUpdatePositionMethod::Play})
```

<a id="sym-247409"></a>

## FGeometryCacheLevelSequenceBaker::FBakeTask::UpdateGatherProgress

Plugins/Experimental/GeometryCacheLevelSequenceBaker/Source/GeometryCacheLevelSequenceBaker/Private/GeometryCacheLevelSequenceBaker.cpp, строка 960 · function

```
void FGeometryCacheLevelSequenceBaker::FBakeTask::UpdateGatherProgress()
```

Передаёт управление SlowTask->EnterProgressFrame с аргументами AmountOfWorkGatherStage/NumSamples. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 960–963

```
962 Вызывает SlowTask->EnterProgressFrame(AmountOfWorkGatherStage/NumSamples)
```

<a id="sym-247410"></a>

## FGeometryCacheLevelSequenceBaker::FBakeTask::UpdateBakeProgress

Plugins/Experimental/GeometryCacheLevelSequenceBaker/Source/GeometryCacheLevelSequenceBaker/Private/GeometryCacheLevelSequenceBaker.cpp, строка 965 · function

```
void FGeometryCacheLevelSequenceBaker::FBakeTask::UpdateBakeProgress()
```

Границы Ctags · строки 965–968

```
967 Вызывает SlowTask->EnterProgressFrame(AmountOfWorkBakeStage/(NumSamples * ComponentTasks.Num()))
```

<a id="sym-247411"></a>

## FGeometryCacheLevelSequenceBaker::FBakeTask::TickProgress

Plugins/Experimental/GeometryCacheLevelSequenceBaker/Source/GeometryCacheLevelSequenceBaker/Private/GeometryCacheLevelSequenceBaker.cpp, строка 970 · function

```
void FGeometryCacheLevelSequenceBaker::FBakeTask::TickProgress()
```

Передаёт управление SlowTask->TickProgress без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 970–973

```
972 Вызывает SlowTask->TickProgress()
```

<a id="sym-247412"></a>

## FGeometryCacheLevelSequenceBaker::EndTask

Plugins/Experimental/GeometryCacheLevelSequenceBaker/Source/GeometryCacheLevelSequenceBaker/Private/GeometryCacheLevelSequenceBaker.cpp, строка 975 · function

```
void FGeometryCacheLevelSequenceBaker::EndTask()
```

AST · строки 975–980

```
978 Объявляет — FScopeLock BakeTaskLifeTimeLock(&CurrentBakeTaskLifeTimeCriticalSection);
979 Записывает в CurrentBakeTask значение nullptr
```

<a id="sym-247413"></a>

## FGeometryCacheLevelSequenceBaker::Bake

Plugins/Experimental/GeometryCacheLevelSequenceBaker/Source/GeometryCacheLevelSequenceBaker/Private/GeometryCacheLevelSequenceBaker.h, строка 36 · prototype

```
void FGeometryCacheLevelSequenceBaker::Bake(TSharedRef<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-0248.md#sym-247382)

<a id="sym-247414"></a>

## FGeometryCacheLevelSequenceBaker::GetBindingsToBake

Plugins/Experimental/GeometryCacheLevelSequenceBaker/Source/GeometryCacheLevelSequenceBaker/Private/GeometryCacheLevelSequenceBaker.h, строка 37 · prototype

```
TArray<FGuid> FGeometryCacheLevelSequenceBaker::GetBindingsToBake(TSharedRef<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-0248.md#sym-247383)

<a id="sym-247415"></a>

## FGeometryCacheLevelSequenceBaker::GetGeometryCacheAssetPathFromUser

Plugins/Experimental/GeometryCacheLevelSequenceBaker/Source/GeometryCacheLevelSequenceBaker/Private/GeometryCacheLevelSequenceBaker.h, строка 38 · prototype

```
bool FGeometryCacheLevelSequenceBaker::GetGeometryCacheAssetPathFromUser(FString & OutPackageName,FString & OutAssetName)
```

[Разбор связанной реализации](symbols-0248.md#sym-247384)

<a id="sym-247416"></a>

## FGeometryCacheLevelSequenceBaker::Tick

Plugins/Experimental/GeometryCacheLevelSequenceBaker/Source/GeometryCacheLevelSequenceBaker/Private/GeometryCacheLevelSequenceBaker.h, строка 40 · prototype

```
void FGeometryCacheLevelSequenceBaker::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0248.md#sym-247385)

<a id="sym-247417"></a>

## FGeometryCacheLevelSequenceBaker::OnWorldTickEnd

Plugins/Experimental/GeometryCacheLevelSequenceBaker/Source/GeometryCacheLevelSequenceBaker/Private/GeometryCacheLevelSequenceBaker.h, строка 41 · prototype

```
void FGeometryCacheLevelSequenceBaker::OnWorldTickEnd(UWorld *,ELevelTick,float)
```

[Разбор связанной реализации](symbols-0248.md#sym-247386)

<a id="sym-247418"></a>

## FGeometryCacheLevelSequenceBaker::IsTickable

Plugins/Experimental/GeometryCacheLevelSequenceBaker/Source/GeometryCacheLevelSequenceBaker/Private/GeometryCacheLevelSequenceBaker.h, строка 42 · prototype

```
bool FGeometryCacheLevelSequenceBaker::IsTickable() const
```

[Разбор связанной реализации](symbols-0248.md#sym-247387)

<a id="sym-247419"></a>

## FGeometryCacheLevelSequenceBaker::GetStatId

Plugins/Experimental/GeometryCacheLevelSequenceBaker/Source/GeometryCacheLevelSequenceBaker/Private/GeometryCacheLevelSequenceBaker.h, строка 43 · function

```
TStatId FGeometryCacheLevelSequenceBaker::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FBlueprintActionDatabase, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 43–43

```
43 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FBlueprintActionDatabase, STATGROUP_Tickables)
```

<a id="sym-247420"></a>

## FGeometryCacheLevelSequenceBaker::FGeometryCacheLevelSequenceBaker

Plugins/Experimental/GeometryCacheLevelSequenceBaker/Source/GeometryCacheLevelSequenceBaker/Private/GeometryCacheLevelSequenceBaker.h, строка 46 · prototype

```
FGeometryCacheLevelSequenceBaker::FGeometryCacheLevelSequenceBaker()
```

Явное объявление · строки 46–46

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-247421"></a>

## FGeometryCacheLevelSequenceBaker::Get

Plugins/Experimental/GeometryCacheLevelSequenceBaker/Source/GeometryCacheLevelSequenceBaker/Private/GeometryCacheLevelSequenceBaker.h, строка 47 · prototype

```
FGeometryCacheLevelSequenceBaker & FGeometryCacheLevelSequenceBaker::Get()
```

[Разбор связанной реализации](symbols-0248.md#sym-247388)

<a id="sym-247422"></a>

## FGeometryCacheLevelSequenceBaker::SetupComponentBakeTasks

Plugins/Experimental/GeometryCacheLevelSequenceBaker/Source/GeometryCacheLevelSequenceBaker/Private/GeometryCacheLevelSequenceBaker.h, строка 49 · prototype

```
void FGeometryCacheLevelSequenceBaker::SetupComponentBakeTasks()
```

[Разбор связанной реализации](symbols-0248.md#sym-247389)

<a id="sym-247423"></a>

## FGeometryCacheLevelSequenceBaker::Gather

Plugins/Experimental/GeometryCacheLevelSequenceBaker/Source/GeometryCacheLevelSequenceBaker/Private/GeometryCacheLevelSequenceBaker.h, строка 50 · prototype

```
void FGeometryCacheLevelSequenceBaker::Gather()
```

[Разбор связанной реализации](symbols-0248.md#sym-247390)

<a id="sym-247424"></a>

## FGeometryCacheLevelSequenceBaker::RequestReadback

Plugins/Experimental/GeometryCacheLevelSequenceBaker/Source/GeometryCacheLevelSequenceBaker/Private/GeometryCacheLevelSequenceBaker.h, строка 51 · prototype

```
void FGeometryCacheLevelSequenceBaker::RequestReadback()
```

[Разбор связанной реализации](symbols-0248.md#sym-247391)

<a id="sym-247425"></a>

## FGeometryCacheLevelSequenceBaker::WriteToAsset

Plugins/Experimental/GeometryCacheLevelSequenceBaker/Source/GeometryCacheLevelSequenceBaker/Private/GeometryCacheLevelSequenceBaker.h, строка 52 · prototype

```
void FGeometryCacheLevelSequenceBaker::WriteToAsset()
```

[Разбор связанной реализации](symbols-0248.md#sym-247393)

<a id="sym-247426"></a>

## FGeometryCacheLevelSequenceBaker::FSkeletalMeshComponentSettingScope::FSkeletalMeshComponentSettingScope

Plugins/Experimental/GeometryCacheLevelSequenceBaker/Source/GeometryCacheLevelSequenceBaker/Private/GeometryCacheLevelSequenceBaker.h, строка 69 · prototype

```
FGeometryCacheLevelSequenceBaker::FSkeletalMeshComponentSettingScope::FSkeletalMeshComponentSettingScope(USkeletalMeshComponent * InComponent)
```

[Разбор связанной реализации](symbols-0248.md#sym-247395)

<a id="sym-247427"></a>

## FGeometryCacheLevelSequenceBaker::FSkeletalMeshComponentSettingScope::~FSkeletalMeshComponentSettingScope

Plugins/Experimental/GeometryCacheLevelSequenceBaker/Source/GeometryCacheLevelSequenceBaker/Private/GeometryCacheLevelSequenceBaker.h, строка 70 · prototype

```
FGeometryCacheLevelSequenceBaker::FSkeletalMeshComponentSettingScope::~FSkeletalMeshComponentSettingScope()
```

[Разбор связанной реализации](symbols-0248.md#sym-247396)

<a id="sym-247428"></a>

## FGeometryCacheLevelSequenceBaker::OnReadbackResultConfirmed

Plugins/Experimental/GeometryCacheLevelSequenceBaker/Source/GeometryCacheLevelSequenceBaker/Private/GeometryCacheLevelSequenceBaker.h, строка 97 · prototype

```
void FGeometryCacheLevelSequenceBaker::OnReadbackResultConfirmed(FComponentTask & Task,int32 SampleIndex,bool bMeshAvailable)
```

[Разбор связанной реализации](symbols-0248.md#sym-247397)

<a id="sym-247429"></a>

## FGeometryCacheLevelSequenceBaker::FEngineFixedDeltaTimeScope::FEngineFixedDeltaTimeScope

Plugins/Experimental/GeometryCacheLevelSequenceBaker/Source/GeometryCacheLevelSequenceBaker/Private/GeometryCacheLevelSequenceBaker.h, строка 103 · prototype

```
FGeometryCacheLevelSequenceBaker::FEngineFixedDeltaTimeScope::FEngineFixedDeltaTimeScope(double NewFixedDeltaTime)
```

[Разбор связанной реализации](symbols-0248.md#sym-247399)

<a id="sym-247430"></a>

## FGeometryCacheLevelSequenceBaker::FEngineFixedDeltaTimeScope::~FEngineFixedDeltaTimeScope

Plugins/Experimental/GeometryCacheLevelSequenceBaker/Source/GeometryCacheLevelSequenceBaker/Private/GeometryCacheLevelSequenceBaker.h, строка 104 · prototype

```
FGeometryCacheLevelSequenceBaker::FEngineFixedDeltaTimeScope::~FEngineFixedDeltaTimeScope()
```

[Разбор связанной реализации](symbols-0248.md#sym-247400)

<a id="sym-247431"></a>

## FGeometryCacheLevelSequenceBaker::FSequencerSettingScope::FSequencerSettingScope

Plugins/Experimental/GeometryCacheLevelSequenceBaker/Source/GeometryCacheLevelSequenceBaker/Private/GeometryCacheLevelSequenceBaker.h, строка 114 · prototype

```
FGeometryCacheLevelSequenceBaker::FSequencerSettingScope::FSequencerSettingScope(TSharedPtr<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-0248.md#sym-247401)

<a id="sym-247432"></a>

## FGeometryCacheLevelSequenceBaker::FSequencerSettingScope::~FSequencerSettingScope

Plugins/Experimental/GeometryCacheLevelSequenceBaker/Source/GeometryCacheLevelSequenceBaker/Private/GeometryCacheLevelSequenceBaker.h, строка 115 · prototype

```
FGeometryCacheLevelSequenceBaker::FSequencerSettingScope::~FSequencerSettingScope()
```

[Разбор связанной реализации](symbols-0248.md#sym-247402)

<a id="sym-247433"></a>

## FGeometryCacheLevelSequenceBaker::FConsoleVariableOverrideScope::FConsoleVariableOverrideScope

Plugins/Experimental/GeometryCacheLevelSequenceBaker/Source/GeometryCacheLevelSequenceBaker/Private/GeometryCacheLevelSequenceBaker.h, строка 122 · prototype

```
FGeometryCacheLevelSequenceBaker::FConsoleVariableOverrideScope::FConsoleVariableOverrideScope()
```

[Разбор связанной реализации](symbols-0248.md#sym-247403)

<a id="sym-247434"></a>

## FGeometryCacheLevelSequenceBaker::FConsoleVariableOverrideScope::~FConsoleVariableOverrideScope

Plugins/Experimental/GeometryCacheLevelSequenceBaker/Source/GeometryCacheLevelSequenceBaker/Private/GeometryCacheLevelSequenceBaker.h, строка 123 · prototype

```
FGeometryCacheLevelSequenceBaker::FConsoleVariableOverrideScope::~FConsoleVariableOverrideScope()
```

[Разбор связанной реализации](symbols-0248.md#sym-247404)

<a id="sym-247435"></a>

## FGeometryCacheLevelSequenceBaker::FWorldTickEndDelegateScope::FWorldTickEndDelegateScope

Plugins/Experimental/GeometryCacheLevelSequenceBaker/Source/GeometryCacheLevelSequenceBaker/Private/GeometryCacheLevelSequenceBaker.h, строка 129 · prototype

```
FGeometryCacheLevelSequenceBaker::FWorldTickEndDelegateScope::FWorldTickEndDelegateScope()
```

[Разбор связанной реализации](symbols-0248.md#sym-247405)

<a id="sym-247436"></a>

## FGeometryCacheLevelSequenceBaker::FWorldTickEndDelegateScope::~FWorldTickEndDelegateScope

Plugins/Experimental/GeometryCacheLevelSequenceBaker/Source/GeometryCacheLevelSequenceBaker/Private/GeometryCacheLevelSequenceBaker.h, строка 130 · prototype

```
FGeometryCacheLevelSequenceBaker::FWorldTickEndDelegateScope::~FWorldTickEndDelegateScope()
```

[Разбор связанной реализации](symbols-0248.md#sym-247406)

<a id="sym-247437"></a>

## FGeometryCacheLevelSequenceBaker::FBakeTask::IsSequencerPlaying

Plugins/Experimental/GeometryCacheLevelSequenceBaker/Source/GeometryCacheLevelSequenceBaker/Private/GeometryCacheLevelSequenceBaker.h, строка 173 · prototype

```
bool FGeometryCacheLevelSequenceBaker::FBakeTask::IsSequencerPlaying()
```

[Разбор связанной реализации](symbols-0248.md#sym-247407)

<a id="sym-247438"></a>

## FGeometryCacheLevelSequenceBaker::FBakeTask::PlaySequencer

Plugins/Experimental/GeometryCacheLevelSequenceBaker/Source/GeometryCacheLevelSequenceBaker/Private/GeometryCacheLevelSequenceBaker.h, строка 174 · prototype

```
void FGeometryCacheLevelSequenceBaker::FBakeTask::PlaySequencer()
```

[Разбор связанной реализации](symbols-0248.md#sym-247408)

<a id="sym-247439"></a>

## FGeometryCacheLevelSequenceBaker::FBakeTask::UpdateGatherProgress

Plugins/Experimental/GeometryCacheLevelSequenceBaker/Source/GeometryCacheLevelSequenceBaker/Private/GeometryCacheLevelSequenceBaker.h, строка 176 · prototype

```
void FGeometryCacheLevelSequenceBaker::FBakeTask::UpdateGatherProgress()
```

[Разбор связанной реализации](symbols-0248.md#sym-247409)

<a id="sym-247440"></a>

## FGeometryCacheLevelSequenceBaker::FBakeTask::UpdateBakeProgress

Plugins/Experimental/GeometryCacheLevelSequenceBaker/Source/GeometryCacheLevelSequenceBaker/Private/GeometryCacheLevelSequenceBaker.h, строка 177 · prototype

```
void FGeometryCacheLevelSequenceBaker::FBakeTask::UpdateBakeProgress()
```

[Разбор связанной реализации](symbols-0248.md#sym-247410)

<a id="sym-247441"></a>

## FGeometryCacheLevelSequenceBaker::FBakeTask::TickProgress

Plugins/Experimental/GeometryCacheLevelSequenceBaker/Source/GeometryCacheLevelSequenceBaker/Private/GeometryCacheLevelSequenceBaker.h, строка 178 · prototype

```
void FGeometryCacheLevelSequenceBaker::FBakeTask::TickProgress()
```

[Разбор связанной реализации](symbols-0248.md#sym-247411)

<a id="sym-247442"></a>

## FGeometryCacheLevelSequenceBaker::EndTask

Plugins/Experimental/GeometryCacheLevelSequenceBaker/Source/GeometryCacheLevelSequenceBaker/Private/GeometryCacheLevelSequenceBaker.h, строка 181 · prototype

```
void FGeometryCacheLevelSequenceBaker::EndTask()
```

[Разбор связанной реализации](symbols-0248.md#sym-247412)

<a id="sym-247443"></a>

## FGeometryCacheLevelSequenceBakerCommands::FGeometryCacheLevelSequenceBakerCommands

Plugins/Experimental/GeometryCacheLevelSequenceBaker/Source/GeometryCacheLevelSequenceBaker/Private/GeometryCacheLevelSequenceBakerCommands.cpp, строка 8 · function

```
FGeometryCacheLevelSequenceBakerCommands::FGeometryCacheLevelSequenceBakerCommands()
```

AST · строки 8–16

```
9 Инициализирует — : TCommands<FGeometryCacheLevelSequenceBakerCommands>( "GeometryCacheLevelSequenceBakerCommands", // Context name for fast lookup NSLOCTEXT("Contexts", "GeometryCacheLevelSequenceBakerCommands", "Geometry Cache Level Sequence Baker"), // Localized context name for displaying NAME_None, // Parent FGeometryCacheLevelSequenceBakerStyle::Get().GetStyleSetName() // Icon Style Set )
15 Пустое тело функции.
```

<a id="sym-247444"></a>

## FGeometryCacheLevelSequenceBakerCommands::RegisterCommands

Plugins/Experimental/GeometryCacheLevelSequenceBaker/Source/GeometryCacheLevelSequenceBaker/Private/GeometryCacheLevelSequenceBakerCommands.cpp, строка 18 · function

```
void FGeometryCacheLevelSequenceBakerCommands::RegisterCommands()
```

AST · строки 18–21

```
20 Вызывает UI_COMMAND(BakeGeometryCache, "Bake Geometry Cache", "Bake the selected skeletal meshes (all if none selected) to a Geometry Cache. (Shots and sub-scenes not supported)", EUserInterfaceActionType::Button, FInputChord())
```

<a id="sym-247445"></a>

## FGeometryCacheLevelSequenceBakerCommands::FGeometryCacheLevelSequenceBakerCommands

Plugins/Experimental/GeometryCacheLevelSequenceBaker/Source/GeometryCacheLevelSequenceBaker/Private/GeometryCacheLevelSequenceBakerCommands.h, строка 11 · prototype

```
FGeometryCacheLevelSequenceBakerCommands::FGeometryCacheLevelSequenceBakerCommands()
```

[Разбор связанной реализации](symbols-0248.md#sym-247443)

<a id="sym-247446"></a>

## FGeometryCacheLevelSequenceBakerCommands::RegisterCommands

Plugins/Experimental/GeometryCacheLevelSequenceBaker/Source/GeometryCacheLevelSequenceBaker/Private/GeometryCacheLevelSequenceBakerCommands.h, строка 16 · prototype

```
void FGeometryCacheLevelSequenceBakerCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0248.md#sym-247444)

<a id="sym-247447"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/GeometryCacheLevelSequenceBaker/Source/GeometryCacheLevelSequenceBaker/Private/GeometryCacheLevelSequenceBakerModule.cpp, строка 11 · prototype

```
DEFINE_LOG_CATEGORY(LogGeometryCacheLevelSequenceBaker)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-247448"></a>

## FGeometryCacheLevelSequenceBakerModule::StartupModule

Plugins/Experimental/GeometryCacheLevelSequenceBaker/Source/GeometryCacheLevelSequenceBaker/Private/GeometryCacheLevelSequenceBakerModule.cpp, строка 15 · function

```
void FGeometryCacheLevelSequenceBakerModule::StartupModule()
```

AST · строки 15–25

```
17 Вызывает FGeometryCacheLevelSequenceBakerStyle::Register()
18 Вызывает FGeometryCacheLevelSequenceBakerCommands::Register()
20 Объявляет — ILevelSequenceEditorModule& LevelSequenceEditorModule = FModuleManager::Get().LoadModuleChecked<ILevelSequenceEditorModule>("LevelSequenceEditor");
21 Записывает в CustomizationHandle значение LevelSequenceEditorModule.RegisterAdditionalLevelSequenceEditorCustomization(FOnGetSequencerCustomizationInstance::CreateLambda([]() { return new FGeometryCacheLevelSequenceBakerCustomization(); }))
```

<a id="sym-247449"></a>

## FGeometryCacheLevelSequenceBakerModule::StartupModule::__anon4e3344740102

Plugins/Experimental/GeometryCacheLevelSequenceBaker/Source/GeometryCacheLevelSequenceBaker/Private/GeometryCacheLevelSequenceBakerModule.cpp, строка 22 · function

```
FGeometryCacheLevelSequenceBakerModule::StartupModule::__anon4e3344740102()
```

Лямбда AST · строки 22–24

```
21 Захват лямбды — []
23 Возвращает new FGeometryCacheLevelSequenceBakerCustomization()
```

<a id="sym-247450"></a>

## FGeometryCacheLevelSequenceBakerModule::ShutdownModule

Plugins/Experimental/GeometryCacheLevelSequenceBaker/Source/GeometryCacheLevelSequenceBaker/Private/GeometryCacheLevelSequenceBakerModule.cpp, строка 27 · function

```
void FGeometryCacheLevelSequenceBakerModule::ShutdownModule()
```

AST · строки 27–31

```
29 Объявляет — ILevelSequenceEditorModule& LevelSequenceEditorModule = FModuleManager::Get().LoadModuleChecked<ILevelSequenceEditorModule>("LevelSequenceEditor");
30 Вызывает LevelSequenceEditorModule.UnregisterAdditionalLevelSequenceEditorCustomization(CustomizationHandle)
```

<a id="sym-247451"></a>

## FGeometryCacheLevelSequenceBakerStyle::Get

Plugins/Experimental/GeometryCacheLevelSequenceBaker/Source/GeometryCacheLevelSequenceBaker/Private/GeometryCacheLevelSequenceBakerStyle.cpp, строка 9 · function

```
FGeometryCacheLevelSequenceBakerStyle & FGeometryCacheLevelSequenceBakerStyle::Get()
```

Границы Ctags · строки 9–13

```
11 Объявляет — static FGeometryCacheLevelSequenceBakerStyle Instance;
12 Возвращает Instance
```

<a id="sym-247452"></a>

## FGeometryCacheLevelSequenceBakerStyle::Register

Plugins/Experimental/GeometryCacheLevelSequenceBaker/Source/GeometryCacheLevelSequenceBaker/Private/GeometryCacheLevelSequenceBakerStyle.cpp, строка 15 · function

```
void FGeometryCacheLevelSequenceBakerStyle::Register()
```

AST · строки 15–18

```
17 Вызывает FSlateStyleRegistry::RegisterSlateStyle(Get())
```

<a id="sym-247453"></a>

## FGeometryCacheLevelSequenceBakerStyle::Unregister

Plugins/Experimental/GeometryCacheLevelSequenceBaker/Source/GeometryCacheLevelSequenceBaker/Private/GeometryCacheLevelSequenceBakerStyle.cpp, строка 20 · function

```
void FGeometryCacheLevelSequenceBakerStyle::Unregister()
```

AST · строки 20–23

```
22 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(Get())
```

<a id="sym-247454"></a>

## FGeometryCacheLevelSequenceBakerStyle::FGeometryCacheLevelSequenceBakerStyle

Plugins/Experimental/GeometryCacheLevelSequenceBaker/Source/GeometryCacheLevelSequenceBaker/Private/GeometryCacheLevelSequenceBakerStyle.cpp, строка 25 · function

```
FGeometryCacheLevelSequenceBakerStyle::FGeometryCacheLevelSequenceBakerStyle()
```

AST · строки 25–40

```
26 Инициализирует — : FSlateStyleSet("GeometryCacheLevelSequenceBakerStyle")
28 Объявляет — static const FVector2D IconSize10x10(10.0f, 10.0f);
29 Объявляет — static const FVector2D IconSize16x12(16.0f, 12.0f);
30 Объявляет — static const FVector2D IconSize16x16(16.0f, 16.0f);
31 Объявляет — static const FVector2D IconSize20x20(20.0f, 20.0f);
32 Объявляет — static const FVector2D IconSize64x64(64.0f, 64.0f);
34 Объявляет — static const FSlateColor DefaultForeground(FLinearColor(0.72f, 0.72f, 0.72f, 1.f));
36 Вызывает FSlateStyleSet::SetContentRoot(FPaths::EnginePluginsDir() / TEXT("Experimental/GeometryCacheLevelSequenceBaker/Resources"))
38 Вызывает Set("GeometryCacheLevelSequenceBakerCommands.BakeGeometryCache", new IMAGE_BRUSH("Icon128", IconSize20x20))
```

<a id="sym-247455"></a>

## FGeometryCacheLevelSequenceBakerStyle::Get

Plugins/Experimental/GeometryCacheLevelSequenceBaker/Source/GeometryCacheLevelSequenceBaker/Private/GeometryCacheLevelSequenceBakerStyle.h, строка 12 · prototype

```
FGeometryCacheLevelSequenceBakerStyle & FGeometryCacheLevelSequenceBakerStyle::Get()
```

[Разбор связанной реализации](symbols-0248.md#sym-247451)

<a id="sym-247456"></a>

## FGeometryCacheLevelSequenceBakerStyle::Register

Plugins/Experimental/GeometryCacheLevelSequenceBaker/Source/GeometryCacheLevelSequenceBaker/Private/GeometryCacheLevelSequenceBakerStyle.h, строка 17 · prototype

```
void FGeometryCacheLevelSequenceBakerStyle::Register()
```

[Разбор связанной реализации](symbols-0248.md#sym-247452)

<a id="sym-247457"></a>

## FGeometryCacheLevelSequenceBakerStyle::Unregister

Plugins/Experimental/GeometryCacheLevelSequenceBaker/Source/GeometryCacheLevelSequenceBaker/Private/GeometryCacheLevelSequenceBakerStyle.h, строка 18 · prototype

```
void FGeometryCacheLevelSequenceBakerStyle::Unregister()
```

[Разбор связанной реализации](symbols-0248.md#sym-247453)

<a id="sym-247458"></a>

## FGeometryCacheLevelSequenceBakerStyle::FGeometryCacheLevelSequenceBakerStyle

Plugins/Experimental/GeometryCacheLevelSequenceBaker/Source/GeometryCacheLevelSequenceBaker/Private/GeometryCacheLevelSequenceBakerStyle.h, строка 21 · prototype

```
FGeometryCacheLevelSequenceBakerStyle::FGeometryCacheLevelSequenceBakerStyle()
```

[Разбор связанной реализации](symbols-0248.md#sym-247454)

<a id="sym-247459"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/GeometryCacheLevelSequenceBaker/Source/GeometryCacheLevelSequenceBaker/Public/GeometryCacheLevelSequenceBakerModule.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogGeometryCacheLevelSequenceBaker,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-247460"></a>

## FGeometryCacheLevelSequenceBakerModule::StartupModule

Plugins/Experimental/GeometryCacheLevelSequenceBaker/Source/GeometryCacheLevelSequenceBaker/Public/GeometryCacheLevelSequenceBakerModule.h, строка 14 · prototype

```
void FGeometryCacheLevelSequenceBakerModule::StartupModule()
```

[Разбор связанной реализации](symbols-0248.md#sym-247448)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-247461"></a>

## FGeometryCacheLevelSequenceBakerModule::ShutdownModule

Plugins/Experimental/GeometryCacheLevelSequenceBaker/Source/GeometryCacheLevelSequenceBaker/Public/GeometryCacheLevelSequenceBakerModule.h, строка 15 · prototype

```
void FGeometryCacheLevelSequenceBakerModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0248.md#sym-247450)

<a id="sym-247462"></a>

## IGeometryCollectionDepNodesPlugin::StartupModule

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionDepNodes/Private/Dataflow/GeometryCollectionDepNodesPlugin.cpp, строка 15 · function

```
void IGeometryCollectionDepNodesPlugin::StartupModule()
```

AST · строки 15–20

```
17 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FGeometryCollectionTransferVertexScalarAttributeNode)
18 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FSetVertexColorInCollectionFromVertexSelectionDataflowNode)
19 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FSetVertexColorInCollectionFromFloatArrayDataflowNode)
```

<a id="sym-247463"></a>

## IGeometryCollectionDepNodesPlugin::ShutdownModule

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionDepNodes/Private/Dataflow/GeometryCollectionDepNodesPlugin.cpp, строка 22 · function

```
void IGeometryCollectionDepNodesPlugin::ShutdownModule()
```

AST · строки 22–24

```
23 Пустое тело функции.
```

<a id="sym-247464"></a>

## UE::Private::FTransferFacade::FTransferFacade

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionDepNodes/Private/Dataflow/GeometryCollectionTransferVertexScalarAttributeDepNode.cpp, строка 23 · function

```
UE::Private::FTransferFacade::FTransferFacade(FManagedArrayCollection & InCollection)
```

AST · строки 23–35

```
24 Инициализирует — : ConstCollection(InCollection) , Collection(&InCollection) , BoneMap(InCollection, FName("BoneMap"), FName("Vertices")) , Vertex(InCollection, FName("Vertex"), FName("Vertices")) , Indices(InCollection, FName("Indices"), FName("Faces")) , Transform(InCollection, FTransformCollection::TransformAttribute, FTransformCollection::TransformGroup) , Parent(InCollection, FTransformCollection::ParentAttribute, FTransformCollection::TransformGroup) , VertexStart(InCollection, "VertexStart", FGeometryCollection::GeometryGroup) , VertexCount(InCollection, "VertexCount", FGeometryCollection::GeometryGroup) , FaceStart(InCollection, "FaceStart", FGeometryCollection::GeometryGroup) , FaceCount(InCollection, "FaceCount", FGeometryCollection::GeometryGroup)
35 Пустое тело функции.
```

<a id="sym-247465"></a>

## UE::Private::FTransferFacade::FTransferFacade

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionDepNodes/Private/Dataflow/GeometryCollectionTransferVertexScalarAttributeDepNode.cpp, строка 37 · function

```
UE::Private::FTransferFacade::FTransferFacade(const FManagedArrayCollection & InCollection)
```

AST · строки 37–49

```
38 Инициализирует — : ConstCollection(InCollection) , Collection(nullptr) , BoneMap(InCollection, FName("BoneMap"), FName("Vertices")) , Vertex(InCollection, FName("Vertex"), FName("Vertices")) , Indices(InCollection, FName("Indices"), FName("Faces")) , Transform(InCollection, FTransformCollection::TransformAttribute, FTransformCollection::TransformGroup) , Parent(InCollection, FTransformCollection::ParentAttribute, FTransformCollection::TransformGroup) , VertexStart(InCollection, "VertexStart", FGeometryCollection::GeometryGroup) , VertexCount(InCollection, "VertexCount", FGeometryCollection::GeometryGroup) , FaceStart(InCollection, "FaceStart", FGeometryCollection::GeometryGroup) , FaceCount(InCollection, "FaceCount", FGeometryCollection::GeometryGroup)
49 Пустое тело функции.
```

<a id="sym-247466"></a>

## UE::Private::FTransferFacade::IsValid

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionDepNodes/Private/Dataflow/GeometryCollectionTransferVertexScalarAttributeDepNode.cpp, строка 52 · function

```
bool UE::Private::FTransferFacade::IsValid() const
```

AST · строки 52–55

```
53 Возвращает BoneMap.IsValid() && Vertex.IsValid() && Indices.IsValid() && Transform.IsValid() && Parent.IsValid() && VertexStart.IsValid() && VertexCount.IsValid() && FaceStart.IsValid() && FaceCount.IsValid()
```

<a id="sym-247467"></a>

## UE::Private::FTransferFacade::GetFloatArray

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionDepNodes/Private/Dataflow/GeometryCollectionTransferVertexScalarAttributeDepNode.cpp, строка 57 · function

```
const TManagedArray<float> * UE::Private::FTransferFacade::GetFloatArray(FString AttributeName,FString Group) const
```

AST · строки 57–60

```
59 Возвращает ConstCollection.FindAttribute<float>(FName(AttributeName), FName(Group))
```

<a id="sym-247468"></a>

## UE::Private::FTransferFacade::GetFloatArray

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionDepNodes/Private/Dataflow/GeometryCollectionTransferVertexScalarAttributeDepNode.cpp, строка 62 · function

```
TManagedArray<float> * UE::Private::FTransferFacade::GetFloatArray(FString AttributeName,FString Group)
```

AST · строки 62–70

```
64 Объявляет — TManagedArray<float>* TargetFloatArray = nullptr;
65 Если (!Collection->HasAttribute(FName(AttributeName), FName(Group)))
67   Вызывает Collection->AddAttribute<float>(FName(AttributeName), FName(Group))
69 Возвращает Collection->FindAttribute<float>(FName(AttributeName), FName(Group))
```

<a id="sym-247469"></a>

## FGeometryCollectionTransferVertexScalarAttributeNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionDepNodes/Private/Dataflow/GeometryCollectionTransferVertexScalarAttributeDepNode.cpp, строка 86 · function

```
void FGeometryCollectionTransferVertexScalarAttributeNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 86–123

```
88 Операция — typedef TPair<FName, FName> NamePair;
89 Объявляет — FCollectionAttributeKey Key = GetValue(Context, &AttributeKey, AttributeKey);
91 Если (Out->IsA(&Collection))
93   Объявляет — FManagedArrayCollection TargetCollection = GetValue(Context, &Collection);
94   Объявляет — const FManagedArrayCollection& SampleCollection = GetValue(Context, &FromCollection);
96   Объявляет — UE::Private::FTransferFacade Target(TargetCollection);
97   Объявляет — const UE::Private::FTransferFacade Sample(SampleCollection);
99   Если (Target.IsValid() && Sample.IsValid())
101     Если (TManagedArray<float>* TargetFloatArray = Target.GetFloatArray(Key.Attribute, Key.Group))
103       Вызывает TargetFloatArray->Fill(0.f)
105       Объявляет — TArray<FIntVector2> AlignedGeometry = FindSourceToTargetGeometryMap(SampleCollection, TargetCollection);
106       Если (AlignedGeometry.Num() == TargetCollection.NumElements(FGeometryCollection::GeometryGroup))
108         Вызывает PairedGeometryTransfer(Key, AlignedGeometry, Sample, Target, TargetFloatArray)
110       Иначе
112         Вызывает NearestVertexTransfer(Key, Sample, Target, TargetFloatArray)
117   Вызывает SetValue(Context, MoveTemp(TargetCollection), &Collection)
119 Иначе
119   Если (Out->IsA(&AttributeKey))
121     Вызывает SetValue(Context, MoveTemp(Key), &AttributeKey)
```

<a id="sym-247470"></a>

## FGeometryCollectionTransferVertexScalarAttributeNode::FindSourceToTargetGeometryMap

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionDepNodes/Private/Dataflow/GeometryCollectionTransferVertexScalarAttributeDepNode.cpp, строка 126 · function

```
TArray<FIntVector2> FGeometryCollectionTransferVertexScalarAttributeNode::FindSourceToTargetGeometryMap(const FManagedArrayCollection & AttributeCollectionVal,const FManagedArrayCollection & CollectionVal) const
```

AST · строки 126–150

```
128 Объявляет — TArray<FIntVector2> Mapping;
129 Объявляет — const TManagedArray<FString>* SourceName = AttributeCollectionVal.FindAttribute<FString>(FName("BoneName"), FTransformCollection::TransformGroup);
130 Объявляет — const TManagedArray<int32>* SourceGeometryGroup = AttributeCollectionVal.FindAttribute<int32>(FName("TransformToGeometryIndex"), FTransformCollection::TransformGroup);
131 Объявляет — const TManagedArray<FString>* TargetName = CollectionVal.FindAttribute<FString>(FName("BoneName"), FTransformCollection::TransformGroup);
132 Объявляет — const TManagedArray<int32>* TargetGeometryGroup = CollectionVal.FindAttribute<int32>(FName("TransformToGeometryIndex"), FTransformCollection::TransformGroup);
133 Если (SourceName && SourceGeometryGroup && TargetName && TargetGeometryGroup)
135   Цикл — for (int i = 0; i < SourceName->Num(); i++)
137     Цикл — for (int j = 0; j < TargetName->Num(); j++)
139       Объявляет — FString TestName = FString::Printf(TEXT("%s_Tet"), *(*SourceName)[i]);
140       Если ((*TargetName)[j].StartsWith(TestName))
142         Вызывает Mapping.Add(FIntVector2((*SourceGeometryGroup)[i], (*TargetGeometryGroup)[j]))
143         Выходит из ближайшего цикла или switch — break;
149 Возвращает Mapping
```

<a id="sym-247471"></a>

## FGeometryCollectionTransferVertexScalarAttributeNode::PairedGeometryTransfer

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionDepNodes/Private/Dataflow/GeometryCollectionTransferVertexScalarAttributeDepNode.cpp, строка 152 · function

```
void FGeometryCollectionTransferVertexScalarAttributeNode::PairedGeometryTransfer(FCollectionAttributeKey Key,const TArray<FIntVector2> & PairedGeometry,const UE::Private::FTransferFacade & Sample,UE::Private::FTransferFacade & Target,TManagedArray<float> * TargetFloatArray) const
```

AST · строки 152–324

```
155 Если (const TManagedArray<float>* FloatArray = Sample.GetFloatArray(Key.Attribute, Key.Group))
157   Объявляет — Chaos::FReal SphereFullRadius;
159   Если (SampleScale == EDataflowTransferNodeSampleScale::Dataflow_Transfer_Asset_Edge || SampleScale == EDataflowTransferNodeSampleScale::Dataflow_Transfer_Asset_Bound)
162     Объявляет — TArray<FVector> ComponentSpaceFullTargetVertices;
163     Вызывает BuildComponentSpaceVertices(&Target.Transform.Get(), &Target.Parent.Get(), &Target.BoneMap.Get(), &Target.Vertex.Get(), 0, Target.Vertex.Num(), ComponentSpaceFullTargetVertices)
167     Объявляет — TArray<FVector> ComponentSpaceFullVertices;
168     Вызывает BuildComponentSpaceVertices(&Sample.Transform.Get(), &Sample.Parent.Get(), &Sample.BoneMap.Get(), &Sample.Vertex.Get(), 0, Sample.Vertex.Num(), ComponentSpaceFullVertices)
170     Если (SampleScale == EDataflowTransferNodeSampleScale::Dataflow_Transfer_Asset_Edge)
172       Записывает в SphereFullRadius значение Chaos::FReal(EdgeMultiplier * FMath::Max( MaxEdgeLength(ComponentSpaceFullTargetVertices, Target.Indices.Get(), 0, 0, Target.Indices.Num()), MaxEdgeLength(ComponentSpaceFullVertices, Sample.Indices.Get(), 0, 0, Sample.Indices.Num())))
176     Иначе
176       Если (SampleScale == EDataflowTransferNodeSampleScale::Dataflow_Transfer_Asset_Bound)
178         Объявляет — Chaos::TVec3<float> CoordMaxs(-FLT_MAX);
179         Объявляет — Chaos::TVec3<float> CoordMins(FLT_MAX);
180         Цикл — for (int32 i = 0; i < ComponentSpaceFullVertices.Num(); i++)
182           Цикл — for (int32 j = 0; j < 3; j++)
184             Если (ComponentSpaceFullVertices[i][j] > CoordMaxs[j])
186               Записывает в CoordMaxs[j] значение ComponentSpaceFullVertices[i][j]
188             Если (ComponentSpaceFullVertices[i][j] < CoordMins[j])
190               Записывает в CoordMins[j] значение ComponentSpaceFullVertices[i][j]
194         Объявляет — Chaos::TVec3<float> CoordDiff = (CoordMaxs - CoordMins) * BoundMultiplier;
195         Записывает в SphereFullRadius значение Chaos::FReal(FGenericPlatformMath::Min(CoordDiff[0], FGenericPlatformMath::Min(CoordDiff[1], CoordDiff[2])))
198   Вызывает ParallelFor(PairedGeometry.Num(), [&](int32 Pdx) { int32 AttributeGeometryIndex = PairedGeometry[Pdx][0]; int32 TargetGeometryIndex = PairedGeometry[Pdx][1]; if (ensure(0 <= AttributeGeometryIndex && AttributeGeometryIndex < Sample.VertexStart.Num())) { if (ensure(0 <= TargetGeometryIndex && TargetGeometryIndex < Target.VertexStart.Num())) { // Build component space vertices for TargetCollection TArray<FVector> ComponentSpaceTargetVertices; // size of num vertices of the geometry entry. BuildComponentSpaceVertices(&Target.Transform.Get(), &Target.Parent.Get(), &Target.BoneMap.Get(), &Target.Vertex.Get(), Target.VertexStart[TargetGeometryIndex], Target.VertexCount[TargetGeometryIndex], ComponentSpaceTargetVertices); // Build component space vertices for SampleCollection TArray<FVector> ComponentSpaceVertices; // size of num vertices of the geometry entry BuildComponentSpaceVertices(&Sample.Transform.Get(), &Sample.Parent.Get(), &Sample.BoneMap.Get(), &Sample.Vertex.Get(), Sample.VertexStart[AttributeGeometryIndex], Sample.VertexCount[AttributeGeometryIndex], ComponentSpaceVertices); // build Sphere based BVH Chaos::FReal SphereRadius = SphereFullRadius; if (SampleScale == EDataflowTransferNodeSampleScale::Dataflow_Transfer_Component_Edge) { SphereRadius = Chaos::FReal(EdgeMultiplier * FMath::Max( MaxEdgeLength(ComponentSpaceTargetVertices, Target.Indices.Get(), Target.VertexStart[TargetGeometryIndex], Target.FaceStart[TargetGeometryIndex], Target.FaceCount[TargetGeometryIndex]), MaxEdgeLength(ComponentSpaceVertices, Sample.Indices.Get(), Sample.VertexStart[AttributeGeometryIndex], Sample.FaceStart[AttributeGeometryIndex], Sample.FaceCount[AttributeGeometryIndex]))); } int32 TargetVertexStartVal = Target.VertexStart[TargetGeometryIndex]; int32 TargetVertexCountVal = Target.VertexCount[TargetGeometryIndex]; int32 VertexStartVal = Sample.VertexStart[AttributeGeometryIndex]; int32 FaceStartVal = Sample.FaceStart[AttributeGeometryIndex]; int32 FaceCountVal = Sample.FaceCount[AttributeGeometryIndex]; if (BoundingVolumeType == EDataflowTransferNodeBoundingVolume::Dataflow_Transfer_Triangle) { TArray<Chaos::TVec3<Chaos::FReal>> ComponentSpaceVerticesTVec3; ComponentSpaceVerticesTVec3.SetNum(ComponentSpaceVertices.Num()); for (int32 SourceIndex = 0; SourceIndex < ComponentSpaceVerticesTVec3.Num(); SourceIndex++) { ComponentSpaceVerticesTVec3[SourceIndex] = Chaos::TVec3<Chaos::FReal>(ComponentSpaceVertices[SourceIndex]); } TConstArrayView<Chaos::TVec3<Chaos::FReal>> ConstComponentSpaceVertices(ComponentSpaceVerticesTVec3); Chaos::FTriangleMesh TriangleMesh; TArray<Chaos::TVec3<int32>> SourceElements; SourceElements.SetNum(FaceCountVal); for (int32 ElementIndex = 0; ElementIndex < FaceCountVal; ++ElementIndex) { FIntVector3 Element = Sample.Indices[FaceStartVal + ElementIndex]; SourceElements[ElementIndex] = Chaos::TVec3<int32>(Element[0]-VertexStartVal, Element[1]-VertexStartVal, Element[2]-VertexStartVal); } TriangleMesh.Init(SourceElements); Chaos::FTriangleMesh::TSpatialHashType<Chaos::FReal> SpatialHash; TriangleMesh.BuildSpatialHash(ConstComponentSpaceVertices, SpatialHash, SphereRadius); for (int32 TargetIndex = 0; TargetIndex < TargetVertexCountVal; TargetIndex++) { TArray<Chaos::TTriangleCollisionPoint<Chaos::FReal>> Result; if (TriangleMesh.PointClosestTriangleQuery(SpatialHash, ConstComponentSpaceVertices, TargetIndex, Chaos::TVec3<Chaos::FReal>(ComponentSpaceTargetVertices[TargetIndex]), SphereRadius / 2.f, SphereRadius / 2.f, [](const int32 PointIndex, const int32 TriangleIndex)->bool {return true; }, Result)) { for (const Chaos::TTriangleCollisionPoint<Chaos::FReal>& CollisionPoint : Result) { Chaos::FRealSingle CurrentDistance = abs(CollisionPoint.Phi); float TriRadius = FalloffThreshold * MaxEdgeLength(ComponentSpaceVertices, Sample.Indices.Get(), VertexStartVal, FaceStartVal+CollisionPoint.Indices[1], 1); float FalloffScale = CalculateFalloffScale(Falloff, TriRadius, CurrentDistance); if (!FMath::IsNearlyZero(FalloffScale)) { int32 TargetCandidateIndex = CollisionPoint.Indices[0]+ TargetVertexStartVal; if (ensure(0 <= TargetCandidateIndex && TargetCandidateIndex < TargetFloatArray->Num())) { float Value = 0.f; for (int32 k = 0; k < 3; k++) { Value += FalloffScale * (CollisionPoint.Bary[k] * (*FloatArray)[Sample.Indices[FaceStartVal+CollisionPoint.Indices[1]][k]]); } (*TargetFloatArray)[TargetCandidateIndex] = FMath::Max((*TargetFloatArray)[TargetCandidateIndex], Value); } } } } } } else if (BoundingVolumeType == EDataflowTransferNodeBoundingVolume::Dataflow_Transfer_Vertex) { TUniquePtr<UE::Private::BVH> VertexBVH(BuildParticleSphereBVH(ComponentSpaceTargetVertices, SphereRadius)); for (int32 i = 0; i < FaceCountVal; i++) { FIntVector3 ComponentTriangle = Sample.Indices[FaceStartVal + i] - FIntVector3(VertexStartVal); if (TriangleHasWeightsToTransfer(Sample.Indices[FaceStartVal + i], *FloatArray)) { TArray<int32> TargetVertexIntersection({}); TriangleToVertexIntersections(*VertexBVH, ComponentSpaceVertices, ComponentTriangle, TargetVertexIntersection); for (int32 j = 0; j < TargetVertexIntersection.Num(); j++) { Chaos::TVector<float, 3> Bary, TriPos0(ComponentSpaceVertices[ComponentTriangle[0]]), TriPos1(ComponentSpaceVertices[ComponentTriangle[1]]), TriPos2(ComponentSpaceVertices[ComponentTriangle[2]]), ParticlePos(ComponentSpaceTargetVertices[TargetVertexIntersection[j]]); Chaos::TVector<Chaos::FRealSingle, 3> ClosestPoint = Chaos::FindClosestPointAndBaryOnTriangle(TriPos0, TriPos1, TriPos2, ParticlePos, Bary); Chaos::FRealSingle CurrentDistance = (ParticlePos - ClosestPoint).Size(); float TriRadius = FalloffThreshold * MaxEdgeLength(ComponentSpaceVertices, Sample.Indices.Get(), VertexStartVal, FaceStartVal+i, 1); float FalloffScale = CalculateFalloffScale(Falloff, TriRadius, CurrentDistance); if (!FMath::IsNearlyZero(FalloffScale)) { int32 TargetIndex = TargetVertexIntersection[j] + TargetVertexStartVal; if (ensure(0 <= TargetIndex && TargetIndex < TargetFloatArray->Num())) { float Value = 0.f; for (int32 k = 0; k < 3; k++) { Value += FalloffScale * (Bary[k] * (*FloatArray)[ComponentTriangle[k] + VertexStartVal]); } (*TargetFloatArray)[TargetIndex] = FMath::Max((*TargetFloatArray)[TargetIndex], Value); } } } } } } } } })
```

<a id="sym-247472"></a>

## FGeometryCollectionTransferVertexScalarAttributeNode::PairedGeometryTransfer::__anon08b333c20102

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionDepNodes/Private/Dataflow/GeometryCollectionTransferVertexScalarAttributeDepNode.cpp, строка 199 · function

```
FGeometryCollectionTransferVertexScalarAttributeNode::PairedGeometryTransfer::__anon08b333c20102(int32 Pdx)
```

Лямбда AST · строки 199–322

```
198 Захват лямбды — [&]
200 Объявляет — int32 AttributeGeometryIndex = PairedGeometry[Pdx][0];
201 Объявляет — int32 TargetGeometryIndex = PairedGeometry[Pdx][1];
202 Если (ensure(0 <= AttributeGeometryIndex && AttributeGeometryIndex < Sample.VertexStart.Num()))
204   Если (ensure(0 <= TargetGeometryIndex && TargetGeometryIndex < Target.VertexStart.Num()))
207     Объявляет — TArray<FVector> ComponentSpaceTargetVertices;
208     Вызывает BuildComponentSpaceVertices(&Target.Transform.Get(), &Target.Parent.Get(), &Target.BoneMap.Get(), &Target.Vertex.Get(), Target.VertexStart[TargetGeometryIndex], Target.VertexCount[TargetGeometryIndex], ComponentSpaceTargetVertices)
212     Объявляет — TArray<FVector> ComponentSpaceVertices;
213     Вызывает BuildComponentSpaceVertices(&Sample.Transform.Get(), &Sample.Parent.Get(), &Sample.BoneMap.Get(), &Sample.Vertex.Get(), Sample.VertexStart[AttributeGeometryIndex], Sample.VertexCount[AttributeGeometryIndex], ComponentSpaceVertices)
217     Объявляет — Chaos::FReal SphereRadius = SphereFullRadius;
218     Если (SampleScale == EDataflowTransferNodeSampleScale::Dataflow_Transfer_Component_Edge)
220       Записывает в SphereRadius значение Chaos::FReal(EdgeMultiplier * FMath::Max( MaxEdgeLength(ComponentSpaceTargetVertices, Target.Indices.Get(), Target.VertexStart[TargetGeometryIndex], Target.FaceStart[TargetGeometryIndex], Target.FaceCount[TargetGeometryIndex]), MaxEdgeLength(ComponentSpaceVertices, Sample.Indices.Get(), Sample.VertexStart[AttributeGeometryIndex], Sample.FaceStart[AttributeGeometryIndex], Sample.FaceCount[AttributeGeometryIndex])))
225     Объявляет — int32 TargetVertexStartVal = Target.VertexStart[TargetGeometryIndex];
226     Объявляет — int32 TargetVertexCountVal = Target.VertexCount[TargetGeometryIndex];
227     Объявляет — int32 VertexStartVal = Sample.VertexStart[AttributeGeometryIndex];
228     Объявляет — int32 FaceStartVal = Sample.FaceStart[AttributeGeometryIndex];
229     Объявляет — int32 FaceCountVal = Sample.FaceCount[AttributeGeometryIndex];
231     Если (BoundingVolumeType == EDataflowTransferNodeBoundingVolume::Dataflow_Transfer_Triangle)
233       Объявляет — TArray<Chaos::TVec3<Chaos::FReal>> ComponentSpaceVerticesTVec3;
234       Вызывает ComponentSpaceVerticesTVec3.SetNum(ComponentSpaceVertices.Num())
235       Цикл — for (int32 SourceIndex = 0; SourceIndex < ComponentSpaceVerticesTVec3.Num(); SourceIndex++)
237         Записывает в ComponentSpaceVerticesTVec3[SourceIndex] значение Chaos::TVec3<Chaos::FReal>(ComponentSpaceVertices[SourceIndex])
239       Объявляет — TConstArrayView<Chaos::TVec3<Chaos::FReal>> ConstComponentSpaceVertices(ComponentSpaceVerticesTVec3);
240       Объявляет — Chaos::FTriangleMesh TriangleMesh;
241       Объявляет — TArray<Chaos::TVec3<int32>> SourceElements;
242       Вызывает SourceElements.SetNum(FaceCountVal)
243       Цикл — for (int32 ElementIndex = 0; ElementIndex < FaceCountVal; ++ElementIndex)
245         Объявляет — FIntVector3 Element = Sample.Indices[FaceStartVal + ElementIndex];
246         Записывает в SourceElements[ElementIndex] значение Chaos::TVec3<int32>(Element[0]-VertexStartVal, Element[1]-VertexStartVal, Element[2]-VertexStartVal)
248       Вызывает TriangleMesh.Init(SourceElements)
249       Объявляет — Chaos::FTriangleMesh::TSpatialHashType<Chaos::FReal> SpatialHash;
250       Вызывает TriangleMesh.BuildSpatialHash(ConstComponentSpaceVertices, SpatialHash, SphereRadius)
251       Цикл — for (int32 TargetIndex = 0; TargetIndex < TargetVertexCountVal; TargetIndex++)
253         Объявляет — TArray<Chaos::TTriangleCollisionPoint<Chaos::FReal>> Result;
254         Если (TriangleMesh.PointClosestTriangleQuery(SpatialHash, ConstComponentSpaceVertices, TargetIndex, Chaos::TVec3<Chaos::FReal>(ComponentSpaceTargetVertices[TargetIndex]), SphereRadius / 2.f, SphereRadius / 2.f, [](const int32 PointIndex, const int32 TriangleIndex)->bool {return true; }, Result))
258           Перебор — for (const Chaos::TTriangleCollisionPoint<Chaos::FReal>& CollisionPoint : Result)
260             Объявляет — Chaos::FRealSingle CurrentDistance = abs(CollisionPoint.Phi);
261             Объявляет — float TriRadius = FalloffThreshold * MaxEdgeLength(ComponentSpaceVertices, Sample.Indices.Get(), VertexStartVal, FaceStartVal+CollisionPoint.Indices[1], 1);
262             Объявляет — float FalloffScale = CalculateFalloffScale(Falloff, TriRadius, CurrentDistance);
263             Если (!FMath::IsNearlyZero(FalloffScale))
265               Объявляет — int32 TargetCandidateIndex = CollisionPoint.Indices[0]+ TargetVertexStartVal;
266               Если (ensure(0 <= TargetCandidateIndex && TargetCandidateIndex < TargetFloatArray->Num()))
268                 Объявляет — float Value = 0.f;
269                 Цикл — for (int32 k = 0; k < 3; k++)
271                   Обновляет Value операцией += с FalloffScale * (CollisionPoint.Bary[k] * (*FloatArray)[Sample.Indices[FaceStartVal+CollisionPoint.Indices[1]][k]])
273                 Записывает в (*TargetFloatArray)[TargetCandidateIndex] значение FMath::Max((*TargetFloatArray)[TargetCandidateIndex], Value)
280     Иначе
280       Если (BoundingVolumeType == EDataflowTransferNodeBoundingVolume::Dataflow_Transfer_Vertex)
282         Объявляет — TUniquePtr<UE::Private::BVH> VertexBVH(BuildParticleSphereBVH(ComponentSpaceTargetVertices, SphereRadius));
283         Цикл — for (int32 i = 0; i < FaceCountVal; i++)
285           Объявляет — FIntVector3 ComponentTriangle = Sample.Indices[FaceStartVal + i] - FIntVector3(VertexStartVal);
286           Если (TriangleHasWeightsToTransfer(Sample.Indices[FaceStartVal + i], *FloatArray))
288             Объявляет — TArray<int32> TargetVertexIntersection({});
289             Вызывает TriangleToVertexIntersections(*VertexBVH, ComponentSpaceVertices, ComponentTriangle, TargetVertexIntersection)
291             Цикл — for (int32 j = 0; j < TargetVertexIntersection.Num(); j++)
293               Объявляет — Chaos::TVector<float, 3> Bary, TriPos0(ComponentSpaceVertices[ComponentTriangle[0]]), TriPos1(ComponentSpaceVertices[ComponentTriangle[1]]), TriPos2(ComponentSpaceVertices[ComponentTriangle[2]]), ParticlePos(ComponentSpaceTargetVertices[TargetVertexIntersection[j]]);
299               Объявляет — Chaos::TVector<Chaos::FRealSingle, 3> ClosestPoint = Chaos::FindClosestPointAndBaryOnTriangle(TriPos0, TriPos1, TriPos2, ParticlePos, Bary);
300               Объявляет — Chaos::FRealSingle CurrentDistance = (ParticlePos - ClosestPoint).Size();
301               Объявляет — float TriRadius = FalloffThreshold * MaxEdgeLength(ComponentSpaceVertices, Sample.Indices.Get(), VertexStartVal, FaceStartVal+i, 1);
302               Объявляет — float FalloffScale = CalculateFalloffScale(Falloff, TriRadius, CurrentDistance);
303               Если (!FMath::IsNearlyZero(FalloffScale))
305                 Объявляет — int32 TargetIndex = TargetVertexIntersection[j] + TargetVertexStartVal;
306                 Если (ensure(0 <= TargetIndex && TargetIndex < TargetFloatArray->Num()))
308                   Объявляет — float Value = 0.f;
309                   Цикл — for (int32 k = 0; k < 3; k++)
311                     Обновляет Value операцией += с FalloffScale * (Bary[k] * (*FloatArray)[ComponentTriangle[k] + VertexStartVal])
313                   Записывает в (*TargetFloatArray)[TargetIndex] значение FMath::Max((*TargetFloatArray)[TargetIndex], Value)
```

<a id="sym-247473"></a>

## FGeometryCollectionTransferVertexScalarAttributeNode::PairedGeometryTransfer::__anon08b333c20102::__anon08b333c20202

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionDepNodes/Private/Dataflow/GeometryCollectionTransferVertexScalarAttributeDepNode.cpp, строка 256 · function

```
bool FGeometryCollectionTransferVertexScalarAttributeNode::PairedGeometryTransfer::__anon08b333c20102::__anon08b333c20202(const int32 PointIndex, const int32 TriangleIndex)
```

Лямбда AST · строки 256–256

```
256 Захват лямбды — []
256 Возвращает true
```

<a id="sym-247474"></a>

## FGeometryCollectionTransferVertexScalarAttributeNode::NearestVertexTransfer

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionDepNodes/Private/Dataflow/GeometryCollectionTransferVertexScalarAttributeDepNode.cpp, строка 326 · function

```
void FGeometryCollectionTransferVertexScalarAttributeNode::NearestVertexTransfer(FCollectionAttributeKey Key,const UE::Private::FTransferFacade & Sample,UE::Private::FTransferFacade & Target,TManagedArray<float> * TargetFloatArray) const
```

AST · строки 326–381

```
328 Если (const TManagedArray<float>* FloatArray = Sample.GetFloatArray(Key.Attribute, Key.Group))
331   Объявляет — TArray<FVector> ComponentSpaceTargetVertices;
332   Вызывает BuildComponentSpaceVertices(&Target.Transform.Get(), &Target.Parent.Get(), &Target.BoneMap.Get(), &Target.Vertex.Get(), 0, Target.Vertex.Num(), ComponentSpaceTargetVertices)
335   Объявляет — TArray<FVector> ComponentSpaceVertices;
336   Вызывает BuildComponentSpaceVertices(&Sample.Transform.Get(), &Sample.Parent.Get(), &Sample.BoneMap.Get(), &Sample.Vertex.Get(), 0, Sample.Vertex.Num(), ComponentSpaceVertices)
339   Объявляет — Chaos::FReal SphereRadius = Chaos::FReal(EdgeMultiplier * FMath::Max( MaxEdgeLength(ComponentSpaceTargetVertices, Target.Indices.Get(), 0, 0, Target.Indices.Num()), MaxEdgeLength(ComponentSpaceVertices, Sample.Indices.Get(), 0, 0, Sample.Indices.Num())));
342   Объявляет — TUniquePtr<UE::Private::BVH> VertexBVH(BuildParticleSphereBVH(ComponentSpaceTargetVertices, SphereRadius));
344   Цикл — for (int32 i = 0; i < Sample.Indices.Num(); i++)
346     Объявляет — FIntVector3 Triangle = Sample.Indices[i];
347     Если (TriangleHasWeightsToTransfer(Triangle, *FloatArray))
349       Объявляет — TArray<int32> TargetVertexIntersection({});
350       Вызывает TriangleToVertexIntersections(*VertexBVH, ComponentSpaceVertices, Triangle, TargetVertexIntersection)
352       Цикл — for (int32 j = 0; j < TargetVertexIntersection.Num(); j++)
354         Объявляет — Chaos::TVector<float, 3> Bary, TriPos0(ComponentSpaceVertices[Sample.Indices[i][0]]), TriPos1(ComponentSpaceVertices[Sample.Indices[i][1]]), TriPos2(ComponentSpaceVertices[Sample.Indices[i][2]]), ParticlePos(ComponentSpaceTargetVertices[TargetVertexIntersection[j]]);
360         Объявляет — Chaos::TVector<Chaos::FRealSingle, 3> ClosestPoint = Chaos::FindClosestPointAndBaryOnTriangle(TriPos0, TriPos1, TriPos2, ParticlePos, Bary);
361         Объявляет — Chaos::FRealSingle CurrentDistance = (ParticlePos - ClosestPoint).Size();
362         Объявляет — float TriRadius = FalloffThreshold * MaxEdgeLength(ComponentSpaceVertices, Sample.Indices.Get(), 0, i, 1);
363         Объявляет — float FalloffScale = CalculateFalloffScale(Falloff, TriRadius, CurrentDistance);
364         Если (!FMath::IsNearlyZero(FalloffScale))
366           Объявляет — int32 TargetIndex = TargetVertexIntersection[j];
367           Если (ensure(0 <= TargetIndex && TargetIndex < TargetFloatArray->Num()))
369             Объявляет — float Value = 0.f;
370             Цикл — for (int32 k = 0; k < 3; k++)
372               Обновляет Value операцией += с FalloffScale * (Bary[k] * (*FloatArray)[Sample.Indices[i][k]])
374             Записывает в (*TargetFloatArray)[TargetIndex] значение FMath::Max((*TargetFloatArray)[TargetIndex], Value)
```

<a id="sym-247475"></a>

## FGeometryCollectionTransferVertexScalarAttributeNode::MaxEdgeLength

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionDepNodes/Private/Dataflow/GeometryCollectionTransferVertexScalarAttributeDepNode.cpp, строка 384 · function

```
float FGeometryCollectionTransferVertexScalarAttributeNode::MaxEdgeLength(TArray<FVector> & Vert,const TManagedArray<FIntVector3> & Tri,int VertexOffset,int TriStart,int TriCount)
```

AST · строки 384–409

```
386 Объявляет — auto TriInRange = [](const FIntVector3& T, int Max) { for (int k = 0; k < 3; k++) { if (ensure(0 <= T[k] && T[k] < Max)) { return true; } } return false; };
397 Объявляет — float Max = 0;
398 Объявляет — int TriStop = TriStart + TriCount;
399 Цикл — for (int i = TriStart; i < TriStop; i++)
401   Если (TriInRange(Tri[i] - FIntVector3(VertexOffset), Vert.Num()))
403     Записывает в Max значение FMath::Max(Max, FVector3f(Vert[Tri[i][0] - VertexOffset] - Vert[Tri[i][1] - VertexOffset]).SquaredLength())
404     Записывает в Max значение FMath::Max(Max, FVector3f(Vert[Tri[i][0] - VertexOffset] - Vert[Tri[i][2] - VertexOffset]).SquaredLength())
405     Записывает в Max значение FMath::Max(Max, FVector3f(Vert[Tri[i][1] - VertexOffset] - Vert[Tri[i][2] - VertexOffset]).SquaredLength())
408 Возвращает FMath::Sqrt(Max)
```

<a id="sym-247476"></a>

## FGeometryCollectionTransferVertexScalarAttributeNode::MaxEdgeLength::__anon08b333c20302

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionDepNodes/Private/Dataflow/GeometryCollectionTransferVertexScalarAttributeDepNode.cpp, строка 386 · function

```
FGeometryCollectionTransferVertexScalarAttributeNode::MaxEdgeLength::__anon08b333c20302(const FIntVector3& T, int Max)
```

Лямбда AST · строки 386–395

```
386 Захват лямбды — []
387 Цикл — for (int k = 0; k < 3; k++)
389   Если (ensure(0 <= T[k] && T[k] < Max))
391     Возвращает true
394 Возвращает false
```

<a id="sym-247477"></a>

## FGeometryCollectionTransferVertexScalarAttributeNode::BuildComponentSpaceVertices

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionDepNodes/Private/Dataflow/GeometryCollectionTransferVertexScalarAttributeDepNode.cpp, строка 411 · function

```
void FGeometryCollectionTransferVertexScalarAttributeNode::BuildComponentSpaceVertices(const TManagedArray<FTransform3f> * LocalSpaceTransform,const TManagedArray<int32> * Parent,const TManagedArray<int32> * BoneMapArray,const TManagedArray<FVector3f> * VertexArray,int32 Start,int32 Count,TArray<FVector> & ComponentSpaceVertices)
```

AST · строки 411–430

```
414 Объявляет — TArray<FTransform> ComponentTransform;
415 Вызывает GeometryCollectionAlgo::GlobalMatrices(*LocalSpaceTransform, *Parent, ComponentTransform)
417 Вызывает ComponentSpaceVertices.SetNumUninitialized(Count)
418 Цикл — for (int i = 0; i < Count; i++)
420   Объявляет — int j = i + Start;
421   Если (0 < (*BoneMapArray)[i] && (*BoneMapArray)[i] < ComponentTransform.Num())
423     Записывает в ComponentSpaceVertices[i] значение ComponentTransform[(*BoneMapArray)[j]].TransformPosition(FVector((*VertexArray)[j]))
425   Иначе
427     Записывает в ComponentSpaceVertices[i] значение FVector((*VertexArray)[j])
```

<a id="sym-247478"></a>

## FGeometryCollectionTransferVertexScalarAttributeNode::BuildParticleSphereBVH

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionDepNodes/Private/Dataflow/GeometryCollectionTransferVertexScalarAttributeDepNode.cpp, строка 432 · function

```
UE::Private::BVH * FGeometryCollectionTransferVertexScalarAttributeNode::BuildParticleSphereBVH(const TArray<FVector> & Vertices,float Radius)
```

AST · строки 432–448

```
434 Объявляет — TArray<Chaos::FSphere*> VertexSpherePtrs;
435 Объявляет — TArray<Chaos::FSphere> VertexSpheres;
437 Вызывает VertexSpheres.Init(Chaos::FSphere(Chaos::TVec3<Chaos::FReal>(0), Radius), Vertices.Num())
438 Вызывает VertexSpherePtrs.SetNum(Vertices.Num())
440 Цикл — for (int32 i = 0; i < Vertices.Num(); i++)
442   Объявляет — Chaos::TVec3<Chaos::FReal> SphereCenter(Vertices[i]);
443   Объявляет — Chaos::FSphere VertexSphere(SphereCenter, Radius);
444   Записывает в VertexSpheres[i] значение Chaos::FSphere(SphereCenter, Radius)
445   Записывает в VertexSpherePtrs[i] значение &VertexSpheres[i]
447 Возвращает new UE::Private::BVH(VertexSpherePtrs)
```

<a id="sym-247479"></a>

## FGeometryCollectionTransferVertexScalarAttributeNode::TriangleHasWeightsToTransfer

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionDepNodes/Private/Dataflow/GeometryCollectionTransferVertexScalarAttributeDepNode.cpp, строка 450 · function

```
bool FGeometryCollectionTransferVertexScalarAttributeNode::TriangleHasWeightsToTransfer(const FIntVector3 & T,const TManagedArray<float> & F)
```

AST · строки 450–453

```
452 Возвращает !FMath::IsNearlyZero((F[T[0]] + F[T[1]] + F[T[2]]))
```

<a id="sym-247480"></a>

## FGeometryCollectionTransferVertexScalarAttributeNode::TriangleToVertexIntersections

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionDepNodes/Private/Dataflow/GeometryCollectionTransferVertexScalarAttributeDepNode.cpp, строка 455 · function

```
void FGeometryCollectionTransferVertexScalarAttributeNode::TriangleToVertexIntersections(UE::Private::BVH & VertexBVH,const TArray<FVector> & ComponentSpaceVertices,const FIntVector3 & Triangle,TArray<int32> & OutTargetVertexIntersection)
```

AST · строки 455–475

```
458 Вызывает OutTargetVertexIntersection.Empty()
460 Объявляет — TArray<int32> TargetVertexIntersection0 = VertexBVH.FindAllIntersections(ComponentSpaceVertices[Triangle[0]]);
461 Объявляет — TArray<int32> TargetVertexIntersection1 = VertexBVH.FindAllIntersections(ComponentSpaceVertices[Triangle[1]]);
462 Объявляет — TArray<int32> TargetVertexIntersection2 = VertexBVH.FindAllIntersections(ComponentSpaceVertices[Triangle[2]]);
463 Вызывает TargetVertexIntersection0.Sort()
464 Вызывает TargetVertexIntersection1.Sort()
465 Вызывает TargetVertexIntersection2.Sort()
467 Цикл — for (int32 k = 0; k < TargetVertexIntersection0.Num(); k++)
469   Если (TargetVertexIntersection1.Contains(TargetVertexIntersection0[k]) && TargetVertexIntersection2.Contains(TargetVertexIntersection0[k]))
472     Вызывает OutTargetVertexIntersection.Emplace(TargetVertexIntersection0[k])
```

<a id="sym-247481"></a>

## FGeometryCollectionTransferVertexScalarAttributeNode::CalculateFalloffScale

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionDepNodes/Private/Dataflow/GeometryCollectionTransferVertexScalarAttributeDepNode.cpp, строка 478 · function

```
float FGeometryCollectionTransferVertexScalarAttributeNode::CalculateFalloffScale(EDataflowTransferNodeFalloff FalloffSetting,float Threshold,float Distance)
```

AST · строки 478–493

```
480 Объявляет — float Denominator = 1.0;
481 Если (Distance > Threshold && !FMath::IsNearlyZero(Threshold))
483   Записывает в Denominator значение Distance / Threshold
485 Выбор ветви — switch (FalloffSetting)
487   Ветка EDataflowTransferNodeFalloff::Dataflow_Transfer_Linear
488     Возвращает 1. / Denominator
489   Ветка EDataflowTransferNodeFalloff::Dataflow_Transfer_Squared
490     Возвращает 1. / FMath::Square(Denominator)
492 Возвращает 1.0
```

<a id="sym-247482"></a>

## FGeometryCollectionTransferVertexScalarAttributeNode::FGeometryCollectionTransferVertexScalarAttributeNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionDepNodes/Private/Dataflow/GeometryCollectionTransferVertexScalarAttributeDepNode.h, строка 117 · function

```
FGeometryCollectionTransferVertexScalarAttributeNode::FGeometryCollectionTransferVertexScalarAttributeNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 117–126

```
118 Инициализирует — : FDataflowNode(InParam, InGuid)
120 Вызывает RegisterInputConnection(&Collection)
121 Вызывает RegisterInputConnection(&FromCollection)
122 Вызывает RegisterInputConnection(&AttributeKey)
124 Вызывает RegisterOutputConnection(&Collection, &Collection)
125 Вызывает RegisterOutputConnection(&AttributeKey, &AttributeKey)
```

<a id="sym-247483"></a>

## FGeometryCollectionTransferVertexScalarAttributeNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionDepNodes/Private/Dataflow/GeometryCollectionTransferVertexScalarAttributeDepNode.h, строка 130 · prototype

```
void FGeometryCollectionTransferVertexScalarAttributeNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0248.md#sym-247469)

<a id="sym-247484"></a>

## FGeometryCollectionTransferVertexScalarAttributeNode::FindSourceToTargetGeometryMap

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionDepNodes/Private/Dataflow/GeometryCollectionTransferVertexScalarAttributeDepNode.h, строка 136 · prototype

```
TArray<FIntVector2> FGeometryCollectionTransferVertexScalarAttributeNode::FindSourceToTargetGeometryMap(const FManagedArrayCollection & SourceCollection,const FManagedArrayCollection & TargetCollection) const
```

[Разбор связанной реализации](symbols-0248.md#sym-247470)

Комментарий исходника

```

private helpers
```

<a id="sym-247485"></a>

## FGeometryCollectionTransferVertexScalarAttributeNode::PairedGeometryTransfer

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionDepNodes/Private/Dataflow/GeometryCollectionTransferVertexScalarAttributeDepNode.h, строка 137 · prototype

```
void FGeometryCollectionTransferVertexScalarAttributeNode::PairedGeometryTransfer(FCollectionAttributeKey Key,const TArray<FIntVector2> & PairedGeometry,const UE::Private::FTransferFacade & Sample,UE::Private::FTransferFacade & Target,TManagedArray<float> * TargetFloatArray) const
```

[Разбор связанной реализации](symbols-0248.md#sym-247471)

<a id="sym-247486"></a>

## FGeometryCollectionTransferVertexScalarAttributeNode::NearestVertexTransfer

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionDepNodes/Private/Dataflow/GeometryCollectionTransferVertexScalarAttributeDepNode.h, строка 138 · prototype

```
void FGeometryCollectionTransferVertexScalarAttributeNode::NearestVertexTransfer(FCollectionAttributeKey Key,const UE::Private::FTransferFacade & Sample,UE::Private::FTransferFacade & Target,TManagedArray<float> * TargetFloatArray) const
```

[Разбор связанной реализации](symbols-0248.md#sym-247474)

<a id="sym-247487"></a>

## FGeometryCollectionTransferVertexScalarAttributeNode::MaxEdgeLength

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionDepNodes/Private/Dataflow/GeometryCollectionTransferVertexScalarAttributeDepNode.h, строка 139 · prototype

```
float FGeometryCollectionTransferVertexScalarAttributeNode::MaxEdgeLength(TArray<FVector> & Vert,const TManagedArray<FIntVector3> & Tri,int VertexOFfset,int TriStart,int TriCount)
```

[Разбор связанной реализации](symbols-0248.md#sym-247475)

<a id="sym-247488"></a>

## FGeometryCollectionTransferVertexScalarAttributeNode::BuildComponentSpaceVertices

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionDepNodes/Private/Dataflow/GeometryCollectionTransferVertexScalarAttributeDepNode.h, строка 140 · prototype

```
void FGeometryCollectionTransferVertexScalarAttributeNode::BuildComponentSpaceVertices(const TManagedArray<FTransform3f> * LocalSpaceTransform,const TManagedArray<int32> * Parent,const TManagedArray<int32> * BoneMapArray,const TManagedArray<FVector3f> * VertexArray,int32 Start,int32 Count,TArray<FVector> & ComponentSpaceVertices)
```

[Разбор связанной реализации](symbols-0248.md#sym-247477)

<a id="sym-247489"></a>

## FGeometryCollectionTransferVertexScalarAttributeNode::BuildParticleSphereBVH

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionDepNodes/Private/Dataflow/GeometryCollectionTransferVertexScalarAttributeDepNode.h, строка 141 · prototype

```
UE::Private::BVH * FGeometryCollectionTransferVertexScalarAttributeNode::BuildParticleSphereBVH(const TArray<FVector> & Vertices,float Radius)
```

[Разбор связанной реализации](symbols-0248.md#sym-247478)

<a id="sym-247490"></a>

## FGeometryCollectionTransferVertexScalarAttributeNode::TriangleHasWeightsToTransfer

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionDepNodes/Private/Dataflow/GeometryCollectionTransferVertexScalarAttributeDepNode.h, строка 142 · prototype

```
bool FGeometryCollectionTransferVertexScalarAttributeNode::TriangleHasWeightsToTransfer(const FIntVector3 & T,const TManagedArray<float> & F)
```

[Разбор связанной реализации](symbols-0248.md#sym-247479)

<a id="sym-247491"></a>

## FGeometryCollectionTransferVertexScalarAttributeNode::TriangleToVertexIntersections

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionDepNodes/Private/Dataflow/GeometryCollectionTransferVertexScalarAttributeDepNode.h, строка 143 · prototype

```
void FGeometryCollectionTransferVertexScalarAttributeNode::TriangleToVertexIntersections(UE::Private::BVH & VertexBVH,const TArray<FVector> & ComponentSpaceVertices,const FIntVector3 & Triangle,TArray<int32> & OutTargetVertexIntersection)
```

[Разбор связанной реализации](symbols-0248.md#sym-247480)

<a id="sym-247492"></a>

## FGeometryCollectionTransferVertexScalarAttributeNode::CalculateFalloffScale

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionDepNodes/Private/Dataflow/GeometryCollectionTransferVertexScalarAttributeDepNode.h, строка 144 · prototype

```
float FGeometryCollectionTransferVertexScalarAttributeNode::CalculateFalloffScale(EDataflowTransferNodeFalloff FalloffSetting,float Threshold,float Distance)
```

[Разбор связанной реализации](symbols-0248.md#sym-247481)

<a id="sym-247493"></a>

## FSetVertexColorInCollectionFromFloatArrayDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionDepNodes/Private/Dataflow/SetVertexColorFromFloatArrayDepNode.cpp, строка 9 · function

```
void FSetVertexColorInCollectionFromFloatArrayDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 9–31

```
11 Если (Out->IsA<FManagedArrayCollection>(&Collection))
13   Объявляет — FManagedArrayCollection InCollection = GetValue<FManagedArrayCollection>(Context, &Collection);
14   Объявляет — const TArray<float>& InFloatArray = GetValue<TArray<float>>(Context, &FloatArray);
16   Объявляет — const int32 NumVertices = InCollection.NumElements(FGeometryCollection::VerticesGroup);
18   Если (InFloatArray.Num() == NumVertices)
20     Если (TManagedArray<FLinearColor>* VertexColors = InCollection.FindAttribute<FLinearColor>("Color", FGeometryCollection::VerticesGroup))
22       Цикл — for (int32 Idx = 0; Idx < NumVertices; ++Idx)
24         Записывает в (*VertexColors)[Idx] значение FLinearColor(Scale * InFloatArray[Idx], Scale * InFloatArray[Idx], Scale * InFloatArray[Idx])
29   Вызывает SetValue(Context, MoveTemp(InCollection), &Collection)
```

<a id="sym-247494"></a>

## FSetVertexColorInCollectionFromFloatArrayDataflowNode::FSetVertexColorInCollectionFromFloatArrayDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionDepNodes/Private/Dataflow/SetVertexColorFromFloatArrayDepNode.h, строка 32 · function

```
FSetVertexColorInCollectionFromFloatArrayDataflowNode::FSetVertexColorInCollectionFromFloatArrayDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 32–38

```
33 Инициализирует — : FDataflowNode(InParam, InGuid)
35 Вызывает RegisterInputConnection(&Collection)
36 Вызывает RegisterInputConnection(&FloatArray)
37 Вызывает RegisterOutputConnection(&Collection, &Collection)
```

<a id="sym-247495"></a>

## FSetVertexColorInCollectionFromFloatArrayDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionDepNodes/Private/Dataflow/SetVertexColorFromFloatArrayDepNode.h, строка 40 · prototype

```
void FSetVertexColorInCollectionFromFloatArrayDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0248.md#sym-247493)

<a id="sym-247496"></a>

## FSetVertexColorInCollectionFromVertexSelectionDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionDepNodes/Private/Dataflow/SetVertexColorFromVertexSelectionDepNode.cpp, строка 7 · function

```
void FSetVertexColorInCollectionFromVertexSelectionDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 7–37

```
9 Если (Out->IsA<FManagedArrayCollection>(&Collection))
11   Объявляет — FManagedArrayCollection InCollection = GetValue<FManagedArrayCollection>(Context, &Collection);
12   Объявляет — const FDataflowVertexSelection& InVertexSelection = GetValue<FDataflowVertexSelection>(Context, &VertexSelection);
14   Если (InCollection.NumElements(FGeometryCollection::VerticesGroup) == InVertexSelection.Num())
16     Объявляет — const int32 NumVertices = InCollection.NumElements(FGeometryCollection::VerticesGroup);
19     Если (TManagedArray<FLinearColor>* VertexColors = InCollection.FindAttribute<FLinearColor>("Color", FGeometryCollection::VerticesGroup))
21       Цикл — for (int32 Idx = 0; Idx < NumVertices; ++Idx)
23         Если (InVertexSelection.IsSelected(Idx))
25           Записывает в (*VertexColors)[Idx] значение SelectedColor
27         Иначе
29           Записывает в (*VertexColors)[Idx] значение NonSelectedColor
35   Вызывает SetValue(Context, MoveTemp(InCollection), &Collection)
```

<a id="sym-247497"></a>

## FSetVertexColorInCollectionFromVertexSelectionDataflowNode::FSetVertexColorInCollectionFromVertexSelectionDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionDepNodes/Private/Dataflow/SetVertexColorFromVertexSelectionDepNode.h, строка 36 · function

```
FSetVertexColorInCollectionFromVertexSelectionDataflowNode::FSetVertexColorInCollectionFromVertexSelectionDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 36–42

```
37 Инициализирует — : FDataflowNode(InParam, InGuid)
39 Вызывает RegisterInputConnection(&Collection)
40 Вызывает RegisterInputConnection(&VertexSelection)
41 Вызывает RegisterOutputConnection(&Collection, &Collection)
```

<a id="sym-247498"></a>

## FSetVertexColorInCollectionFromVertexSelectionDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionDepNodes/Private/Dataflow/SetVertexColorFromVertexSelectionDepNode.h, строка 44 · prototype

```
void FSetVertexColorInCollectionFromVertexSelectionDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0248.md#sym-247496)

<a id="sym-247499"></a>

## IGeometryCollectionDepNodesPlugin::StartupModule

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionDepNodes/Public/Dataflow/GeometryCollectionDepNodesPlugin.h, строка 15 · prototype

```
void IGeometryCollectionDepNodesPlugin::StartupModule()
```

[Разбор связанной реализации](symbols-0248.md#sym-247462)

<a id="sym-247500"></a>

## IGeometryCollectionDepNodesPlugin::ShutdownModule

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionDepNodes/Public/Dataflow/GeometryCollectionDepNodesPlugin.h, строка 16 · prototype

```
void IGeometryCollectionDepNodesPlugin::ShutdownModule()
```

[Разбор связанной реализации](symbols-0248.md#sym-247463)

<a id="sym-247501"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/ActorFactoryGeometryCollection.cpp, строка 18 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogGeometryCollectionFactories,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-247502"></a>

## UActorFactoryGeometryCollection::UActorFactoryGeometryCollection

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/ActorFactoryGeometryCollection.cpp, строка 23 · function

```
UActorFactoryGeometryCollection::UActorFactoryGeometryCollection(const FObjectInitializer & ObjectInitializer)
```

AST · строки 23–28

```
24 Инициализирует — : Super(ObjectInitializer)
26 Записывает в DisplayName значение LOCTEXT("GeometryCollectionDisplayName", "GeometryCollection")
27 Записывает в NewActorClass значение AGeometryCollectionActor::StaticClass()
```

<a id="sym-247503"></a>

## UActorFactoryGeometryCollection::CanCreateActorFrom

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/ActorFactoryGeometryCollection.cpp, строка 30 · function

```
bool UActorFactoryGeometryCollection::CanCreateActorFrom(const FAssetData & AssetData,FText & OutErrorMsg)
```

AST · строки 30–39

```
32 Если (!AssetData.IsValid() || !AssetData.IsInstanceOf(UGeometryCollection::StaticClass()))
34   Записывает в OutErrorMsg значение NSLOCTEXT("CanCreateActor", "NoGeometryCollectionSpecified", "No GeometryCollection mesh was specified.")
35   Возвращает false
38 Возвращает true
```

<a id="sym-247504"></a>

## UActorFactoryGeometryCollection::PostSpawnActor

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/ActorFactoryGeometryCollection.cpp, строка 41 · function

```
void UActorFactoryGeometryCollection::PostSpawnActor(UObject * Asset,AActor * NewActor)
```

AST · строки 41–65

```
43 Вызывает Super::PostSpawnActor(Asset, NewActor)
45 Объявляет — UGeometryCollection* GeometryCollection = CastChecked<UGeometryCollection>(Asset);
46 Объявляет — AGeometryCollectionActor* NewGeometryCollectionActor = CastChecked<AGeometryCollectionActor>(NewActor);
49 Вызывает NewGeometryCollectionActor->GetGeometryCollectionComponent()->UnregisterComponent()
52 Вызывает NewGeometryCollectionActor->GetGeometryCollectionComponent()->SetRestCollection(GeometryCollection)
55 Записывает в NewGeometryCollectionActor->GetGeometryCollectionComponent()->EnableClustering значение GeometryCollection->EnableClustering
56 Записывает в NewGeometryCollectionActor->GetGeometryCollectionComponent()->ClusterGroupIndex значение GeometryCollection->ClusterGroupIndex
57 Записывает в NewGeometryCollectionActor->GetGeometryCollectionComponent()->MaxClusterLevel значение GeometryCollection->MaxClusterLevel
58 Если (GeometryCollection->PhysicsMaterial == nullptr)
60   Вызывает NewGeometryCollectionActor->GetGeometryCollectionComponent()->SetPhysMaterialOverride(GEngine->DefaultDestructiblePhysMaterial)
64 Вызывает NewGeometryCollectionActor->GetGeometryCollectionComponent()->RegisterComponent()
```

<a id="sym-247505"></a>

## UActorFactoryGeometryCollection::PostSpawnActor

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/ActorFactoryGeometryCollection.h, строка 20 · prototype

```
void UActorFactoryGeometryCollection::PostSpawnActor(UObject * Asset,AActor * NewActor)
```

[Разбор связанной реализации](symbols-0248.md#sym-247504)

Комментарий исходника

```
~ Begin UActorFactory Interface
```

<a id="sym-247506"></a>

## UActorFactoryGeometryCollection::CanCreateActorFrom

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/ActorFactoryGeometryCollection.h, строка 21 · prototype

```
bool UActorFactoryGeometryCollection::CanCreateActorFrom(const FAssetData & AssetData,FText & OutErrorMsg)
```

[Разбор связанной реализации](symbols-0248.md#sym-247503)

<a id="sym-247507"></a>

## UAssetDefinition_GeometryCollection::GetAssetDisplayName

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/AssetDefinition_GeometryCollection.cpp, строка 40 · function

```
FText UAssetDefinition_GeometryCollection::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_GeometryCollection", "Geometry Collection". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_GeometryCollection", "Geometry Collection")
```

<a id="sym-247508"></a>

## UAssetDefinition_GeometryCollection::GetAssetClass

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/AssetDefinition_GeometryCollection.cpp, строка 45 · function

```
TSoftClassPtr<UObject> UAssetDefinition_GeometryCollection::GetAssetClass() const
```

Возвращает результат UGeometryCollection::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает UGeometryCollection::StaticClass()
```

<a id="sym-247509"></a>

## UAssetDefinition_GeometryCollection::GetAssetColor

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/AssetDefinition_GeometryCollection.cpp, строка 50 · function

```
FLinearColor UAssetDefinition_GeometryCollection::GetAssetColor() const
```

AST · строки 50–53

```
52 Возвращает UE::GeometryCollection::FColorScheme::Asset
```

<a id="sym-247510"></a>

## UAssetDefinition_GeometryCollection::GetAssetCategories

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/AssetDefinition_GeometryCollection.cpp, строка 55 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_GeometryCollection::GetAssetCategories() const
```

AST · строки 55–62

```
57 Объявляет — static const TArray<FAssetCategoryPath> Categories = { FAssetCategoryPath(EAssetCategoryPaths::Physics, LOCTEXT("GeometryCollection_SubMenu", "Geometry Collection"), ECategoryMenuType::Section) };
61 Возвращает Categories
```

<a id="sym-247511"></a>

## UAssetDefinition_GeometryCollection::LoadThumbnailInfo

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/AssetDefinition_GeometryCollection.cpp, строка 64 · function

```
UThumbnailInfo * UAssetDefinition_GeometryCollection::LoadThumbnailInfo(const FAssetData & InAsset) const
```

AST · строки 64–67

```
66 Возвращает UE::Editor::FindOrCreateThumbnailInfo(InAsset.GetAsset(), USceneThumbnailInfo::StaticClass())
```

<a id="sym-247512"></a>

## UAssetDefinition_GeometryCollection::GetAssetOpenSupport

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/AssetDefinition_GeometryCollection.cpp, строка 69 · function

```
FAssetOpenSupport UAssetDefinition_GeometryCollection::GetAssetOpenSupport(const FAssetOpenSupportArgs & OpenSupportArgs) const
```

AST · строки 69–76

```
71 Если (bCanEditGeometryCollection)
73   Возвращает Super::GetAssetOpenSupport(OpenSupportArgs)
75 Возвращает FAssetOpenSupport(EAssetOpenMethod::View, false)
```

<a id="sym-247513"></a>

## UAssetDefinition_GeometryCollection::OpenAssets

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/AssetDefinition_GeometryCollection.cpp, строка 79 · function

```
EAssetCommandResult UAssetDefinition_GeometryCollection::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 79–118

```
81 Объявляет — TArray<UGeometryCollection*> GeometryCollectionObjects = OpenArgs.LoadObjects<UGeometryCollection>();
84 Вызывает ensure(GeometryCollectionObjects.Num() == 0 || GeometryCollectionObjects.Num() == 1)
85 Если (GeometryCollectionObjects.Num() == 1)
88   Если (UGeometryCollection* const GeometryCollection = Cast<UGeometryCollection>(GeometryCollectionObjects[0]))
90     Если (FDataflowEditorToolkit::HasDataflowAsset(GeometryCollection))
92       Объявляет — UAssetEditorSubsystem* const AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>();
94       Объявляет — UDataflowEditor* const AssetEditor = NewObject<UDataflowEditor>(AssetEditorSubsystem, NAME_None, RF_Transient);
96       Если (UDataflowSimulationSettings* SimulationSettings = NewObject<UDataflowSimulationSettings>())
98         Записывает в SimulationSettings->bIsSimulationPlayingByDefault значение false
99         Записывает в SimulationSettings->bIsAsyncCachingSupported значение false
100         Записывает в SimulationSettings->bIsAsyncCachingEnabledByDefault значение false
101         Вызывает AssetEditor->AddEditorSettings(SimulationSettings)
104       Вызывает AssetEditor->RegisterToolCategories({"General"})
106       Объявляет — const TSubclassOf<AActor> ActorClass = StaticLoadClass(AActor::StaticClass(), nullptr, TEXT("/GeometryCollectionPlugin/BP_GeometryCollectionPreview.BP_GeometryCollectionPreview_C"), nullptr, LOAD_None, nullptr);
108       Вызывает AssetEditor->Initialize({ GeometryCollection }, ActorClass)
109       Возвращает EAssetCommandResult::Handled
112     Вызывает FSimpleAssetEditor::CreateEditor(EToolkitMode::Standalone, OpenArgs.ToolkitHost, GeometryCollection)
113     Возвращает EAssetCommandResult::Handled
117 Возвращает EAssetCommandResult::Unhandled
```

<a id="sym-247514"></a>

## MenuExtension_GeometryCollection::GetOrCreateAsset

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/AssetDefinition_GeometryCollection.cpp, строка 126 · function

```
T * MenuExtension_GeometryCollection::GetOrCreateAsset(const FString Path,FString Name)
```

AST · строки 126–153

```
128 Объявляет — const FString AssetPath = FPaths::Combine(Path, Name);
129 Если (UEditorAssetLibrary::DoesAssetExist(AssetPath))
131   Если (T* ExistingObject = Cast<T>(UEditorAssetLibrary::LoadAsset(AssetPath)))
133     Возвращает ExistingObject
137 Объявляет — FString UniqueAssetName;
138 Объявляет — FString UniquePackageName;
139 Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools");
140 Вызывает AssetToolsModule.Get().CreateUniqueAssetName(AssetPath, TEXT(""), UniquePackageName, UniqueAssetName)
143 Объявляет — UObject* OuterForAsset = CreatePackage(*UniquePackageName);
146 Объявляет — T* NewAsset = NewObject<T>(OuterForAsset, T::StaticClass(), *UniqueAssetName, RF_Public | RF_Standalone | RF_Transactional);
147 Если (NewAsset)
149   Вызывает FAssetRegistryModule::AssetCreated(NewAsset)
150   Вызывает NewAsset->Modify()
152 Возвращает NewAsset
```

<a id="sym-247515"></a>

## MenuExtension_GeometryCollection::ExecuteExportToSkeletalMesh

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/AssetDefinition_GeometryCollection.cpp, строка 155 · function

```
void MenuExtension_GeometryCollection::ExecuteExportToSkeletalMesh(const FToolMenuContext & InContext)
```

AST · строки 155–205

```
157 Объявляет — const FAssetToolsModule& AssetToolsModule = FModuleManager::Get().LoadModuleChecked<FAssetToolsModule>("AssetTools");
159 Если (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext))
161   Объявляет — TArray<UGeometryCollection*> GeometryCollections = Context->LoadSelectedObjects<UGeometryCollection>();
162   Если (!GeometryCollections.IsEmpty())
164     Перебор — for (const UGeometryCollection* GeometryCollection : GeometryCollections)
166       Если (GeometryCollection)
169         Если (UPackage* AssetOuterPackage = Cast<UPackage>(GeometryCollection->GetOuter()))
171           Объявляет — FString AssetPackageName = AssetOuterPackage->GetName();
172           Объявляет — FString AssetFolderPath = FPackageName::GetLongPackagePath(AssetPackageName);
173           Объявляет — FString AssetBaseName = FPaths::GetBaseFilename(AssetPackageName);
174           Вызывает AssetBaseName.RemoveFromStart(TEXT("GC_"))
176           Объявляет — FString SkeletalMeshAssetName = FString::Printf(TEXT("SK_%s"), *AssetBaseName);
177           Объявляет — FString SkeletonAssetName = FString::Printf(TEXT("SKEL_%s"), *AssetBaseName);
179           Объявляет — USkeletalMesh* SkeletalMesh = GetOrCreateAsset<USkeletalMesh>(AssetFolderPath, SkeletalMeshAssetName);
180           Объявляет — USkeleton* Skeleton = GetOrCreateAsset<USkeleton>(AssetFolderPath, SkeletonAssetName);
182           Если (SkeletalMesh && Skeleton)
185             Если (GeometryCollection->GetGeometryCollection())
187               Вызывает FGeometryCollectionEngineConversion::ConvertCollectionToSkeletalMesh(*GeometryCollection->GetGeometryCollection(), GeometryCollection->Materials, *SkeletalMesh, *Skeleton)
190             Вызывает SkeletalMesh->PostEditChange()
191             Вызывает Skeleton->PostEditChange()
193             Вызывает SkeletalMesh->MarkPackageDirty()
194             Вызывает Skeleton->MarkPackageDirty()
196             Вызывает FAssetRegistryModule::AssetCreated(SkeletalMesh)
197             Вызывает FAssetRegistryModule::AssetCreated(Skeleton)
```

<a id="sym-247516"></a>

## MenuExtension_GeometryCollection::__anon1e3b77b90102

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/AssetDefinition_GeometryCollection.cpp, строка 208 · function

```
MenuExtension_GeometryCollection::__anon1e3b77b90102()
```

Лямбда AST · строки 208–225

```
207 Захват лямбды — []
209 Вызывает UToolMenus::RegisterStartupCallback( FSimpleMulticastDelegate::FDelegate::CreateLambda([]() { FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME); UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UGeometryCollection::StaticClass()); FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions"); { const TAttribute<FText> Label = LOCTEXT("ExportToSkeletalMesh_Label", "Export to SkeletalMesh"); const TAttribute<FText> ToolTip = LOCTEXT("ExportToSkeletalMesh_Tooltip", "Export the geometry collection to a skeletal mesh asset with the same name"); const TAttribute<FSlateIcon> Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.SkeletalMesh"); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteExportToSkeletalMesh); Section.AddMenuEntry("GeometryCollection_ConvertToSkeletalMesh", Label, ToolTip, Icon, UIAction); } }))
```

<a id="sym-247517"></a>

## MenuExtension_GeometryCollection::__anon1e3b77b90102::__anon1e3b77b90202

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/AssetDefinition_GeometryCollection.cpp, строка 211 · function

```
MenuExtension_GeometryCollection::__anon1e3b77b90102::__anon1e3b77b90202()
```

Лямбда AST · строки 211–224

```
210 Захват лямбды — []
212 Объявляет — FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME);
213 Объявляет — UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UGeometryCollection::StaticClass());
214 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions");
216 Объявляет — const TAttribute<FText> Label = LOCTEXT("ExportToSkeletalMesh_Label", "Export to SkeletalMesh");
217 Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("ExportToSkeletalMesh_Tooltip", "Export the geometry collection to a skeletal mesh asset with the same name");
218 Объявляет — const TAttribute<FSlateIcon> Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.SkeletalMesh");
220 Объявляет — FToolUIAction UIAction;
221 Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&ExecuteExportToSkeletalMesh)
222 Вызывает Section.AddMenuEntry("GeometryCollection_ConvertToSkeletalMesh", Label, ToolTip, Icon, UIAction)
```

<a id="sym-247518"></a>

## FGeomComponentCacheParametersCustomization::MakeInstance

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/DetailCustomizations/GeomComponentCacheCustomization.cpp, строка 21 · function

```
TSharedRef<IPropertyTypeCustomization> FGeomComponentCacheParametersCustomization::MakeInstance()
```

AST · строки 21–24

```
23 Возвращает MakeShared<FGeomComponentCacheParametersCustomization>()
```

<a id="sym-247519"></a>

## FGeomComponentCacheParametersCustomization::CustomizeHeader

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/DetailCustomizations/GeomComponentCacheCustomization.cpp, строка 26 · function

```
void FGeomComponentCacheParametersCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 26–32

```
28 Операция — HeaderRow.NameContent() [ PropertyHandle->CreatePropertyNameWidget() ]
```

<a id="sym-247520"></a>

## FGeomComponentCacheParametersCustomization::CustomizeChildren

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/DetailCustomizations/GeomComponentCacheCustomization.cpp, строка 34 · function

```
void FGeomComponentCacheParametersCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 34–211

```
36 Записывает в TargetCacheHandle значение PropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FGeomComponentCacheParameters, TargetCache))
38 Если (IPropertyHandle* HandlePtr = TargetCacheHandle.Get())
40   Вызывает HandlePtr->MarkHiddenByCustomization()
42   Объявляет — UObject* CachePtr = nullptr;
43   Вызывает HandlePtr->GetValue(CachePtr)
46   Объявляет — const ISlateStyle* Style = IGeometryCollectionEditorPlugin::GetEditorStyle();
47   Вызывает check(Style)
49   Объявляет — auto MessageVisibility = [this]() { UObject* CacheObject = nullptr; TargetCacheHandle->GetValue(CacheObject); return CacheObject ? EVisibility::Visible : EVisibility::Collapsed; };
57   Объявляет — auto GetBorderImage = [this, Style]() { UObject* CacheObject = nullptr; TargetCacheHandle->GetValue(CacheObject); const UGeometryCollection* Collection = GetCollection(); UGeometryCollectionCache* TypedCacheObject = Cast<UGeometryCollectionCache>(CacheObject); if(CacheObject && Collection) { bool bIdsMatch = false; bool bStatesMatch = false; CheckTagsMatch(Collection, TypedCacheObject, bIdsMatch, bStatesMatch); if(!bIdsMatch) { return Style->GetBrush("GeomCacheCompat.Error"); } if(!bStatesMatch) { return Style->GetBrush("GeomCacheCompat.Warning"); } } return Style->GetBrush("GeomCacheCompat.OK"); };
86   Объявляет — auto GetIcon = [this]() { UObject* CacheObject = nullptr; TargetCacheHandle->GetValue(CacheObject); const UGeometryCollection* Collection = GetCollection(); UGeometryCollectionCache* TypedCacheObject = Cast<UGeometryCollectionCache>(CacheObject); if(CacheObject && Collection) { bool bIdsMatch = false; bool bStatesMatch = false; CheckTagsMatch(Collection, TypedCacheObject, bIdsMatch, bStatesMatch); if(!bIdsMatch || !bStatesMatch) { return FEditorFontGlyphs::Exclamation_Triangle; } } return FEditorFontGlyphs::Check; };
110   Объявляет — auto GetMessageText = [this]() { UObject* CacheObject = nullptr; TargetCacheHandle->GetValue(CacheObject); const UGeometryCollection* Collection = GetCollection(); UGeometryCollectionCache* TypedCacheObject = Cast<UGeometryCollectionCache>(CacheObject); if(CacheObject && Collection) { bool bIdsMatch = false; bool bStatesMatch = false; CheckTagsMatch(Collection, TypedCacheObject, bIdsMatch, bStatesMatch); if(!bIdsMatch) { return LOCTEXT("Message_IdMismatch", "Cache incompatible, not valid for record or playback"); } if(!bStatesMatch) { return LOCTEXT("Message_StateMismatch", "Cache is stale, valid for record but not playback."); } // Everything matches return LOCTEXT("Message_Ok", "Cache valid for playback and record"); } return FText::GetEmpty(); };
142   Объявляет — auto IsEnabled = [this]() -> bool { return (GetCollection() != nullptr); };
147   Операция — ChildBuilder.AddCustomRow(LOCTEXT("TargetCache_Info", "Target Cache")) .WholeRowContent() [ SNew(SBorder) .Padding(6.0f) .BorderImage_Lambda(GetBorderImage) .Visibility_Lambda(MessageVisibility) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 4.0f, 0.0f) [ SNew(STextBlock) .TextStyle(*Style, "GeomCacheCompat.Font") .Font(FAppStyle::GetFontStyle("FontAwesome.10")) .Text_Lambda(GetIcon) ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .FillWidth(1.0f) [ SNew(STextBlock) .Text_Lambda(GetMessageText) .TextStyle(*Style, "GeomCacheCompat.Font") ] ] ]
178   Операция — ChildBuilder.AddCustomRow(LOCTEXT("TargetCache_RowName", "Target Cache")) .NameContent() [ HandlePtr->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SObjectPropertyEntryBox) .PropertyHandle(TargetCacheHandle) .AllowedClass(UGeometryCollectionCache::StaticClass()) .ThumbnailPool(CustomizationUtils.GetThumbnailPool()) .OnShouldFilterAsset(FOnShouldFilterAsset::CreateRaw(this, &FGeomComponentCacheParametersCustomization::ShouldFilterAsset)) .DisplayUseSelected(true) .DisplayBrowse(true) .IsEnabled_Lambda(IsEnabled) ]
196 Объявляет — uint32 NumChildren = 0;
197 Объявляет — FPropertyAccess::Result AccessResult = PropertyHandle->GetNumChildren(NumChildren);
199 Если (AccessResult != FPropertyAccess::Fail && NumChildren > 0)
201   Цикл — for(uint32 Index = 0; Index < NumChildren; ++Index)
203     Объявляет — TSharedPtr<IPropertyHandle> ChildHandle = PropertyHandle->GetChildHandle(Index);
205     Если (!ChildHandle->IsCustomized())
207       Вызывает ChildBuilder.AddProperty(ChildHandle.ToSharedRef())
```

<a id="sym-247521"></a>

## FGeomComponentCacheParametersCustomization::CustomizeChildren::__anonb09c034f0102

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/DetailCustomizations/GeomComponentCacheCustomization.cpp, строка 50 · function

```
FGeomComponentCacheParametersCustomization::CustomizeChildren::__anonb09c034f0102()
```

Лямбда AST · строки 50–55

```
49 Захват лямбды — [this]
51 Объявляет — UObject* CacheObject = nullptr;
52 Вызывает TargetCacheHandle->GetValue(CacheObject)
54 Возвращает CacheObject ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-247522"></a>

## FGeomComponentCacheParametersCustomization::CustomizeChildren::__anonb09c034f0202

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/DetailCustomizations/GeomComponentCacheCustomization.cpp, строка 58 · function

```
FGeomComponentCacheParametersCustomization::CustomizeChildren::__anonb09c034f0202()
```

Лямбда AST · строки 58–84

```
57 Захват лямбды — [this, Style]
59 Объявляет — UObject* CacheObject = nullptr;
60 Вызывает TargetCacheHandle->GetValue(CacheObject)
62 Объявляет — const UGeometryCollection* Collection = GetCollection();
63 Объявляет — UGeometryCollectionCache* TypedCacheObject = Cast<UGeometryCollectionCache>(CacheObject);
65 Если (CacheObject && Collection)
67   Объявляет — bool bIdsMatch = false;
68   Объявляет — bool bStatesMatch = false;
70   Вызывает CheckTagsMatch(Collection, TypedCacheObject, bIdsMatch, bStatesMatch)
72   Если (!bIdsMatch)
74     Возвращает Style->GetBrush("GeomCacheCompat.Error")
77   Если (!bStatesMatch)
79     Возвращает Style->GetBrush("GeomCacheCompat.Warning")
83 Возвращает Style->GetBrush("GeomCacheCompat.OK")
```

<a id="sym-247523"></a>

## FGeomComponentCacheParametersCustomization::CustomizeChildren::__anonb09c034f0302

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/DetailCustomizations/GeomComponentCacheCustomization.cpp, строка 87 · function

```
FGeomComponentCacheParametersCustomization::CustomizeChildren::__anonb09c034f0302()
```

Лямбда AST · строки 87–108

```
86 Захват лямбды — [this]
88 Объявляет — UObject* CacheObject = nullptr;
89 Вызывает TargetCacheHandle->GetValue(CacheObject)
91 Объявляет — const UGeometryCollection* Collection = GetCollection();
92 Объявляет — UGeometryCollectionCache* TypedCacheObject = Cast<UGeometryCollectionCache>(CacheObject);
94 Если (CacheObject && Collection)
96   Объявляет — bool bIdsMatch = false;
97   Объявляет — bool bStatesMatch = false;
99   Вызывает CheckTagsMatch(Collection, TypedCacheObject, bIdsMatch, bStatesMatch)
101   Если (!bIdsMatch || !bStatesMatch)
103     Возвращает FEditorFontGlyphs::Exclamation_Triangle
107 Возвращает FEditorFontGlyphs::Check
```

<a id="sym-247524"></a>

## FGeomComponentCacheParametersCustomization::CustomizeChildren::__anonb09c034f0402

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/DetailCustomizations/GeomComponentCacheCustomization.cpp, строка 111 · function

```
FGeomComponentCacheParametersCustomization::CustomizeChildren::__anonb09c034f0402()
```

Лямбда AST · строки 111–140

```
110 Захват лямбды — [this]
112 Объявляет — UObject* CacheObject = nullptr;
113 Вызывает TargetCacheHandle->GetValue(CacheObject)
115 Объявляет — const UGeometryCollection* Collection = GetCollection();
116 Объявляет — UGeometryCollectionCache* TypedCacheObject = Cast<UGeometryCollectionCache>(CacheObject);
118 Если (CacheObject && Collection)
120   Объявляет — bool bIdsMatch = false;
121   Объявляет — bool bStatesMatch = false;
123   Вызывает CheckTagsMatch(Collection, TypedCacheObject, bIdsMatch, bStatesMatch)
125   Если (!bIdsMatch)
127     Возвращает LOCTEXT("Message_IdMismatch", "Cache incompatible, not valid for record or playback")
130   Если (!bStatesMatch)
132     Возвращает LOCTEXT("Message_StateMismatch", "Cache is stale, valid for record but not playback.")
136   Возвращает LOCTEXT("Message_Ok", "Cache valid for playback and record")
139 Возвращает FText::GetEmpty()
```

<a id="sym-247525"></a>

## FGeomComponentCacheParametersCustomization::CustomizeChildren::__anonb09c034f0502

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/DetailCustomizations/GeomComponentCacheCustomization.cpp, строка 143 · function

```
bool FGeomComponentCacheParametersCustomization::CustomizeChildren::__anonb09c034f0502()
```

Лямбда AST · строки 143–145

```
142 Захват лямбды — [this]
144 Возвращает (GetCollection() != nullptr)
```

<a id="sym-247526"></a>

## FGeomComponentCacheParametersCustomization::AddReferencedObjects

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/DetailCustomizations/GeomComponentCacheCustomization.cpp, строка 213 · function

```
void FGeomComponentCacheParametersCustomization::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 213–220

```
215 Объявляет — auto* Collection = GetCollectionRef();
216 Если (Collection && *Collection)
218   Вызывает Collector.AddReferencedObject(*Collection)
```

<a id="sym-247527"></a>

## FGeomComponentCacheParametersCustomization::GetCollection

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/DetailCustomizations/GeomComponentCacheCustomization.cpp, строка 222 · function

```
const UGeometryCollection * FGeomComponentCacheParametersCustomization::GetCollection() const
```

AST · строки 222–226

```
224 Объявляет — auto Ref = GetCollectionRef();
225 Возвращает Ref ? *Ref : nullptr
```

<a id="sym-247528"></a>

## FGeomComponentCacheParametersCustomization::GetCollectionRef

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/DetailCustomizations/GeomComponentCacheCustomization.cpp, строка 228 · function

```
TObjectPtr<const UGeometryCollection> * FGeomComponentCacheParametersCustomization::GetCollectionRef() const
```

AST · строки 228–251

```
230 Если (!TargetCacheHandle.IsValid())
232   Возвращает nullptr
235 Если (IPropertyHandle* HandlePtr = TargetCacheHandle.Get())
238   Объявляет — TArray<UObject*> Outers;
239   Вызывает HandlePtr->GetOuterObjects(Outers)
241   Перебор — for(UObject* PotentialComponent : Outers)
243     Если (UGeometryCollectionComponent* AsTyped = Cast<UGeometryCollectionComponent>(PotentialComponent))
245       Возвращает &AsTyped->RestCollection
250 Возвращает nullptr
```

<a id="sym-247529"></a>

## FGeomComponentCacheParametersCustomization::ShouldFilterAsset

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/DetailCustomizations/GeomComponentCacheCustomization.cpp, строка 253 · function

```
bool FGeomComponentCacheParametersCustomization::ShouldFilterAsset(const FAssetData & InData) const
```

AST · строки 253–278

```
255 Объявляет — FString IdTagValue;
256 Объявляет — FString StateTagValue;
257 Вызывает InData.GetTagValue(UGeometryCollectionCache::TagName_IdGuid, IdTagValue)
258 Вызывает InData.GetTagValue(UGeometryCollectionCache::TagName_StateGuid, StateTagValue)
260 Объявляет — const UGeometryCollection* Collection = GetCollection();
262 Если (Collection && !IdTagValue.IsEmpty() && !StateTagValue.IsEmpty())
264   Объявляет — FGuid IdGuid;
265   Объявляет — FGuid StateGuid;
266   Вызывает FGuid::Parse(IdTagValue, IdGuid)
267   Вызывает FGuid::Parse(StateTagValue, StateGuid)
269   Если (Collection && IdGuid == Collection->GetIdGuid())
272     Возвращает false
277 Возвращает true
```

<a id="sym-247530"></a>

## FGeomComponentCacheParametersCustomization::CheckTagsMatch

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/DetailCustomizations/GeomComponentCacheCustomization.cpp, строка 280 · function

```
void FGeomComponentCacheParametersCustomization::CheckTagsMatch(const UGeometryCollection * InCollection,const UGeometryCollectionCache * InCache,bool & bOutIdsMatch,bool & bOutStatesMatch)
```

AST · строки 280–296

```
282 Вызывает check(InCollection && InCache)
284 Объявляет — FAssetData CacheAssetData(InCache);
285 Объявляет — FString IdGuidString;
287 Вызывает ensure(CacheAssetData.GetTagValue(UGeometryCollectionCache::TagName_IdGuid, IdGuidString))
289 Объявляет — FGuid EmbeddedIdGuid;
291 Объявляет — const bool bIdGuidValid = FGuid::Parse(IdGuidString, EmbeddedIdGuid);
292 Объявляет — const bool bStateGuidValid = InCache->GetCompatibleStateGuid().IsValid();
294 Записывает в bOutIdsMatch значение bIdGuidValid && EmbeddedIdGuid == InCollection->GetIdGuid()
295 Записывает в bOutStatesMatch значение bStateGuidValid && InCache->GetCompatibleStateGuid() == InCollection->GetStateGuid()
```

<a id="sym-247531"></a>

## FGeometryCollectionCustomization::MakeInstance

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/DetailCustomizations/GeometryCollectionCustomization.cpp, строка 20 · function

```
TSharedRef<IDetailCustomization> FGeometryCollectionCustomization::MakeInstance()
```

AST · строки 20–23

```
22 Возвращает MakeShareable(new FGeometryCollectionCustomization())
```

<a id="sym-247532"></a>

## FGeometryCollectionCustomization::CustomizeDetails

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/DetailCustomizations/GeometryCollectionCustomization.cpp, строка 25 · function

```
void FGeometryCollectionCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 25–87

```
29 Вызывает DetailBuilder.GetObjectsBeingCustomized(ObjectsCustomized)
31 Объявляет — IDetailCategoryBuilder& CollisionsCategory = DetailBuilder.EditCategory(TEXT("Collisions"));
33 Объявляет — IDetailGroup& ManualUpdateGroup = CollisionsCategory.AddGroup("ManualUpdate", LOCTEXT("ManualUpdateLabel", "ManualUpdate"));
34 Операция — ManualUpdateGroup.HeaderRow() [ SNew(SBorder) .Padding(FMargin(3.0f)) [ SNew(SVerticalBox) +SVerticalBox::Slot() .Padding(FMargin(6.f, 3.f)) .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 10.0f, 0.0f) [ SNew(STextBlock) .Text(LOCTEXT("UpdateChangesManually", "Update Changes Manually")) .Font(IDetailLayoutBuilder::GetDetailFont()) .Justification(ETextJustify::Right) ] +SHorizontalBox::Slot() [ SNew(SCheckBox) .ToolTipText(LOCTEXT("UpdateChangesManually_Tooltip", "Defer collision regeneration until manually triggered.")) .OnCheckStateChanged(this, &FGeometryCollectionCustomization::OnCheckStateChanged) ] ] +SVerticalBox::Slot() .Padding(FMargin(6.f, 3.f)) .AutoHeight() [ SNew(SBox) .Visibility(this, &FGeometryCollectionCustomization::ApplyButtonVisibility) .WidthOverride(100.f) .HeightOverride(25.f) [ SNew(SButton) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .OnClicked(this, &FGeometryCollectionCustomization::OnApplyChanges) .IsEnabled(this, &FGeometryCollectionCustomization::IsApplyNeeded) .ToolTipText(LOCTEXT("ApplyChanges_Tooltip", "Regenerate collisions using new parameters.")) [ SNew(STextBlock) .Text(LOCTEXT("ApplyChanges", "Apply Changes")) .Font(IDetailLayoutBuilder::GetDetailFont()) .Justification(ETextJustify::Center) ] ] ] ] ]
```

<a id="sym-247533"></a>

## FGeometryCollectionCustomization::IsApplyNeeded

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/DetailCustomizations/GeometryCollectionCustomization.cpp, строка 89 · function

```
bool FGeometryCollectionCustomization::IsApplyNeeded() const
```

AST · строки 89–102

```
91 Цикл — for (int32 i = 0; i < ObjectsCustomized.Num(); i++)
93   Если (UGeometryCollection* GeometryCollection = Cast<UGeometryCollection>(ObjectsCustomized[i].Get()))
95     Если (GeometryCollection->IsSimulationDataDirty())
97       Возвращает true
101 Возвращает false
```

<a id="sym-247534"></a>

## FGeometryCollectionCustomization::OnApplyChanges

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/DetailCustomizations/GeometryCollectionCustomization.cpp, строка 104 · function

```
FReply FGeometryCollectionCustomization::OnApplyChanges()
```

AST · строки 104–118

```
106 Вызывает ParallelFor(ObjectsCustomized.Num(), [&ObjectsCustomized = ObjectsCustomized](int32 Idx) { if (UGeometryCollection* GeometryCollection = Cast<UGeometryCollection>(ObjectsCustomized[Idx].Get())) { if (GeometryCollection->IsSimulationDataDirty()) { GeometryCollection->CreateSimulationData(); } } })
117 Возвращает FReply::Handled()
```

<a id="sym-247535"></a>

## FGeometryCollectionCustomization::OnApplyChanges::__anon31f6b7d80102

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/DetailCustomizations/GeometryCollectionCustomization.cpp, строка 107 · function

```
FGeometryCollectionCustomization::OnApplyChanges::__anon31f6b7d80102(int32 Idx)
```

Лямбда AST · строки 107–115

```
106 Захват лямбды — [&ObjectsCustomized = ObjectsCustomized]
108 Если (UGeometryCollection* GeometryCollection = Cast<UGeometryCollection>(ObjectsCustomized[Idx].Get()))
110   Если (GeometryCollection->IsSimulationDataDirty())
112     Вызывает GeometryCollection->CreateSimulationData()
```

<a id="sym-247536"></a>

## FGeometryCollectionCustomization::OnCheckStateChanged

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/DetailCustomizations/GeometryCollectionCustomization.cpp, строка 120 · function

```
void FGeometryCollectionCustomization::OnCheckStateChanged(ECheckBoxState InNewState)
```

AST · строки 120–131

```
122 Записывает в bManualApplyActivated значение (InNewState == ECheckBoxState::Checked)
124 Перебор — for (TWeakObjectPtr<UObject> ObjectCustomized : ObjectsCustomized)
126   Если (UGeometryCollection* GeometryCollection = Cast<UGeometryCollection>(ObjectCustomized.Get()))
128     Записывает в GeometryCollection->bManualDataCreate значение bManualApplyActivated
```

<a id="sym-247537"></a>

## FGeometryCollectionCustomization::ApplyButtonVisibility

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/DetailCustomizations/GeometryCollectionCustomization.cpp, строка 133 · function

```
EVisibility FGeometryCollectionCustomization::ApplyButtonVisibility() const
```

AST · строки 133–143

```
135 Если (bManualApplyActivated)
137   Возвращает EVisibility::Visible
139 Иначе
141   Возвращает EVisibility::Collapsed
```

<a id="sym-247538"></a>

## FGeometryCollectionCustomization::MakeInstance

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/DetailCustomizations/GeometryCollectionCustomization.h, строка 14 · prototype

```
TSharedRef<IDetailCustomization> FGeometryCollectionCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0248.md#sym-247531)

<a id="sym-247539"></a>

## FGeometryCollectionCustomization::CustomizeDetails

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/DetailCustomizations/GeometryCollectionCustomization.h, строка 15 · prototype

```
void FGeometryCollectionCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0248.md#sym-247532)

<a id="sym-247540"></a>

## FGeometryCollectionCustomization::IsApplyNeeded

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/DetailCustomizations/GeometryCollectionCustomization.h, строка 18 · prototype

```
bool FGeometryCollectionCustomization::IsApplyNeeded() const
```

[Разбор связанной реализации](symbols-0248.md#sym-247533)

<a id="sym-247541"></a>

## FGeometryCollectionCustomization::OnApplyChanges

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/DetailCustomizations/GeometryCollectionCustomization.h, строка 19 · prototype

```
FReply FGeometryCollectionCustomization::OnApplyChanges()
```

[Разбор связанной реализации](symbols-0248.md#sym-247534)

<a id="sym-247542"></a>

## FGeometryCollectionCustomization::OnCheckStateChanged

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/DetailCustomizations/GeometryCollectionCustomization.h, строка 20 · prototype

```
void FGeometryCollectionCustomization::OnCheckStateChanged(ECheckBoxState InNewState)
```

[Разбор связанной реализации](symbols-0248.md#sym-247536)

<a id="sym-247543"></a>

## FGeometryCollectionCustomization::ApplyButtonVisibility

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/DetailCustomizations/GeometryCollectionCustomization.h, строка 21 · prototype

```
EVisibility FGeometryCollectionCustomization::ApplyButtonVisibility() const
```

[Разбор связанной реализации](symbols-0248.md#sym-247537)

<a id="sym-247544"></a>

## FWarningMessageCustomization::MakeInstance

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/DetailCustomizations/WarningMessageCustomization.cpp, строка 16 · function

```
TSharedRef<IPropertyTypeCustomization> FWarningMessageCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FWarningMessageCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает MakeShareable(new FWarningMessageCustomization)
```

<a id="sym-247545"></a>

## FWarningMessageCustomization::CustomizeHeader

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/DetailCustomizations/WarningMessageCustomization.cpp, строка 21 · function

```
void FWarningMessageCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 21–82

```
24 Вызывает StructPropertyHandle->MarkResetToDefaultCustomized()
27 Объявляет — bool bHasBegunPlay = false;
28 Перебор — for (const TWeakObjectPtr<UObject>& SelectedObject: StructCustomizationUtils.GetPropertyUtilities()->GetSelectedObjects())
30   Если (AGeometryCollectionActor* const Actor = Cast<AGeometryCollectionActor>(SelectedObject.Get()))
32     Записывает в bHasBegunPlay значение Actor->HasActorBegunPlay()
33     Выходит из ближайшего цикла или switch — break;
37 Если (!bHasBegunPlay)
39   Объявляет — static const FText ToolTipMessage = NSLOCTEXT("GeometryCollectionDebugDrawWarningMessage", "WarningMessage_ToolTip", "The actor must be playing for these debug draw properties to have any effect.");
40   Объявляет — static const FText Message = NSLOCTEXT("GeometryCollectionDebugDrawWarningMessage", "WarningMessage_MessageWaiting", "Waiting for Play");
41   Объявляет — static const FSlateColor Color = FAppStyle::GetSlateColor("SelectionColor");
44   Операция — HeaderRow.ValueContent() .MinDesiredWidth(140.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0.f) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("NoBorder")) .ToolTipText(ToolTipMessage) .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("FontAwesome.11")) .Text(FEditorFontGlyphs::Exclamation_Triangle) .ColorAndOpacity(Color) ] ] + SHorizontalBox::Slot() .AutoWidth() .Padding(4.f, 0.f) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("NoBorder")) .ToolTipText(ToolTipMessage) .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(STextBlock) .Font(FCoreStyle::GetDefaultFontStyle("Italic", 9) ) .Text(Message) .ColorAndOpacity(Color) ] ] ]
```

<a id="sym-247546"></a>

## FWarningMessageCustomization::CustomizeChildren

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/DetailCustomizations/WarningMessageCustomization.cpp, строка 84 · function

```
void FWarningMessageCustomization::CustomizeChildren(TSharedRef<IPropertyHandle>,IDetailChildrenBuilder &,IPropertyTypeCustomizationUtils &)
```

AST · строки 84–86

```
85 Пустое тело функции.
```

<a id="sym-247547"></a>

## FWarningMessageCustomization::MakeInstance

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/DetailCustomizations/WarningMessageCustomization.h, строка 12 · prototype

```
TSharedRef<IPropertyTypeCustomization> FWarningMessageCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0248.md#sym-247544)

<a id="sym-247548"></a>

## FWarningMessageCustomization::CustomizeHeader

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/DetailCustomizations/WarningMessageCustomization.h, строка 14 · prototype

```
void FWarningMessageCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0248.md#sym-247545)

<a id="sym-247549"></a>

## FWarningMessageCustomization::CustomizeChildren

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/DetailCustomizations/WarningMessageCustomization.h, строка 15 · prototype

```
void FWarningMessageCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0248.md#sym-247546)

<a id="sym-247550"></a>

## FGeometryCollectionAssetBroker::GetSupportedAssetClass

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/GeometryCollectionAssetBroker.cpp, строка 8 · function

```
UClass * FGeometryCollectionAssetBroker::GetSupportedAssetClass()
```

Возвращает результат UGeometryCollection::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8–11

```
10 Возвращает UGeometryCollection::StaticClass()
```

<a id="sym-247551"></a>

## FGeometryCollectionAssetBroker::AssignAssetToComponent

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/GeometryCollectionAssetBroker.cpp, строка 13 · function

```
bool FGeometryCollectionAssetBroker::AssignAssetToComponent(UActorComponent * InComponent,UObject * InAsset)
```

AST · строки 13–28

```
15 Если (UGeometryCollectionComponent* GeometryCollectionComponent = Cast<UGeometryCollectionComponent>(InComponent))
17   Объявляет — UGeometryCollection* GeomCollection = Cast<UGeometryCollection>(InAsset);
19   Если ((GeomCollection != nullptr) || (InAsset == nullptr))
21     Вызывает GeometryCollectionComponent->SetRestCollection(GeomCollection)
23     Возвращает true
27 Возвращает false
```

<a id="sym-247552"></a>

## FGeometryCollectionAssetBroker::GetAssetFromComponent

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/GeometryCollectionAssetBroker.cpp, строка 30 · function

```
UObject * FGeometryCollectionAssetBroker::GetAssetFromComponent(UActorComponent * InComponent)
```

AST · строки 30–37

```
32 Если (UGeometryCollectionComponent* GeometryCollectionComponent = Cast<UGeometryCollectionComponent>(InComponent))
34   Возвращает (UObject*)GeometryCollectionComponent->GetRestCollection()
36 Возвращает nullptr
```

<a id="sym-247553"></a>

## UGeometryCollectionCacheFactory::UGeometryCollectionCacheFactory

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/GeometryCollectionCacheFactory.cpp, строка 18 · function

```
UGeometryCollectionCacheFactory::UGeometryCollectionCacheFactory()
```

AST · строки 18–21

```
20 Записывает в SupportedClass значение UGeometryCollectionCache::StaticClass()
```

<a id="sym-247554"></a>

## UGeometryCollectionCacheFactory::CanCreateNew

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/GeometryCollectionCacheFactory.cpp, строка 23 · function

```
bool UGeometryCollectionCacheFactory::CanCreateNew() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 23–26

```
25 Возвращает true
```

<a id="sym-247555"></a>

## UGeometryCollectionCacheFactory::FactoryCanImport

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/GeometryCollectionCacheFactory.cpp, строка 28 · function

```
bool UGeometryCollectionCacheFactory::FactoryCanImport(const FString & Filename)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 28–31

```
30 Возвращает false
```

<a id="sym-247556"></a>

## UGeometryCollectionCacheFactory::ShouldShowInNewMenu

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/GeometryCollectionCacheFactory.cpp, строка 33 · function

```
bool UGeometryCollectionCacheFactory::ShouldShowInNewMenu() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 33–36

```
35 Возвращает true
```

<a id="sym-247557"></a>

## UGeometryCollectionCacheFactory::FactoryCreateNew

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/GeometryCollectionCacheFactory.cpp, строка 38 · function

```
UObject * UGeometryCollectionCacheFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 38–48

```
40 Если (TargetCollection)
42   Объявляет — UGeometryCollectionCache* NewCache = NewObject<UGeometryCollectionCache>(InParent, InClass, InName, Flags);
44   Возвращает NewCache
47 Возвращает nullptr
```

<a id="sym-247558"></a>

## UGeometryCollectionCacheFactory::ConfigureProperties

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/GeometryCollectionCacheFactory.cpp, строка 50 · function

```
bool UGeometryCollectionCacheFactory::ConfigureProperties()
```

AST · строки 50–80

```
52 Записывает в TargetCollection значение nullptr
54 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
57 Объявляет — FAssetPickerConfig AssetPickerConfig;
58 Вызывает AssetPickerConfig.Filter.ClassPaths.Add(UGeometryCollection::StaticClass()->GetClassPathName())
59 Записывает в AssetPickerConfig.OnAssetSelected значение FOnAssetSelected::CreateUObject(this, &UGeometryCollectionCacheFactory::OnConfigSelection)
60 Записывает в AssetPickerConfig.InitialAssetViewType значение EAssetViewType::List
63 Записывает в PickerWindow значение SNew(SWindow) .Title(LOCTEXT("CreateCacheOptions", "Pick Target Geometry Collection")) .ClientSize(FVector2D(500, 600)) .SupportsMinimize(false) .SupportsMaximize(false) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Menu.Background")) [ ContentBrowserModule.Get().CreateAssetPicker(AssetPickerConfig) ] ]
76 Вызывает GEditor->EditorAddModalWindow(PickerWindow.ToSharedRef())
77 Вызывает PickerWindow.Reset()
79 Возвращает !!TargetCollection
```

<a id="sym-247559"></a>

## UGeometryCollectionCacheFactory::OnConfigSelection

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/GeometryCollectionCacheFactory.cpp, строка 82 · function

```
void UGeometryCollectionCacheFactory::OnConfigSelection(const FAssetData & InSelectedAssetData)
```

AST · строки 82–86

```
84 Записывает в TargetCollection значение Cast<UGeometryCollection>(InSelectedAssetData.GetAsset())
85 Вызывает PickerWindow->RequestDestroyWindow()
```

<a id="sym-247560"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/GeometryCollectionCommands.cpp, строка 25 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(UGeometryCollectionCommandsLogging,NoLogging,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-247561"></a>

## FGeometryCollectionCommands::ToString

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/GeometryCollectionCommands.cpp, строка 27 · function

```
void FGeometryCollectionCommands::ToString(UWorld * World)
```

AST · строки 27–40

```
29 Если (USelection* SelectedActors = GEditor->GetSelectedActors())
31   Цикл — for (FSelectionIterator Iter(*SelectedActors); Iter; ++Iter)
33     Если (AGeometryCollectionActor* Actor = Cast<AGeometryCollectionActor>(*Iter))
35       Объявляет — const UGeometryCollection* RestCollection = Actor->GetGeometryCollectionComponent()->GetRestCollection();
36       Вызывает GeometryCollectionAlgo::PrintParentHierarchy(RestCollection->GetGeometryCollection().Get())
```

<a id="sym-247562"></a>

## FGeometryCollectionCommands::WriteToHeaderFile

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/GeometryCollectionCommands.cpp, строка 42 · function

```
void FGeometryCollectionCommands::WriteToHeaderFile(const TArray<FString> & Args,UWorld * World)
```

AST · строки 42–69

```
44 Если (Args.Num() > 1)
46   Если (USelection* SelectedActors = GEditor->GetSelectedActors())
48     Цикл — for (FSelectionIterator Iter(*SelectedActors); Iter; ++Iter)
50       Если (AGeometryCollectionActor* Actor = Cast<AGeometryCollectionActor>(*Iter))
52         Объявляет — FString Name = *Args[0];
53         Вызывает ensure(!Name.IsEmpty())
54         Объявляет — FString Path = *Args[1];
55         Если (Path.IsEmpty())
57           Записывает в Path значение ""
59         Вызывает UE_LOGF(UGeometryCollectionCommandsLogging, Log, "... %ls %ls", *Name, *Path)
61         Объявляет — const UGeometryCollection* RestCollection = Actor->GetGeometryCollectionComponent()->GetRestCollection();
62         Вызывает RestCollection->GetGeometryCollection().Get()->WriteDataToHeaderFile(Name, Path)
64         Завершает вызов без значения
```

<a id="sym-247563"></a>

## FGeometryCollectionCommands::WriteToOBJFile

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/GeometryCollectionCommands.cpp, строка 71 · function

```
void FGeometryCollectionCommands::WriteToOBJFile(const TArray<FString> & Args,UWorld * World)
```

AST · строки 71–98

```
73 Если (Args.Num() > 1)
75   Если (USelection* SelectedActors = GEditor->GetSelectedActors())
77     Цикл — for (FSelectionIterator Iter(*SelectedActors); Iter; ++Iter)
79       Если (AGeometryCollectionActor* Actor = Cast<AGeometryCollectionActor>(*Iter))
81         Объявляет — FString Name = *Args[0];
82         Вызывает ensure(!Name.IsEmpty())
83         Объявляет — FString Path = *Args[1];
84         Если (Path.IsEmpty())
86           Записывает в Path значение ""
88         Вызывает UE_LOGF(UGeometryCollectionCommandsLogging, Log, "... %ls %ls", *Name, *Path)
90         Объявляет — const UGeometryCollection* RestCollection = Actor->GetGeometryCollectionComponent()->GetRestCollection();
91         Вызывает RestCollection->GetGeometryCollection().Get()->WriteDataToOBJFile(Name, Path)
93         Завершает вызов без значения
```

<a id="sym-247564"></a>

## FGeometryCollectionCommands::PrintStatistics

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/GeometryCollectionCommands.cpp, строка 100 · function

```
void FGeometryCollectionCommands::PrintStatistics(UWorld * World)
```

AST · строки 100–116

```
102 Если (USelection* SelectedActors = GEditor->GetSelectedActors())
104   Цикл — for (FSelectionIterator Iter(*SelectedActors); Iter; ++Iter)
106     Если (AGeometryCollectionActor* Actor = Cast<AGeometryCollectionActor>(*Iter))
108       Объявляет — const UGeometryCollection* RestCollection = Actor->GetGeometryCollectionComponent()->GetRestCollection();
109       Объявляет — const FGeometryCollection* GeometryCollection = RestCollection->GetGeometryCollection().Get();
111       Вызывает GeometryCollectionAlgo::PrintStatistics(GeometryCollection)
112       Завершает вызов без значения
```

<a id="sym-247565"></a>

## FGeometryCollectionCommands::PrintDetailedStatistics

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/GeometryCollectionCommands.cpp, строка 118 · function

```
void FGeometryCollectionCommands::PrintDetailedStatistics(UWorld * World)
```

AST · строки 118–135

```
120 Если (USelection* SelectedActors = GEditor->GetSelectedActors())
122   Цикл — for (FSelectionIterator Iter(*SelectedActors); Iter; ++Iter)
124     Если (AGeometryCollectionActor* Actor = Cast<AGeometryCollectionActor>(*Iter))
126       Объявляет — const UGeometryCollection* RestCollection = Actor->GetGeometryCollectionComponent()->GetRestCollection();
127       Объявляет — const FGeometryCollection* GeometryCollection = RestCollection->GetGeometryCollection().Get();
128       Объявляет — const UGeometryCollectionCache* Cache = Actor->GetGeometryCollectionComponent()->CacheParameters.TargetCache;
130       Вызывает GeometryCollectionEngineUtility::PrintDetailedStatistics(GeometryCollection, Cache)
131       Завершает вызов без значения
```

<a id="sym-247566"></a>

## FGeometryCollectionCommands::PrintDetailedStatisticsSummary

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/GeometryCollectionCommands.cpp, строка 137 · function

```
void FGeometryCollectionCommands::PrintDetailedStatisticsSummary(UWorld * World)
```

AST · строки 137–159

```
139 Если (USelection* SelectedActors = GEditor->GetSelectedActors())
141   Объявляет — TArray<const FGeometryCollection*> GeometryCollectionArray;
143   Цикл — for (FSelectionIterator Iter(*SelectedActors); Iter; ++Iter)
145     Если (AGeometryCollectionActor* Actor = Cast<AGeometryCollectionActor>(*Iter))
147       Объявляет — const UGeometryCollection* RestCollection = Actor->GetGeometryCollectionComponent()->GetRestCollection();
148       Объявляет — const FGeometryCollection* GeometryCollection = RestCollection->GetGeometryCollection().Get();
150       Если (GeometryCollection != nullptr)
152         Вызывает GeometryCollectionArray.Add(GeometryCollection)
157   Вызывает GeometryCollectionEngineUtility::PrintDetailedStatisticsSummary(GeometryCollectionArray)
```

<a id="sym-247567"></a>

## FGeometryCollectionCommands::DeleteCoincidentVertices

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/GeometryCollectionCommands.cpp, строка 161 · function

```
void FGeometryCollectionCommands::DeleteCoincidentVertices(const TArray<FString> & Args,UWorld * World)
```

AST · строки 161–180

```
163 Если (USelection* SelectedActors = GEditor->GetSelectedActors())
165   Цикл — for (FSelectionIterator Iter(*SelectedActors); Iter; ++Iter)
167     Если (AGeometryCollectionActor* Actor = Cast<AGeometryCollectionActor>(*Iter))
169       Объявляет — float Tol = 1e-2f;
170       Если (Args.Num() > 0)
171         Записывает в Tol значение FCString::Atof(*Args[0])
172       Вызывает ensure(Tol > 0.f)
173       Вызывает UE_LOGF(UGeometryCollectionCommandsLogging, Log, "... %f", Tol)
175       Объявляет — const UGeometryCollection* RestCollection = Actor->GetGeometryCollectionComponent()->GetRestCollection();
176       Вызывает GeometryCollectionAlgo::DeleteCoincidentVertices(RestCollection->GetGeometryCollection().Get(), Tol)
```

<a id="sym-247568"></a>

## ParseSupportedAttributeTypes

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/GeometryCollectionCommands.cpp, строка 192 · function

```
SupportedAttributeTypes ParseSupportedAttributeTypes(FString TypeStr)
```

AST · строки 192–207

```
194 Если (TypeStr.Equals("bool"))
196   Возвращает SupportedAttributeTypes::BOOL_ATTR_TYPE
198 Иначе
198   Если (TypeStr.Equals("int"))
200     Возвращает SupportedAttributeTypes::INT_ATTR_TYPE
202   Иначе
202     Если (TypeStr.Equals("float"))
204       Возвращает SupportedAttributeTypes::FLOAT_ATTR_TYPE
206 Возвращает SupportedAttributeTypes::UNKNOWN_ATTR_TYPE
```

<a id="sym-247569"></a>

## FGeometryCollectionCommands::SetNamedAttributeValues

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/GeometryCollectionCommands.cpp, строка 209 · function

```
void FGeometryCollectionCommands::SetNamedAttributeValues(const TArray<FString> & Args,UWorld * World)
```

AST · строки 209–371

```
211 Если (USelection* SelectedActors = GEditor->GetSelectedActors())
213   Цикл — for (FSelectionIterator Iter(*SelectedActors); Iter; ++Iter)
215     Если (AGeometryCollectionActor* Actor = Cast<AGeometryCollectionActor>(*Iter))
217       Объявляет — FString InType = "";
218       Если (Args.Num() > 0)
219         Записывает в InType значение *Args[0]
221       Объявляет — FName InAttributeName = "";
222       Если (Args.Num() > 1)
223         Записывает в InAttributeName значение *Args[1]
225       Объявляет — FName InGroupName = "";
226       Если (Args.Num() > 2)
227         Записывает в InGroupName значение *Args[2]
229       Если (Args.Num() > 3)
232         Объявляет — FName InPatternName = "";
233         Если (Args.Num() > 4)
234           Записывает в InPatternName значение *Args[4]
236         Объявляет — FString InPattern = "*";
237         Если (Args.Num() > 5)
238           Записывает в InPattern значение *Args[5]
240         Объявляет — FGeometryCollectionEdit RestCollectionEdit = Actor->GetGeometryCollectionComponent()->EditRestCollection();
242         Если (UGeometryCollection* RestCollectionObject = RestCollectionEdit.GetRestCollection())
244           Если (TSharedPtr<FGeometryCollection, ESPMode::ThreadSafe> RestCollection = RestCollectionObject->GetGeometryCollection())
246             Объявляет — SupportedAttributeTypes ResolvedType = ParseSupportedAttributeTypes(InType);
247             Если (ResolvedType == SupportedAttributeTypes::BOOL_ATTR_TYPE)
249               Если (RestCollection->FindAttribute<bool>(InAttributeName, InGroupName))
252                 Объявляет — bool InValue = false;
253                 Записывает в InValue значение bool(FCString::Atoi(*Args[3]))
256                 Объявляет — const FRegexPattern RegexPattern(InPattern);
257                 Объявляет — TManagedArray<bool>& AttributeArray = RestCollection->ModifyAttribute<bool>(InAttributeName, InGroupName);
259                 Если (InPatternName.GetStringLength())
261                   Если (RestCollection->HasAttribute(InPatternName, InGroupName))
263                     Если (RestCollection->FindAttribute<FString>(InPatternName, InGroupName))
265                       Объявляет — const TManagedArray<FString>& NameArray = RestCollection->GetAttribute<FString>(InPatternName, InGroupName);
267                       Цикл — for (int i = 0; i < NameArray.Num(); i++)
269                         Объявляет — FRegexMatcher RegexMatcher(RegexPattern, NameArray[i]);
270                         Если (RegexMatcher.FindNext())
272                           Записывает в AttributeArray[i] значение InValue
278                 Иначе
280                   Цикл — for (int i = 0; i < AttributeArray.Num(); i++)
281                     Записывает в AttributeArray[i] значение InValue
285             Иначе
285               Если (ResolvedType == SupportedAttributeTypes::INT_ATTR_TYPE)
287                 Если (RestCollection->FindAttribute<int32>(InAttributeName, InGroupName))
290                   Объявляет — int32 InValue = 0;
291                   Записывает в InValue значение FCString::Atoi(*Args[3])
294                   Объявляет — const FRegexPattern RegexPattern(InPattern);
295                   Объявляет — TManagedArray<int32>& AttributeArray = RestCollection->ModifyAttribute<int32>(InAttributeName, InGroupName);
297                   Если (InPatternName.GetStringLength())
299                     Если (RestCollection->HasAttribute(InPatternName, InGroupName))
301                       Если (RestCollection->FindAttribute<FString>(InPatternName, InGroupName))
303                         Объявляет — const TManagedArray<FString>& NameArray = RestCollection->GetAttribute<FString>(InPatternName, InGroupName);
305                         Цикл — for (int i = 0; i < NameArray.Num(); i++)
307                           Объявляет — FRegexMatcher RegexMatcher(RegexPattern, NameArray[i]);
308                           Если (RegexMatcher.FindNext())
310                             Записывает в AttributeArray[i] значение InValue
316                   Иначе
318                     Цикл — for (int i = 0; i < AttributeArray.Num(); i++)
319                       Записывает в AttributeArray[i] значение InValue
323               Иначе
323                 Если (ResolvedType == SupportedAttributeTypes::FLOAT_ATTR_TYPE)
325                   Если (RestCollection->FindAttribute<float>(InAttributeName, InGroupName))
328                     Объявляет — float InValue = 0;
329                     Записывает в InValue значение FCString::Atof(*Args[3])
332                     Объявляет — const FRegexPattern RegexPattern(InPattern);
333                     Объявляет — TManagedArray<float>& AttributeArray = RestCollection->ModifyAttribute<float>(InAttributeName, InGroupName);
335                     Если (InPatternName.GetStringLength())
337                       Если (RestCollection->HasAttribute(InPatternName, InGroupName))
339                         Если (RestCollection->FindAttribute<FString>(InPatternName, InGroupName))
341                           Объявляет — const TManagedArray<FString>& NameArray = RestCollection->GetAttribute<FString>(InPatternName, InGroupName);
343                           Цикл — for (int i = 0; i < NameArray.Num(); i++)
345                             Объявляет — FRegexMatcher RegexMatcher(RegexPattern, NameArray[i]);
346                             Если (RegexMatcher.FindNext())
348                               Записывает в AttributeArray[i] значение InValue
354                     Иначе
356                       Цикл — for (int i = 0; i < AttributeArray.Num(); i++)
357                         Записывает в AttributeArray[i] значение InValue
361                 Иначе
363                   Вызывает UE_LOGF(UGeometryCollectionCommandsLogging, Log, "Error Unknown Array Type %ls", *InType)
```

<a id="sym-247570"></a>

## FGeometryCollectionCommands::DeleteZeroAreaFaces

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/GeometryCollectionCommands.cpp, строка 375 · function

```
void FGeometryCollectionCommands::DeleteZeroAreaFaces(const TArray<FString> & Args,UWorld * World)
```

AST · строки 375–394

```
377 Если (USelection* SelectedActors = GEditor->GetSelectedActors())
379   Цикл — for (FSelectionIterator Iter(*SelectedActors); Iter; ++Iter)
381     Если (AGeometryCollectionActor* Actor = Cast<AGeometryCollectionActor>(*Iter))
383       Объявляет — float Tol = 1e-4f;
384       Если (Args.Num() > 0)
385         Записывает в Tol значение FCString::Atof(*Args[0])
386       Вызывает ensure(Tol > 0.f)
387       Вызывает UE_LOGF(UGeometryCollectionCommandsLogging, Log, "... %f", Tol)
389       Объявляет — const UGeometryCollection* RestCollection = Actor->GetGeometryCollectionComponent()->GetRestCollection();
390       Вызывает GeometryCollectionAlgo::DeleteZeroAreaFaces(RestCollection->GetGeometryCollection().Get(), Tol)
```

<a id="sym-247571"></a>

## FGeometryCollectionCommands::DeleteHiddenFaces

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/GeometryCollectionCommands.cpp, строка 396 · function

```
void FGeometryCollectionCommands::DeleteHiddenFaces(UWorld * World)
```

AST · строки 396–409

```
398 Если (USelection* SelectedActors = GEditor->GetSelectedActors())
400   Цикл — for (FSelectionIterator Iter(*SelectedActors); Iter; ++Iter)
402     Если (AGeometryCollectionActor* Actor = Cast<AGeometryCollectionActor>(*Iter))
404       Объявляет — const UGeometryCollection* RestCollection = Actor->GetGeometryCollectionComponent()->GetRestCollection();
405       Вызывает GeometryCollectionAlgo::DeleteHiddenFaces(RestCollection->GetGeometryCollection().Get())
```

<a id="sym-247572"></a>

## FGeometryCollectionCommands::DeleteStaleVertices

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/GeometryCollectionCommands.cpp, строка 411 · function

```
void FGeometryCollectionCommands::DeleteStaleVertices(UWorld * World)
```

AST · строки 411–424

```
413 Если (USelection* SelectedActors = GEditor->GetSelectedActors())
415   Цикл — for (FSelectionIterator Iter(*SelectedActors); Iter; ++Iter)
417     Если (AGeometryCollectionActor* Actor = Cast<AGeometryCollectionActor>(*Iter))
419       Объявляет — const UGeometryCollection* RestCollection = Actor->GetGeometryCollectionComponent()->GetRestCollection();
420       Вызывает GeometryCollectionAlgo::DeleteStaleVertices(RestCollection->GetGeometryCollection().Get())
```

<a id="sym-247573"></a>

## FGeometryCollectionCommands::EnsureSingleRoot

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/GeometryCollectionCommands.cpp, строка 426 · function

```
int32 FGeometryCollectionCommands::EnsureSingleRoot(UGeometryCollection * RestCollection)
```

AST · строки 426–461

```
428 Если (RestCollection)
430   Объявляет — TManagedArray<FTransform3f>& Transform = RestCollection->GetGeometryCollection()->Transform;
431   Объявляет — TManagedArray<int32>& Parent = RestCollection->GetGeometryCollection()->Parent;
432   Объявляет — int32 NumElements = RestCollection->GetGeometryCollection()->NumElements(FGeometryCollection::TransformGroup);
433   Если (GeometryCollectionAlgo::HasMultipleRoots(RestCollection->GetGeometryCollection().Get()))
435     Объявляет — TArray<int32> RootIndices;
436     Цикл — for (int32 Index = 0; Index < NumElements; Index++)
438       Если (Parent[Index] == FGeometryCollection::Invalid)
440         Вызывает RootIndices.Add(Index)
443     Объявляет — int32 RootIndex = RestCollection->GetGeometryCollection()->AddElements(1, FGeometryCollection::TransformGroup);
444     Вызывает Transform[RootIndex].SetTranslation(FVector3f(GeometryCollectionAlgo::AveragePosition(RestCollection->GetGeometryCollection().Get(), RootIndices)))
445     Вызывает GeometryCollectionAlgo::ParentTransforms(RestCollection->GetGeometryCollection().Get(), RootIndex, RootIndices)
446     Возвращает RootIndex
448   Иначе
450     Цикл — for (int32 Index = 0; Index < NumElements; Index++)
452       Если (Parent[Index] == FGeometryCollection::Invalid)
454         Возвращает Index
458   Вызывает check(false)
460 Возвращает -1
```

<a id="sym-247574"></a>

## SplitAcrossYZPlaneRecursive

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/GeometryCollectionCommands.cpp, строка 465 · function

```
void SplitAcrossYZPlaneRecursive(uint32 RootIndex,const FTransform & ParentTransform,UGeometryCollection * Collection)
```

AST · строки 465–506

```
467 Объявляет — TSet<uint32> RootIndices;
468 Объявляет — TManagedArray<TSet<int32>>& Children = Collection->GetGeometryCollection()->Children;
469 Объявляет — TManagedArray<FTransform3f>& Transform = Collection->GetGeometryCollection()->Transform;
471 Объявляет — TArray<int32> SelectedBonesA, SelectedBonesB;
472 Перебор — for (auto& ChildIndex : Children[RootIndex])
474   Если (Children[ChildIndex].Num())
476     Вызывает SplitAcrossYZPlaneRecursive(ChildIndex, ParentTransform, Collection)
479   Объявляет — FVector Translation = (FTransform(Transform[ChildIndex])*ParentTransform).GetTranslation();
480   Вызывает UE_LOGF(UGeometryCollectionCommandsLogging, Log, "... [%d] global:(%3.5f,%3.5f,%3.5f) local:(%3.5f,%3.5f,%3.5f)", ChildIndex, Translation.X, Translation.Y, Translation.Z, Transform[ChildIndex].GetTranslation().X, Transform[ChildIndex].GetTranslation().Y, Transform[ChildIndex].GetTranslation().Z )
484   Если (Translation.X > 0.f)
486     Вызывает SelectedBonesA.Add(ChildIndex)
488   Иначе
490     Вызывает SelectedBonesB.Add(ChildIndex)
494 Если (SelectedBonesB.Num() && SelectedBonesA.Num())
496   Объявляет — int32 BoneAIndex = Collection->GetGeometryCollection()->AddElements(1, FGeometryCollection::TransformGroup);
497   Вызывает GeometryCollectionAlgo::ParentTransform(Collection->GetGeometryCollection().Get(), RootIndex, BoneAIndex)
498   Вызывает Transform[BoneAIndex].SetTranslation(FVector3f(GeometryCollectionAlgo::AveragePosition(Collection->GetGeometryCollection().Get(), SelectedBonesA)))
499   Вызывает GeometryCollectionAlgo::ParentTransforms(Collection->GetGeometryCollection().Get(), BoneAIndex, SelectedBonesA)
501   Объявляет — int32 BoneBIndex = Collection->GetGeometryCollection()->AddElements(1, FGeometryCollection::TransformGroup);
502   Вызывает GeometryCollectionAlgo::ParentTransform(Collection->GetGeometryCollection().Get(), RootIndex, BoneBIndex)
503   Вызывает Transform[BoneBIndex].SetTranslation(FVector3f(GeometryCollectionAlgo::AveragePosition(Collection->GetGeometryCollection().Get(), SelectedBonesB)))
504   Вызывает GeometryCollectionAlgo::ParentTransforms(Collection->GetGeometryCollection().Get(), BoneBIndex, SelectedBonesB)
```

<a id="sym-247575"></a>

## FGeometryCollectionCommands::SplitAcrossYZPlane

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/GeometryCollectionCommands.cpp, строка 508 · function

```
void FGeometryCollectionCommands::SplitAcrossYZPlane(UWorld * World)
```

AST · строки 508–548

```
510 Вызывает UE_LOGF(UGeometryCollectionCommandsLogging, Log, "FGeometryCollectionCommands::SplitAcrossXZPlane")
511 Если (USelection* SelectedActors = GEditor->GetSelectedActors())
513   Цикл — for (FSelectionIterator Iter(*SelectedActors); Iter; ++Iter)
515     Если (AGeometryCollectionActor* Actor = Cast<AGeometryCollectionActor>(*Iter))
517       Объявляет — FGeometryCollectionEdit RestCollectionEdit = Actor->GetGeometryCollectionComponent()->EditRestCollection();
518       Объявляет — UGeometryCollection* RestCollection = RestCollectionEdit.GetRestCollection();
519       Вызывает ensure(RestCollection)
521       Вызывает FGeometryCollectionCommands::EnsureSingleRoot(RestCollection)
523       Объявляет — TManagedArray<int32>& Parent = RestCollection->GetGeometryCollection()->Parent;
524       Цикл — for (int32 Index = 0; Index < Parent.Num(); Index++)
526         Если (Parent[Index] == FGeometryCollection::Invalid)
528           Вызывает SplitAcrossYZPlaneRecursive(Index, Actor->GetTransform(), RestCollection)
533       Цикл — for (TActorIterator<AGeometryCollectionActor> ActorItr(Actor->GetWorld(), AGeometryCollectionActor::StaticClass()); ActorItr; ++ActorItr)
535         Если (AGeometryCollectionActor* LocalActor = Cast<AGeometryCollectionActor>(*ActorItr))
537           Если (LocalActor->GetGeometryCollectionComponent()->GetRestCollection() == RestCollection)
539             Вызывает UE_LOGF(UGeometryCollectionCommandsLogging, Log, "...%ls", *LocalActor->GetActorLabel())
```

<a id="sym-247576"></a>

## FGeometryCollectionCommands::DeleteGeometry

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/GeometryCollectionCommands.cpp, строка 551 · function

```
void FGeometryCollectionCommands::DeleteGeometry(const TArray<FString> & Args,UWorld * World)
```

AST · строки 551–586

```
553 Вызывает UE_LOGF(UGeometryCollectionCommandsLogging, Log, "FGeometryCollectionCommands::SplitAcrossXZPlane")
554 Если (Args.Num() > 0)
556   Объявляет — TArray<FAssetData> SelectedAssets;
557   Вызывает GEditor->GetContentBrowserSelections(SelectedAssets)
558   Перебор — for (const FAssetData& AssetData : SelectedAssets)
560     Если (AssetData.GetAsset()->IsA<UGeometryCollection>())
562       Если (UGeometryCollection* Collection = static_cast<UGeometryCollection *>(AssetData.GetAsset()))
564         Объявляет — int32 Arg = FCString::Atoi(*Args[0]);
565         Цикл — for (int32 i = 0; i < Args.Num(); i++)
567           Объявляет — FString EntryName(Args[i]);
568           Вызывает UE_LOGF(UGeometryCollectionCommandsLogging, Log, "... %ls", *EntryName)
570           Объявляет — int32 IndexToRemove = Collection->GetGeometryCollection()->BoneName.Find(EntryName);
571           Если (0 <= IndexToRemove)
573             Вызывает Collection->RemoveElements(FGeometryCollection::TransformGroup, { IndexToRemove })
576             Объявляет — int32 NumMaterials = Collection->NumElements(FGeometryCollection::MaterialGroup);
577             Объявляет — TArray<int32> MaterialIndices;
578             Вызывает GeometryCollectionAlgo::ContiguousArray(MaterialIndices, NumMaterials)
579             Вызывает Collection->RemoveElements(FGeometryCollection::MaterialGroup, MaterialIndices)
```

<a id="sym-247577"></a>

## FGeometryCollectionCommands::SelectAllGeometry

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/GeometryCollectionCommands.cpp, строка 588 · function

```
void FGeometryCollectionCommands::SelectAllGeometry(const TArray<FString> & Args,UWorld * World)
```

AST · строки 588–603

```
590 Если (USelection* SelectedActors = GEditor->GetSelectedActors())
592   Цикл — for (FSelectionIterator Iter(*SelectedActors); Iter; ++Iter)
594     Если (AGeometryCollectionActor* Actor = Cast<AGeometryCollectionActor>(*Iter))
596       Объявляет — FScopedColorEdit ColorEdit = Actor->GetGeometryCollectionComponent()->EditBoneSelection();
597       Вызывает ColorEdit.SelectBones(GeometryCollection::ESelectionMode::AllGeometry)
601 Вызывает FEditorSupportDelegates::RedrawAllViewports.Broadcast()
```

<a id="sym-247578"></a>

## FGeometryCollectionCommands::SelectNone

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/GeometryCollectionCommands.cpp, строка 605 · function

```
void FGeometryCollectionCommands::SelectNone(const TArray<FString> & Args,UWorld * World)
```

AST · строки 605–620

```
607 Если (USelection* SelectedActors = GEditor->GetSelectedActors())
609   Цикл — for (FSelectionIterator Iter(*SelectedActors); Iter; ++Iter)
611     Если (AGeometryCollectionActor* Actor = Cast<AGeometryCollectionActor>(*Iter))
613       Объявляет — FScopedColorEdit ColorEdit = Actor->GetGeometryCollectionComponent()->EditBoneSelection();
614       Вызывает ColorEdit.SelectBones(GeometryCollection::ESelectionMode::None)
618 Вызывает FEditorSupportDelegates::RedrawAllViewports.Broadcast()
```

<a id="sym-247579"></a>

## FGeometryCollectionCommands::SelectLessThenVolume

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/GeometryCollectionCommands.cpp, строка 622 · function

```
void FGeometryCollectionCommands::SelectLessThenVolume(const TArray<FString> & Args,UWorld * World)
```

AST · строки 622–668

```
624 Объявляет — float Volume = 2000.0f;
625 Если (Args.Num() > 0)
627   Записывает в Volume значение FCString::Atof(*Args[0])
631 Объявляет — int32 SelectedBoneCount = 0;
632 Если (USelection* SelectedActors = GEditor->GetSelectedActors())
634   Цикл — for (FSelectionIterator Iter(*SelectedActors); Iter; ++Iter)
636     Если (AGeometryCollectionActor* Actor = Cast<AGeometryCollectionActor>(*Iter))
638       Объявляет — const UGeometryCollection* RestCollection = Actor->GetGeometryCollectionComponent()->GetRestCollection();
639       Объявляет — FGeometryCollection* GeometryCollection = RestCollection->GetGeometryCollection().Get();
640       Объявляет — FScopedColorEdit EditBoneColor = Actor->GetGeometryCollectionComponent()->EditBoneSelection();
641       Объявляет — TArray<int32> SelectedBones( EditBoneColor.GetSelectedBones() );
643       Цикл — for( int32 BoundingBoxIndex = 0, ni = GeometryCollection->BoundingBox.Num() ; BoundingBoxIndex < ni ; ++BoundingBoxIndex )
645         Объявляет — const FBox& BoundingBox = GeometryCollection->BoundingBox[BoundingBoxIndex];
647         Если (BoundingBox.GetVolume() < Volume)
649           Объявляет — int32 BoneIndex = GeometryCollection->TransformIndex[BoundingBoxIndex];
650           Вызывает SelectedBones.AddUnique(BoneIndex)
651           Операция — ++SelectedBoneCount
655       Если (SelectedBoneCount > 0)
657         Вызывает EditBoneColor.SetSelectedBones(SelectedBones)
658         Вызывает EditBoneColor.SetHighlightedBones(SelectedBones)
660         Вызывает FSceneOutlinerDelegates::Get().OnComponentSelectionChanged.Broadcast(Actor->GetGeometryCollectionComponent())
665 Вызывает UE_LOGF(UGeometryCollectionCommandsLogging, Log, "Selected %d Bones", SelectedBoneCount)
667 Вызывает FEditorSupportDelegates::RedrawAllViewports.Broadcast()
```

<a id="sym-247580"></a>

## FGeometryCollectionCommands::SelectInverseGeometry

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/GeometryCollectionCommands.cpp, строка 670 · function

```
void FGeometryCollectionCommands::SelectInverseGeometry(const TArray<FString> & Args,UWorld * World)
```

AST · строки 670–685

```
672 Если (USelection* SelectedActors = GEditor->GetSelectedActors())
674   Цикл — for (FSelectionIterator Iter(*SelectedActors); Iter; ++Iter)
676     Если (AGeometryCollectionActor* Actor = Cast<AGeometryCollectionActor>(*Iter))
678       Объявляет — FScopedColorEdit ColorEdit = Actor->GetGeometryCollectionComponent()->EditBoneSelection();
679       Вызывает ColorEdit.SelectBones(GeometryCollection::ESelectionMode::InverseGeometry)
683 Вызывает FEditorSupportDelegates::RedrawAllViewports.Broadcast()
```

<a id="sym-247581"></a>

## FGeometryCollectionCommands::BuildProximityDatabase

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/GeometryCollectionCommands.cpp, строка 687 · function

```
void FGeometryCollectionCommands::BuildProximityDatabase(const TArray<FString> & Args,UWorld * World)
```

AST · строки 687–705

```
689 Если (USelection* SelectedActors = GEditor->GetSelectedActors())
691   Цикл — for (FSelectionIterator Iter(*SelectedActors); Iter; ++Iter)
693     Если (AGeometryCollectionActor* Actor = Cast<AGeometryCollectionActor>(*Iter))
695       Объявляет — const UGeometryCollection* RestCollection = Actor->GetGeometryCollectionComponent()->GetRestCollection();
697       Если (2 <= RestCollection->GetGeometryCollection().Get()->NumElements(FGeometryCollection::GeometryGroup))
699         Объявляет — FGeometryCollectionProximityUtility ProximityUtility(RestCollection->GetGeometryCollection().Get());
700         Вызывает ProximityUtility.UpdateProximity()
```

<a id="sym-247582"></a>

## FGeometryCollectionCommands::SetupNestedBoneAsset

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/GeometryCollectionCommands.cpp, строка 707 · function

```
void FGeometryCollectionCommands::SetupNestedBoneAsset(UWorld * World)
```

AST · строки 707–721

```
709 Объявляет — TArray<FAssetData> SelectedAssets;
710 Вызывает GEditor->GetContentBrowserSelections(SelectedAssets)
711 Перебор — for (const FAssetData& AssetData : SelectedAssets)
713   Если (AssetData.GetAsset()->IsA<UGeometryCollection>())
715     Если (UGeometryCollection* Collection = static_cast<UGeometryCollection *>(AssetData.GetAsset()))
717       Вызывает GeometryCollection::SetupNestedBoneCollection(Collection->GetGeometryCollection().Get())
```

<a id="sym-247583"></a>

## FGeometryCollectionCommands::SetupTwoClusteredCubesAsset

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/GeometryCollectionCommands.cpp, строка 723 · function

```
void FGeometryCollectionCommands::SetupTwoClusteredCubesAsset(UWorld * World)
```

AST · строки 723–737

```
725 Объявляет — TArray<FAssetData> SelectedAssets;
726 Вызывает GEditor->GetContentBrowserSelections(SelectedAssets)
727 Перебор — for (const FAssetData& AssetData : SelectedAssets)
729   Если (AssetData.GetAsset()->IsA<UGeometryCollection>())
731     Если (UGeometryCollection* Collection = static_cast<UGeometryCollection *>(AssetData.GetAsset()))
733       Вызывает GeometryCollection::SetupTwoClusteredCubesCollection(Collection->GetGeometryCollection().Get())
```

<a id="sym-247584"></a>

## FGeometryCollectionCommands::HealGeometry

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/GeometryCollectionCommands.cpp, строка 739 · function

```
void FGeometryCollectionCommands::HealGeometry(UWorld * World)
```

AST · строки 739–758

```
741 Если (USelection* SelectedActors = GEditor->GetSelectedActors())
743   Цикл — for (FSelectionIterator Iter(*SelectedActors); Iter; ++Iter)
745     Если (AGeometryCollectionActor* Actor = Cast<AGeometryCollectionActor>(*Iter))
747       Объявляет — const UGeometryCollection* RestCollection = Actor->GetGeometryCollectionComponent()->GetRestCollection();
749       Объявляет — TArray<TArray<TArray<int32>>> BoundaryVertexIndices;
750       Вызывает GeometryCollectionAlgo::FindOpenBoundaries(RestCollection->GetGeometryCollection().Get(), 1e-2f, BoundaryVertexIndices)
751       Если (BoundaryVertexIndices.Num() > 0)
753         Вызывает GeometryCollectionAlgo::TriangulateBoundaries(RestCollection->GetGeometryCollection().Get(), BoundaryVertexIndices)
```

<a id="sym-247585"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/GeometryCollectionConversion.cpp, строка 34 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(UGeometryCollectionConversionLogging,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-247586"></a>

## FGeometryCollectionConversion::AppendStaticMesh

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/GeometryCollectionConversion.cpp, строка 39 · function

```
void FGeometryCollectionConversion::AppendStaticMesh(const UStaticMesh * StaticMesh,const TArray<UMaterialInterface * > & Materials,const FTransform & StaticMeshTransform,UGeometryCollection * GeometryCollectionObject,bool ReindexMaterials)
```

Передаёт управление FGeometryCollectionEngineConversion::AppendStaticMesh с аргументами StaticMesh, Materials, StaticMeshTransform, GeometryCollectionObject, ReindexMaterials. Сам вызов записан как отдельная инструкция.

AST · строки 39–42

```
41 Вызывает FGeometryCollectionEngineConversion::AppendStaticMesh(StaticMesh, Materials, StaticMeshTransform, GeometryCollectionObject, ReindexMaterials)
```

<a id="sym-247587"></a>

## FGeometryCollectionConversion::AppendStaticMesh

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/GeometryCollectionConversion.cpp, строка 44 · function

```
void FGeometryCollectionConversion::AppendStaticMesh(const UStaticMesh * StaticMesh,const UStaticMeshComponent * StaticMeshComponent,const FTransform & StaticMeshTransform,UGeometryCollection * GeometryCollection,bool ReindexMaterials)
```

Передаёт управление FGeometryCollectionEngineConversion::AppendStaticMesh с аргументами StaticMesh, StaticMeshComponent, StaticMeshTransform, GeometryCollection, ReindexMaterials. Сам вызов записан как отдельная инструкция.

AST · строки 44–47

```
46 Вызывает FGeometryCollectionEngineConversion::AppendStaticMesh(StaticMesh, StaticMeshComponent, StaticMeshTransform, GeometryCollection, ReindexMaterials)
```

<a id="sym-247588"></a>

## FGeometryCollectionConversion::AppendSkeletalMesh

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/GeometryCollectionConversion.cpp, строка 49 · function

```
void FGeometryCollectionConversion::AppendSkeletalMesh(const USkeletalMesh * SkeletalMesh,const USkeletalMeshComponent * SkeletalMeshComponent,const FTransform & SkeletalMeshTransform,UGeometryCollection * GeometryCollection,bool ReindexMaterials)
```

Передаёт управление FGeometryCollectionEngineConversion::AppendSkeletalMesh с аргументами SkeletalMesh, SkeletalMeshComponent, SkeletalMeshTransform, GeometryCollection, ReindexMaterials. Сам вызов записан как отдельная инструкция.

AST · строки 49–52

```
51 Вызывает FGeometryCollectionEngineConversion::AppendSkeletalMesh(SkeletalMesh, SkeletalMeshComponent, SkeletalMeshTransform, GeometryCollection, ReindexMaterials)
```

<a id="sym-247589"></a>

## FGeometryCollectionConversion::AppendGeometryCollection

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/GeometryCollectionConversion.cpp, строка 54 · function

```
void FGeometryCollectionConversion::AppendGeometryCollection(const UGeometryCollection * SourceGeometryCollection,const TArray<UMaterialInterface * > & Materials,const FTransform & GeometryCollectionTransform,UGeometryCollection * TargetGeometryCollectionObject,bool ReindexMaterials)
```

Передаёт управление FGeometryCollectionEngineConversion::AppendGeometryCollection с аргументами SourceGeometryCollection, Materials, GeometryCollectionTransform, TargetGeometryCollectionObject, ReindexMaterials. Сам вызов записан как отдельная инструкция.

AST · строки 54–57

```
56 Вызывает FGeometryCollectionEngineConversion::AppendGeometryCollection(SourceGeometryCollection, Materials, GeometryCollectionTransform, TargetGeometryCollectionObject, ReindexMaterials)
```

<a id="sym-247590"></a>

## FGeometryCollectionConversion::AppendGeometryCollection

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/GeometryCollectionConversion.cpp, строка 59 · function

```
void FGeometryCollectionConversion::AppendGeometryCollection(const UGeometryCollection * SourceGeometryCollection,const UGeometryCollectionComponent * GeometryCollectionComponent,const FTransform & GeometryCollectionTransform,UGeometryCollection * TargetGeometryCollectionObject,bool ReindexMaterials)
```

Передаёт управление FGeometryCollectionEngineConversion::AppendGeometryCollection с аргументами SourceGeometryCollection, GeometryCollectionComponent, GeometryCollectionTransform, TargetGeometryCollectionObject, ReindexMaterials. Сам вызов записан как отдельная инструкция.

AST · строки 59–62

```
61 Вызывает FGeometryCollectionEngineConversion::AppendGeometryCollection(SourceGeometryCollection, GeometryCollectionComponent, GeometryCollectionTransform, TargetGeometryCollectionObject, ReindexMaterials)
```

<a id="sym-247591"></a>

## FGeometryCollectionAsset::IsCreated

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/GeometryCollectionConversion.cpp, строка 69 · function

```
bool FGeometryCollectionAsset::IsCreated() const
```

AST · строки 69–72

```
71 Возвращает (Package != nullptr && GeometryCollection != nullptr)
```

<a id="sym-247592"></a>

## FGeometryCollectionAsset::Create

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/GeometryCollectionConversion.cpp, строка 74 · function

```
void FGeometryCollectionAsset::Create()
```

AST · строки 74–89

```
76 Если (ensure(!IsCreated()))
78   Объявляет — FGeometryCollectionAsset NewAsset;
79   Записывает в Package значение CreatePackage(TEXT("/Game/GeometryCollectionAsset"))
80   Объявляет — const auto GeometryCollectionFactory = NewObject<UGeometryCollectionFactory>();
81   Записывает в GeometryCollection значение static_cast<UGeometryCollection*>( GeometryCollectionFactory->FactoryCreateNew(UGeometryCollection::StaticClass(), NewAsset.Package, FName("GeometryCollectionAsset"), RF_Standalone | RF_Public, nullptr, GWarn))
```

<a id="sym-247593"></a>

## FGeometryCollectionAsset::Finalize

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/GeometryCollectionConversion.cpp, строка 91 · function

```
void FGeometryCollectionAsset::Finalize() const
```

AST · строки 91–99

```
93 Если (ensure(IsCreated()))
95   Вызывает FAssetRegistryModule::AssetCreated(GeometryCollection)
96   Вызывает GeometryCollection->MarkPackageDirty()
97   Вызывает Package->SetDirtyFlag(true)
```

<a id="sym-247594"></a>

## FGeometryCollectionConversion::CreateGeometryCollectionCommand

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/GeometryCollectionConversion.cpp, строка 102 · function

```
void FGeometryCollectionConversion::CreateGeometryCollectionCommand(UWorld * World)
```

AST · строки 102–107

```
104 Объявляет — FGeometryCollectionAsset GeometryCollectionAsset;
105 Вызывает GeometryCollectionAsset.Create()
106 Вызывает GeometryCollectionAsset.Finalize()
```

<a id="sym-247595"></a>

## FGeometryCollectionConversion::CreateFromSelectedActorsCommand

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/GeometryCollectionConversion.cpp, строка 109 · function

```
void FGeometryCollectionConversion::CreateFromSelectedActorsCommand(UWorld * World)
```

AST · строки 109–172

```
112 Объявляет — USelection* SelectedActors = GEditor->GetSelectedActors();
113 Если (!SelectedActors)
115   Завершает вызов без значения
118 Объявляет — FGeometryCollectionAsset GeometryCollectionAsset;
119 Цикл — for (FSelectionIterator Iter(*SelectedActors); Iter; ++Iter)
121   Если (AActor* Actor = Cast<AActor>(*Iter))
123     Объявляет — TArray<UStaticMeshComponent*> StaticMeshComponents;
124     Вызывает Actor->GetComponents(StaticMeshComponents)
125     Если (StaticMeshComponents.Num() > 0)
127       Цикл — for (int Index = 0; Index < StaticMeshComponents.Num(); Index++)
129         Если (StaticMeshComponents[Index]->GetStaticMesh())
131           Если (!GeometryCollectionAsset.IsCreated())
133             Вызывает GeometryCollectionAsset.Create()
135           Вызывает FGeometryCollectionEngineConversion::AppendStaticMesh( StaticMeshComponents[Index]->GetStaticMesh(), StaticMeshComponents[Index], Actor->GetTransform(), GeometryCollectionAsset.GeometryCollection)
144     Объявляет — TArray<USkeletalMeshComponent*> SkeletalMeshComponents;
145     Вызывает Actor->GetComponents(SkeletalMeshComponents)
146     Если (SkeletalMeshComponents.Num() > 0)
148       Цикл — for (int Index = 0; Index < SkeletalMeshComponents.Num(); Index++)
150         Если (SkeletalMeshComponents[Index]->GetSkeletalMeshAsset())
152           Если (!GeometryCollectionAsset.IsCreated())
154             Вызывает GeometryCollectionAsset.Create()
156           Вызывает FGeometryCollectionEngineConversion::AppendSkeletalMesh( SkeletalMeshComponents[Index]->GetSkeletalMeshAsset(), SkeletalMeshComponents[Index], Actor->GetTransform(), GeometryCollectionAsset.GeometryCollection)
167 Если (GeometryCollectionAsset.IsCreated())
169   Вызывает GeometryCollectionAlgo::PrepareForSimulation(GeometryCollectionAsset.GeometryCollection->GetGeometryCollection().Get())
170   Вызывает GeometryCollectionAsset.Finalize()
```

<a id="sym-247596"></a>

## FGeometryCollectionConversion::CreateFromSelectedAssetsCommand

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/GeometryCollectionConversion.cpp, строка 174 · function

```
void FGeometryCollectionConversion::CreateFromSelectedAssetsCommand(UWorld * World)
```

AST · строки 174–216

```
177 Объявляет — FGeometryCollectionAsset GeometryCollectionAsset;
179 Объявляет — TArray<FAssetData> SelectedAssets;
180 Вызывает GEditor->GetContentBrowserSelections(SelectedAssets)
181 Перебор — for (const FAssetData& AssetData : SelectedAssets)
183   Если (AssetData.GetAsset()->IsA<UStaticMesh>())
185     Вызывает UE_LOGF(UGeometryCollectionConversionLogging, Log, "Static Mesh Content Browser : %ls", *AssetData.GetClass()->GetName())
186     Если (!GeometryCollectionAsset.IsCreated())
188       Вызывает GeometryCollectionAsset.Create()
190     Вызывает FGeometryCollectionEngineConversion::AppendStaticMesh( static_cast<const UStaticMesh*>(AssetData.GetAsset()), nullptr, FTransform(), GeometryCollectionAsset.GeometryCollection)
196   Иначе
196     Если (AssetData.GetAsset()->IsA<USkeletalMesh>())
198       Вызывает UE_LOGF(UGeometryCollectionConversionLogging, Log, "Skeletal Mesh Content Browser : %ls", *AssetData.GetClass()->GetName())
199       Если (!GeometryCollectionAsset.IsCreated())
201         Вызывает GeometryCollectionAsset.Create()
203       Вызывает FGeometryCollectionEngineConversion::AppendSkeletalMesh( static_cast<const USkeletalMesh *>(AssetData.GetAsset()), nullptr, FTransform(), GeometryCollectionAsset.GeometryCollection)
211 Если (GeometryCollectionAsset.IsCreated())
213   Вызывает GeometryCollectionAlgo::PrepareForSimulation(GeometryCollectionAsset.GeometryCollection->GetGeometryCollection().Get())
214   Вызывает GeometryCollectionAsset.Finalize()
```

<a id="sym-247597"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/GeometryCollectionEditorPlugin.cpp, строка 38 · function

```
IMPLEMENT_MODULE(IGeometryCollectionEditorPlugin,GeometryCollectionEditor)
```

Границы Ctags · строки 38–267

```
45 Вызывает FGeometryCollectionEditorStyle::Get()
47 Вызывает FGeometryCollectionSelectionCommands::Register()
49 Записывает в AssetBroker значение new FGeometryCollectionAssetBroker()
50 Вызывает FComponentAssetBrokerage::RegisterBroker(MakeShareable(AssetBroker), UGeometryCollectionComponent::StaticClass(), true, true)
52 Если (GIsEditor && !IsRunningCommandlet())
54   Вызывает EditorCommands.Add(IConsoleManager::Get().RegisterConsoleCommand( TEXT("GeometryCollection.CreateFromSelectedActors"), TEXT("Creates a GeometryCollection from the selected Actors that contain Skeletal and Statict Mesh Components"), FConsoleCommandWithWorldDelegate::CreateStatic(&FGeometryCollectionConversion::CreateFromSelectedActorsCommand), ECVF_Default ))
60   Вызывает EditorCommands.Add(IConsoleManager::Get().RegisterConsoleCommand( TEXT("GeometryCollection.CreateFromSelectedAssets"), TEXT("Creates a GeometryCollection from the selected Skeletal Mesh and Static Mesh Assets"), FConsoleCommandWithWorldDelegate::CreateStatic(&FGeometryCollectionConversion::CreateFromSelectedAssetsCommand), ECVF_Default ))
66   Вызывает EditorCommands.Add(IConsoleManager::Get().RegisterConsoleCommand( TEXT("GeometryCollection.ToString"), TEXT("Dump the contents of the collection to the log file. WARNING: The collection can be very large."), FConsoleCommandWithWorldDelegate::CreateStatic(&FGeometryCollectionCommands::ToString), ECVF_Default ))
72   Вызывает EditorCommands.Add(IConsoleManager::Get().RegisterConsoleCommand( TEXT("GeometryCollection.ClusterAlongYZPlane"), TEXT("Debuigging command to split the unclustered geometry collection along the YZPlane."), FConsoleCommandWithWorldDelegate::CreateStatic(&FGeometryCollectionCommands::SplitAcrossYZPlane), ECVF_Default ))
78   Вызывает EditorCommands.Add(IConsoleManager::Get().RegisterConsoleCommand( TEXT("GeometryCollection.DeleteGeometry"), TEXT("Delete geometry by transform name."), FConsoleCommandWithWorldAndArgsDelegate::CreateStatic(&FGeometryCollectionCommands::DeleteGeometry), ECVF_Default ))
84   Вызывает EditorCommands.Add(IConsoleManager::Get().RegisterConsoleCommand( TEXT("GeometryCollection.SelectAllGeometry"), TEXT("Select all geometry in hierarchy."), FConsoleCommandWithWorldAndArgsDelegate::CreateStatic(&FGeometryCollectionCommands::SelectAllGeometry), ECVF_Default ))
90   Вызывает EditorCommands.Add(IConsoleManager::Get().RegisterConsoleCommand( TEXT("GeometryCollection.SelectNone"), TEXT("Deselect all geometry in hierarchy."), FConsoleCommandWithWorldAndArgsDelegate::CreateStatic(&FGeometryCollectionCommands::SelectNone), ECVF_Default ))
96   Вызывает EditorCommands.Add(IConsoleManager::Get().RegisterConsoleCommand( TEXT("GeometryCollection.SelectLessThenVolume"), TEXT("Select all geometry with a volume less than specified."), FConsoleCommandWithWorldAndArgsDelegate::CreateStatic(&FGeometryCollectionCommands::SelectLessThenVolume), ECVF_Default ))
102   Вызывает EditorCommands.Add(IConsoleManager::Get().RegisterConsoleCommand( TEXT("GeometryCollection.SelectInverseGeometry"), TEXT("Deselect inverse of currently selected geometry in hierarchy."), FConsoleCommandWithWorldAndArgsDelegate::CreateStatic(&FGeometryCollectionCommands::SelectInverseGeometry), ECVF_Default ))
108   Вызывает EditorCommands.Add(IConsoleManager::Get().RegisterConsoleCommand( TEXT("GeometryCollection.WriteToHeaderFile"), TEXT("Dump the contents of the collection to a header file. WARNING: The collection can be very large."), FConsoleCommandWithWorldAndArgsDelegate::CreateStatic(&FGeometryCollectionCommands::WriteToHeaderFile), ECVF_Default ))
114   Вызывает EditorCommands.Add(IConsoleManager::Get().RegisterConsoleCommand( TEXT("GeometryCollection.WriteToOBJFile"), TEXT("Dump the contents of the collection to an OBJ file. WARNING: The collection can be very large."), FConsoleCommandWithWorldAndArgsDelegate::CreateStatic(&FGeometryCollectionCommands::WriteToOBJFile), ECVF_Default ))
120   Вызывает EditorCommands.Add(IConsoleManager::Get().RegisterConsoleCommand( TEXT("GeometryCollection.BuildProximityDatabase"), TEXT("Build the Proximity information in the GeometryGroup for the selected collection."), FConsoleCommandWithWorldAndArgsDelegate::CreateStatic(&FGeometryCollectionCommands::BuildProximityDatabase), ECVF_Default ))
126   Вызывает EditorCommands.Add(IConsoleManager::Get().RegisterConsoleCommand( TEXT("GeometryCollection.DeleteCoincidentVertices"), TEXT("Delete coincident vertices on a GeometryCollection. WARNING: The collection can be very large."), FConsoleCommandWithWorldAndArgsDelegate::CreateStatic(&FGeometryCollectionCommands::DeleteCoincidentVertices), ECVF_Default ))
132   Вызывает EditorCommands.Add(IConsoleManager::Get().RegisterConsoleCommand( TEXT("GeometryCollection.DeleteZeroAreaFaces"), TEXT("Delete zero area faces on a GeometryCollection. WARNING: The collection can be very large."), FConsoleCommandWithWorldAndArgsDelegate::CreateStatic(&FGeometryCollectionCommands::DeleteZeroAreaFaces), ECVF_Default ))
138   Вызывает EditorCommands.Add(IConsoleManager::Get().RegisterConsoleCommand( TEXT("GeometryCollection.DeleteHiddenFaces"), TEXT("Delete hidden faces on a GeometryCollection. WARNING: The collection can be very large."), FConsoleCommandWithWorldDelegate::CreateStatic(&FGeometryCollectionCommands::DeleteHiddenFaces), ECVF_Default ))
144   Вызывает EditorCommands.Add(IConsoleManager::Get().RegisterConsoleCommand( TEXT("GeometryCollection.DeleteStaleVertices"), TEXT("Delete stale vertices on a GeometryCollection. WARNING: The collection can be very large."), FConsoleCommandWithWorldDelegate::CreateStatic(&FGeometryCollectionCommands::DeleteStaleVertices), ECVF_Default ))
150   Вызывает EditorCommands.Add(IConsoleManager::Get().RegisterConsoleCommand( TEXT("GeometryCollection.PrintStatistics"), TEXT("Prints statistics of the contents of the collection."), FConsoleCommandWithWorldDelegate::CreateStatic(&FGeometryCollectionCommands::PrintStatistics), ECVF_Default ))
156   Вызывает EditorCommands.Add(IConsoleManager::Get().RegisterConsoleCommand( TEXT("GeometryCollection.PrintDetailedStatistics"), TEXT("Prints detailed statistics of the contents of the collection."), FConsoleCommandWithWorldDelegate::CreateStatic(&FGeometryCollectionCommands::PrintDetailedStatistics), ECVF_Default ))
162   Вызывает EditorCommands.Add(IConsoleManager::Get().RegisterConsoleCommand( TEXT("GeometryCollection.PrintDetailedStatisticsSummary"), TEXT("Prints detailed statistics of the contents of the selected collection(s)."), FConsoleCommandWithWorldDelegate::CreateStatic(&FGeometryCollectionCommands::PrintDetailedStatisticsSummary), ECVF_Default ))
168   Вызывает EditorCommands.Add(IConsoleManager::Get().RegisterConsoleCommand( TEXT("GeometryCollection.SetupNestedBoneAsset"), TEXT("Converts the selected GeometryCollectionAsset into a test asset."), FConsoleCommandWithWorldDelegate::CreateStatic(&FGeometryCollectionCommands::SetupNestedBoneAsset), ECVF_Default ))
174   Вызывает EditorCommands.Add(IConsoleManager::Get().RegisterConsoleCommand( TEXT("GeometryCollection.SetupTwoClusteredCubesAsset"), TEXT("Addes two clustered cubes to the selected actor."), FConsoleCommandWithWorldDelegate::CreateStatic(&FGeometryCollectionCommands::SetupTwoClusteredCubesAsset), ECVF_Default ))
180   Вызывает EditorCommands.Add(IConsoleManager::Get().RegisterConsoleCommand( TEXT("GeometryCollection.Heal"), TEXT("Tries to fill holes in go."), FConsoleCommandWithWorldDelegate::CreateStatic(&FGeometryCollectionCommands::HealGeometry), ECVF_Default ))
186   Вызывает EditorCommands.Add(IConsoleManager::Get().RegisterConsoleCommand( TEXT("GeometryCollection.SetNamedAttributeValues"), TEXT("Command to set attributes within a named group."), FConsoleCommandWithWorldAndArgsDelegate::CreateStatic(&FGeometryCollectionCommands::SetNamedAttributeValues), ECVF_Default ))
195 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::Get().LoadModuleChecked<FLevelEditorModule>("LevelEditor");
196 Объявляет — TSharedRef<FUICommandList> CommandList = LevelEditorModule.GetGlobalLevelEditorActions();
197 Вызывает CommandList->MapAction( FGeometryCollectionSelectionCommands::Get().SelectAllGeometry, FExecuteAction::CreateLambda([]() { FGeometryCollectionCommands::SelectAllGeometry(TArray<FString>(), nullptr); }))
203 Вызывает CommandList->MapAction( FGeometryCollectionSelectionCommands::Get().SelectNone, FExecuteAction::CreateLambda([]() { FGeometryCollectionCommands::SelectNone(TArray<FString>(), nullptr); }))
209 Вызывает CommandList->MapAction( FGeometryCollectionSelectionCommands::Get().SelectInverseGeometry, FExecuteAction::CreateLambda([]() { FGeometryCollectionCommands::SelectInverseGeometry(TArray<FString>(), nullptr); }))
217 Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
218 Вызывает ModularFeatures.RegisterModularFeature(ITargetCacheProvider::GetFeatureName(), &TargetCacheProvider)
221 Объявляет — FPropertyEditorModule* PropertyModule = FModuleManager::GetModulePtr<FPropertyEditorModule>("PropertyEditor");
222 Если (PropertyModule)
224   Вызывает PropertyModule->RegisterCustomPropertyTypeLayout("GeomComponentCacheParameters", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FGeomComponentCacheParametersCustomization::MakeInstance))
225   Вызывает PropertyModule->RegisterCustomPropertyTypeLayout("GeometryCollectionDebugDrawWarningMessage", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FWarningMessageCustomization::MakeInstance))
227   Объявляет — const FName GeometryCollectionName = UGeometryCollection::StaticClass()->GetFName();
228   Вызывает PropertyModule->RegisterCustomClassLayout(GeometryCollectionName, FOnGetDetailCustomizationInstance::CreateStatic(&FGeometryCollectionCustomization::MakeInstance))
232 Вызывает FEditorModeRegistry::Get().RegisterMode<FGeometryCollectionSelectRigidBodyEdMode>( FGeometryCollectionSelectRigidBodyEdMode::EditorModeID, NSLOCTEXT("GeometryCollectionSelectRigidBody", "GeometryCollectionSelectRigidBodyEdMode", "Geometry Collection Select Editor Mode"))
237 Записывает в StyleSet значение MakeShared<FSlateStyleSet>(GetEditorStyleName())
239 Вызывает StyleSet->SetContentRoot(FPaths::EngineContentDir() / TEXT("Editor/Slate"))
240 Вызывает StyleSet->SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
242 Вызывает StyleSet->Set("GeomCacheCompat.Error", new BOX_BRUSH(StyleSet, "Common/RoundedSelection_16x", 4.0f / 16.0f, FLinearColor(0.728f, 0.0f, 0.0f)))
243 Вызывает StyleSet->Set("GeomCacheCompat.Warning", new BOX_BRUSH(StyleSet, "Common/RoundedSelection_16x", 4.0f / 16.0f, FLinearColor(0.728f, 0.364f, 0.003f)))
244 Вызывает StyleSet->Set("GeomCacheCompat.OK", new BOX_BRUSH(StyleSet, "Common/RoundedSelection_16x", 4.0f / 16.0f, FLinearColor(0.10616f, 0.48777f, 0.10616f)))
246 Вызывает StyleSet->Set("GeomCacheCompat.Font", FTextBlockStyle() .SetFont(DEFAULT_FONT("Bold", 10)) .SetColorAndOpacity(FLinearColor(1.0f, 1.0f, 1.0f)) .SetHighlightColor(FLinearColor(1.0f, 1.0f, 1.0f)) .SetShadowOffset(FVector2D(1, 1)) .SetShadowColorAndOpacity(FLinearColor(0, 0, 0, 0.9f)))
253 Вызывает UE::Dataflow::Private::RegisterMedialSkeletonRenderableType()
255 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*StyleSet.Get())
257 Вызывает UThumbnailManager::Get().RegisterCustomRenderer(UGeometryCollection::StaticClass(), UGeometryCollectionThumbnailRenderer::StaticClass())
260 Вызывает UToolMenus::RegisterStartupCallback( FSimpleMulticastDelegate::FDelegate::CreateRaw(this, &IGeometryCollectionEditorPlugin::RegisterMenus))
263 Вызывает FDataflowTemplateRegistry::Get().RegisterTemplateFolder(UGeometryCollection::StaticClass(), { TEXT("/GeometryCollectionPlugin/DataflowTemplates"), FSlateIcon("GeometryCollectionEditorStyle", "ClassThumbnail.GeometryCollection") })
266 Записывает в DataflowMenusHandle значение UE::DataflowAssetDefinitionHelpers::RegisterDataflowAssetMenus(UGeometryCollection::StaticClass())
```

<a id="sym-247598"></a>

## IMPLEMENT_MODULE::__anon182e52070102

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/GeometryCollectionEditorPlugin.cpp, строка 200 · function

```
IMPLEMENT_MODULE::__anon182e52070102()
```

Лямбда AST · строки 200–202

```
199 Захват лямбды — []
201 Вызывает FGeometryCollectionCommands::SelectAllGeometry(TArray<FString>(), nullptr)
```

<a id="sym-247599"></a>

## IMPLEMENT_MODULE::__anon182e52070202

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/GeometryCollectionEditorPlugin.cpp, строка 206 · function

```
IMPLEMENT_MODULE::__anon182e52070202()
```

Лямбда AST · строки 206–208

```
205 Захват лямбды — []
207 Вызывает FGeometryCollectionCommands::SelectNone(TArray<FString>(), nullptr)
```

<a id="sym-247600"></a>

## IMPLEMENT_MODULE::__anon182e52070302

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/GeometryCollectionEditorPlugin.cpp, строка 212 · function

```
IMPLEMENT_MODULE::__anon182e52070302()
```

Лямбда AST · строки 212–214

```
211 Захват лямбды — []
213 Вызывает FGeometryCollectionCommands::SelectInverseGeometry(TArray<FString>(), nullptr)
```

<a id="sym-247601"></a>

## IGeometryCollectionEditorPlugin::ShutdownModule

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/GeometryCollectionEditorPlugin.cpp, строка 270 · function

```
void IGeometryCollectionEditorPlugin::ShutdownModule()
```

AST · строки 270–313

```
272 Если (UObjectInitialized())
274   Вызывает UE::DataflowAssetDefinitionHelpers::UnregisterDataflowAssetMenus(DataflowMenusHandle)
276   Вызывает UThumbnailManager::Get().UnregisterCustomRenderer(UGeometryCollection::StaticClass())
278   Вызывает FComponentAssetBrokerage::UnregisterBroker(MakeShareable(AssetBroker))
281   Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
282   Вызывает ModularFeatures.UnregisterModularFeature(ITargetCacheProvider::GetFeatureName(), &TargetCacheProvider)
285   Объявляет — FPropertyEditorModule* PropertyModule = FModuleManager::GetModulePtr<FPropertyEditorModule>("PropertyEditor");
286   Если (PropertyModule)
288     Вызывает PropertyModule->UnregisterCustomPropertyTypeLayout("GeomCollectionCacheParameters")
289     Вызывает PropertyModule->UnregisterCustomPropertyTypeLayout("GeometryCollectionDebugDrawActorSelectedRigidBody")
290     Вызывает PropertyModule->UnregisterCustomPropertyTypeLayout("GeometryCollectionDebugDrawWarningMessage")
292     Объявляет — const FName GeometryCollectionName = UGeometryCollection::StaticClass()->GetFName();
293     Вызывает PropertyModule->UnregisterCustomClassLayout(GeometryCollectionName)
297   Вызывает FEditorModeRegistry::Get().UnregisterMode(FGeometryCollectionSelectRigidBodyEdMode::EditorModeID)
300   Вызывает UToolMenus::UnRegisterStartupCallback(this)
301   Вызывает UToolMenus::UnregisterOwner(this)
304   Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::Get().LoadModuleChecked<FLevelEditorModule>("LevelEditor");
305   Объявляет — TSharedRef<FUICommandList> CommandList = LevelEditorModule.GetGlobalLevelEditorActions();
306   Вызывает CommandList->UnmapAction(FGeometryCollectionSelectionCommands::Get().SelectAllGeometry)
307   Вызывает CommandList->UnmapAction(FGeometryCollectionSelectionCommands::Get().SelectNone)
308   Вызывает CommandList->UnmapAction(FGeometryCollectionSelectionCommands::Get().SelectInverseGeometry)
311   Вызывает FGeometryCollectionSelectionCommands::Unregister()
```

<a id="sym-247602"></a>

## IGeometryCollectionEditorPlugin::GetEditorStyleName

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/GeometryCollectionEditorPlugin.cpp, строка 315 · function

```
FName IGeometryCollectionEditorPlugin::GetEditorStyleName()
```

Возвращает результат TEXT с аргументами "GeometryCollectionStyle". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 315–318

```
317 Возвращает TEXT("GeometryCollectionStyle")
```

<a id="sym-247603"></a>

## IGeometryCollectionEditorPlugin::GetEditorStyle

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/GeometryCollectionEditorPlugin.cpp, строка 320 · function

```
const ISlateStyle * IGeometryCollectionEditorPlugin::GetEditorStyle()
```

AST · строки 320–323

```
322 Возвращает FSlateStyleRegistry::FindSlateStyle(GetEditorStyleName())
```

<a id="sym-247604"></a>

## IGeometryCollectionEditorPlugin::CreateGeometrySelectionMenu

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/GeometryCollectionEditorPlugin.cpp, строка 325 · function

```
void IGeometryCollectionEditorPlugin::CreateGeometrySelectionMenu(FMenuBuilder & InMenuBuilder)
```

AST · строки 325–330

```
327 Вызывает InMenuBuilder.AddMenuEntry(FGeometryCollectionSelectionCommands::Get().SelectAllGeometry)
328 Вызывает InMenuBuilder.AddMenuEntry(FGeometryCollectionSelectionCommands::Get().SelectNone)
329 Вызывает InMenuBuilder.AddMenuEntry(FGeometryCollectionSelectionCommands::Get().SelectInverseGeometry)
```

<a id="sym-247605"></a>

## IGeometryCollectionEditorPlugin::OnExtendLevelEditorViewMenu

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/GeometryCollectionEditorPlugin.cpp, строка 332 · function

```
TSharedRef<FExtender> IGeometryCollectionEditorPlugin::OnExtendLevelEditorViewMenu(const TSharedRef<FUICommandList> InCommandList)
```

AST · строки 332–344

```
334 Объявляет — TSharedRef<FExtender> Extender(new FExtender());
336 Вызывает Extender->AddMenuExtension( "SelectGeometryCollections", EExtensionHook::After, nullptr, FMenuExtensionDelegate::CreateRaw(this, &IGeometryCollectionEditorPlugin::CreateGeometrySelectionMenu) )
343 Возвращает Extender
```

<a id="sym-247606"></a>

## IGeometryCollectionEditorPlugin::RegisterMenus

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/GeometryCollectionEditorPlugin.cpp, строка 346 · function

```
void IGeometryCollectionEditorPlugin::RegisterMenus()
```

AST · строки 346–372

```
348 Объявляет — FToolMenuOwnerScoped OwnerScoped(this);
351 Объявляет — UToolMenu* Menu = UToolMenus::Get()->ExtendMenu("LevelEditor.MainMenu.Select.GeometryCollections");
353 Объявляет — FToolMenuSection& Section = Menu->AddSection( "GeometryCollections", NSLOCTEXT("LevelViewportContextMenu", "GeometryCollectionHeading", "Geometry Collection") );
358 Вызывает Section.AddMenuEntry(FGeometryCollectionSelectionCommands::Get().SelectAllGeometry)
359 Вызывает Section.AddMenuEntry(FGeometryCollectionSelectionCommands::Get().SelectNone)
360 Вызывает Section.AddMenuEntry(FGeometryCollectionSelectionCommands::Get().SelectInverseGeometry)
363 Записывает в ViewMenuExtender значение FLevelEditorModule::FLevelEditorMenuExtender::CreateRaw( this, &IGeometryCollectionEditorPlugin::OnExtendLevelEditorViewMenu )
367 Объявляет — FLevelEditorModule& LevelEditor = FModuleManager::LoadModuleChecked<FLevelEditorModule>(TEXT("LevelEditor"));
368 Объявляет — TArray<FLevelEditorModule::FLevelEditorMenuExtender>& MenuExtenders = LevelEditor.GetAllLevelEditorToolbarViewMenuExtenders();
370 Вызывает MenuExtenders.Add(ViewMenuExtender)
371 Записывает в ViewMenuExtenderHandle значение MenuExtenders.Last().GetHandle()
```

<a id="sym-247607"></a>

## FGeometryCollectionEditorStyle::FGeometryCollectionEditorStyle

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/GeometryCollectionEditorStyle.h, строка 10 · function

```
FGeometryCollectionEditorStyle::FGeometryCollectionEditorStyle()
```

AST · строки 10–21

```
10 Инициализирует — : FSlateStyleSet("GeometryCollectionEditorStyle")
12 Объявляет — const FVector2D Icon16x16(16.f, 16.f);
13 Объявляет — const FVector2D Icon64x64(64.f, 64.f);
15 Вызывает SetContentRoot(FPaths::EnginePluginsDir() / TEXT("Experimental/GeometryCollectionPlugin/Resources"))
17 Вызывает Set("ClassIcon.GeometryCollection", new FSlateImageBrush(RootToContentDir(TEXT("GeometryCollection_16x.png")), Icon16x16))
18 Вызывает Set("ClassThumbnail.GeometryCollection", new FSlateImageBrush(RootToContentDir(TEXT("GeometryCollection_64x.png")), Icon64x64))
20 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-247608"></a>

## FGeometryCollectionEditorStyle::~FGeometryCollectionEditorStyle

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/GeometryCollectionEditorStyle.h, строка 23 · function

```
FGeometryCollectionEditorStyle::~FGeometryCollectionEditorStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 23–26

```
25 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-247609"></a>

## FGeometryCollectionEditorStyle::Get

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/GeometryCollectionEditorStyle.h, строка 30 · function

```
FGeometryCollectionEditorStyle & FGeometryCollectionEditorStyle::Get()
```

Границы Ctags · строки 30–37

```
32 Если (!Singleton.IsSet())
34   Вызывает Singleton.Emplace()
36 Возвращает Singleton.GetValue()
```

<a id="sym-247610"></a>

## FGeometryCollectionEditorStyle::Destroy

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/GeometryCollectionEditorStyle.h, строка 39 · function

```
void FGeometryCollectionEditorStyle::Destroy()
```

Передаёт управление Singleton.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 39–42

```
41 Вызывает Singleton.Reset()
```

<a id="sym-247611"></a>

## UGeometryCollectionFactory::UGeometryCollectionFactory

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/GeometryCollectionFactory.cpp, строка 27 · function

```
UGeometryCollectionFactory::UGeometryCollectionFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 27–33

```
28 Инициализирует — : Super(ObjectInitializer)
30 Записывает в bCreateNew значение true
31 Записывает в bEditAfterNew значение true
32 Записывает в SupportedClass значение UGeometryCollection::StaticClass()
```

<a id="sym-247612"></a>

## UGeometryCollectionFactory::StaticFactoryCreateNew

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/GeometryCollectionFactory.cpp, строка 35 · function

```
UGeometryCollection * UGeometryCollectionFactory::StaticFactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 35–38

```
37 Возвращает static_cast<UGeometryCollection*>(NewObject<UGeometryCollection>(InParent, Class, Name, Flags | RF_Transactional | RF_Public | RF_Standalone))
```

<a id="sym-247613"></a>

## AppendActorComponentsRecursive

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/GeometryCollectionFactory.cpp, строка 40 · function

```
void AppendActorComponentsRecursive(const AActor * Actor,TArray<GeometryCollectionStaticMeshConversionTuple> & StaticMeshList,TArray<GeometryCollectionSkeletalMeshConversionTuple> & SkeletalMeshList,TArray<GeometryCollectionTuple> & GeometryCollectionList)
```

AST · строки 40–106

```
46 Объявляет — FTransform ActorTransform = Actor->GetTransform();
48 Объявляет — TArray<UStaticMeshComponent*> StaticMeshComponents;
49 Вызывает Actor->GetComponents(StaticMeshComponents)
50 Если (StaticMeshComponents.Num() > 0)
52   Цикл — for (int Index = 0; Index < StaticMeshComponents.Num(); Index++)
54     Если (StaticMeshComponents[Index]->GetStaticMesh())
56       Вызывает StaticMeshList.Add(GeometryCollectionStaticMeshConversionTuple( StaticMeshComponents[Index]->GetStaticMesh(), StaticMeshComponents[Index], StaticMeshComponents[Index]->GetComponentTransform()))
64 Объявляет — TArray<USkeletalMeshComponent*> SkeletalMeshComponents;
65 Вызывает Actor->GetComponents(SkeletalMeshComponents)
66 Если (SkeletalMeshComponents.Num() > 0)
68   Цикл — for (int Index = 0; Index < SkeletalMeshComponents.Num(); Index++)
70     Если (SkeletalMeshComponents[Index]->GetSkeletalMeshAsset())
72       Вызывает SkeletalMeshList.Add(GeometryCollectionSkeletalMeshConversionTuple( SkeletalMeshComponents[Index]->GetSkeletalMeshAsset(), SkeletalMeshComponents[Index], SkeletalMeshComponents[Index]->GetComponentTransform()))
80 Объявляет — TArray<UGeometryCollectionComponent*> GeometryCollectionComponents;
81 Вызывает Actor->GetComponents(GeometryCollectionComponents)
82 Если (GeometryCollectionComponents.Num() > 0)
84   Цикл — for (int Index = 0; Index < GeometryCollectionComponents.Num(); Index++)
86     Если (GeometryCollectionComponents[Index]->GetRestCollection())
88       Вызывает GeometryCollectionList.Add(GeometryCollectionTuple( GeometryCollectionComponents[Index]->GetRestCollection(), GeometryCollectionComponents[Index], GeometryCollectionComponents[Index]->GetComponentTransform()))
96 Объявляет — TArray<UChildActorComponent*> ChildActorComponents;
97 Вызывает Actor->GetComponents(ChildActorComponents)
98 Перебор — for (UChildActorComponent* ChildComponent : ChildActorComponents)
100   Объявляет — AActor* ChildActor = ChildComponent->GetChildActor();
101   Если (ChildActor)
103     Вызывает AppendActorComponentsRecursive(ChildActor, StaticMeshList, SkeletalMeshList, GeometryCollectionList)
```

<a id="sym-247614"></a>

## UGeometryCollectionFactory::FactoryCreateNew

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/GeometryCollectionFactory.cpp, строка 108 · function

```
UObject * UGeometryCollectionFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 108–205

```
110 Объявляет — FTransform LastTransform = FTransform::Identity;
111 Объявляет — TArray< GeometryCollectionStaticMeshConversionTuple > StaticMeshList;
112 Объявляет — TArray< GeometryCollectionSkeletalMeshConversionTuple > SkeletalMeshList;
113 Объявляет — TArray< GeometryCollectionTuple > GeometryCollectionList;
115 Объявляет — TArray<FAssetData> SelectedAssets;
116 Вызывает GEditor->GetContentBrowserSelections(SelectedAssets)
118 Перебор — for (const FAssetData& AssetData : SelectedAssets)
120   Если (AssetData.GetAsset()->IsA<UStaticMesh>())
122     Объявляет — UStaticMeshComponent *DummyValue(NULL);
123     Вызывает StaticMeshList.Add(GeometryCollectionStaticMeshConversionTuple(static_cast<const UStaticMesh *>(AssetData.GetAsset()), DummyValue, FTransform()))
125   Иначе
125     Если (AssetData.GetAsset()->IsA<USkeletalMesh>())
127       Объявляет — USkeletalMeshComponent *DummyValue(NULL);
128       Вызывает SkeletalMeshList.Add(GeometryCollectionSkeletalMeshConversionTuple(static_cast<const USkeletalMesh *>(AssetData.GetAsset()), DummyValue, FTransform()))
130     Иначе
130       Если (AssetData.GetAsset()->IsA<UGeometryCollection>())
132         Объявляет — UGeometryCollectionComponent *DummyValue(NULL);
133         Вызывает GeometryCollectionList.Add(GeometryCollectionTuple(static_cast<const UGeometryCollection *>(AssetData.GetAsset()), DummyValue, FTransform()))
138 Если (USelection* SelectedActors = GEditor->GetSelectedActors())
140   Цикл — for (FSelectionIterator Iter(*SelectedActors); Iter; ++Iter)
142     Если (AActor* Actor = Cast<AActor>(*Iter))
144       Вызывает AppendActorComponentsRecursive(Actor, StaticMeshList, SkeletalMeshList, GeometryCollectionList)
146       Если (SelectedActors->GetBottom<AActor>() == Actor)
148         Записывает в LastTransform значение Actor->GetTransform()
149         Вызывает LastTransform.SetScale3D(FVector(1.f, 1.f, 1.f))
155 Объявляет — UGeometryCollection* NewGeometryCollection = StaticFactoryCreateNew(Class, InParent, Name, Flags, Context, Warn);
157 Перебор — for (GeometryCollectionStaticMeshConversionTuple & StaticMeshData : StaticMeshList)
159   Вызывает FGeometryCollectionEngineConversion::AppendStaticMesh(StaticMeshData.Get<0>(), StaticMeshData.Get<1>(), StaticMeshData.Get<2>(), NewGeometryCollection, false)
162 Перебор — for (GeometryCollectionSkeletalMeshConversionTuple & SkeletalMeshData : SkeletalMeshList)
164   Вызывает FGeometryCollectionEngineConversion::AppendSkeletalMesh(SkeletalMeshData.Get<0>(), SkeletalMeshData.Get<1>(), SkeletalMeshData.Get<2>(), NewGeometryCollection, false)
167 Перебор — for (GeometryCollectionTuple & GeometryCollectionData : GeometryCollectionList)
169   Вызывает NewGeometryCollection->AppendGeometry(*GeometryCollectionData.Get<0>(), false, GeometryCollectionData.Get<2>())
173 Вызывает NewGeometryCollection->InitializeMaterials(false)
174 Вызывает GeometryCollectionAlgo::PrepareForSimulation(NewGeometryCollection->GetGeometryCollection().Get())
178 Если (TSharedPtr<FGeometryCollection, ESPMode::ThreadSafe> Collection = NewGeometryCollection->GetGeometryCollection())
180   Объявляет — TManagedArray<int32> & Parent = Collection->Parent;
181   Объявляет — TManagedArray<FTransform3f>& Transform = Collection->Transform;
183   Цикл — for(int TransformGroupIndex =0; TransformGroupIndex<Collection->Transform.Num(); TransformGroupIndex++)
185     Если (Parent[TransformGroupIndex] == FGeometryCollection::Invalid)
187       Записывает в Transform[TransformGroupIndex] значение Transform[TransformGroupIndex].GetRelativeTransform(FTransform3f(LastTransform))
192 Вызывает UE::DataflowAssetDefinitionHelpers::SetDataflowFromTemplatePicker(NewGeometryCollection)
203 Вызывает NewGeometryCollection->Modify()
204 Возвращает NewGeometryCollection
```

<a id="sym-247615"></a>

## FTargetCacheProviderEditor::GetCacheForCollection

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/GeometryCollectionProviderEditor.cpp, строка 12 · function

```
UGeometryCollectionCache * FTargetCacheProviderEditor::GetCacheForCollection(const UGeometryCollection * InCollection)
```

AST · строки 12–25

```
15 Объявляет — UPackage* CollectionPackage = InCollection->GetOutermost();
16 Вызывает check(CollectionPackage)
18 Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools");
19 Объявляет — FString PackageName;
20 Объявляет — FString AssetName;
21 Вызывает AssetToolsModule.Get().CreateUniqueAssetName(CollectionPackage->GetName(), TEXT("_Cache"), PackageName, AssetName)
23 Объявляет — UObject* NewCacheObj = AssetToolsModule.Get().CreateAsset(AssetName, FPackageName::GetLongPackagePath(PackageName), UGeometryCollectionCache::StaticClass(), nullptr);
24 Возвращает CastChecked<UGeometryCollectionCache>(NewCacheObj)
```

<a id="sym-247616"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/GeometryCollectionSelectRigidBodyEdMode.cpp, строка 19 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogGeometryCollectionSelectRigidBodyEdMode,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-247617"></a>

## FGeometryCollectionSelectRigidBodyEdMode::CanActivateMode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/GeometryCollectionSelectRigidBodyEdMode.cpp, строка 24 · function

```
bool FGeometryCollectionSelectRigidBodyEdMode::CanActivateMode()
```

AST · строки 24–43

```
26 Объявляет — auto HasValidEditorLevelViewport = [](const TIndirectArray<FWorldContext>& WorldContexts, TMap<FName, FSlatePlayInEditorInfo>& SlatePlayInEditorMap) { // Code copied from UEditorEngine::ToggleBetweenPIEandSIE to prevent ensure() triggering in external window PIE for (const FWorldContext& WorldContext : WorldContexts) { if (WorldContext.WorldType == EWorldType::PIE && !WorldContext.RunAsDedicated) { const FSlatePlayInEditorInfo* const SlatePlayInEditorInfo = SlatePlayInEditorMap.Find(WorldContext.ContextHandle); return SlatePlayInEditorInfo ? SlatePlayInEditorInfo->DestinationSlateViewport.IsValid(): false; } } return false; };
40 Возвращает GEditor && GEditor->PlayWorld // Playing in editor && !IsRunningGame() // Not running in -game mode && HasValidEditorLevelViewport(GEditor->GetWorldContexts(), GEditor->SlatePlayInEditorMap)
```

<a id="sym-247618"></a>

## FGeometryCollectionSelectRigidBodyEdMode::CanActivateMode::__anond3adb09c0102

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/GeometryCollectionSelectRigidBodyEdMode.cpp, строка 27 · function

```
FGeometryCollectionSelectRigidBodyEdMode::CanActivateMode::__anond3adb09c0102(const TIndirectArray<FWorldContext>& WorldContexts, TMap<FName, FSlatePlayInEditorInfo>& SlatePlayInEditorMap)
```

Лямбда AST · строки 27–38

```
26 Захват лямбды — []
29 Перебор — for (const FWorldContext& WorldContext : WorldContexts)
31   Если (WorldContext.WorldType == EWorldType::PIE && !WorldContext.RunAsDedicated)
33     Объявляет — const FSlatePlayInEditorInfo* const SlatePlayInEditorInfo = SlatePlayInEditorMap.Find(WorldContext.ContextHandle);
34     Возвращает SlatePlayInEditorInfo ? SlatePlayInEditorInfo->DestinationSlateViewport.IsValid(): false
37 Возвращает false
```

<a id="sym-247619"></a>

## FGeometryCollectionSelectRigidBodyEdMode::ActivateMode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/GeometryCollectionSelectRigidBodyEdMode.cpp, строка 45 · function

```
void FGeometryCollectionSelectRigidBodyEdMode::ActivateMode(TSharedRef<IPropertyHandle> PropertyHandleId,TSharedRef<IPropertyHandle> PropertyHandleSolver,TFunction<void ()> OnEnterMode,TFunction<void ()> OnExitMode)
```

AST · строки 45–97

```
48 Если (CanActivateMode())
51   Если (!GEditor->bIsSimulatingInEditor)
54     Вызывает GEditor->RequestToggleBetweenPIEandSIE()
57     Вызывает UE_LOGF(LogGeometryCollectionSelectRigidBodyEdMode, Warning, "Player possession ejected by rigid body picker.")
58     Если (GEngine)
60       Вызывает GEngine->AddOnScreenDebugMessage(-1, 5.f, FColor::Yellow, TEXT("Player possession ejected by rigid body picker."))
65   Вызывает GLevelEditorModeTools().ActivateMode(EditorModeID)
66   Если (FEdMode* const EdMode = GLevelEditorModeTools().GetActiveMode(EditorModeID))
69     Объявляет — FGeometryCollectionSelectRigidBodyEdMode* const GeometryCollectionSelectRigidBodyEdMode = static_cast<FGeometryCollectionSelectRigidBodyEdMode*>(EdMode);
70     Записывает в GeometryCollectionSelectRigidBodyEdMode->PropertyHandleId значение PropertyHandleId
71     Записывает в GeometryCollectionSelectRigidBodyEdMode->PropertyHandleSolver значение PropertyHandleSolver
72     Записывает в GeometryCollectionSelectRigidBodyEdMode->OnExitMode значение OnExitMode
75     Если (OnEnterMode)
77       Вызывает OnEnterMode()
81     Вызывает UE_LOGF(LogGeometryCollectionSelectRigidBodyEdMode, Log, "Click on the rigid body to select...")
82     Если (GEngine)
84       Вызывает GEngine->AddOnScreenDebugMessage(MessageKey, 3600.f, FColor::White, TEXT("Click on the rigid body to select..."))
88 Иначе
91   Вызывает UE_LOGF(LogGeometryCollectionSelectRigidBodyEdMode, Error, "The rigid body picker is only available in play in editor.")
92   Если (GEngine)
94     Вызывает GEngine->AddOnScreenDebugMessage(-1, 5.f, FColor::Red, TEXT("The rigid body picker is only available in play in editor."))
```

<a id="sym-247620"></a>

## FGeometryCollectionSelectRigidBodyEdMode::IsModeActive

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/GeometryCollectionSelectRigidBodyEdMode.cpp, строка 99 · function

```
bool FGeometryCollectionSelectRigidBodyEdMode::IsModeActive()
```

AST · строки 99–102

```
101 Возвращает GLevelEditorModeTools().IsModeActive(EditorModeID)
```

<a id="sym-247621"></a>

## FGeometryCollectionSelectRigidBodyEdMode::DeactivateMode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/GeometryCollectionSelectRigidBodyEdMode.cpp, строка 104 · function

```
void FGeometryCollectionSelectRigidBodyEdMode::DeactivateMode()
```

AST · строки 104–116

```
107 Если (GLevelEditorModeTools().IsModeActive(EditorModeID))
109   Вызывает GLevelEditorModeTools().DeactivateMode(EditorModeID)
111   Если (GEngine)
113     Вызывает GEngine->RemoveOnScreenDebugMessage(MessageKey)
```

<a id="sym-247622"></a>

## FGeometryCollectionSelectRigidBodyEdMode::Tick

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/GeometryCollectionSelectRigidBodyEdMode.cpp, строка 118 · function

```
void FGeometryCollectionSelectRigidBodyEdMode::Tick(FEditorViewportClient *,float)
```

AST · строки 118–126

```
120 Если (!GEditor || !GEditor->PlayWorld || !GEditor->bIsSimulatingInEditor)
123   Записывает в bIsHoveringGeometryCollection значение false
124   Вызывает DeactivateMode()
```

<a id="sym-247623"></a>

## FGeometryCollectionSelectRigidBodyEdMode::MouseMove

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/GeometryCollectionSelectRigidBodyEdMode.cpp, строка 128 · function

```
bool FGeometryCollectionSelectRigidBodyEdMode::MouseMove(FEditorViewportClient *,FViewport * Viewport,int32 x,int32 y)
```

AST · строки 128–137

```
130 Ветка препроцессора — #if GEOMETRYCOLLECTION_EDITOR_SELECTION
132   Объявляет — const HHitProxy* const HitProxy = Viewport->GetHitProxy(x, y);
133   Записывает в bIsHoveringGeometryCollection значение HitProxy && HitProxy->IsA(HGeometryCollection::StaticGetType())
134   Вызывает UE_CLOGF(bIsHoveringGeometryCollection, LogGeometryCollectionSelectRigidBodyEdMode, VeryVerbose, "Hovering GeometryCollectionActor %ls, Transform Index %d.", *static_cast<const HGeometryCollection*>(HitProxy)->Component->GetOwner()->GetName(), static_cast<const HGeometryCollection*>(HitProxy)->BoneIndex)
136 Возвращает true
```

<a id="sym-247624"></a>

## FGeometryCollectionSelectRigidBodyEdMode::HandleClick

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/GeometryCollectionSelectRigidBodyEdMode.cpp, строка 139 · function

```
bool FGeometryCollectionSelectRigidBodyEdMode::HandleClick(FEditorViewportClient *,HHitProxy * HitProxy,const FViewportClick &)
```

AST · строки 139–144

```
142 Вызывает DeactivateMode()
143 Возвращает true
```

<a id="sym-247625"></a>

## FGeometryCollectionSelectRigidBodyEdMode::EnableTransformSelectionMode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/GeometryCollectionSelectRigidBodyEdMode.cpp, строка 146 · function

```
void FGeometryCollectionSelectRigidBodyEdMode::EnableTransformSelectionMode(bool bEnable)
```

AST · строки 146–162

```
148 Если (!GEditor || !GEditor->PlayWorld)
148   Завершает вызов без значения
151 Цикл — for (TActorIterator<AGeometryCollectionActor> ActorIterator(GEditor->PlayWorld); ActorIterator; ++ActorIterator)
153   Объявляет — UGeometryCollectionComponent* const GeometryCollectionComponent = ActorIterator->GetGeometryCollectionComponent();
154   Если (GeometryCollectionComponent)
156     Вызывает UE_LOGF(LogGeometryCollectionSelectRigidBodyEdMode, Verbose, "EnableTransformSelectionMode(%d) called for AGeometryCollectionActor %ls.", bEnable, *ActorIterator->GetName())
157     Ветка препроцессора — #if GEOMETRYCOLLECTION_EDITOR_SELECTION
158       Вызывает GeometryCollectionComponent->EnableTransformSelectionMode(bEnable)
```

<a id="sym-247626"></a>

## FGeometryCollectionSelectRigidBodyEdMode::CanActivateMode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/GeometryCollectionSelectRigidBodyEdMode.h, строка 17 · prototype

```
bool FGeometryCollectionSelectRigidBodyEdMode::CanActivateMode()
```

[Разбор связанной реализации](symbols-0248.md#sym-247617)

Комментарий исходника

```
Check whether this mode can be activated (needs to run in SIE/PIE).
```

<a id="sym-247627"></a>

## FGeometryCollectionSelectRigidBodyEdMode::ActivateMode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/GeometryCollectionSelectRigidBodyEdMode.h, строка 20 · prototype

```
void FGeometryCollectionSelectRigidBodyEdMode::ActivateMode(TSharedRef<IPropertyHandle> PropertyHandleId,TSharedRef<IPropertyHandle> PropertyHandleSolver,TFunction<void ()> OnEnterMode,TFunction<void ()> OnExitMode)
```

[Разбор связанной реализации](symbols-0248.md#sym-247619)

Комментарий исходника

```
Activate this editor mode.
```

<a id="sym-247628"></a>

## FGeometryCollectionSelectRigidBodyEdMode::DeactivateMode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/GeometryCollectionSelectRigidBodyEdMode.h, строка 23 · prototype

```
void FGeometryCollectionSelectRigidBodyEdMode::DeactivateMode()
```

[Разбор связанной реализации](symbols-0248.md#sym-247621)

Комментарий исходника

```
Deactivate this editor mode.
```

<a id="sym-247629"></a>

## FGeometryCollectionSelectRigidBodyEdMode::IsModeActive

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/GeometryCollectionSelectRigidBodyEdMode.h, строка 26 · prototype

```
bool FGeometryCollectionSelectRigidBodyEdMode::IsModeActive()
```

[Разбор связанной реализации](symbols-0248.md#sym-247620)

Комментарий исходника

```
Return whether this editor mode is active.
```

<a id="sym-247630"></a>

## FGeometryCollectionSelectRigidBodyEdMode::FGeometryCollectionSelectRigidBodyEdMode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/GeometryCollectionSelectRigidBodyEdMode.h, строка 28 · function

```
FGeometryCollectionSelectRigidBodyEdMode::FGeometryCollectionSelectRigidBodyEdMode()
```

AST · строки 28–28

```
28 Инициализирует — : bIsHoveringGeometryCollection(false)
28 Пустое тело функции.
```

<a id="sym-247631"></a>

## FGeometryCollectionSelectRigidBodyEdMode::~FGeometryCollectionSelectRigidBodyEdMode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/GeometryCollectionSelectRigidBodyEdMode.h, строка 29 · prototype

```
FGeometryCollectionSelectRigidBodyEdMode::~FGeometryCollectionSelectRigidBodyEdMode()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-247632"></a>

## FGeometryCollectionSelectRigidBodyEdMode::Enter

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/GeometryCollectionSelectRigidBodyEdMode.h, строка 32 · function

```
void FGeometryCollectionSelectRigidBodyEdMode::Enter()
```

Передаёт управление EnableTransformSelectionMode с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 32–32

```
32 Вызывает EnableTransformSelectionMode(true)
```

<a id="sym-247633"></a>

## FGeometryCollectionSelectRigidBodyEdMode::Exit

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/GeometryCollectionSelectRigidBodyEdMode.h, строка 33 · function

```
void FGeometryCollectionSelectRigidBodyEdMode::Exit()
```

AST · строки 33–33

```
33 Вызывает EnableTransformSelectionMode(false)
33 Вызывает PropertyHandleId.Reset()
33 Если (OnExitMode)
33   Вызывает OnExitMode()
```

<a id="sym-247634"></a>

## FGeometryCollectionSelectRigidBodyEdMode::IsCompatibleWith

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/GeometryCollectionSelectRigidBodyEdMode.h, строка 34 · function

```
bool FGeometryCollectionSelectRigidBodyEdMode::IsCompatibleWith(FEditorModeID) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 34–34

```
34 Возвращает false
```

<a id="sym-247635"></a>

## FGeometryCollectionSelectRigidBodyEdMode::GetCursor

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/GeometryCollectionSelectRigidBodyEdMode.h, строка 36 · function

```
bool FGeometryCollectionSelectRigidBodyEdMode::GetCursor(EMouseCursor::Type & OutCursor) const
```

AST · строки 36–36

```
36 Записывает в OutCursor значение bIsHoveringGeometryCollection ? EMouseCursor::EyeDropper: EMouseCursor::SlashedCircle
36 Возвращает true
```

<a id="sym-247636"></a>

## FGeometryCollectionSelectRigidBodyEdMode::UsesTransformWidget

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/GeometryCollectionSelectRigidBodyEdMode.h, строка 38 · function

```
bool FGeometryCollectionSelectRigidBodyEdMode::UsesTransformWidget() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 38–38

```
38 Возвращает false
```

<a id="sym-247637"></a>

## FGeometryCollectionSelectRigidBodyEdMode::UsesTransformWidget

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/GeometryCollectionSelectRigidBodyEdMode.h, строка 39 · function

```
bool FGeometryCollectionSelectRigidBodyEdMode::UsesTransformWidget(UE::Widget::EWidgetMode) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 39–39

```
39 Возвращает false
```

<a id="sym-247638"></a>

## FGeometryCollectionSelectRigidBodyEdMode::Tick

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/GeometryCollectionSelectRigidBodyEdMode.h, строка 41 · prototype

```
void FGeometryCollectionSelectRigidBodyEdMode::Tick(FEditorViewportClient * ViewportClient,float DeltaTime)
```

[Разбор связанной реализации](symbols-0248.md#sym-247622)

<a id="sym-247639"></a>

## FGeometryCollectionSelectRigidBodyEdMode::HandleClick

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/GeometryCollectionSelectRigidBodyEdMode.h, строка 43 · prototype

```
bool FGeometryCollectionSelectRigidBodyEdMode::HandleClick(FEditorViewportClient * InViewportClient,HHitProxy * HitProxy,const FViewportClick & Click)
```

[Разбор связанной реализации](symbols-0248.md#sym-247624)

<a id="sym-247640"></a>

## FGeometryCollectionSelectRigidBodyEdMode::MouseMove

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/GeometryCollectionSelectRigidBodyEdMode.h, строка 44 · prototype

```
bool FGeometryCollectionSelectRigidBodyEdMode::MouseMove(FEditorViewportClient * ViewportClient,FViewport * Viewport,int32 x,int32 y)
```

[Разбор связанной реализации](symbols-0248.md#sym-247623)

<a id="sym-247641"></a>

## FGeometryCollectionSelectRigidBodyEdMode::IsSelectionAllowed

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/GeometryCollectionSelectRigidBodyEdMode.h, строка 46 · function

```
bool FGeometryCollectionSelectRigidBodyEdMode::IsSelectionAllowed(AActor *,bool) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 46–46

```
46 Возвращает false
```

<a id="sym-247642"></a>

## FGeometryCollectionSelectRigidBodyEdMode::EnableTransformSelectionMode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/GeometryCollectionSelectRigidBodyEdMode.h, строка 49 · prototype

```
void FGeometryCollectionSelectRigidBodyEdMode::EnableTransformSelectionMode(bool bEnable)
```

[Разбор связанной реализации](symbols-0248.md#sym-247625)

<a id="sym-247643"></a>

## FGeometryCollectionSelectionCommands::RegisterCommands

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/GeometryCollectionSelectionCommands.cpp, строка 7 · function

```
void FGeometryCollectionSelectionCommands::RegisterCommands()
```

AST · строки 7–12

```
9 Вызывает UI_COMMAND(SelectAllGeometry, "Select All Geometry In Hierarchy", "Select all geometry in hierarchy", EUserInterfaceActionType::Button, FInputChord())
10 Вызывает UI_COMMAND(SelectNone, "Deselect All Geometry In Hierarchy", "Deselect all geometry in hierarchy", EUserInterfaceActionType::Button, FInputChord())
11 Вызывает UI_COMMAND(SelectInverseGeometry, "Select Inverse Geometry In Hierarchy", "Select inverse geometry in hierarchy", EUserInterfaceActionType::Button, FInputChord())
```

<a id="sym-247644"></a>

## UGeometryCollectionThumbnailRenderer::UGeometryCollectionThumbnailRenderer

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/GeometryCollectionThumbnailRenderer.cpp, строка 13 · function

```
UGeometryCollectionThumbnailRenderer::UGeometryCollectionThumbnailRenderer(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–17

```
14 Инициализирует — : Super(ObjectInitializer)
16 Записывает в ThumbnailScene значение nullptr
```

<a id="sym-247645"></a>

## UGeometryCollectionThumbnailRenderer::Draw

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/GeometryCollectionThumbnailRenderer.cpp, строка 19 · function

```
void UGeometryCollectionThumbnailRenderer::Draw(UObject * Object,int32 X,int32 Y,uint32 Width,uint32 Height,FRenderTarget * RenderTarget,FCanvas * Canvas,bool bAdditionalViewFamily)
```

AST · строки 19–43

```
21 Объявляет — UGeometryCollection* GeometryCollection = Cast<UGeometryCollection>(Object);
22 Если (IsValid(GeometryCollection))
24   Если (ThumbnailScene == nullptr)
26     Записывает в ThumbnailScene значение new FGeometryCollectionThumbnailScene()
29   Вызывает ThumbnailScene->SetGeometryCollection(GeometryCollection)
30   Вызывает ThumbnailScene->GetScene()->UpdateSpeedTreeWind(0.0)
32   Объявляет — FSceneViewFamilyContext ViewFamily(FSceneViewFamily::ConstructionValues(RenderTarget, ThumbnailScene->GetScene(), FEngineShowFlags(ESFIM_Game)) .SetTime(UThumbnailRenderer::GetTime()) .SetAdditionalViewFamily(bAdditionalViewFamily));
36   Вызывает ViewFamily.EngineShowFlags.DisableAdvancedFeatures()
37   Записывает в ViewFamily.EngineShowFlags.MotionBlur значение 0
38   Записывает в ViewFamily.EngineShowFlags.LOD значение 0
40   Вызывает RenderViewFamily(Canvas, &ViewFamily, ThumbnailScene->CreateView(&ViewFamily, X, Y, Width, Height))
41   Вызывает ThumbnailScene->SetGeometryCollection(nullptr)
```

<a id="sym-247646"></a>

## UGeometryCollectionThumbnailRenderer::BeginDestroy

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/GeometryCollectionThumbnailRenderer.cpp, строка 45 · function

```
void UGeometryCollectionThumbnailRenderer::BeginDestroy()
```

AST · строки 45–54

```
47 Если (ThumbnailScene != nullptr)
49   Операция — delete ThumbnailScene
50   Записывает в ThumbnailScene значение nullptr
53 Вызывает Super::BeginDestroy()
```

<a id="sym-247647"></a>

## FGeometryCollectionThumbnailScene::FGeometryCollectionThumbnailScene

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/GeometryCollectionThumbnailScene.cpp, строка 10 · function

```
FGeometryCollectionThumbnailScene::FGeometryCollectionThumbnailScene()
```

AST · строки 10–24

```
12 Записывает в bForceAllUsedMipsResident значение false
16 Объявляет — FActorSpawnParameters SpawnInfo;
17 Записывает в SpawnInfo.SpawnCollisionHandlingOverride значение ESpawnActorCollisionHandlingMethod::AlwaysSpawn
18 Записывает в SpawnInfo.bNoFail значение true
19 Записывает в SpawnInfo.ObjectFlags значение RF_Transient
20 Записывает в PreviewActor значение GetWorld()->SpawnActor<AGeometryCollectionActor>(SpawnInfo)
22 Вызывает PreviewActor->GetGeometryCollectionComponent()->SetMobility(EComponentMobility::Movable)
23 Вызывает PreviewActor->SetActorEnableCollision(false)
```

<a id="sym-247648"></a>

## FGeometryCollectionThumbnailScene::SetGeometryCollection

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/GeometryCollectionThumbnailScene.cpp, строка 26 · function

```
void FGeometryCollectionThumbnailScene::SetGeometryCollection(UGeometryCollection * GeometryCollection)
```

AST · строки 26–50

```
28 Если (UGeometryCollectionComponent* Component = PreviewActor->GetGeometryCollectionComponent())
30   Вызывает Component->SetRestCollection(GeometryCollection)
31   Вызывает Component->ForceNativeRendering(true)
33   Если (GeometryCollection)
35     Объявляет — FTransform MeshTransform = FTransform::Identity;
37     Вызывает PreviewActor->SetActorLocation(FVector(0, 0, 0), false)
39     Вызывает Component->UpdateCachedBounds()
42     Объявляет — const FVector::FReal BoundsZOffset = GetBoundsZOffset(Component->Bounds);
43     Объявляет — const FVector PlacedLocation = -Component->Bounds.Origin + FVector(0, 0, BoundsZOffset);
45     Вызывает PreviewActor->SetActorLocation(PlacedLocation, false)
46     Вызывает Component->UpdateCachedBounds()
47     Вызывает Component->RecreateRenderState_Concurrent()
```

<a id="sym-247649"></a>

## FGeometryCollectionThumbnailScene::GetViewMatrixParameters

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollection/GeometryCollectionThumbnailScene.cpp, строка 52 · function

```
void FGeometryCollectionThumbnailScene::GetViewMatrixParameters(const float InFOVDegrees,FVector & OutOrigin,float & OutOrbitPitch,float & OutOrbitYaw,float & OutOrbitZoom) const
```

AST · строки 52–83

```
54 Вызывает check(PreviewActor)
55 Вызывает check(PreviewActor->GetGeometryCollectionComponent())
56 Вызывает check(PreviewActor->GetGeometryCollectionComponent()->GetRestCollection())
58 Объявляет — UGeometryCollectionComponent* Component = PreviewActor->GetGeometryCollectionComponent();
60 Объявляет — const float HalfFOVRadians = FMath::DegreesToRadians<float>(InFOVDegrees) * 0.5f;
62 Объявляет — const float HalfMeshSize = Component->Bounds.SphereRadius * 1.15;
63 Объявляет — const float BoundsZOffset = GetBoundsZOffset(Component->Bounds);
64 Объявляет — const float TargetDistance = HalfMeshSize / FMath::Tan(HalfFOVRadians);
66 Объявляет — USceneThumbnailInfo* ThumbnailInfo = Cast<USceneThumbnailInfo>(PreviewActor->GetGeometryCollectionComponent()->GetRestCollection()->ThumbnailInfo);
67 Если (ThumbnailInfo)
69   Если (TargetDistance + ThumbnailInfo->OrbitZoom < 0)
71     Записывает в ThumbnailInfo->OrbitZoom значение -TargetDistance
74 Иначе
76   Записывает в ThumbnailInfo значение USceneThumbnailInfo::StaticClass()->GetDefaultObject<USceneThumbnailInfo>()
79 Записывает в OutOrigin значение FVector(0, 0, -BoundsZOffset)
80 Записывает в OutOrbitPitch значение ThumbnailInfo->OrbitPitch
81 Записывает в OutOrbitYaw значение ThumbnailInfo->OrbitYaw
82 Записывает в OutOrbitZoom значение TargetDistance + ThumbnailInfo->OrbitZoom
```

<a id="sym-247650"></a>

## UDataflowMedialSkeletonRenderSettings::UDataflowMedialSkeletonRenderSettings

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollectionRendering/DataflowMedialSkeletonRenderableType.cpp, строка 35 · function

```
UDataflowMedialSkeletonRenderSettings::UDataflowMedialSkeletonRenderSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 35–42

```
37 Объявляет — constexpr bool bOnlyRGB = true;
39 Вызывает ColorRamp.SetColorAtTime(0.0f, FLinearColor::Blue, bOnlyRGB)
40 Вызывает ColorRamp.SetColorAtTime(0.5f, FLinearColor::Yellow, bOnlyRGB)
41 Вызывает ColorRamp.SetColorAtTime(1.0f, FLinearColor::Red, bOnlyRGB)
```

<a id="sym-247651"></a>

## UE::Dataflow::Private::FMedialSkeletonRenderableType::UE_DATAFLOW_IRENDERABLE_PRIMARY_TYPE

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollectionRendering/DataflowMedialSkeletonRenderableType.cpp, строка 52 · prototype

```
UE::Dataflow::Private::FMedialSkeletonRenderableType::UE_DATAFLOW_IRENDERABLE_PRIMARY_TYPE(FDataflowMedialSkeleton,MedialSkeleton)
```

[Одноимённые определения макроса](macros.md#macro-1912)

<a id="sym-247652"></a>

## UE::Dataflow::Private::FMedialSkeletonRenderableType::UE_DATAFLOW_IRENDERABLE_RENDER_GROUP

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollectionRendering/DataflowMedialSkeletonRenderableType.cpp, строка 53 · prototype

```
UE::Dataflow::Private::FMedialSkeletonRenderableType::UE_DATAFLOW_IRENDERABLE_RENDER_GROUP(MedialSkeleton)
```

[Одноимённые определения макроса](macros.md#macro-1913)

<a id="sym-247653"></a>

## UE::Dataflow::Private::FMedialSkeletonRenderableType::UE_DATAFLOW_IRENDERABLE_VIEW_MODE

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollectionRendering/DataflowMedialSkeletonRenderableType.cpp, строка 54 · prototype

```
UE::Dataflow::Private::FMedialSkeletonRenderableType::UE_DATAFLOW_IRENDERABLE_VIEW_MODE(FDataflowConstruction3DViewMode)
```

[Одноимённые определения макроса](macros.md#macro-1915)

<a id="sym-247654"></a>

## UE::Dataflow::Private::FMedialSkeletonRenderableType::UE_DATAFLOW_IRENDERABLE_SETTINGS

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollectionRendering/DataflowMedialSkeletonRenderableType.cpp, строка 55 · prototype

```
UE::Dataflow::Private::FMedialSkeletonRenderableType::UE_DATAFLOW_IRENDERABLE_SETTINGS(UDataflowMedialSkeletonRenderSettings)
```

[Одноимённые определения макроса](macros.md#macro-1914)

<a id="sym-247655"></a>

## UE::Dataflow::Private::FMedialSkeletonRenderableType::FMedialSkeletonRenderableType

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollectionRendering/DataflowMedialSkeletonRenderableType.cpp, строка 58 · function

```
UE::Dataflow::Private::FMedialSkeletonRenderableType::FMedialSkeletonRenderableType()
```

AST · строки 58–62

```
60 Записывает в PointsMaterial значение UE::Dataflow::RenderMaterial::GetDataflowPointsMaterial()
61 Записывает в LinesMaterial значение UE::Dataflow::RenderMaterial::GetDataflowLinesMaterial()
```

<a id="sym-247656"></a>

## UE::Dataflow::Private::FMedialSkeletonRenderableType::GetPrimitiveComponents

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollectionRendering/DataflowMedialSkeletonRenderableType.cpp, строка 64 · function

```
void UE::Dataflow::Private::FMedialSkeletonRenderableType::GetPrimitiveComponents(const FRenderableTypeInstance & Instance,FRenderableComponents & OutComponents) const
```

AST · строки 64–313

```
66 Объявляет — const UDataflowMedialSkeletonRenderSettings* Settings = Instance.GetTypedRenderSettings<UDataflowMedialSkeletonRenderSettings>();
67 Если (Settings)
69   Объявляет — const FDataflowMedialSkeleton Skeleton = GetMedialSkeleton(Instance, {});
71   Объявляет — static FName BaseParentName = TEXT("MedialSkeleton");
72   Объявляет — UPrimitiveComponent* ParentComponent = OutComponents.AddNewComponent<UStaticMeshComponent>(BaseParentName);
73   Если (!ParentComponent)
75     Завершает вызов без значения
78   Объявляет — const TArray<FSphere>& SphereArray = Skeleton.Skeleton.Spheres;
79   Объявляет — const int32 NumSpheres = SphereArray.Num();
81   Если (Settings->bShowSpheres)
83     Если (NumSpheres > 0)
85       Объявляет — const FName SphereArrayComponentName = Instance.GetComponentName(TEXT("SphereArray"));
87       Объявляет — UStaticMesh* SphereMesh = UE::Dataflow::RenderGeometry::GetDataflowSphere();
88       Если (SphereMesh)
90         Объявляет — UInstancedStaticMeshComponent* ISMComponent = OutComponents.AddNewComponent<UInstancedStaticMeshComponent>(SphereArrayComponentName, ParentComponent);
92         Если (ISMComponent)
94           Вызывает ISMComponent->PreAllocateInstancesMemory(NumSpheres)
95           Вызывает ISMComponent->SetStaticMesh(SphereMesh)
97           Вызывает ISMComponent->SetCollisionEnabled(ECollisionEnabled::NoCollision)
99           Объявляет — FBox ComponentBoundingBox;
100           Перебор — for (const FSphere& Sphere : SphereArray)
102             Обновляет ComponentBoundingBox операцией += с FBox(Sphere.Center - FVector(Sphere.W), Sphere.Center + FVector(Sphere.W))
104             Объявляет — FTransform SphereTransform;
105             Вызывает SphereTransform.SetTranslation(Sphere.Center)
106             Вызывает SphereTransform.SetScale3D(FVector(Sphere.W) / 50.f)
108             Вызывает ISMComponent->AddInstance(SphereTransform)
111           Вызывает ISMComponent->SetNumCustomDataFloats(3)
113           Объявляет — UMaterialInterface* SpheresMaterial = Settings->bWireframe ? UE::Dataflow::RenderMaterial::GetDataflowColorWireframeMaterial() : UE::Dataflow::RenderMaterial::GetDataflowColorMaterial();
117           Если (SpheresMaterial)
119             Объявляет — UMaterialInstanceDynamic* MaterialInstance = UMaterialInstanceDynamic::Create(SpheresMaterial, ISMComponent);
120             Если (MaterialInstance)
122               Вызывает ISMComponent->SetMaterial(0, MaterialInstance)
124               Вызывает MaterialInstance->SetScalarParameterValue(FName("Transparency"), Settings->Transparency)
126               Объявляет — TArray<float> Colors;
127               Вызывает Colors.Init(1.0, NumSpheres * 3)
129               Объявляет — double SizeMin = DOUBLE_BIG_NUMBER;
130               Объявляет — double SizeMax = -DOUBLE_BIG_NUMBER;
132               Перебор — for (const FSphere& Sphere : SphereArray)
134                 Объявляет — double Radius = Sphere.W;
136                 Если (Radius > 0.01)
138                   Если (Radius <= SizeMin)
140                     Записывает в SizeMin значение Radius
143                   Если (Radius >= SizeMax)
145                     Записывает в SizeMax значение Radius
150               Если (SizeMax - SizeMin > UE_SMALL_NUMBER)
152                 Объявляет — int32 Idx = 0;
153                 Перебор — for (const FSphere& Sphere : SphereArray)
155                   Объявляет — double Radius = Sphere.W;
157                   Объявляет — FLinearColor Color = Settings->Color;
159                   Если (Settings->SpheresColorMethod == EDataflowMedialSkeletonSpheresColorMethodType::Random)
161                     Записывает в Color значение UE::Dataflow::Color::GetRandomColor(Settings->RandomSeed, Idx)
163                   Иначе
163                     Если (Settings->SpheresColorMethod == EDataflowMedialSkeletonSpheresColorMethodType::BySize)
165                       Объявляет — double NormalizedValue = (Radius - SizeMin) / (SizeMax - SizeMin);
166                       Записывает в Color значение Settings->ColorRamp.GetLinearColorValue(NormalizedValue)
168                     Иначе
168                       Если (Settings->SpheresColorMethod == EDataflowMedialSkeletonSpheresColorMethodType::ByIDs)
170                         Объявляет — double NormalizedValue = double(Idx) / double(NumSpheres);
171                         Записывает в Color значение Settings->ColorRamp.GetLinearColorValue(NormalizedValue)
174                   Записывает в Colors[3 * Idx + 0] значение Color.R
175                   Записывает в Colors[3 * Idx + 1] значение Color.G
176                   Записывает в Colors[3 * Idx + 2] значение Color.B
178                   Операция — Idx++
182               Вызывает ISMComponent->SetCustomData(0, NumSpheres - 1, Colors)
190   Объявляет — UPointSetComponent* PointComponent = nullptr;
191   Если (Settings->bShowCenters)
193     Если (NumSpheres > 0)
195       Объявляет — TArray<FRenderablePoint> RenderablePoints;
196       Вызывает RenderablePoints.SetNumUninitialized(NumSpheres)
198       Объявляет — int32 Idx = 0;
199       Перебор — for (const FSphere& Sphere : SphereArray)
201         Записывает в RenderablePoints[Idx] значение FRenderablePoint(SphereArray[Idx].Center, Settings->CentersColor.ToFColor(true), Settings->Size)
203         Операция — Idx++
206       Если (RenderablePoints.Num() > 0)
208         Объявляет — const FName PointComponentName = Instance.GetComponentName(TEXT("Centers"));
210         Записывает в PointComponent значение OutComponents.AddNewComponent<UPointSetComponent>(PointComponentName, ParentComponent)
211         Если (PointComponent)
213           Вызывает PointComponent->ReservePoints(NumSpheres)
214           Вызывает PointComponent->AddPoints(RenderablePoints)
215           Вызывает PointComponent->SetPointMaterial(PointsMaterial)
222   Если (Settings->bShowIDs)
224     Если (NumSpheres > 0)
226       Объявляет — static FName DebugMeshComponentBaseName = TEXT("DebugInfo");
228       Если (UDataflowDebugMeshComponent* DebugDrawComponent = OutComponents.AddNewComponent<UDataflowDebugMeshComponent>(DebugMeshComponentBaseName, PointComponent))
230         Вызывает DebugDrawComponent->IDs.Reserve(NumSpheres)
231         Цикл — for (int32 SphereIdx = 0; SphereIdx < NumSpheres; ++SphereIdx)
233           Объявляет — UDataflowDebugMeshComponent::FText3d Text;
234           Записывает в Text.Color значение Settings->IDsColor.ToFColor(true)
235           Записывает в Text.Location значение SphereArray[SphereIdx].Center + FVector(1.0, 0.0, -1.0)
236           Записывает в Text.Text значение FString::FromInt(SphereIdx)
237           Вызывает DebugDrawComponent->IDs.Add(MoveTemp(Text))
243   Если (Settings->bShowLines)
245     Объявляет — TArray<FVector> LineStarts;
246     Объявляет — TArray<FVector> LineEnds;
248     Цикл — for (int32 ClusterIdx = 0; ClusterIdx < Skeleton.Skeleton.ClusterNeighbors.Num(); ++ClusterIdx)
250       Если (!ensure(Skeleton.Skeleton.Spheres.IsValidIndex(ClusterIdx)))
252         Переходит к следующей итерации — continue;
254       Объявляет — FVector3d A = Skeleton.Skeleton.Spheres[ClusterIdx].Center;
256       Перебор — for (int32 NbrIdx : Skeleton.Skeleton.ClusterNeighbors[ClusterIdx])
258         Если (!ensure(Skeleton.Skeleton.Spheres.IsValidIndex(NbrIdx)))
260           Переходит к следующей итерации — continue;
263         Объявляет — FVector3d B = Skeleton.Skeleton.Spheres[NbrIdx].Center;
265         Вызывает LineStarts.Add(A)
266         Вызывает LineEnds.Add(B)
270     Объявляет — const FName LineComponentName = Instance.GetComponentName(TEXT("Connectivity_Lines"));
272     Если (ULineSetComponent* LineComponent = OutComponents.AddNewComponent<ULineSetComponent>(LineComponentName, ParentComponent))
274       Вызывает LineComponent->AddLines(LineStarts, LineEnds, Settings->LinesColor.ToFColor(true), Settings->LineThickness)
275       Вызывает LineComponent->SetLineMaterial(LinesMaterial)
280   Если (Settings->bShowTriangles)
282     Объявляет — using namespace UE::Geometry;
283     Объявляет — TArray<FIndex3i> ClusterTriangles = Skeleton.Skeleton.ClusterTriangles;
285     Объявляет — TArray<FVector> LineStarts;
285     Вызывает LineStarts.Reserve(ClusterTriangles.Num() * 3)
286     Объявляет — TArray<FVector> LineEnds;
286     Вызывает LineEnds.Reserve(ClusterTriangles.Num() * 3)
288     Перебор — for (const FIndex3i& Triangle : ClusterTriangles)
290       Если (SphereArray.IsValidIndex(Triangle.A) && SphereArray.IsValidIndex(Triangle.B) && SphereArray.IsValidIndex(Triangle.C))
294         Объявляет — FVector A = SphereArray[Triangle.A].Center;
295         Объявляет — FVector B = SphereArray[Triangle.B].Center;
296         Объявляет — FVector C = SphereArray[Triangle.C].Center;
298         Вызывает LineStarts.Add(A)
298         Вызывает LineEnds.Add(B)
299         Вызывает LineStarts.Add(B)
299         Вызывает LineEnds.Add(C)
300         Вызывает LineStarts.Add(C)
300         Вызывает LineEnds.Add(A)
304     Объявляет — const FName LineComponentName = Instance.GetComponentName(TEXT("Triangles"));
306     Если (ULineSetComponent* LineComponent = OutComponents.AddNewComponent<ULineSetComponent>(LineComponentName, ParentComponent))
308       Вызывает LineComponent->AddLines(LineStarts, LineEnds, Settings->TrianglesColor.ToFColor(true), Settings->TrianglesLineThickness)
309       Вызывает LineComponent->SetLineMaterial(LinesMaterial)
```

<a id="sym-247657"></a>

## UE::Dataflow::Private::RegisterMedialSkeletonRenderableType

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollectionRendering/DataflowMedialSkeletonRenderableType.cpp, строка 321 · function

```
void UE::Dataflow::Private::RegisterMedialSkeletonRenderableType()
```

AST · строки 321–337

```
323 Вызывает UE_DATAFLOW_REGISTER_RENDERABLE_TYPE(FMedialSkeletonRenderableType)
325 Объявляет — static const FName DisplayCategoryName(TEXT("Display"));
326 Объявляет — static const FName SpheresCategoryName(TEXT("Spheres"));
327 Объявляет — static const FName CentersCategoryName(TEXT("Centers"));
328 Объявляет — static const FName LinesCategoryName(TEXT("Lines"));
329 Объявляет — static const FName TrianglesCategoryName(TEXT("Triangles"));
331 Вызывает UDataflowRenderableTypeSettings::RegisterSection( UDataflowMedialSkeletonRenderSettings::StaticClass(), "MedialSkeleton", LOCTEXT("MedialSkeleton", "MedialSkeleton"), { DisplayCategoryName, SpheresCategoryName, CentersCategoryName, LinesCategoryName, TrianglesCategoryName } )
```

<a id="sym-247658"></a>

## UDataflowMedialSkeletonRenderSettings::UDataflowMedialSkeletonRenderSettings

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollectionRendering/DataflowMedialSkeletonRenderableType.h, строка 24 · prototype

```
UDataflowMedialSkeletonRenderSettings::UDataflowMedialSkeletonRenderSettings(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-0248.md#sym-247650)

<a id="sym-247659"></a>

## UE::Dataflow::Private::RegisterMedialSkeletonRenderableType

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Private/GeometryCollectionRendering/DataflowMedialSkeletonRenderableType.h, строка 102 · prototype

```
void UE::Dataflow::Private::RegisterMedialSkeletonRenderableType()
```

[Разбор связанной реализации](symbols-0248.md#sym-247657)

<a id="sym-247660"></a>

## UAssetDefinition_GeometryCollection::GetAssetDisplayName

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Public/GeometryCollection/AssetDefinition_GeometryCollection.h, строка 18 · prototype

```
UE_API FText UAssetDefinition_GeometryCollection::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-0248.md#sym-247507)

<a id="sym-247661"></a>

## UAssetDefinition_GeometryCollection::GetAssetClass

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Public/GeometryCollection/AssetDefinition_GeometryCollection.h, строка 19 · prototype

```
UE_API TSoftClassPtr<UObject> UAssetDefinition_GeometryCollection::GetAssetClass() const
```

[Разбор связанной реализации](symbols-0248.md#sym-247508)

<a id="sym-247662"></a>

## UAssetDefinition_GeometryCollection::GetAssetColor

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Public/GeometryCollection/AssetDefinition_GeometryCollection.h, строка 20 · prototype

```
UE_API FLinearColor UAssetDefinition_GeometryCollection::GetAssetColor() const
```

[Разбор связанной реализации](symbols-0248.md#sym-247509)

<a id="sym-247663"></a>

## UAssetDefinition_GeometryCollection::GetAssetCategories

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Public/GeometryCollection/AssetDefinition_GeometryCollection.h, строка 21 · prototype

```
UE_API TConstArrayView<FAssetCategoryPath> UAssetDefinition_GeometryCollection::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-0248.md#sym-247510)

<a id="sym-247664"></a>

## UAssetDefinition_GeometryCollection::LoadThumbnailInfo

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Public/GeometryCollection/AssetDefinition_GeometryCollection.h, строка 22 · prototype

```
UE_API UThumbnailInfo * UAssetDefinition_GeometryCollection::LoadThumbnailInfo(const FAssetData & InAssetData) const
```

[Разбор связанной реализации](symbols-0248.md#sym-247511)

<a id="sym-247665"></a>

## UAssetDefinition_GeometryCollection::GetAssetOpenSupport

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Public/GeometryCollection/AssetDefinition_GeometryCollection.h, строка 24 · prototype

```
UE_API FAssetOpenSupport UAssetDefinition_GeometryCollection::GetAssetOpenSupport(const FAssetOpenSupportArgs & OpenSupportArgs) const
```

[Разбор связанной реализации](symbols-0248.md#sym-247512)

<a id="sym-247666"></a>

## UAssetDefinition_GeometryCollection::OpenAssets

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Public/GeometryCollection/AssetDefinition_GeometryCollection.h, строка 25 · prototype

```
UE_API EAssetCommandResult UAssetDefinition_GeometryCollection::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0248.md#sym-247513)

<a id="sym-247667"></a>

## FGeomComponentCacheParametersCustomization::MakeInstance

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Public/GeometryCollection/DetailCustomizations/GeomComponentCacheCustomization.h, строка 15 · prototype

```
TSharedRef<IPropertyTypeCustomization> FGeomComponentCacheParametersCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0248.md#sym-247518)

<a id="sym-247668"></a>

## FGeomComponentCacheParametersCustomization::CustomizeHeader

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Public/GeometryCollection/DetailCustomizations/GeomComponentCacheCustomization.h, строка 18 · prototype

```
void FGeomComponentCacheParametersCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0248.md#sym-247519)

Комментарий исходника

```
IPropertyTypeCustomization
```

<a id="sym-247669"></a>

## FGeomComponentCacheParametersCustomization::CustomizeChildren

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Public/GeometryCollection/DetailCustomizations/GeomComponentCacheCustomization.h, строка 19 · prototype

```
void FGeomComponentCacheParametersCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0248.md#sym-247520)

<a id="sym-247670"></a>

## FGeomComponentCacheParametersCustomization::AddReferencedObjects

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Public/GeometryCollection/DetailCustomizations/GeomComponentCacheCustomization.h, строка 22 · prototype

```
void FGeomComponentCacheParametersCustomization::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0248.md#sym-247526)

Комментарий исходника

```
FGCObject
```

<a id="sym-247671"></a>

## FGeomComponentCacheParametersCustomization::GetReferencerName

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Public/GeometryCollection/DetailCustomizations/GeomComponentCacheCustomization.h, строка 23 · function

```
FString FGeomComponentCacheParametersCustomization::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FGeomComponentCacheParametersCustomization". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает TEXT("FGeomComponentCacheParametersCustomization")
```

<a id="sym-247672"></a>

## FGeomComponentCacheParametersCustomization::GetCollection

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Public/GeometryCollection/DetailCustomizations/GeomComponentCacheCustomization.h, строка 31 · prototype

```
const UGeometryCollection * FGeomComponentCacheParametersCustomization::GetCollection() const
```

[Разбор связанной реализации](symbols-0248.md#sym-247527)

Комментарий исходника

```
Get the collection attached to the parameter struct.
```

<a id="sym-247673"></a>

## FGeomComponentCacheParametersCustomization::GetCollectionRef

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Public/GeometryCollection/DetailCustomizations/GeomComponentCacheCustomization.h, строка 32 · prototype

```
TObjectPtr<const UGeometryCollection> * FGeomComponentCacheParametersCustomization::GetCollectionRef() const
```

[Разбор связанной реализации](symbols-0248.md#sym-247528)

<a id="sym-247674"></a>

## FGeomComponentCacheParametersCustomization::ShouldFilterAsset

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Public/GeometryCollection/DetailCustomizations/GeomComponentCacheCustomization.h, строка 35 · prototype

```
bool FGeomComponentCacheParametersCustomization::ShouldFilterAsset(const FAssetData & InData) const
```

[Разбор связанной реализации](symbols-0248.md#sym-247529)

Комментарий исходника

```
Whether we filter out caches. Condition is that the Id guids match.
```

<a id="sym-247675"></a>

## FGeomComponentCacheParametersCustomization::CheckTagsMatch

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Public/GeometryCollection/DetailCustomizations/GeomComponentCacheCustomization.h, строка 39 · prototype

```
void FGeomComponentCacheParametersCustomization::CheckTagsMatch(const UGeometryCollection * InCollection,const UGeometryCollectionCache * InCache,bool & bOutIdsMatch,bool & bOutStatesMatch)
```

[Разбор связанной реализации](symbols-0248.md#sym-247530)

Комментарий исходника

```
Check the conditions required for a cache to be compatible with recording and playback. bOutIdsMatch describes whether the cache
is compatible at all and bOutStatesMatch describes whether playback is possible using that cache and collection combo.
```

<a id="sym-247676"></a>

## FGeometryCollectionAssetBroker::GetSupportedAssetClass

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Public/GeometryCollection/GeometryCollectionAssetBroker.h, строка 13 · prototype

```
UClass * FGeometryCollectionAssetBroker::GetSupportedAssetClass()
```

[Разбор связанной реализации](symbols-0248.md#sym-247550)

Комментарий исходника

```
Begin IComponentAssetBroker Implementation
```

<a id="sym-247677"></a>

## FGeometryCollectionAssetBroker::AssignAssetToComponent

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Public/GeometryCollection/GeometryCollectionAssetBroker.h, строка 14 · prototype

```
bool FGeometryCollectionAssetBroker::AssignAssetToComponent(UActorComponent * InComponent,UObject * InAsset)
```

[Разбор связанной реализации](symbols-0248.md#sym-247551)

<a id="sym-247678"></a>

## FGeometryCollectionAssetBroker::GetAssetFromComponent

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Public/GeometryCollection/GeometryCollectionAssetBroker.h, строка 15 · prototype

```
UObject * FGeometryCollectionAssetBroker::GetAssetFromComponent(UActorComponent * InComponent)
```

[Разбор связанной реализации](symbols-0248.md#sym-247552)

<a id="sym-247679"></a>

## UGeometryCollectionCacheFactory::UGeometryCollectionCacheFactory

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Public/GeometryCollection/GeometryCollectionCacheFactory.h, строка 27 · prototype

```
UGeometryCollectionCacheFactory::UGeometryCollectionCacheFactory()
```

[Разбор связанной реализации](symbols-0248.md#sym-247553)

<a id="sym-247680"></a>

## UGeometryCollectionCacheFactory::CanCreateNew

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Public/GeometryCollection/GeometryCollectionCacheFactory.h, строка 30 · prototype

```
bool UGeometryCollectionCacheFactory::CanCreateNew() const
```

[Разбор связанной реализации](symbols-0248.md#sym-247554)

Комментарий исходника

```
UFactory Interface
```

<a id="sym-247681"></a>

## UGeometryCollectionCacheFactory::FactoryCanImport

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Public/GeometryCollection/GeometryCollectionCacheFactory.h, строка 31 · prototype

```
bool UGeometryCollectionCacheFactory::FactoryCanImport(const FString & Filename)
```

[Разбор связанной реализации](symbols-0248.md#sym-247555)

<a id="sym-247682"></a>

## UGeometryCollectionCacheFactory::ShouldShowInNewMenu

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Public/GeometryCollection/GeometryCollectionCacheFactory.h, строка 32 · prototype

```
bool UGeometryCollectionCacheFactory::ShouldShowInNewMenu() const
```

[Разбор связанной реализации](symbols-0248.md#sym-247556)

<a id="sym-247683"></a>

## UGeometryCollectionCacheFactory::FactoryCreateNew

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Public/GeometryCollection/GeometryCollectionCacheFactory.h, строка 33 · prototype

```
UObject * UGeometryCollectionCacheFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0248.md#sym-247557)

<a id="sym-247684"></a>

## UGeometryCollectionCacheFactory::ConfigureProperties

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Public/GeometryCollection/GeometryCollectionCacheFactory.h, строка 34 · prototype

```
bool UGeometryCollectionCacheFactory::ConfigureProperties()
```

[Разбор связанной реализации](symbols-0248.md#sym-247558)

<a id="sym-247685"></a>

## UGeometryCollectionCacheFactory::OnConfigSelection

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Public/GeometryCollection/GeometryCollectionCacheFactory.h, строка 40 · prototype

```
void UGeometryCollectionCacheFactory::OnConfigSelection(const FAssetData & InSelectedAssetData)
```

[Разбор связанной реализации](symbols-0248.md#sym-247559)

Комментарий исходника

```
Callback from window created in ConfigureProperties once a user picks a target Geometry Collection
```

<a id="sym-247686"></a>

## FGeometryCollectionCommands::ToString

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Public/GeometryCollection/GeometryCollectionCommands.h, строка 23 · prototype

```
UE_API void FGeometryCollectionCommands::ToString(UWorld * World)
```

[Разбор связанной реализации](symbols-0248.md#sym-247561)

Комментарий исходника

```
Command invoked from "GeometryCollection.ToString", uses the selected GeometryCollectionActor to output the RestCollection to the Log
 @param World
```

<a id="sym-247687"></a>

## FGeometryCollectionCommands::WriteToHeaderFile

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Public/GeometryCollection/GeometryCollectionCommands.h, строка 29 · prototype

```
UE_API void FGeometryCollectionCommands::WriteToHeaderFile(const TArray<FString> & Args,UWorld * World)
```

[Разбор связанной реализации](symbols-0248.md#sym-247562)

Комментарий исходника

```
Command invoked from "GeometryCollection.WriteToHeaderFile", uses the selected GeometryCollectionActor to output the RestCollection to a header file
 @param World
```

<a id="sym-247688"></a>

## FGeometryCollectionCommands::WriteToOBJFile

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Public/GeometryCollection/GeometryCollectionCommands.h, строка 35 · prototype

```
UE_API void FGeometryCollectionCommands::WriteToOBJFile(const TArray<FString> & Args,UWorld * World)
```

[Разбор связанной реализации](symbols-0248.md#sym-247563)

Комментарий исходника

```
Command invoked from "GeometryCollection.WriteToOBJFile", uses the selected GeometryCollectionActor to output the RestCollection to an OBJ file
 @param World
```

<a id="sym-247689"></a>

## FGeometryCollectionCommands::PrintStatistics

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Public/GeometryCollection/GeometryCollectionCommands.h, строка 41 · prototype

```
UE_API void FGeometryCollectionCommands::PrintStatistics(UWorld * World)
```

[Разбор связанной реализации](symbols-0248.md#sym-247564)

Комментарий исходника

```
Command invoked from "GeometryCollectionAlgo.PrintStatistics", uses the selected GeometryCollectionActor to output statistics
 @param World
```

<a id="sym-247690"></a>

## FGeometryCollectionCommands::PrintDetailedStatistics

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Public/GeometryCollection/GeometryCollectionCommands.h, строка 47 · prototype

```
UE_API void FGeometryCollectionCommands::PrintDetailedStatistics(UWorld * World)
```

[Разбор связанной реализации](symbols-0248.md#sym-247565)

Комментарий исходника

```
Command invoked from "GeometryCollectionAlgo.PrintDetailedStatistics", uses the selected GeometryCollectionActor to output detailed statistics
 @param World
```

<a id="sym-247691"></a>

## FGeometryCollectionCommands::PrintDetailedStatisticsSummary

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Public/GeometryCollection/GeometryCollectionCommands.h, строка 53 · prototype

```
UE_API void FGeometryCollectionCommands::PrintDetailedStatisticsSummary(UWorld * World)
```

[Разбор связанной реализации](symbols-0248.md#sym-247566)

Комментарий исходника

```
Command invoked from "GeometryCollectionAlgo.PrintDetailedStatisticsSummary", uses the selected GeometryCollectionActor to output detailed statistics
 @param World
```

<a id="sym-247692"></a>

## FGeometryCollectionCommands::DeleteCoincidentVertices

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Public/GeometryCollection/GeometryCollectionCommands.h, строка 59 · prototype

```
UE_API void FGeometryCollectionCommands::DeleteCoincidentVertices(const TArray<FString> & Args,UWorld * World)
```

[Разбор связанной реализации](symbols-0248.md#sym-247567)

Комментарий исходника

```
@param World
```

<a id="sym-247693"></a>

## FGeometryCollectionCommands::SetNamedAttributeValues

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Public/GeometryCollection/GeometryCollectionCommands.h, строка 77 · prototype

```
UE_API void FGeometryCollectionCommands::SetNamedAttributeValues(const TArray<FString> & Args,UWorld * World)
```

[Разбор связанной реализации](symbols-0248.md#sym-247569)

Комментарий исходника

```
Command to set attributes within a named group. 

   GeometryCollection.SetNamedAttributeValues <type> <Attribute> <Group> <Value> [<Regex Attribute> <Regex>]

   Where type is in SupportedAttributeTypes (bool,int32,float)
     and <Attribute> exists within <Group>
     with optional regex matching against <RegexAttribute> within <Group>

 For Example : 
    GeometryCollection.SetNamedAttributeValues bool SimulatableParticlesAttribute Transform 0 BoneName Cube_1_1

    This will set the bool attribute SimulatableParticlesAttribute of the Transform group to false where BoneName equals Cube_1_1
```

<a id="sym-247694"></a>

## FGeometryCollectionCommands::DeleteZeroAreaFaces

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Public/GeometryCollection/GeometryCollectionCommands.h, строка 83 · prototype

```
UE_API void FGeometryCollectionCommands::DeleteZeroAreaFaces(const TArray<FString> & Args,UWorld * World)
```

[Разбор связанной реализации](symbols-0248.md#sym-247570)

Комментарий исходника

```
@param World
```

<a id="sym-247695"></a>

## FGeometryCollectionCommands::DeleteHiddenFaces

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Public/GeometryCollection/GeometryCollectionCommands.h, строка 89 · prototype

```
UE_API void FGeometryCollectionCommands::DeleteHiddenFaces(UWorld * World)
```

[Разбор связанной реализации](symbols-0248.md#sym-247571)

Комментарий исходника

```
@param World
```

<a id="sym-247696"></a>

## FGeometryCollectionCommands::DeleteStaleVertices

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Public/GeometryCollection/GeometryCollectionCommands.h, строка 95 · prototype

```
UE_API void FGeometryCollectionCommands::DeleteStaleVertices(UWorld * World)
```

[Разбор связанной реализации](symbols-0248.md#sym-247572)

Комментарий исходника

```
@param World
```

<a id="sym-247697"></a>

## FGeometryCollectionCommands::SplitAcrossYZPlane

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Public/GeometryCollection/GeometryCollectionCommands.h, строка 100 · prototype

```
UE_API void FGeometryCollectionCommands::SplitAcrossYZPlane(UWorld * World)
```

[Разбор связанной реализации](symbols-0248.md#sym-247575)

Комментарий исходника

```
Split across xz-plane
```

<a id="sym-247698"></a>

## FGeometryCollectionCommands::DeleteGeometry

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Public/GeometryCollection/GeometryCollectionCommands.h, строка 105 · prototype

```
UE_API void FGeometryCollectionCommands::DeleteGeometry(const TArray<FString> & Args,UWorld * World)
```

[Разбор связанной реализации](symbols-0248.md#sym-247576)

Комментарий исходника

```
Remove the selected geometry entry
```

<a id="sym-247699"></a>

## FGeometryCollectionCommands::SelectAllGeometry

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Public/GeometryCollection/GeometryCollectionCommands.h, строка 110 · prototype

```
UE_API void FGeometryCollectionCommands::SelectAllGeometry(const TArray<FString> & Args,UWorld * World)
```

[Разбор связанной реализации](symbols-0248.md#sym-247577)

Комментарий исходника

```
Select all geometry in hierarchy
```

<a id="sym-247700"></a>

## FGeometryCollectionCommands::SelectNone

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Public/GeometryCollection/GeometryCollectionCommands.h, строка 115 · prototype

```
UE_API void FGeometryCollectionCommands::SelectNone(const TArray<FString> & Args,UWorld * World)
```

[Разбор связанной реализации](symbols-0248.md#sym-247578)

Комментарий исходника

```
Select no geometry in hierarchy
```

<a id="sym-247701"></a>

## FGeometryCollectionCommands::SelectLessThenVolume

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Public/GeometryCollection/GeometryCollectionCommands.h, строка 120 · prototype

```
UE_API void FGeometryCollectionCommands::SelectLessThenVolume(const TArray<FString> & Args,UWorld * World)
```

[Разбор связанной реализации](symbols-0248.md#sym-247579)

Комментарий исходника

```
Select no geometry in hierarchy
```

<a id="sym-247702"></a>

## FGeometryCollectionCommands::SelectInverseGeometry

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Public/GeometryCollection/GeometryCollectionCommands.h, строка 125 · prototype

```
UE_API void FGeometryCollectionCommands::SelectInverseGeometry(const TArray<FString> & Args,UWorld * World)
```

[Разбор связанной реализации](symbols-0248.md#sym-247580)

Комментарий исходника

```
Select inverse of currently selected geometry in hierarchy
```

<a id="sym-247703"></a>

## FGeometryCollectionCommands::EnsureSingleRoot

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Public/GeometryCollection/GeometryCollectionCommands.h, строка 130 · prototype

```
UE_API int32 FGeometryCollectionCommands::EnsureSingleRoot(UGeometryCollection * RestCollection)
```

[Разбор связанной реализации](symbols-0248.md#sym-247573)

Комментарий исходника

```
Ensure single root.
```

<a id="sym-247704"></a>

## FGeometryCollectionCommands::BuildProximityDatabase

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Public/GeometryCollection/GeometryCollectionCommands.h, строка 135 · prototype

```
UE_API void FGeometryCollectionCommands::BuildProximityDatabase(const TArray<FString> & Args,UWorld * World)
```

[Разбор связанной реализации](symbols-0248.md#sym-247581)

Комментарий исходника

```
Build Proximity Database
```

<a id="sym-247705"></a>

## FGeometryCollectionCommands::SetupNestedBoneAsset

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Public/GeometryCollection/GeometryCollectionCommands.h, строка 140 · prototype

```
UE_API void FGeometryCollectionCommands::SetupNestedBoneAsset(UWorld * World)
```

[Разбор связанной реализации](symbols-0248.md#sym-247582)

Комментарий исходника

```
Test Bone Asset
```

<a id="sym-247706"></a>

## FGeometryCollectionCommands::SetupTwoClusteredCubesAsset

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Public/GeometryCollection/GeometryCollectionCommands.h, строка 145 · prototype

```
UE_API void FGeometryCollectionCommands::SetupTwoClusteredCubesAsset(UWorld * World)
```

[Разбор связанной реализации](symbols-0248.md#sym-247583)

Комментарий исходника

```
Setup two clustered cubes
```

<a id="sym-247707"></a>

## FGeometryCollectionCommands::HealGeometry

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Public/GeometryCollection/GeometryCollectionCommands.h, строка 150 · prototype

```
UE_API void FGeometryCollectionCommands::HealGeometry(UWorld * World)
```

[Разбор связанной реализации](symbols-0248.md#sym-247584)

Комментарий исходника

```
Remove Holes
```

<a id="sym-247708"></a>

## FGeometryCollectionConversion::AppendStaticMesh

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Public/GeometryCollection/GeometryCollectionConversion.h, строка 31 · prototype

```
UE_API void FGeometryCollectionConversion::AppendStaticMesh(const UStaticMesh * StaticMesh,const TArray<UMaterialInterface * > & Materials,const FTransform & StaticMeshTransform,UGeometryCollection * GeometryCollectionObject,bool ReindexMaterials=true)
```

[Разбор связанной реализации](symbols-0248.md#sym-247586)

Комментарий исходника

```
Appends a static mesh to a GeometryCollectionComponent.
 @param StaticMesh : Const mesh to read vertex/normals/index data from
 @param Materials : Materials fetched from the StaticMeshComponent used to configure this geometry
 @param StaticMeshTransform : Mesh transform.
 @param GeometryCollection  : Collection to append the mesh into.
```

<a id="sym-247709"></a>

## FGeometryCollectionConversion::AppendStaticMesh

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Public/GeometryCollection/GeometryCollectionConversion.h, строка 39 · prototype

```
UE_API void FGeometryCollectionConversion::AppendStaticMesh(const UStaticMesh * StaticMesh,const UStaticMeshComponent * StaticMeshComponent,const FTransform & StaticMeshTransform,UGeometryCollection * GeometryCollection,bool ReindexMaterials=true)
```

[Разбор связанной реализации](symbols-0248.md#sym-247587)

Комментарий исходника

```
Appends a static mesh to a GeometryCollectionComponent.
 @param StaticMeshComponent : Const mesh to read vertex/normals/index data from
 @param StaticMeshTransform : Mesh transform.
 @param GeometryCollection  : Collection to append the mesh into.
```

<a id="sym-247710"></a>

## FGeometryCollectionConversion::AppendSkeletalMesh

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Public/GeometryCollection/GeometryCollectionConversion.h, строка 47 · prototype

```
UE_API void FGeometryCollectionConversion::AppendSkeletalMesh(const USkeletalMesh * SkeletalMesh,const USkeletalMeshComponent * SkeletalMeshComponent,const FTransform & SkeletalMeshTransform,UGeometryCollection * GeometryCollection,bool ReindexMaterials=true)
```

[Разбор связанной реализации](symbols-0248.md#sym-247588)

Комментарий исходника

```
Appends a skeletal mesh to a GeometryCollectionComponent.
 @param SkeletalMeshComponent : Const mesh to read vertex/normals/index data from
 @param SkeletalMeshTransform : Mesh transform.
 @param GeometryCollection    : Collection to append the mesh into.
```

<a id="sym-247711"></a>

## FGeometryCollectionConversion::AppendGeometryCollection

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Public/GeometryCollection/GeometryCollectionConversion.h, строка 56 · prototype

```
UE_API void FGeometryCollectionConversion::AppendGeometryCollection(const UGeometryCollection * SourceGeometryCollection,const TArray<UMaterialInterface * > & Materials,const FTransform & GeometryCollectionTransform,UGeometryCollection * TargetGeometryCollectionObject,bool ReindexMaterials=true)
```

[Разбор связанной реализации](symbols-0248.md#sym-247589)

Комментарий исходника

```
Appends a GeometryCollection to a GeometryCollectionComponent.
 @param SourceGeometryCollection : Const GeometryCollection to read vertex/normals/index data from
 @param Materials : Materials fetched from the GeometryCollectionComponent used to configure this geometry
 @param GeometryCollectionTransform : GeometryCollection transform.
 @param TargetGeometryCollection  : Collection to append the GeometryCollection into.
```

<a id="sym-247712"></a>

## FGeometryCollectionConversion::AppendGeometryCollection

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Public/GeometryCollection/GeometryCollectionConversion.h, строка 64 · prototype

```
UE_API void FGeometryCollectionConversion::AppendGeometryCollection(const UGeometryCollection * SourceGeometryCollection,const UGeometryCollectionComponent * GeometryCollectionComponent,const FTransform & GeometryCollectionTransform,UGeometryCollection * TargetGeometryCollectionObject,bool ReindexMaterials=true)
```

[Разбор связанной реализации](symbols-0248.md#sym-247590)

Комментарий исходника

```
Appends a GeometryCollection to a GeometryCollectionComponent.
 @param GeometryCollectionComponent : Const GeometryCollection to read vertex/normals/index data from
 @param GeometryCollectionTransform : GeometryCollection transform.
 @param TargetGeometryCollection  : Collection to append the GeometryCollection into.
```

<a id="sym-247713"></a>

## FGeometryCollectionConversion::CreateGeometryCollectionCommand

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Public/GeometryCollection/GeometryCollectionConversion.h, строка 71 · prototype

```
UE_API void FGeometryCollectionConversion::CreateGeometryCollectionCommand(UWorld * World)
```

[Разбор связанной реализации](symbols-0248.md#sym-247594)

Комментарий исходника

```
Command invoked from "GeometryCollection.CreatGeometryCollection", uses the selected Actors to create a GeometryCollection Asset
 @param World
```

<a id="sym-247714"></a>

## FGeometryCollectionConversion::CreateFromSelectedActorsCommand

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Public/GeometryCollection/GeometryCollectionConversion.h, строка 77 · prototype

```
UE_API void FGeometryCollectionConversion::CreateFromSelectedActorsCommand(UWorld * World)
```

[Разбор связанной реализации](symbols-0248.md#sym-247595)

Комментарий исходника

```
Command invoked from "GeometryCollection.CreateFromSelectedActors", uses the selected Actors to create a GeometryCollection Asset
 @param World
```

<a id="sym-247715"></a>

## FGeometryCollectionConversion::CreateFromSelectedAssetsCommand

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Public/GeometryCollection/GeometryCollectionConversion.h, строка 83 · prototype

```
UE_API void FGeometryCollectionConversion::CreateFromSelectedAssetsCommand(UWorld * World)
```

[Разбор связанной реализации](symbols-0248.md#sym-247596)

Комментарий исходника

```
Command invoked from "GeometryCollection.CreateFromSelectedAssets", uses the selected Assets to create a GeometryCollection Asset
 @param World
```

<a id="sym-247716"></a>

## IGeometryCollectionEditorPlugin::StartupModule

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Public/GeometryCollection/GeometryCollectionEditorPlugin.h, строка 28 · prototype

```
void IGeometryCollectionEditorPlugin::StartupModule()
```

Реализация для этой записи пока не установлена.

<a id="sym-247717"></a>

## IGeometryCollectionEditorPlugin::ShutdownModule

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Public/GeometryCollection/GeometryCollectionEditorPlugin.h, строка 29 · prototype

```
void IGeometryCollectionEditorPlugin::ShutdownModule()
```

[Разбор связанной реализации](symbols-0248.md#sym-247601)

<a id="sym-247718"></a>

## IGeometryCollectionEditorPlugin::Get

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Public/GeometryCollection/GeometryCollectionEditorPlugin.h, строка 37 · function

```
IGeometryCollectionEditorPlugin & IGeometryCollectionEditorPlugin::Get()
```

Границы Ctags · строки 37–40

```
39 Возвращает FModuleManager::LoadModuleChecked< IGeometryCollectionEditorPlugin >( "GeometryCollectionEditorPlugin" )
```

<a id="sym-247719"></a>

## IGeometryCollectionEditorPlugin::IsAvailable

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Public/GeometryCollection/GeometryCollectionEditorPlugin.h, строка 47 · function

```
bool IGeometryCollectionEditorPlugin::IsAvailable()
```

AST · строки 47–50

```
49 Возвращает FModuleManager::Get().IsModuleLoaded( "GeometryCollectionEditorPlugin" )
```

<a id="sym-247720"></a>

## IGeometryCollectionEditorPlugin::GetStyleSet

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Public/GeometryCollection/GeometryCollectionEditorPlugin.h, строка 52 · function

```
TSharedPtr<FSlateStyleSet> IGeometryCollectionEditorPlugin::GetStyleSet()
```

AST · строки 52–52

```
52 Возвращает StyleSet
```

<a id="sym-247721"></a>

## IGeometryCollectionEditorPlugin::GetEditorStyleName

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Public/GeometryCollection/GeometryCollectionEditorPlugin.h, строка 54 · prototype

```
FName IGeometryCollectionEditorPlugin::GetEditorStyleName()
```

[Разбор связанной реализации](symbols-0248.md#sym-247602)

<a id="sym-247722"></a>

## IGeometryCollectionEditorPlugin::GetEditorStyle

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Public/GeometryCollection/GeometryCollectionEditorPlugin.h, строка 55 · prototype

```
const ISlateStyle * IGeometryCollectionEditorPlugin::GetEditorStyle()
```

[Разбор связанной реализации](symbols-0248.md#sym-247603)

<a id="sym-247723"></a>

## IGeometryCollectionEditorPlugin::RegisterMenus

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Public/GeometryCollection/GeometryCollectionEditorPlugin.h, строка 58 · prototype

```
void IGeometryCollectionEditorPlugin::RegisterMenus()
```

[Разбор связанной реализации](symbols-0248.md#sym-247606)

<a id="sym-247724"></a>

## IGeometryCollectionEditorPlugin::CreateGeometrySelectionMenu

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Public/GeometryCollection/GeometryCollectionEditorPlugin.h, строка 60 · prototype

```
void IGeometryCollectionEditorPlugin::CreateGeometrySelectionMenu(FMenuBuilder & InMenuBuilder)
```

[Разбор связанной реализации](symbols-0248.md#sym-247604)

<a id="sym-247725"></a>

## IGeometryCollectionEditorPlugin::OnExtendLevelEditorViewMenu

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Public/GeometryCollection/GeometryCollectionEditorPlugin.h, строка 61 · prototype

```
TSharedRef<FExtender> IGeometryCollectionEditorPlugin::OnExtendLevelEditorViewMenu(const TSharedRef<FUICommandList> InCommandList)
```

[Разбор связанной реализации](symbols-0248.md#sym-247605)

<a id="sym-247726"></a>

## UGeometryCollectionFactory::FactoryCreateNew

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Public/GeometryCollection/GeometryCollectionFactory.h, строка 31 · prototype

```
UE_API UObject * UGeometryCollectionFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0248.md#sym-247614)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-247727"></a>

## UGeometryCollectionFactory::StaticFactoryCreateNew

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Public/GeometryCollection/GeometryCollectionFactory.h, строка 34 · prototype

```
UE_API UGeometryCollection * UGeometryCollectionFactory::StaticFactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0248.md#sym-247612)

<a id="sym-247728"></a>

## FTargetCacheProviderEditor::GetCacheForCollection

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Public/GeometryCollection/GeometryCollectionProviderEditor.h, строка 11 · prototype

```
UGeometryCollectionCache * FTargetCacheProviderEditor::GetCacheForCollection(const UGeometryCollection * InCollection)
```

[Разбор связанной реализации](symbols-0248.md#sym-247615)

<a id="sym-247729"></a>

## FGeometryCollectionSelectionCommands::FGeometryCollectionSelectionCommands

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Public/GeometryCollection/GeometryCollectionSelectionCommands.h, строка 12 · function

```
FGeometryCollectionSelectionCommands::FGeometryCollectionSelectionCommands()
```

AST · строки 12–21

```
13 Инициализирует — : TCommands<FGeometryCollectionSelectionCommands> ( TEXT("GeometryCollectionSelection"), NSLOCTEXT("Contexts", "GeometryCollectionSelection", "Geometry Collection Selection Commands"), NAME_None, FAppStyle::GetAppStyleSetName() )
20 Пустое тело функции.
```

<a id="sym-247730"></a>

## FGeometryCollectionSelectionCommands::RegisterCommands

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Public/GeometryCollection/GeometryCollectionSelectionCommands.h, строка 23 · prototype

```
void FGeometryCollectionSelectionCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0248.md#sym-247643)

<a id="sym-247731"></a>

## UGeometryCollectionThumbnailRenderer::Draw

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Public/GeometryCollection/GeometryCollectionThumbnailRenderer.h, строка 25 · prototype

```
void UGeometryCollectionThumbnailRenderer::Draw(UObject * Object,int32 X,int32 Y,uint32 Width,uint32 Height,FRenderTarget * RenderTarget,FCanvas * Canvas,bool bAdditionalViewFamily)
```

[Разбор связанной реализации](symbols-0248.md#sym-247645)

Комментарий исходника

```
Begin UThumbnailRenderer Object
```

<a id="sym-247732"></a>

## UGeometryCollectionThumbnailRenderer::BeginDestroy

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Public/GeometryCollection/GeometryCollectionThumbnailRenderer.h, строка 29 · prototype

```
void UGeometryCollectionThumbnailRenderer::BeginDestroy()
```

[Разбор связанной реализации](symbols-0248.md#sym-247646)

Комментарий исходника

```
Begin UObject implementation
```

<a id="sym-247733"></a>

## FGeometryCollectionThumbnailScene::FGeometryCollectionThumbnailScene

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Public/GeometryCollection/GeometryCollectionThumbnailScene.h, строка 15 · prototype

```
FGeometryCollectionThumbnailScene::FGeometryCollectionThumbnailScene()
```

[Разбор связанной реализации](symbols-0248.md#sym-247647)

Комментарий исходника

```
Constructor
```

<a id="sym-247734"></a>

## FGeometryCollectionThumbnailScene::SetGeometryCollection

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Public/GeometryCollection/GeometryCollectionThumbnailScene.h, строка 18 · prototype

```
void FGeometryCollectionThumbnailScene::SetGeometryCollection(UGeometryCollection * GeometryCollection)
```

[Разбор связанной реализации](symbols-0248.md#sym-247648)

Комментарий исходника

```
Sets the geometry collection to use in the next CreateView()
```

<a id="sym-247735"></a>

## FGeometryCollectionThumbnailScene::GetViewMatrixParameters

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionEditor/Public/GeometryCollection/GeometryCollectionThumbnailScene.h, строка 22 · prototype

```
void FGeometryCollectionThumbnailScene::GetViewMatrixParameters(const float InFOVDegrees,FVector & OutOrigin,float & OutOrbitPitch,float & OutOrbitYaw,float & OutOrbitZoom) const
```

[Разбор связанной реализации](symbols-0248.md#sym-247649)

Комментарий исходника

```
FThumbnailPreviewScene implementation
```

<a id="sym-247736"></a>

## GeometryCollectionExample::TorusGeometry::TorusGeometry

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionExampleCore/Resource/TorusGeometry.h, строка 10 · function

```
GeometryCollectionExample::TorusGeometry::TorusGeometry()
```

AST · строки 10–10

```
10 Пустое тело функции.
```

<a id="sym-247737"></a>

## GeometryCollectionExample::TorusGeometry::~TorusGeometry

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionExampleCore/Resource/TorusGeometry.h, строка 11 · function

```
GeometryCollectionExample::TorusGeometry::~TorusGeometry()
```

AST · строки 11–11

```
11 Пустое тело функции.
```

<a id="sym-247738"></a>

## FCreateColorArrayFromFloatArrayDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/CreateColorArrayFromFloatArrayNode.cpp, строка 8 · function

```
void FCreateColorArrayFromFloatArrayDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 8–46

```
10 Если (Out->IsA(&ColorArray))
12   Объявляет — TArray<FLinearColor> ColorArrayVal;
13   Объявляет — const TArray<float>& InFloatArray = GetValue<TArray<float>>(Context, &FloatArray);
14   Объявляет — int Num = InFloatArray.Num();
15   Если (Num)
17     Объявляет — float MaxValue = 0;
18     Если (bNormalizeInput)
20       Цикл — for (int32 Idx = 0; Idx < Num; ++Idx)
22         Записывает в MaxValue значение FMath::Max(MaxValue, InFloatArray[Idx])
25     Иначе
27       Записывает в MaxValue значение 1.0
30     Если (FMath::IsNearlyZero(MaxValue))
32       Вызывает ColorArrayVal.Init(FLinearColor::Black, Num)
34     Иначе
36       Вызывает ColorArrayVal.Init(Color, Num)
37       Цикл — for (int32 Idx = 0; Idx < Num; ++Idx)
39         Обновляет ColorArrayVal[Idx] операцией *= с InFloatArray[Idx] / MaxValue
44   Вызывает SetValue(Context, MoveTemp(ColorArrayVal), &ColorArray)
```

<a id="sym-247739"></a>

## UE::Dataflow::RegisterGeometryCollectionNodesColors

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/DataflowNodeAndPinTypeColors.cpp, строка 10 · function

```
void UE::Dataflow::RegisterGeometryCollectionNodesColors()
```

AST · строки 10–48

```
12 Объявляет — static const FLinearColor CDefaultNodeBodyTintColor = FLinearColor(0.f, 0.f, 0.f, 0.5f);
13 Объявляет — static const float CDefaultWireThickness = 1.5f;
14 Объявляет — static const float CDoubleWireThickness = 3.f;
17 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY_NODE_COLORS_BY_CATEGORY("GeometryCollection|Fracture", FLinearColor(1.f, 0.159421f, 0.107247f), CDefaultNodeBodyTintColor)
18 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY_NODE_COLORS_BY_CATEGORY("GeometryCollection|Cluster", FLinearColor(1.f, 0.159421f, 0.107247f), CDefaultNodeBodyTintColor)
19 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY_NODE_COLORS_BY_CATEGORY("Generators", FLinearColor(.4f, 0.8f, 0.f), CDefaultNodeBodyTintColor)
20 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY_NODE_COLORS_BY_CATEGORY("GeometryCollection|Development", FLinearColor(1.f, 0.159421f, 0.107247f), CDefaultNodeBodyTintColor)
21 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY_NODE_COLORS_BY_CATEGORY("GeometryCollection|Mesh", FLinearColor(1.f, 0.159421f, 0.107247f), CDefaultNodeBodyTintColor)
22 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY_NODE_COLORS_BY_CATEGORY("SphereCovering", FLinearColor(1.f, 0.16f, 0.05f), CDefaultNodeBodyTintColor)
23 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY_NODE_COLORS_BY_CATEGORY("GeometryCollection|Edit", FLinearColor(0.f, 1.f, 0.05f), CDefaultNodeBodyTintColor)
24 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY_NODE_COLORS_BY_CATEGORY("Fields", FLinearColor(1.f, 0.527115f, 0.215861f), CDefaultNodeBodyTintColor)
25 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY_NODE_COLORS_BY_CATEGORY("Materials", FLinearColor(0.000574f, 0.720486f, 0.000574f), CDefaultNodeBodyTintColor)
26 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY_NODE_COLORS_BY_CATEGORY("Mesh", FLinearColor(0.001103f, 0.695758f, 1.000000f), CDefaultNodeBodyTintColor)
27 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY_NODE_COLORS_BY_CATEGORY("GeometryCollection", FLinearColor(0.f, 1.f, 0.115661f), CDefaultNodeBodyTintColor)
28 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY_NODE_COLORS_BY_CATEGORY("Development", FLinearColor(1.f, 0.f, 0.f), CDefaultNodeBodyTintColor)
29 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY_NODE_COLORS_BY_CATEGORY("Utilities|String", FLinearColor(0.5f, 0.f, 0.5f), CDefaultNodeBodyTintColor)
30 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY_NODE_COLORS_BY_CATEGORY("Fracture", FLinearColor(1.f, 0.159421f, 0.107247f), CDefaultNodeBodyTintColor)
31 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY_NODE_COLORS_BY_CATEGORY("Utilities", FLinearColor(0.387153f, 0.387153f, 0.387153f, 2.935552f), CDefaultNodeBodyTintColor)
32 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY_NODE_COLORS_BY_CATEGORY("Override", FLinearColor(1.f, 0.4f, 0.4f), CDefaultNodeBodyTintColor)
33 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY_NODE_COLORS_BY_CATEGORY("GeometryCollection|Sampling", FLinearColor(.1f, 1.f, 0.6f), CDefaultNodeBodyTintColor)
34 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY_NODE_COLORS_BY_CATEGORY("GeometryCollection|Selection", FLinearColor(1.f, 0.367096f, 0.001948f), CDefaultNodeBodyTintColor)
35 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY_NODE_COLORS_BY_CATEGORY("GeometryCollection|Texture", FLinearColor(1.f, 0.074733f, 0.048698f), CDefaultNodeBodyTintColor)
36 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY_NODE_COLORS_BY_CATEGORY("GeometryCollection|UV", FLinearColor(0.f, 0.926815f, 1.f), CDefaultNodeBodyTintColor)
37 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY_NODE_COLORS_BY_CATEGORY("Convert", FLinearColor(1.f, 1.f, 0.1f), CDefaultNodeBodyTintColor)
40 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY_PIN_SETTINGS_BY_TYPE("FManagedArrayCollection", FLinearColor(0.803819f, 0.803819f, 0.803819f, 1.0f), CDoubleWireThickness)
41 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY_PIN_SETTINGS_BY_TYPE("TArray<FString>", FLinearColor(1.0f, 0.172585f, 0.0f, 1.0f), CDefaultWireThickness)
42 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY_PIN_SETTINGS_BY_TYPE("FBox", FLinearColor(0.013575f, 0.770000f, 0.429609f, 1.0f), CDefaultWireThickness)
43 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY_PIN_SETTINGS_BY_TYPE("FSphere", FLinearColor(0.2f, 0.6f, 1.f, 1.0f), CDefaultWireThickness)
44 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY_PIN_SETTINGS_BY_TYPE("TArray<TObjectPtr<UMaterial>>", FLinearColor(0.f, 0.2f, 0.0f, 1.0f), CDefaultWireThickness)
45 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY_PIN_SETTINGS_BY_TYPE("TArray<TObjectPtr<UMaterialInterface>>", FLinearColor(0.f, 0.4f, 0.0f, 1.0f), CDoubleWireThickness)
46 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY_PIN_SETTINGS_BY_TYPE("TArray<FGeometryCollectionAutoInstanceMesh>", FLinearColor(0.f, 1.f, 1.0f, 1.0f), CDefaultWireThickness)
47 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY_PIN_SETTINGS_BY_TYPE("TObjectPtr<UStaticMesh>", FLinearColor(0.f, 1.f, 1.f, 1.0f), CDefaultWireThickness)
```

<a id="sym-247740"></a>

## UE::Dataflow::Private::AutoConvertArrayToSingleFilter

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionArrayNodes.cpp, строка 16 · function

```
bool UE::Dataflow::Private::AutoConvertArrayToSingleFilter(FName FromType,FName ToType)
```

AST · строки 16–20

```
18 Объявляет — const FName ElementType = FDataflowArrayTypePolicy::GetElementType(FromType);
19 Возвращает (ToType == ElementType)
```

<a id="sym-247741"></a>

## UE::Dataflow::Private::AutoConvertSingleToArrayFilter

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionArrayNodes.cpp, строка 22 · function

```
bool UE::Dataflow::Private::AutoConvertSingleToArrayFilter(FName FromType,FName ToType)
```

AST · строки 22–31

```
24 Если (FDataflowArrayTypePolicy::SupportsTypeStatic(FromType))
27   Возвращает false
29 Объявляет — const FName ElementType = FDataflowArrayTypePolicy::GetElementType(ToType);
30 Возвращает (FromType == ElementType)
```

<a id="sym-247742"></a>

## UE::Dataflow::GeometryCollectionArrayNodes

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionArrayNodes.cpp, строка 34 · function

```
void UE::Dataflow::GeometryCollectionArrayNodes()
```

AST · строки 34–59

```
36 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FFloatArrayToIntArrayDataflowNode)
37 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FBoolArrayToFaceSelectionDataflowNode)
38 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FFloatArrayToVertexSelectionDataflowNode)
39 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FFloatArrayNormalizeDataflowNode)
40 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FVectorArrayNormalizeDataflowNode)
41 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FUnionIntArraysDataflowNode)
42 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FRemoveFloatArrayElementDataflowNode)
43 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FFloatArrayComputeStatisticsDataflowNode)
44 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FRandomizeFloatArrayDataflowNode)
45 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowGetArraySizeNode)
46 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowGetArrayElementNode)
47 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowConvertToArrayNode)
48 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowMakeArrayNode)
49 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowMakeManagedArrayCollectionArrayNode)
53 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FGetFloatArrayElementDataflowNode)
54 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FGetArrayElementDataflowNode)
55 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FGetNumArrayElementsDataflowNode)
57 Вызывает UE_DATAFLOW_REGISTER_AUTOCONVERT_WITH_FILTER(FDataflowArrayTypes, FDataflowAnyType, FDataflowGetArrayElementNode, &Private::AutoConvertArrayToSingleFilter)
58 Вызывает UE_DATAFLOW_REGISTER_AUTOCONVERT_WITH_FILTER(FDataflowAnyType, FDataflowArrayTypes, FDataflowConvertToArrayNode, &Private::AutoConvertSingleToArrayFilter)
```

<a id="sym-247743"></a>

## FGetFloatArrayElementDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionArrayNodes.cpp, строка 62 · function

```
void FGetFloatArrayElementDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 62–72

```
64 Если (Out->IsA(&FloatValue))
66   Объявляет — const TArray<float>& InArray = GetValue(Context, &FloatArray);
67   Объявляет — const int32& InIndex = GetValue(Context, &Index);
68   Объявляет — const float OutputValue = InArray.IsValidIndex(InIndex) ? InArray[InIndex] : 0.0f;
70   Вызывает SetValue(Context, OutputValue, &FloatValue)
```

<a id="sym-247744"></a>

## FFloatArrayToIntArrayDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionArrayNodes.cpp, строка 74 · function

```
void FFloatArrayToIntArrayDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 74–138

```
76 Если (Out->IsA<TArray<int32>>(&IntArray))
78   Объявляет — TArray<float> FloatVal = GetValue<TArray<float>>(Context, &FloatArray);
79   Объявляет — TArray<int32> RetVal;
79   Вызывает RetVal.SetNumUninitialized(FloatVal.Num())
80   Если (Function == EFloatArrayToIntArrayFunctionEnum::Dataflow_FloatToInt_Function_Floor)
82     Цикл — for (int32 i = 0; i < FloatVal.Num(); i++)
84       Записывает в RetVal[i] значение FMath::FloorToInt32(FloatVal[i])
87   Иначе
87     Если (Function == EFloatArrayToIntArrayFunctionEnum::Dataflow_FloatToInt_Function_Ceil)
89       Цикл — for (int32 i = 0; i < FloatVal.Num(); i++)
91         Записывает в RetVal[i] значение FMath::CeilToInt32(FloatVal[i])
94     Иначе
94       Если (Function == EFloatArrayToIntArrayFunctionEnum::Dataflow_FloatToInt_Function_Round)
96         Цикл — for (int32 i = 0; i < FloatVal.Num(); i++)
98           Записывает в RetVal[i] значение FMath::RoundToInt32(FloatVal[i])
101       Иначе
101         Если (Function == EFloatArrayToIntArrayFunctionEnum::Dataflow_FloatToInt_Function_Truncate)
103           Цикл — for (int32 i = 0; i < FloatVal.Num(); i++)
105             Записывает в RetVal[i] значение int32(FMath::TruncToFloat(FloatVal[i]))
109         Иначе
109           Если (Function == EFloatArrayToIntArrayFunctionEnum::Dataflow_FloatToInt_NonZeroToIndex)
111             Объявляет — int32 RetValIndex = 0;
112             Цикл — for (int32 i = 0; i < FloatVal.Num(); i++)
114               Если (FloatVal[i] != 0.0)
116                 Записывает в RetVal[RetValIndex] значение i
117                 Операция — RetValIndex++
120             Вызывает RetVal.SetNum(RetValIndex)
122           Иначе
122             Если (Function == EFloatArrayToIntArrayFunctionEnum::Dataflow_FloatToInt_ZeroToIndex)
124               Объявляет — int32 RetValIndex = 0;
125               Цикл — for (int32 i = 0; i < FloatVal.Num(); i++)
127                 Если (FloatVal[i] == 0.0)
129                   Записывает в RetVal[RetValIndex] значение i
130                   Операция — RetValIndex++
133               Вызывает RetVal.SetNum(RetValIndex)
136   Вызывает SetValue(Context, MoveTemp(RetVal), &IntArray)
```

<a id="sym-247745"></a>

## FGetArrayElementDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionArrayNodes.cpp, строка 140 · function

```
void FGetArrayElementDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 140–153

```
142 Если (Out->IsA<FVector>(&Point))
144   Объявляет — const TArray<FVector>& Array = GetValue<TArray<FVector>>(Context, &Points);
145   Если (Array.Num() > 0 && Index >= 0 && Index < Array.Num())
147     Вызывает SetValue(Context, Array[Index], &Point)
148     Завершает вызов без значения
151   Вызывает SetValue(Context, FVector(0.f), &Point)
```

<a id="sym-247746"></a>

## FGetNumArrayElementsDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionArrayNodes.cpp, строка 155 · function

```
void FGetNumArrayElementsDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 155–182

```
157 Если (Out->IsA<int32>(&NumElements))
159   Если (IsConnected<TArray<float>>(&FloatArray))
161     Вызывает SetValue(Context, GetValue<TArray<float>>(Context, &FloatArray).Num(), &NumElements)
162     Завершает вызов без значения
164   Иначе
164     Если (IsConnected<TArray<int32>>(&IntArray))
166       Вызывает SetValue(Context, GetValue<TArray<int32>>(Context, &IntArray).Num(), &NumElements)
167       Завершает вызов без значения
169     Иначе
169       Если (IsConnected<TArray<FVector>>(&Points))
171         Вызывает SetValue(Context, GetValue<TArray<FVector>>(Context, &Points).Num(), &NumElements)
172         Завершает вызов без значения
174       Иначе
174         Если (IsConnected<TArray<FVector3f>>(&Vector3fArray))
176           Вызывает SetValue(Context, GetValue<TArray<FVector3f>>(Context, &Vector3fArray).Num(), &NumElements)
177           Завершает вызов без значения
180   Вызывает SetValue(Context, 0, &NumElements)
```

<a id="sym-247747"></a>

## FBoolArrayToFaceSelectionDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionArrayNodes.cpp, строка 184 · function

```
void FBoolArrayToFaceSelectionDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 184–196

```
186 Если (Out->IsA<FDataflowFaceSelection>(&FaceSelection))
188   Объявляет — const TArray<bool>& InBoolAttributeData = GetValue<TArray<bool>>(Context, &BoolAttributeData);
190   Объявляет — FDataflowFaceSelection NewFaceSelection;
191   Вызывает NewFaceSelection.Initialize(InBoolAttributeData.Num(), false)
192   Вызывает NewFaceSelection.SetFromArray(InBoolAttributeData)
194   Вызывает SetValue(Context, MoveTemp(NewFaceSelection), &FaceSelection)
```

<a id="sym-247748"></a>

## FFloatArrayToVertexSelectionDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionArrayNodes.cpp, строка 199 · function

```
void FFloatArrayToVertexSelectionDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 199–249

```
201 Если (Out->IsA<FDataflowVertexSelection>(&VertexSelection))
203   Объявляет — const TArray<float>& InFloatArray = GetValue<TArray<float>>(Context, &FloatArray);
205   Объявляет — FDataflowVertexSelection NewVertexSelection;
206   Вызывает NewVertexSelection.Initialize(InFloatArray.Num(), false)
208   Цикл — for (int32 Idx = 0; Idx < InFloatArray.Num(); ++Idx)
210     Если (Operation == ECompareOperation1Enum::Dataflow_Compare_Equal)
212       Если (InFloatArray[Idx] == Threshold)
214         Вызывает NewVertexSelection.SetSelected(Idx)
217     Иначе
217       Если (Operation == ECompareOperation1Enum::Dataflow_Compare_Smaller)
219         Если (InFloatArray[Idx] < Threshold)
221           Вызывает NewVertexSelection.SetSelected(Idx)
224       Иначе
224         Если (Operation == ECompareOperation1Enum::Dataflow_Compare_SmallerOrEqual)
226           Если (InFloatArray[Idx] <= Threshold)
228             Вызывает NewVertexSelection.SetSelected(Idx)
231         Иначе
231           Если (Operation == ECompareOperation1Enum::Dataflow_Compare_Greater)
233             Если (InFloatArray[Idx] > Threshold)
235               Вызывает NewVertexSelection.SetSelected(Idx)
238           Иначе
238             Если (Operation == ECompareOperation1Enum::Dataflow_Compare_GreaterOrEqual)
240               Если (InFloatArray[Idx] >= Threshold)
242                 Вызывает NewVertexSelection.SetSelected(Idx)
247   Вызывает SetValue(Context, MoveTemp(NewVertexSelection), &VertexSelection)
```

<a id="sym-247749"></a>

## FFloatArrayNormalizeDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionArrayNodes.cpp, строка 251 · function

```
void FFloatArrayNormalizeDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 251–337

```
253 Если (Out->IsA<TArray<float>>(&OutFloatArray))
255   Объявляет — const TArray<float>& InInFloatArray = GetValue<TArray<float>>(Context, &InFloatArray);
256   Объявляет — const FDataflowVertexSelection& InSelection = GetValue<FDataflowVertexSelection>(Context, &Selection);
257   Объявляет — const float InMinRange = GetValue<float>(Context, &MinRange);
258   Объявляет — const float InMaxRange = GetValue<float>(Context, &MaxRange);
260   Объявляет — const int32 NumElems = InFloatArray.Num();
262   Объявляет — TArray<float> NewFloatArray;
263   Вызывает NewFloatArray.Init(false, NumElems)
265   Если (IsConnected<FDataflowVertexSelection>(&Selection))
267     Если (InInFloatArray.Num() == InSelection.Num())
270       Объявляет — float MinValue = 1e9, MaxValue = 1e-9f;
272       Цикл — for (int32 Idx = 0; Idx < NumElems; ++Idx)
274         Если (InSelection.IsSelected(Idx))
276           Если (InInFloatArray[Idx] < MinValue)
278             Записывает в MinValue значение InInFloatArray[Idx]
281           Если (InInFloatArray[Idx] > MaxValue)
283             Записывает в MaxValue значение InInFloatArray[Idx]
288       Цикл — for (int32 Idx = 0; Idx < NumElems; ++Idx)
290         Если (InSelection.IsSelected(Idx))
293           Записывает в NewFloatArray[Idx] значение (NewFloatArray[Idx] - MinValue) / (MaxValue - MinValue)
296           Записывает в NewFloatArray[Idx] значение InMinRange + NewFloatArray[Idx] * (InMaxRange - InMinRange)
300       Вызывает SetValue(Context, MoveTemp(NewFloatArray), &OutFloatArray)
301       Завершает вызов без значения
304   Иначе
307     Объявляет — float MinValue = 1e9f, MaxValue = 1e-9f;
309     Цикл — for (int32 Idx = 0; Idx < NumElems; ++Idx)
311       Если (InInFloatArray[Idx] < MinValue)
313         Записывает в MinValue значение InInFloatArray[Idx]
316       Если (InInFloatArray[Idx] > MaxValue)
318         Записывает в MaxValue значение InInFloatArray[Idx]
322     Цикл — for (int32 Idx = 0; Idx < NumElems; ++Idx)
325       Записывает в NewFloatArray[Idx] значение (NewFloatArray[Idx] - MinValue) / (MaxValue - MinValue)
328       Записывает в NewFloatArray[Idx] значение InMinRange + NewFloatArray[Idx] * (InMaxRange - InMinRange)
331     Вызывает SetValue(Context, MoveTemp(NewFloatArray), &OutFloatArray)
332     Завершает вызов без значения
335   Вызывает SetValue(Context, TArray<float>(), &OutFloatArray)
```

<a id="sym-247750"></a>

## FVectorArrayNormalizeDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionArrayNodes.cpp, строка 340 · function

```
void FVectorArrayNormalizeDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 340–390

```
342 Если (Out->IsA<TArray<FVector>>(&OutVectorArray))
344   Объявляет — const TArray<FVector>& InInVectorArray = GetValue<TArray<FVector>>(Context, &InVectorArray);
345   Объявляет — const FDataflowVertexSelection& InSelection = GetValue<FDataflowVertexSelection>(Context, &Selection);
346   Объявляет — const float InMagnitude = GetValue<float>(Context, &Magnitude);
348   Объявляет — const int32 NumElems = InInVectorArray.Num();
350   Объявляет — TArray<FVector> NewVectorArray;
351   Вызывает NewVectorArray.Init(FVector(0.f), NumElems)
353   Если (IsConnected<FDataflowVertexSelection>(&Selection))
355     Если (InInVectorArray.Num() == InSelection.Num())
357       Цикл — for (int32 Idx = 0; Idx < NumElems; ++Idx)
359         Объявляет — FVector Vector = InInVectorArray[Idx];
361         Если (InSelection.IsSelected(Idx))
363           Вызывает Vector.Normalize()
364           Обновляет Vector операцией *= с InMagnitude
365           Записывает в NewVectorArray[Idx] значение Vector
369       Вызывает SetValue(Context, MoveTemp(NewVectorArray), &OutVectorArray)
370       Завершает вызов без значения
373   Иначе
375     Цикл — for (int32 Idx = 0; Idx < NumElems; ++Idx)
377       Объявляет — FVector Vector = InInVectorArray[Idx];
379       Вызывает Vector.Normalize()
380       Обновляет Vector операцией *= с InMagnitude
381       Записывает в NewVectorArray[Idx] значение Vector
384     Вызывает SetValue(Context, MoveTemp(NewVectorArray), &OutVectorArray)
385     Завершает вызов без значения
388   Вызывает SetValue<TArray<FVector>>(Context, TArray<FVector>(), &OutVectorArray)
```

<a id="sym-247751"></a>

## FUnionIntArraysDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionArrayNodes.cpp, строка 392 · function

```
void FUnionIntArraysDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 392–409

```
394 Если (Out->IsA<TArray<int32>>(&OutArray))
396   Объявляет — TArray<int32> Array1 = GetValue<TArray<int32>>(Context, &InArray1);
397   Объявляет — TArray<int32> Array2 = GetValue<TArray<int32>>(Context, &InArray2);
398   Объявляет — TArray<int32> OutputArray;
399   Цикл — for (int32 i = 0; i < Array1.Num(); i++)
401     Вызывает OutputArray.AddUnique(Array1[i])
403   Цикл — for (int32 i = 0; i < Array2.Num(); i++)
405     Вызывает OutputArray.AddUnique(Array2[i])
407   Вызывает SetValue(Context, MoveTemp(OutputArray), &OutArray)
```

<a id="sym-247752"></a>

## FRemoveFloatArrayElementDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionArrayNodes.cpp, строка 411 · function

```
void FRemoveFloatArrayElementDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 411–433

```
413 Если (Out->IsA(&FloatArray))
415   Объявляет — TArray<float> Array = GetValue<TArray<float>>(Context, &FloatArray);
416   Если (Array.Num() > 0 && Array.IsValidIndex(Index))
418     Если (bPreserveOrder)
420       Вызывает Array.RemoveAt(Index)
422     Иначе
424       Вызывает Array.RemoveAtSwap(Index, EAllowShrinking::No)
427     Вызывает SetValue(Context, Array, &FloatArray)
428     Завершает вызов без значения
431   Вызывает SetValue(Context, Array, &FloatArray)
```

<a id="sym-247753"></a>

## ComputeMin

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionArrayNodes.cpp, строка 437 · function

```
float ComputeMin(const TArray<float> & FloatArray,TArray<int32> & IndexArr)
```

AST · строки 437–457

```
439 Объявляет — float MinVal = TNumericLimits<float>::Max();
440 Цикл — for (int32 Idx = 0; Idx < FloatArray.Num(); ++Idx)
442   Если (FloatArray[Idx] < MinVal)
444     Записывает в MinVal значение FloatArray[Idx]
448 Цикл — for (int32 Idx = 0; Idx < FloatArray.Num(); ++Idx)
450   Если (FloatArray[Idx] == MinVal)
452     Вызывает IndexArr.Add(Idx)
456 Возвращает MinVal
```

<a id="sym-247754"></a>

## ComputeMax

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionArrayNodes.cpp, строка 459 · function

```
float ComputeMax(const TArray<float> & FloatArray,TArray<int32> & IndexArr)
```

AST · строки 459–479

```
461 Объявляет — float MaxVal = TNumericLimits<float>::Min();
462 Цикл — for (int32 Idx = 0; Idx < FloatArray.Num(); ++Idx)
464   Если (FloatArray[Idx] > MaxVal)
466     Записывает в MaxVal значение FloatArray[Idx]
470 Цикл — for (int32 Idx = 0; Idx < FloatArray.Num(); ++Idx)
472   Если (FloatArray[Idx] == MaxVal)
474     Вызывает IndexArr.Add(Idx)
478 Возвращает MaxVal
```

<a id="sym-247755"></a>

## ComputeMean

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionArrayNodes.cpp, строка 481 · function

```
float ComputeMean(const TArray<float> & FloatArray,TArray<int32> & IndexArr)
```

AST · строки 481–491

```
483 Объявляет — double SumVal = 0.f;
485 Цикл — for (int32 Idx = 0; Idx < FloatArray.Num(); ++Idx)
487   Обновляет SumVal операцией += с FloatArray[Idx]
490 Возвращает (float)(SumVal / (double)FloatArray.Num())
```

<a id="sym-247756"></a>

## ComputeMedian

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionArrayNodes.cpp, строка 493 · function

```
float ComputeMedian(TArray<float> FloatArray,TArray<int32> & IndexArr)
```

AST · строки 493–514

```
495 Вызывает FloatArray.Sort()
496 Объявляет — float MedianVal;
497 Объявляет — int32 NumElems = FloatArray.Num();
499 Если (NumElems % 2 == 0)
501   Записывает в MedianVal значение (FloatArray[NumElems / 2 - 1] + FloatArray[NumElems / 2]) / 2.f
503   Вызывает IndexArr.Add(NumElems / 2 - 1)
504   Вызывает IndexArr.Add(NumElems / 2)
506 Иначе
508   Записывает в MedianVal значение FloatArray[(NumElems - 1) / 2]
510   Вызывает IndexArr.Add((NumElems - 1) / 2)
513 Возвращает MedianVal
```

<a id="sym-247757"></a>

## ComputeMode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionArrayNodes.cpp, строка 516 · function

```
float ComputeMode(const TArray<float> & FloatArray,TArray<int32> & IndexArr)
```

AST · строки 516–549

```
518 Объявляет — float MaxVal = 0.f;
519 Объявляет — int32 MaxCount = 0;
521 Цикл — for (int32 Idx1 = 0; Idx1 < FloatArray.Num(); ++Idx1)
523   Объявляет — int32 Count = 0;
525   Цикл — for (int32 Idx2 = 0; Idx2 < FloatArray.Num(); ++Idx2)
527     Если (FloatArray[Idx2] == FloatArray[Idx1])
529       Операция — Count++
532     Если (Count > MaxCount)
534       Записывает в MaxCount значение Count
535       Записывает в MaxVal значение FloatArray[Idx1]
540 Цикл — for (int32 Idx = 0; Idx < FloatArray.Num(); ++Idx)
542   Если (FloatArray[Idx] == MaxVal)
544     Вызывает IndexArr.Add(Idx)
548 Возвращает MaxVal
```

<a id="sym-247758"></a>

## ComputeSum

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionArrayNodes.cpp, строка 551 · function

```
float ComputeSum(const TArray<float> & FloatArray,TArray<int32> & IndexArr)
```

AST · строки 551–561

```
553 Объявляет — double SumVal = 0.f;
555 Цикл — for (int32 Idx = 0; Idx < FloatArray.Num(); ++Idx)
557   Обновляет SumVal операцией += с FloatArray[Idx]
560 Возвращает (float)SumVal
```

<a id="sym-247759"></a>

## FFloatArrayComputeStatisticsDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionArrayNodes.cpp, строка 565 · function

```
void FFloatArrayComputeStatisticsDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 565–619

```
567 Если (Out->IsA(&Value) || Out->IsA(&Indices))
569   Объявляет — const TArray<float>& InFloatArray = GetValue(Context, &FloatArray);
570   Объявляет — const FDataflowTransformSelection& InTransformSelection = GetValue(Context, &TransformSelection);
572   Объявляет — TArray<float> Array;
573   Если (IsConnected<FDataflowTransformSelection>(&TransformSelection) && InTransformSelection.Num() == InFloatArray.Num())
575     Цикл — for (int32 Idx = 0; Idx < InFloatArray.Num(); ++Idx)
577       Если (InTransformSelection.IsSelected(Idx))
579         Вызывает Array.Add(InFloatArray[Idx])
583   Иначе
585     Цикл — for (int32 Idx = 0; Idx < InFloatArray.Num(); ++Idx)
587       Вызывает Array.Add(InFloatArray[Idx])
591   Объявляет — float OutValue;
592   Объявляет — TArray<int32> OutIndices;
594   Выбор ветви — switch (OperationName)
596     Ветка EStatisticsOperationEnum::Dataflow_EStatisticsOperationEnum_Min
597       Записывает в OutValue значение ComputeMin(Array, OutIndices)
598       Выходит из ближайшего цикла или switch — break;
599     Ветка EStatisticsOperationEnum::Dataflow_EStatisticsOperationEnum_Max
600       Записывает в OutValue значение ComputeMax(Array, OutIndices)
601       Выходит из ближайшего цикла или switch — break;
602     Ветка EStatisticsOperationEnum::Dataflow_EStatisticsOperationEnum_Mean
603       Записывает в OutValue значение ComputeMean(Array, OutIndices)
604       Выходит из ближайшего цикла или switch — break;
605     Ветка EStatisticsOperationEnum::Dataflow_EStatisticsOperationEnum_Median
606       Записывает в OutValue значение ComputeMedian(Array, OutIndices)
607       Выходит из ближайшего цикла или switch — break;
608     Ветка EStatisticsOperationEnum::Dataflow_EStatisticsOperationEnum_Mode
609       Записывает в OutValue значение ComputeMode(Array, OutIndices)
610       Выходит из ближайшего цикла или switch — break;
611     Ветка EStatisticsOperationEnum::Dataflow_EStatisticsOperationEnum_Sum
612       Записывает в OutValue значение ComputeSum(Array, OutIndices)
613       Выходит из ближайшего цикла или switch — break;
616   Вызывает SetValue(Context, OutValue, &Value)
617   Вызывает SetValue(Context, OutIndices, &Indices)
```

<a id="sym-247760"></a>

## FRandomizeFloatArrayDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionArrayNodes.cpp, строка 621 · function

```
void FRandomizeFloatArrayDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 621–645

```
623 Если (Out->IsA(&FloatArray))
625   Объявляет — const TArray<float> InFloatArray = GetValue(Context, &FloatArray);
626   Объявляет — const float InRandomRangeMin = GetValue(Context, &RandomRangeMin);
627   Объявляет — const float InRandomRangeMax = GetValue(Context, &RandomRangeMax);
628   Объявляет — const int32 InRandomSeed = GetValue(Context, &RandomSeed);
629   Объявляет — TArray<float> OutFloatArray;
631   Объявляет — FRandomStream RandStream(InRandomSeed);
633   Объявляет — const int32 NumPoints = InFloatArray.Num();
634   Если (NumPoints > 0)
636     Вызывает OutFloatArray.Reserve(NumPoints)
637     Цикл — for (int32 Idx = 0; Idx < NumPoints; ++Idx)
639       Вызывает OutFloatArray.Emplace(RandStream.FRandRange(InRandomRangeMin, InRandomRangeMax))
643   Вызывает SetValue(Context, MoveTemp(OutFloatArray), &FloatArray)
```

<a id="sym-247761"></a>

## FDataflowGetArraySizeNode::FDataflowGetArraySizeNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionArrayNodes.cpp, строка 649 · function

```
FDataflowGetArraySizeNode::FDataflowGetArraySizeNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 649–654

```
650 Инициализирует — : FDataflowNode(InParam, InGuid)
652 Вызывает RegisterInputConnection(&Array)
653 Вызывает RegisterOutputConnection(&Size)
```

<a id="sym-247762"></a>

## FDataflowGetArraySizeNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionArrayNodes.cpp, строка 656 · function

```
void FDataflowGetArraySizeNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 656–663

```
658 Если (Out->IsA(&Size))
660   Объявляет — const UE::Dataflow::FContextValue InArray = GetValue(Context, &Array);
661   Вызывает SetValue(Context, InArray.Num(), &Size)
```

<a id="sym-247763"></a>

## FDataflowGetArrayElementNode::FDataflowGetArrayElementNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionArrayNodes.cpp, строка 667 · function

```
FDataflowGetArrayElementNode::FDataflowGetArrayElementNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 667–679

```
668 Инициализирует — : FDataflowNode(InParam, InGuid)
670 Объявляет — static FName ArrayElementDependencyGroup("ArrayElement");
672 Вызывает RegisterInputConnection(&Array) .SetTypeDependencyGroup(ArrayElementDependencyGroup)
674 Вызывает RegisterInputConnection(&Index)
675 Вызывает RegisterOutputConnection(&Array, &Array) .SetTypeDependencyGroup(ArrayElementDependencyGroup)
677 Вызывает RegisterOutputConnection(&Element) .SetTypeDependencyGroup(ArrayElementDependencyGroup)
```

<a id="sym-247764"></a>

## FDataflowGetArrayElementNode::GetDependentConnectionType

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionArrayNodes.cpp, строка 681 · function

```
FName FDataflowGetArrayElementNode::GetDependentConnectionType(const FDataflowConnection & SourceConnection,const FDataflowConnection & DependentConnection) const
```

AST · строки 681–693

```
683 Если (SourceConnection.IsA(&Array) && DependentConnection.IsA(&Element))
685   Возвращает FDataflowArrayTypePolicy::GetElementType(SourceConnection.GetType())
687 Иначе
687   Если (SourceConnection.IsA(&Element) && DependentConnection.IsA(&Array))
689     Возвращает FDataflowArrayTypePolicy::GetArrayType(SourceConnection.GetType())
692 Возвращает FDataflowNode::GetDependentConnectionType(SourceConnection, DependentConnection)
```

<a id="sym-247765"></a>

## FDataflowGetArrayElementNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionArrayNodes.cpp, строка 695 · function

```
void FDataflowGetArrayElementNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 695–708

```
697 Если (Out->IsA(&Array))
699   Вызывает ForwardInput(Context, &Array, &Array)
701 Иначе
701   Если (Out->IsA(&Element))
703     Объявляет — const UE::Dataflow::FContextValue InArray = GetValue(Context, &Array);
704     Объявляет — const int32 InIndex = GetValue(Context, &Index);
705     Объявляет — UE::Dataflow::FContextValue OutElement = InArray.GetAt(InIndex);
706     Вызывает SetValue(Context, MoveTemp(OutElement), &Element)
```

<a id="sym-247766"></a>

## FDataflowConvertToArrayNode::FDataflowConvertToArrayNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionArrayNodes.cpp, строка 711 · function

```
FDataflowConvertToArrayNode::FDataflowConvertToArrayNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 711–721

```
712 Инициализирует — : FDataflowNode(InParam, InGuid)
714 Объявляет — static FName ArrayElementDependencyGroup("ArrayElement");
716 Вызывает RegisterInputConnection(&Element) .SetTypeDependencyGroup(ArrayElementDependencyGroup)
719 Вызывает RegisterOutputConnection(&Array) .SetTypeDependencyGroup(ArrayElementDependencyGroup)
```

<a id="sym-247767"></a>

## FDataflowConvertToArrayNode::GetDependentConnectionType

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionArrayNodes.cpp, строка 723 · function

```
FName FDataflowConvertToArrayNode::GetDependentConnectionType(const FDataflowConnection & SourceConnection,const FDataflowConnection & DependentConnection) const
```

AST · строки 723–741

```
725 Если (SourceConnection.IsA(&Array) && DependentConnection.IsA(&Element))
727   Возвращает FDataflowArrayTypePolicy::GetElementType(SourceConnection.GetType())
729 Иначе
729   Если (SourceConnection.IsA(&Element) && DependentConnection.IsA(&Array))
731     Если (FDataflowArrayTypePolicy::SupportsTypeStatic(SourceConnection.GetType()))
734       Возвращает SourceConnection.GetType()
737     Возвращает FDataflowArrayTypePolicy::GetArrayType(SourceConnection.GetType())
740 Возвращает FDataflowNode::GetDependentConnectionType(SourceConnection, DependentConnection)
```

<a id="sym-247768"></a>

## FDataflowConvertToArrayNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionArrayNodes.cpp, строка 743 · function

```
void FDataflowConvertToArrayNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 743–751

```
745 Если (Out->IsA(&Array))
747   Объявляет — const UE::Dataflow::FContextValue InElement = GetValue(Context, &Element);
748   Объявляет — UE::Dataflow::FContextValue OutArray = InElement.ToArray();
749   Вызывает SetValue(Context, MoveTemp(OutArray), &Array)
```

<a id="sym-247769"></a>

## FDataflowMakeArrayNode::FDataflowMakeArrayNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionArrayNodes.cpp, строка 754 · function

```
FDataflowMakeArrayNode::FDataflowMakeArrayNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 754–767

```
755 Инициализирует — : FDataflowNode(InParam, InGuid)
758 Вызывает RegisterOutputConnection(&Array) .SetTypeDependencyGroup(ArrayElementDependencyGroup)
762 Цикл — for (int32 Index = 0; Index < NumInitialElements; ++Index)
764   Вызывает AddPins()
766 Вызывает check(GetNumInputs() == NumRequiredInputs + NumInitialElements)
```

<a id="sym-247770"></a>

## FDataflowMakeArrayNode::GetDependentConnectionType

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionArrayNodes.cpp, строка 769 · function

```
FName FDataflowMakeArrayNode::GetDependentConnectionType(const FDataflowConnection & SourceConnection,const FDataflowConnection & DependentConnection) const
```

AST · строки 769–799

```
771 Объявляет — auto IsElementConnection = [this](const FDataflowConnection& Connection) { for (const FDataflowAllTypes& Element : Elements) { if (Connection.IsA(&Element)) { return true; } } return false; };
783 Если (SourceConnection.IsA(&Array) && IsElementConnection(DependentConnection))
785   Возвращает FDataflowArrayTypePolicy::GetElementType(SourceConnection.GetType())
787 Иначе
787   Если (DependentConnection.IsA(&Array) && IsElementConnection(SourceConnection))
789     Если (FDataflowArrayTypePolicy::SupportsTypeStatic(SourceConnection.GetType()))
792       Возвращает SourceConnection.GetType()
794     Возвращает FDataflowArrayTypePolicy::GetArrayType(SourceConnection.GetType())
798 Возвращает FDataflowNode::GetDependentConnectionType(SourceConnection, DependentConnection)
```

<a id="sym-247771"></a>

## FDataflowMakeArrayNode::GetDependentConnectionType::__anon35d691550102

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionArrayNodes.cpp, строка 772 · function

```
FDataflowMakeArrayNode::GetDependentConnectionType::__anon35d691550102(const FDataflowConnection& Connection)
```

Лямбда AST · строки 772–781

```
771 Захват лямбды — [this]
773 Перебор — for (const FDataflowAllTypes& Element : Elements)
775   Если (Connection.IsA(&Element))
777     Возвращает true
780 Возвращает false
```

<a id="sym-247772"></a>

## FDataflowMakeArrayNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionArrayNodes.cpp, строка 801 · function

```
void FDataflowMakeArrayNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 801–833

```
803 Если (Out->IsA(&Array))
805   Объявляет — TArray<const UE::Dataflow::FContextValue> InElements;
807   Вызывает InElements.Reserve(Elements.Num())
809   Объявляет — bool bIsAppendingArrays = false;
810   Цикл — for (int32 Index = 0; Index < Elements.Num(); ++Index)
812     Если (IsConnected(GetConnectionReference(Index)))
814       Объявляет — const UE::Dataflow::FContextValue& InElement = InElements.Emplace_GetRef(GetValue(Context, GetConnectionReference(Index)));
815       Если (InElement.IsArray())
817         Записывает в bIsAppendingArrays значение true
822   Если (bIsAppendingArrays)
824     Объявляет — UE::Dataflow::FContextValue OutArray = UE::Dataflow::FContextValue::AppendArrays(Context, InElements);
825     Вызывает SetValue(Context, MoveTemp(OutArray), &Array)
827   Иначе
829     Объявляет — UE::Dataflow::FContextValue OutArray = UE::Dataflow::FContextValue::MakeArray(Context, InElements);
830     Вызывает SetValue(Context, MoveTemp(OutArray), &Array)
```

<a id="sym-247773"></a>

## FDataflowMakeArrayNode::AddPins

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionArrayNodes.cpp, строка 835 · function

```
TArray<UE::Dataflow::FPin> FDataflowMakeArrayNode::AddPins()
```

AST · строки 835–851

```
837 Объявляет — const int32 Index = Elements.AddDefaulted();
838 Объявляет — FDataflowInput& Input = RegisterInputArrayConnection(GetConnectionReference(Index));
839 Если (Index > 0)
841   Если (const FDataflowInput* Input0 = FindInput(GetConnectionReference(0)))
843     Если (Input0->HasConcreteType())
845       Вызывает SetConnectionConcreteType(&Input, Input0->GetType(), ArrayElementDependencyGroup)
849 Вызывает Input.SetTypeDependencyGroup(ArrayElementDependencyGroup)
850 Возвращает { { UE::Dataflow::FPin::EDirection::INPUT, Input.GetType(), Input.GetName() } }
```

<a id="sym-247774"></a>

## FDataflowMakeArrayNode::GetPinsToRemove

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionArrayNodes.cpp, строка 853 · function

```
TArray<UE::Dataflow::FPin> FDataflowMakeArrayNode::GetPinsToRemove() const
```

AST · строки 853–862

```
855 Объявляет — const int32 Index = Elements.Num() - 1;
856 Вызывает check(Elements.IsValidIndex(Index))
857 Если (const FDataflowInput* const Input = FindInput(GetConnectionReference(Index)))
859   Возвращает { { UE::Dataflow::FPin::EDirection::INPUT, Input->GetType(), Input->GetName() } }
861 Возвращает Super::GetPinsToRemove()
```

<a id="sym-247775"></a>

## FDataflowMakeArrayNode::OnPinRemoved

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionArrayNodes.cpp, строка 864 · function

```
void FDataflowMakeArrayNode::OnPinRemoved(const UE::Dataflow::FPin & Pin)
```

AST · строки 864–877

```
866 Объявляет — const int32 Index = Elements.Num() - 1;
867 Вызывает check(Elements.IsValidIndex(Index))
868 Ветка препроцессора — #if DO_CHECK
869   Объявляет — const FDataflowInput* const Input = FindInput(GetConnectionReference(Index));
870   Вызывает check(Input)
871   Вызывает check(Input->GetName() == Pin.Name)
872   Вызывает check(Input->GetType() == Pin.Type)
874 Вызывает Elements.SetNum(Index)
876 Возвращает Super::OnPinRemoved(Pin)
```

<a id="sym-247776"></a>

## FDataflowMakeArrayNode::GetConnectionReference

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionArrayNodes.cpp, строка 879 · function

```
UE::Dataflow::TConnectionReference<FDataflowAllTypes> FDataflowMakeArrayNode::GetConnectionReference(int32 Index) const
```

AST · строки 879–882

```
881 Возвращает { &Elements[Index], Index, &Elements }
```

<a id="sym-247777"></a>

## FDataflowMakeArrayNode::PostSerialize

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionArrayNodes.cpp, строка 884 · function

```
void FDataflowMakeArrayNode::PostSerialize(const FArchive & Ar)
```

AST · строки 884–923

```
888 Если (Ar.IsLoading())
890   Цикл — for (int32 Index = 0; Index < NumInitialElements; ++Index)
892     Вызывает check(FindInput(GetConnectionReference(Index)))
895   Цикл — for (int32 Index = NumInitialElements; Index < Elements.Num(); ++Index)
897     Вызывает FindOrRegisterInputArrayConnection(GetConnectionReference(Index)) .SetTypeDependencyGroup(ArrayElementDependencyGroup)
900   Если (Ar.IsTransacting())
902     Объявляет — const int32 OrigNumRegisteredInputs = GetNumInputs();
903     Вызывает check(OrigNumRegisteredInputs >= NumRequiredInputs + NumInitialElements)
904     Объявляет — const int32 OrigNumElements = Elements.Num();
905     Объявляет — const int32 OrigNumRegisteredElements = (OrigNumRegisteredInputs - NumRequiredInputs);
906     Если (OrigNumRegisteredElements > OrigNumElements)
910       Вызывает Elements.SetNum(OrigNumRegisteredElements)
911       Цикл — for (int32 Index = OrigNumElements; Index < Elements.Num(); ++Index)
913         Вызывает UnregisterInputConnection(GetConnectionReference(Index))
915       Вызывает Elements.SetNum(OrigNumElements)
918   Иначе
920     Вызывает ensureAlways(Elements.Num() + NumRequiredInputs == GetNumInputs())
```

<a id="sym-247778"></a>

## FDataflowMakeManagedArrayCollectionArrayNode::FDataflowMakeManagedArrayCollectionArrayNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionArrayNodes.cpp, строка 926 · function

```
FDataflowMakeManagedArrayCollectionArrayNode::FDataflowMakeManagedArrayCollectionArrayNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 926–934

```
927 Инициализирует — : FDataflowNode(InParam, InGuid)
929 Объявляет — static FName ArrayElementDependencyGroup("ArrayElement");
931 Вызывает RegisterInputConnection(&Array)
932 Вызывает RegisterInputConnection(&Element)
933 Вызывает RegisterOutputConnection(&Array, &Array)
```

<a id="sym-247779"></a>

## FDataflowMakeManagedArrayCollectionArrayNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionArrayNodes.cpp, строка 936 · function

```
void FDataflowMakeManagedArrayCollectionArrayNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 936–950

```
938 Если (Out->IsA(&Array))
940   Если (IsConnected(&Element))
942     Объявляет — TArray<FManagedArrayCollection> OutArray = GetValue(Context, &Array);
943     Вызывает OutArray.Emplace(GetValue(Context, &Element))
944     Вызывает SetValue(Context, MoveTemp(OutArray), &Array)
945     Завершает вызов без значения
948   Вызывает SafeForwardInput(Context, &Array, &Array)
```

<a id="sym-247780"></a>

## UE::Dataflow::GeometryCollectionEngineAssetNodes

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionAssetNodes.cpp, строка 23 · function

```
void UE::Dataflow::GeometryCollectionEngineAssetNodes()
```

AST · строки 23–41

```
25 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FGeometryCollectionTerminalDataflowNode_v2)
26 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FGetGeometryCollectionAssetDataflowNode)
27 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FGetGeometryCollectionSourcesDataflowNode)
28 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FCreateGeometryCollectionFromSourcesDataflowNode_v2)
29 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FGeometryCollectionToCollectionDataflowNode_v2)
30 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FBlueprintToCollectionDataflowNode_v2)
31 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FMakeRootProxyMeshDataflowNode)
32 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FMakeRootProxyMeshArrayDataflowNode)
33 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FAddRootProxyMeshToArrayDataflowNode)
36 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FGeometryCollectionTerminalDataflowNode)
37 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FCreateGeometryCollectionFromSourcesDataflowNode)
38 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FGeometryCollectionToCollectionDataflowNode)
39 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FBlueprintToCollectionDataflowNode)
40 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FAssetRandomSeedDataflowNode)
```

<a id="sym-247781"></a>

## FMakeRootProxyMeshDataflowNode::FMakeRootProxyMeshDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionAssetNodes.cpp, строка 45 · function

```
FMakeRootProxyMeshDataflowNode::FMakeRootProxyMeshDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 45–53

```
46 Инициализирует — : FDataflowNode(InParam, InGuid)
48 Вызывает RegisterInputConnection(&Mesh)
49 Вызывает RegisterInputConnection(&Transform)
50 Вызывает RegisterInputConnection(&OverrideMaterials)
52 Вызывает RegisterOutputConnection(&RootProxyMesh)
```

<a id="sym-247782"></a>

## FMakeRootProxyMeshDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionAssetNodes.cpp, строка 55 · function

```
void FMakeRootProxyMeshDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 55–66

```
57 Если (Out->IsA(&RootProxyMesh))
59   Объявляет — FDataflowRootProxyMesh OutRootProxyMesh;
60   Записывает в OutRootProxyMesh.Mesh значение GetValue(Context, &Mesh)
61   Записывает в OutRootProxyMesh.Transform значение GetValue(Context, &Transform)
62   Записывает в OutRootProxyMesh.OverrideMaterials значение GetValue(Context, &OverrideMaterials)
64   Вызывает SetValue(Context, MoveTemp(OutRootProxyMesh), &RootProxyMesh)
```

<a id="sym-247783"></a>

## FMakeRootProxyMeshArrayDataflowNode::FMakeRootProxyMeshArrayDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionAssetNodes.cpp, строка 69 · function

```
FMakeRootProxyMeshArrayDataflowNode::FMakeRootProxyMeshArrayDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 69–73

```
70 Инициализирует — : FDataflowNode(InParam, InGuid)
72 Вызывает RegisterOutputConnection(&RootProxyMeshes)
```

<a id="sym-247784"></a>

## FMakeRootProxyMeshArrayDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionAssetNodes.cpp, строка 75 · function

```
void FMakeRootProxyMeshArrayDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 75–81

```
77 Если (Out->IsA(&RootProxyMeshes))
79   Вызывает SetValue(Context, RootProxyMeshes, &RootProxyMeshes)
```

<a id="sym-247785"></a>

## FAddRootProxyMeshToArrayDataflowNode::FAddRootProxyMeshToArrayDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionAssetNodes.cpp, строка 84 · function

```
FAddRootProxyMeshToArrayDataflowNode::FAddRootProxyMeshToArrayDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 84–91

```
85 Инициализирует — : FDataflowNode(InParam, InGuid)
87 Вызывает RegisterInputConnection(&RootProxyMeshes)
88 Вызывает RegisterInputConnection(&RootProxyMesh)
90 Вызывает RegisterOutputConnection(&RootProxyMeshes, &RootProxyMeshes)
```

<a id="sym-247786"></a>

## FAddRootProxyMeshToArrayDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionAssetNodes.cpp, строка 93 · function

```
void FAddRootProxyMeshToArrayDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 93–104

```
95 Если (Out->IsA(&RootProxyMeshes))
97   Объявляет — const FDataflowRootProxyMesh& InRootProxyMesh = GetValue(Context, &RootProxyMesh);
99   Объявляет — TArray<FDataflowRootProxyMesh> OutArray;
100   Вызывает OutArray.Add(InRootProxyMesh)
102   Вызывает SetValue(Context, MoveTemp(OutArray), &RootProxyMeshes)
```

<a id="sym-247787"></a>

## FGeometryCollectionTerminalDataflowNode_v2::FGeometryCollectionTerminalDataflowNode_v2

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionAssetNodes.cpp, строка 108 · function

```
FGeometryCollectionTerminalDataflowNode_v2::FGeometryCollectionTerminalDataflowNode_v2(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 108–119

```
109 Инициализирует — : FDataflowTerminalNode(InParam, InGuid)
111 Вызывает RegisterInputConnection(&Collection)
112 Вызывает RegisterInputConnection(&Materials)
113 Вызывает RegisterInputConnection(&InstancedMeshes)
114 Вызывает RegisterInputConnection(&RootProxyMeshes)
116 Вызывает RegisterOutputConnection(&Collection, &Collection)
117 Вызывает RegisterOutputConnection(&Materials, &Materials)
118 Вызывает RegisterOutputConnection(&InstancedMeshes, &InstancedMeshes)
```

<a id="sym-247788"></a>

## FGeometryCollectionTerminalDataflowNode_v2::SetAssetValue

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionAssetNodes.cpp, строка 121 · function

```
void FGeometryCollectionTerminalDataflowNode_v2::SetAssetValue(TObjectPtr<UObject> Asset,UE::Dataflow::FContext & Context) const
```

AST · строки 121–171

```
123 Операция — using FGeometryCollectionPtr = TSharedPtr<FGeometryCollection, ESPMode::ThreadSafe>;
124 Операция — using FMaterialArray = TArray<TObjectPtr<UMaterialInterface>>;
125 Операция — using FInstancedMeshesArray = TArray<FGeometryCollectionAutoInstanceMesh>;
126 Операция — using FRootProxyMeshesArray = TArray<FDataflowRootProxyMesh>;
128 Если (UGeometryCollection* CollectionAsset = Cast<UGeometryCollection>(Asset.Get()))
131   Если (IsConnected(&RootProxyMeshes))
133     Вызывает CollectionAsset->RootProxyData.Reset()
136   Если (FGeometryCollectionPtr GeometryCollection = CollectionAsset->GetGeometryCollection())
138     Объявляет — const FManagedArrayCollection& InCollection = GetValue(Context, &Collection);
139     Объявляет — const FMaterialArray& InMaterials = GetValue(Context, &Materials);
140     Объявляет — const FInstancedMeshesArray& InInstancedMeshes = GetValue(Context, &InstancedMeshes);
141     Объявляет — const FRootProxyMeshesArray& InRootProxyMeshes = GetValue(Context, &RootProxyMeshes);
143     Объявляет — constexpr bool bHasInternalMaterial = false;
144     Вызывает CollectionAsset->ResetFrom(InCollection, InMaterials, bHasInternalMaterial)
146     Вызывает CollectionAsset->SetAutoInstanceMeshes(InInstancedMeshes)
148     Если (IsConnected(&RootProxyMeshes))
150       Объявляет — const GeometryCollection::Facades::FCollectionTransformFacade TransformFacade(*GeometryCollection);
151       Объявляет — const FTransform RootTransform = TransformFacade.GetRootTransform();
153       Объявляет — FGeometryCollectionProxyMeshData& Data = CollectionAsset->RootProxyData;
154       Перебор — for (const FDataflowRootProxyMesh& ProxyMesh : InRootProxyMeshes)
156         Вызывает Data.ProxyMeshes.Add(ProxyMesh.Mesh)
158         Вызывает Data.MeshTransforms.Add(FTransform3f(ProxyMesh.Transform.GetRelativeTransform(RootTransform)))
159         Записывает в Data.MeshOverrideMaterials.AddDefaulted_GetRef().Materials значение ProxyMesh.OverrideMaterials
163     Ветка препроцессора — #if WITH_EDITOR
165       Вызывает CollectionAsset->RebuildRenderData()
167       Вызывает CollectionAsset->PropagateTransformUpdateToComponents()
```

<a id="sym-247789"></a>

## FGeometryCollectionTerminalDataflowNode_v2::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionAssetNodes.cpp, строка 173 · function

```
void FGeometryCollectionTerminalDataflowNode_v2::Evaluate(UE::Dataflow::FContext & Context) const
```

AST · строки 173–179

```
176 Вызывает SafeForwardInput(Context, &Collection, &Collection)
177 Вызывает SafeForwardInput(Context, &Materials, &Materials)
178 Вызывает SafeForwardInput(Context, &InstancedMeshes, &InstancedMeshes)
```

<a id="sym-247790"></a>

## FGeometryCollectionTerminalDataflowNode::FGeometryCollectionTerminalDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionAssetNodes.cpp, строка 183 · function

```
FGeometryCollectionTerminalDataflowNode::FGeometryCollectionTerminalDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 183–194

```
184 Инициализирует — : FDataflowTerminalNode(InParam, InGuid)
186 Вызывает RegisterInputConnection(&Collection)
187 Вызывает RegisterOutputConnection(&Collection, &Collection)
188 Вызывает RegisterInputConnection(&Materials)
189 Вызывает RegisterInputConnection(&MaterialInstances)
190 Вызывает RegisterOutputConnection(&Materials, &Materials)
191 Вызывает RegisterOutputConnection(&MaterialInstances, &MaterialInstances)
192 Вызывает RegisterInputConnection(&InstancedMeshes)
193 Вызывает RegisterOutputConnection(&InstancedMeshes, &InstancedMeshes)
```

<a id="sym-247791"></a>

## FGeometryCollectionTerminalDataflowNode::SetAssetValue

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionAssetNodes.cpp, строка 198 · function

```
void FGeometryCollectionTerminalDataflowNode::SetAssetValue(TObjectPtr<UObject> Asset,UE::Dataflow::FContext & Context) const
```

AST · строки 198–241

```
200 Операция — using FGeometryCollectionPtr = TSharedPtr<FGeometryCollection, ESPMode::ThreadSafe>;
201 Операция — using FMaterialArray = TArray<TObjectPtr<UMaterial>>;
202 Операция — using FMaterialInstanceArray = TArray<TObjectPtr<UMaterialInterface>>;
203 Операция — using FInstancedMeshesArray = TArray<FGeometryCollectionAutoInstanceMesh>;
205 Если (UGeometryCollection* CollectionAsset = Cast<UGeometryCollection>(Asset.Get()))
207   Если (FGeometryCollectionPtr GeometryCollection = CollectionAsset->GetGeometryCollection())
210     Объявляет — FManagedArrayCollection InCollection = GetValue(Context, &Collection);
215     Объявляет — FGeometryCollectionConvexPropertiesInterface ConvexPropertiesInterface(&InCollection);
216     Вызывает ConvexPropertiesInterface.InitializeInterface()
218     Объявляет — const FMaterialArray& InMaterials = GetValue(Context, &Materials);
219     Объявляет — const FMaterialInstanceArray& InMaterialInstances = GetValue(Context, &MaterialInstances);
220     Объявляет — const FInstancedMeshesArray& InInstancedMeshes = GetValue(Context, &InstancedMeshes);
222     Объявляет — const bool bHasInternalMaterial = false;
223     Если (InMaterialInstances.Num() > 0)
225       Вызывает CollectionAsset->ResetFrom(InCollection, InMaterialInstances, false)
227     Иначе
229       Вызывает CollectionAsset->ResetFrom(InCollection, InMaterials, false)
231     Вызывает CollectionAsset->SetAutoInstanceMeshes(InInstancedMeshes)
233     Ветка препроцессора — #if WITH_EDITOR
235       Вызывает CollectionAsset->RebuildRenderData()
237       Вызывает CollectionAsset->PropagateTransformUpdateToComponents()
```

<a id="sym-247792"></a>

## FGeometryCollectionTerminalDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionAssetNodes.cpp, строка 243 · function

```
void FGeometryCollectionTerminalDataflowNode::Evaluate(UE::Dataflow::FContext & Context) const
```

AST · строки 243–250

```
246 Вызывает SafeForwardInput(Context, &Collection, &Collection)
247 Вызывает SafeForwardInput(Context, &Materials, &Materials)
248 Вызывает SafeForwardInput(Context, &MaterialInstances, &MaterialInstances)
249 Вызывает SafeForwardInput(Context, &InstancedMeshes, &InstancedMeshes)
```

<a id="sym-247793"></a>

## FGetGeometryCollectionAssetDataflowNode::FGetGeometryCollectionAssetDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionAssetNodes.cpp, строка 254 · function

```
FGetGeometryCollectionAssetDataflowNode::FGetGeometryCollectionAssetDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 254–258

```
255 Инициализирует — : FDataflowNode(InParam, InGuid)
257 Вызывает RegisterOutputConnection(&Asset)
```

<a id="sym-247794"></a>

## FGetGeometryCollectionAssetDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionAssetNodes.cpp, строка 260 · function

```
void FGetGeometryCollectionAssetDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 260–270

```
262 Вызывает ensure(Out->IsA(&Asset))
264 Объявляет — TObjectPtr<UGeometryCollection> CollectionAsset(nullptr);
265 Если (const UE::Dataflow::FEngineContext* EngineContext = Context.AsType<UE::Dataflow::FEngineContext>())
267   Записывает в CollectionAsset значение Cast<UGeometryCollection>(EngineContext->Owner)
269 Вызывает SetValue(Context, CollectionAsset, &Asset)
```

<a id="sym-247795"></a>

## FGetGeometryCollectionSourcesDataflowNode::FGetGeometryCollectionSourcesDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionAssetNodes.cpp, строка 274 · function

```
FGetGeometryCollectionSourcesDataflowNode::FGetGeometryCollectionSourcesDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 274–279

```
275 Инициализирует — : FDataflowNode(InParam, InGuid)
277 Вызывает RegisterInputConnection(&Asset)
278 Вызывает RegisterOutputConnection(&Sources)
```

<a id="sym-247796"></a>

## FGetGeometryCollectionSourcesDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionAssetNodes.cpp, строка 281 · function

```
void FGetGeometryCollectionSourcesDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 281–298

```
283 Вызывает ensure(Out->IsA(&Sources))
285 Объявляет — TArray<FGeometryCollectionSource> OutSources;
287 Если (const TObjectPtr<const UGeometryCollection> InAsset = GetValue(Context, &Asset))
289   Ветка препроцессора — #if WITH_EDITORONLY_DATA
290     Записывает в OutSources значение InAsset->GeometrySource
291     Ветка препроцессора — #else
292       Вызывает ensureMsgf(false, TEXT("FGetGeometryCollectionSourcesDataflowNode - GeometrySource is only available in editor, returning an empty array"))
297 Вызывает SetValue(Context, OutSources, &Sources)
```

<a id="sym-247797"></a>

## FCreateGeometryCollectionFromSourcesDataflowNode::FCreateGeometryCollectionFromSourcesDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionAssetNodes.cpp, строка 303 · function

```
FCreateGeometryCollectionFromSourcesDataflowNode::FCreateGeometryCollectionFromSourcesDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 303–311

```
304 Инициализирует — : FDataflowNode(InParam, InGuid)
306 Вызывает RegisterInputConnection(&Sources)
307 Вызывает RegisterOutputConnection(&Collection)
308 Вызывает RegisterOutputConnection(&Materials)
309 Вызывает RegisterOutputConnection(&MaterialInstances)
310 Вызывает RegisterOutputConnection(&InstancedMeshes)
```

<a id="sym-247798"></a>

## FCreateGeometryCollectionFromSourcesDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionAssetNodes.cpp, строка 313 · function

```
void FCreateGeometryCollectionFromSourcesDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 313–389

```
315 Вызывает ensure(Out->IsA(&Collection) || Out->IsA(&Materials) || Out->IsA(&MaterialInstances) || Out->IsA(&InstancedMeshes))
317 Объявляет — const TArray<FGeometryCollectionSource>& InSources = GetValue(Context, &Sources);
319 Объявляет — FGeometryCollection OutCollection;
320 Объявляет — TArray<TObjectPtr<UMaterialInterface>> OutMaterialInstances;
321 Объявляет — TArray<FGeometryCollectionAutoInstanceMesh> OutInstancedMeshes;
324 Объявляет — GeometryCollection::Facades::FCollectionInstancedMeshFacade InstancedMeshFacade(OutCollection);
325 Вызывает InstancedMeshFacade.DefineSchema()
327 Объявляет — constexpr bool bReindexMaterialsInLoop = false;
328 Цикл — for (int32 SourceIndex = 0; SourceIndex < InSources.Num(); SourceIndex++)
330   Объявляет — const FGeometryCollectionSource& Source = InSources[SourceIndex];
331   Объявляет — const int32 NumTransformsBeforeAppending = OutCollection.NumElements(FGeometryCollection::TransformGroup);
334   Вызывает FGeometryCollectionEngineConversion::AppendGeometryCollectionSource(Source, OutCollection, MutableView(OutMaterialInstances), bReindexMaterialsInLoop)
337   Объявляет — FGeometryCollectionAutoInstanceMesh InstancedMesh;
338   Записывает в InstancedMesh.Mesh значение Cast<UStaticMesh>(Source.SourceGeometryObject.TryLoad())
339   Записывает в InstancedMesh.Materials значение Source.SourceMaterial
340   Записывает в InstancedMesh.NumInstances значение 0
341   Вызывает InstancedMesh.CustomData.Reset()
343   Объявляет — int32 InstancedMeshIndex = OutInstancedMeshes.Find(InstancedMesh);
344   Если (InstancedMeshIndex == INDEX_NONE)
346     Записывает в InstancedMeshIndex значение OutInstancedMeshes.Add(InstancedMesh)
348   Операция — OutInstancedMeshes[InstancedMeshIndex].NumInstances++
349   Вызывает OutInstancedMeshes[InstancedMeshIndex].CustomData.Append(Source.InstanceCustomData)
352   Объявляет — const int32 NumTransformsAfterAppending = OutCollection.NumElements(FGeometryCollection::TransformGroup);
354   Цикл — for (int32 TransformIndex = NumTransformsBeforeAppending; TransformIndex < NumTransformsAfterAppending; TransformIndex++)
356     Вызывает InstancedMeshFacade.SetIndex(TransformIndex, InstancedMeshIndex)
359 Если (bReindexMaterialsInLoop == false)
361   Вызывает OutCollection.ReindexMaterials()
366 Объявляет — const int32 NumTransforms = InstancedMeshFacade.GetNumIndices();
367 Цикл — for (int32 TransformIndex = 0; TransformIndex < NumTransforms; TransformIndex++)
372 Если (FGeometryCollectionClusteringUtility::ContainsMultipleRootBones(&OutCollection))
374   Вызывает FGeometryCollectionClusteringUtility::ClusterAllBonesUnderNewRoot(&OutCollection)
378 Объявляет — Chaos::Facades::FCollectionHierarchyFacade HierarchyFacade(OutCollection);
379 Вызывает HierarchyFacade.GenerateLevelAttribute()
381 Объявляет — TArray<TObjectPtr<UMaterial>> OutMaterials;
382 Вызывает FGeometryCollectionEngineConversion::GetMaterialsFromInstances(OutMaterialInstances, OutMaterials)
385 Вызывает SetValue(Context, static_cast<const FManagedArrayCollection&>(OutCollection), &Collection)
386 Вызывает SetValue(Context, MoveTemp(OutMaterials), &Materials)
387 Вызывает SetValue(Context, MoveTemp(OutMaterialInstances), &MaterialInstances)
388 Вызывает SetValue(Context, MoveTemp(OutInstancedMeshes), &InstancedMeshes)
```

<a id="sym-247799"></a>

## FCreateGeometryCollectionFromSourcesDataflowNode_v2::FCreateGeometryCollectionFromSourcesDataflowNode_v2

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionAssetNodes.cpp, строка 393 · function

```
FCreateGeometryCollectionFromSourcesDataflowNode_v2::FCreateGeometryCollectionFromSourcesDataflowNode_v2(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 393–401

```
394 Инициализирует — : FDataflowNode(InParam, InGuid)
396 Вызывает RegisterInputConnection(&Sources)
397 Вызывает RegisterOutputConnection(&Collection)
398 Вызывает RegisterOutputConnection(&Materials)
399 Вызывает RegisterOutputConnection(&InstancedMeshes)
400 Вызывает RegisterOutputConnection(&RootProxyMeshes)
```

<a id="sym-247800"></a>

## FCreateGeometryCollectionFromSourcesDataflowNode_v2::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionAssetNodes.cpp, строка 403 · function

```
void FCreateGeometryCollectionFromSourcesDataflowNode_v2::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 403–503

```
405 Вызывает ensure(Out->IsA(&Collection) || Out->IsA(&Materials) || Out->IsA(&InstancedMeshes) || Out->IsA(&RootProxyMeshes))
407 Объявляет — TArray<FGeometryCollectionSource> InSources;
408 Если (IsConnected(&Sources))
410   Записывает в InSources значение GetValue(Context, &Sources)
412 Иначе
415   Если (const UE::Dataflow::FEngineContext* EngineContext = Context.AsType<UE::Dataflow::FEngineContext>())
417     Если (UGeometryCollection* CollectionAsset = Cast<UGeometryCollection>(EngineContext->Owner))
419       Ветка препроцессора — #if WITH_EDITORONLY_DATA
420         Записывает в InSources значение CollectionAsset->GeometrySource
421         Ветка препроцессора — #else
422           Вызывает ensureMsgf(false, TEXT("FCreateGeometryCollectionFromSourcesDataflowNode - GeometrySource is only available in editor, returning an empty array"))
427 Если (InSources.IsEmpty())
429   Вызывает Context.Warning(TEXT("Geometry source array is empty, this will result in an empty collection"), this, Out)
432 Объявляет — FGeometryCollection OutCollection;
433 Объявляет — TArray<TObjectPtr<UMaterialInterface>> OutMaterials;
434 Объявляет — TArray<FGeometryCollectionAutoInstanceMesh> OutInstancedMeshes;
435 Объявляет — TArray<FDataflowRootProxyMesh> OutRootProxyMeshes;
438 Объявляет — GeometryCollection::Facades::FCollectionInstancedMeshFacade InstancedMeshFacade(OutCollection);
439 Вызывает InstancedMeshFacade.DefineSchema()
441 Объявляет — constexpr bool bReindexMaterialsInLoop = false;
442 Цикл — for (int32 SourceIndex = 0; SourceIndex < InSources.Num(); SourceIndex++)
444   Объявляет — const FGeometryCollectionSource& Source = InSources[SourceIndex];
445   Объявляет — const int32 NumTransformsBeforeAppending = OutCollection.NumElements(FGeometryCollection::TransformGroup);
448   Вызывает FGeometryCollectionEngineConversion::AppendGeometryCollectionSource(Source, OutCollection, MutableView(OutMaterials), bReindexMaterialsInLoop)
450   Объявляет — UStaticMesh* StaticMeshObject = Cast<UStaticMesh>(Source.SourceGeometryObject.TryLoad());
453   Объявляет — FGeometryCollectionAutoInstanceMesh InstancedMesh;
454   Записывает в InstancedMesh.Mesh значение StaticMeshObject
455   Записывает в InstancedMesh.Materials значение Source.SourceMaterial
456   Записывает в InstancedMesh.NumInstances значение 0
457   Вызывает InstancedMesh.CustomData.Reset()
459   Объявляет — int32 InstancedMeshIndex = OutInstancedMeshes.Find(InstancedMesh);
460   Если (InstancedMeshIndex == INDEX_NONE)
462     Записывает в InstancedMeshIndex значение OutInstancedMeshes.Add(InstancedMesh)
464   Операция — OutInstancedMeshes[InstancedMeshIndex].NumInstances++
465   Вызывает OutInstancedMeshes[InstancedMeshIndex].CustomData.Append(Source.InstanceCustomData)
468   Объявляет — const int32 NumTransformsAfterAppending = OutCollection.NumElements(FGeometryCollection::TransformGroup);
470   Цикл — for (int32 TransformIndex = NumTransformsBeforeAppending; TransformIndex < NumTransformsAfterAppending; TransformIndex++)
472     Вызывает InstancedMeshFacade.SetIndex(TransformIndex, InstancedMeshIndex)
476   Объявляет — FDataflowRootProxyMesh RootProxyMesh;
477   Записывает в RootProxyMesh.Mesh значение StaticMeshObject
478   Записывает в RootProxyMesh.Transform значение Source.LocalTransform
479   Записывает в RootProxyMesh.OverrideMaterials значение Source.SourceMaterial
480   Вызывает OutRootProxyMeshes.Add(RootProxyMesh)
483 Если (bReindexMaterialsInLoop == false)
485   Вызывает OutCollection.ReindexMaterials()
489 Если (FGeometryCollectionClusteringUtility::ContainsMultipleRootBones(&OutCollection))
491   Вызывает FGeometryCollectionClusteringUtility::ClusterAllBonesUnderNewRoot(&OutCollection)
495 Объявляет — Chaos::Facades::FCollectionHierarchyFacade HierarchyFacade(OutCollection);
496 Вызывает HierarchyFacade.GenerateLevelAttribute()
499 Вызывает SetValue(Context, static_cast<const FManagedArrayCollection&>(OutCollection), &Collection)
500 Вызывает SetValue(Context, MoveTemp(OutMaterials), &Materials)
501 Вызывает SetValue(Context, MoveTemp(OutInstancedMeshes), &InstancedMeshes)
502 Вызывает SetValue(Context, MoveTemp(OutRootProxyMeshes), &RootProxyMeshes)
```

<a id="sym-247801"></a>

## FGeometryCollectionToCollectionDataflowNode::FGeometryCollectionToCollectionDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionAssetNodes.cpp, строка 508 · function

```
FGeometryCollectionToCollectionDataflowNode::FGeometryCollectionToCollectionDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 508–515

```
509 Инициализирует — : FDataflowNode(InParam, InGuid)
511 Вызывает RegisterOutputConnection(&Collection)
512 Вызывает RegisterOutputConnection(&Materials)
513 Вызывает RegisterOutputConnection(&MaterialInstances)
514 Вызывает RegisterOutputConnection(&InstancedMeshes)
```

<a id="sym-247802"></a>

## FGeometryCollectionToCollectionDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionAssetNodes.cpp, строка 517 · function

```
void FGeometryCollectionToCollectionDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 517–538

```
519 Вызывает ensure(Out->IsA(&Collection) || Out->IsA(&Materials) || Out->IsA(&MaterialInstances) || Out->IsA(&InstancedMeshes))
521 Объявляет — FManagedArrayCollection OutCollection;
522 Объявляет — TArray<TObjectPtr<UMaterialInterface>> OutMaterialInstances;
523 Объявляет — TArray<FGeometryCollectionAutoInstanceMesh> OutInstancedMeshes;
525 Если (GeometryCollection)
527   Вызывает FGeometryCollectionEngineConversion::ConvertGeometryCollectionToGeometryCollection(GeometryCollection, OutCollection, OutMaterialInstances, OutInstancedMeshes)
530 Объявляет — TArray<TObjectPtr<UMaterial>> OutMaterials;
531 Вызывает FGeometryCollectionEngineConversion::GetMaterialsFromInstances(OutMaterialInstances, OutMaterials)
534 Вызывает SetValue(Context, MoveTemp(OutCollection), &Collection)
535 Вызывает SetValue(Context, MoveTemp(OutMaterials), &Materials)
536 Вызывает SetValue(Context, MoveTemp(OutMaterialInstances), &MaterialInstances)
537 Вызывает SetValue(Context, MoveTemp(OutInstancedMeshes), &InstancedMeshes)
```

<a id="sym-247803"></a>

## FGeometryCollectionToCollectionDataflowNode_v2::FGeometryCollectionToCollectionDataflowNode_v2

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionAssetNodes.cpp, строка 542 · function

```
FGeometryCollectionToCollectionDataflowNode_v2::FGeometryCollectionToCollectionDataflowNode_v2(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 542–551

```
543 Инициализирует — : FDataflowNode(InParam, InGuid)
545 Вызывает RegisterInputConnection(&GeometryCollection)
547 Вызывает RegisterOutputConnection(&Collection)
548 Вызывает RegisterOutputConnection(&Materials)
549 Вызывает RegisterOutputConnection(&InstancedMeshes)
550 Вызывает RegisterOutputConnection(&RootProxyMeshes)
```

<a id="sym-247804"></a>

## FGeometryCollectionToCollectionDataflowNode_v2::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionAssetNodes.cpp, строка 553 · function

```
void FGeometryCollectionToCollectionDataflowNode_v2::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 553–593

```
555 Вызывает ensure(Out->IsA(&Collection) || Out->IsA(&Materials) || Out->IsA(&InstancedMeshes) || Out->IsA(&RootProxyMeshes))
557 Объявляет — FManagedArrayCollection OutCollection;
558 Объявляет — TArray<TObjectPtr<UMaterialInterface>> OutMaterials;
559 Объявляет — TArray<FGeometryCollectionAutoInstanceMesh> OutInstancedMeshes;
560 Объявляет — TArray<FDataflowRootProxyMesh> OutRootProxyMeshes;
562 Объявляет — const TObjectPtr<UGeometryCollection> InGeometryCollection = GetValue(Context, &GeometryCollection);
563 Если (InGeometryCollection)
565   Вызывает FGeometryCollectionEngineConversion::ConvertGeometryCollectionToGeometryCollection(InGeometryCollection, OutCollection, OutMaterials, OutInstancedMeshes)
567   Объявляет — FTransform RootTransform = FTransform::Identity;
568   Если (InGeometryCollection->GetGeometryCollection())
570     Объявляет — const GeometryCollection::Facades::FCollectionTransformFacade TransformFacade(*InGeometryCollection->GetGeometryCollection());
571     Записывает в RootTransform значение TransformFacade.GetRootTransform()
574   Объявляет — const FGeometryCollectionProxyMeshData& RootProxyData = InGeometryCollection->RootProxyData;
575   Цикл — for (int32 MeshIndex = 0; MeshIndex < InGeometryCollection->RootProxyData.ProxyMeshes.Num(); MeshIndex++)
577     Объявляет — FDataflowRootProxyMesh RootProxyMesh;
578     Записывает в RootProxyMesh.Mesh значение RootProxyData.ProxyMeshes[MeshIndex]
579     Записывает в RootProxyMesh.Transform значение FTransform(RootProxyData.GetMeshTransform(MeshIndex)) * RootTransform
580     Если (RootProxyData.MeshOverrideMaterials.IsValidIndex(MeshIndex))
582       Записывает в RootProxyMesh.OverrideMaterials значение RootProxyData.MeshOverrideMaterials[MeshIndex].Materials
584     Вызывает OutRootProxyMeshes.Emplace(RootProxyMesh)
589 Вызывает SetValue(Context, MoveTemp(OutCollection), &Collection)
590 Вызывает SetValue(Context, MoveTemp(OutMaterials), &Materials)
591 Вызывает SetValue(Context, MoveTemp(OutInstancedMeshes), &InstancedMeshes)
592 Вызывает SetValue(Context, MoveTemp(OutRootProxyMeshes), &RootProxyMeshes)
```

<a id="sym-247805"></a>

## FBlueprintToCollectionDataflowNode::FBlueprintToCollectionDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionAssetNodes.cpp, строка 598 · function

```
FBlueprintToCollectionDataflowNode::FBlueprintToCollectionDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 598–605

```
599 Инициализирует — : FDataflowNode(InParam, InGuid)
601 Вызывает RegisterOutputConnection(&Collection)
602 Вызывает RegisterOutputConnection(&Materials)
603 Вызывает RegisterOutputConnection(&MaterialInstances)
604 Вызывает RegisterOutputConnection(&InstancedMeshes)
```

<a id="sym-247806"></a>

## FBlueprintToCollectionDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionAssetNodes.cpp, строка 607 · function

```
void FBlueprintToCollectionDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 607–643

```
609 Вызывает ensure(Out->IsA(&Collection) || Out->IsA(&Materials) || Out->IsA(&MaterialInstances) || Out->IsA(&InstancedMeshes))
611 Объявляет — FManagedArrayCollection OutCollection;
612 Объявляет — TArray<TObjectPtr<UMaterialInterface>> OutMaterialInstances;
613 Объявляет — TArray<FGeometryCollectionAutoInstanceMesh> OutInstancedMeshes;
615 Если (Blueprint)
617   Если (TUniquePtr<FPreviewScene> PreviewScene = MakeUnique<FPreviewScene>(FPreviewScene::ConstructionValues()))
619     Если (UWorld* PreviewWorld = PreviewScene->GetWorld())
621       Объявляет — FActorSpawnParameters SpawnInfo;
622       Записывает в SpawnInfo.SpawnCollisionHandlingOverride значение ESpawnActorCollisionHandlingMethod::AlwaysSpawn
623       Записывает в SpawnInfo.bNoFail значение true
624       Записывает в SpawnInfo.ObjectFlags значение RF_Transient
626       Если (AActor* PreviewActor = PreviewWorld->SpawnActor(Blueprint->GeneratedClass, nullptr, SpawnInfo))
628         Объявляет — FGeometryCollectionEngineConversion::FSkeletalMeshToCollectionConversionParameters ConversionParameters;
629         Вызывает FGeometryCollectionEngineConversion::ConvertActorToGeometryCollection(PreviewActor, OutCollection, OutMaterialInstances, OutInstancedMeshes, ConversionParameters, bSplitComponents)
635 Объявляет — TArray<TObjectPtr<UMaterial>> OutMaterials;
636 Вызывает FGeometryCollectionEngineConversion::GetMaterialsFromInstances(OutMaterialInstances, OutMaterials)
639 Вызывает SetValue(Context, MoveTemp(OutCollection), &Collection)
640 Вызывает SetValue(Context, MoveTemp(OutMaterials), &Materials)
641 Вызывает SetValue(Context, MoveTemp(OutMaterialInstances), &MaterialInstances)
642 Вызывает SetValue(Context, MoveTemp(OutInstancedMeshes), &InstancedMeshes)
```

<a id="sym-247807"></a>

## FBlueprintToCollectionDataflowNode_v2::FBlueprintToCollectionDataflowNode_v2

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionAssetNodes.cpp, строка 647 · function

```
FBlueprintToCollectionDataflowNode_v2::FBlueprintToCollectionDataflowNode_v2(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 647–654

```
648 Инициализирует — : FDataflowNode(InParam, InGuid)
650 Вызывает RegisterOutputConnection(&Collection)
651 Вызывает RegisterOutputConnection(&Materials)
652 Вызывает RegisterOutputConnection(&InstancedMeshes)
653 Вызывает RegisterOutputConnection(&RootProxyMeshes)
```

<a id="sym-247808"></a>

## FBlueprintToCollectionDataflowNode_v2::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionAssetNodes.cpp, строка 656 · function

```
void FBlueprintToCollectionDataflowNode_v2::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 656–712

```
658 Вызывает ensure(Out->IsA(&Collection) || Out->IsA(&Materials) || Out->IsA(&InstancedMeshes) || Out->IsA(&RootProxyMeshes))
660 Объявляет — FManagedArrayCollection OutCollection;
661 Объявляет — TArray<TObjectPtr<UMaterialInterface>> OutMaterials;
662 Объявляет — TArray<FGeometryCollectionAutoInstanceMesh> OutInstancedMeshes;
663 Объявляет — TArray<FDataflowRootProxyMesh> OutRootProxyMeshes;
665 Если (Blueprint)
667   Если (TUniquePtr<FPreviewScene> PreviewScene = MakeUnique<FPreviewScene>(FPreviewScene::ConstructionValues()))
669     Если (UWorld* PreviewWorld = PreviewScene->GetWorld())
671       Объявляет — FActorSpawnParameters SpawnInfo;
672       Записывает в SpawnInfo.SpawnCollisionHandlingOverride значение ESpawnActorCollisionHandlingMethod::AlwaysSpawn
673       Записывает в SpawnInfo.bNoFail значение true
674       Записывает в SpawnInfo.ObjectFlags значение RF_Transient
676       Если (AActor* PreviewActor = PreviewWorld->SpawnActor(Blueprint->GeneratedClass, nullptr, SpawnInfo))
678         Объявляет — FGeometryCollectionEngineConversion::FSkeletalMeshToCollectionConversionParameters ConversionParameters;
679         Вызывает FGeometryCollectionEngineConversion::ConvertActorToGeometryCollection(PreviewActor, OutCollection, OutMaterials, OutInstancedMeshes, ConversionParameters, bSplitComponents)
682         Объявляет — const FTransform ActorTransform(PreviewActor->GetTransform());
684         Объявляет — TInlineComponentArray<UStaticMeshComponent*> StaticMeshComponents(PreviewActor);
685         Перебор — for (UStaticMeshComponent* StaticMeshComponent : StaticMeshComponents)
687           Если (StaticMeshComponent)
689             Если (UStaticMesh* StaticMeshObject = StaticMeshComponent->GetStaticMesh())
691               Объявляет — FTransform MeshTransform(StaticMeshComponent->GetComponentTransform());
692               Вызывает MeshTransform.SetTranslation((MeshTransform.GetTranslation() - ActorTransform.GetTranslation()))
694               Объявляет — FDataflowRootProxyMesh RootProxyMesh;
695               Записывает в RootProxyMesh.Mesh значение StaticMeshObject
696               Записывает в RootProxyMesh.Transform значение MeshTransform
697               Записывает в RootProxyMesh.OverrideMaterials значение StaticMeshComponent->GetMaterials()
698               Вызывает OutRootProxyMeshes.Add(RootProxyMesh)
708 Вызывает SetValue(Context, MoveTemp(OutCollection), &Collection)
709 Вызывает SetValue(Context, MoveTemp(OutMaterials), &Materials)
710 Вызывает SetValue(Context, MoveTemp(OutInstancedMeshes), &InstancedMeshes)
711 Вызывает SetValue(Context, MoveTemp(OutRootProxyMeshes), &RootProxyMeshes)
```

<a id="sym-247809"></a>

## FAssetRandomSeedDataflowNode::FAssetRandomSeedDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionAssetNodes.cpp, строка 716 · function

```
FAssetRandomSeedDataflowNode::FAssetRandomSeedDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 716–721

```
717 Инициализирует — : FDataflowNode(InParam, InGuid)
719 Вызывает RegisterInputConnection(&Seed)
720 Вызывает RegisterOutputConnection(&RandomSeed)
```

<a id="sym-247810"></a>

## FAssetRandomSeedDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionAssetNodes.cpp, строка 723 · function

```
void FAssetRandomSeedDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 723–742

```
725 Если (Out->IsA(&RandomSeed))
727   Объявляет — const int32 InSeed = GetValue(Context, &Seed);
729   Если (const UE::Dataflow::FEngineContext* EngineContext = Context.AsType<UE::Dataflow::FEngineContext>())
731     Если (EngineContext->Owner)
733       Объявляет — const int32 HashVal = (int32)HashCombine(GetTypeHash(EngineContext->Owner->GetPathName()) + GetTypeHash(InSeed));
734       Вызывает SetValue(Context, HashVal, &RandomSeed)
736       Завершает вызов без значения
740   Вызывает SetValue(Context, InSeed, &RandomSeed)
```

<a id="sym-247811"></a>

## UE::Dataflow::GeometryCollectionClusteringNodes

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionClusteringNodes.cpp, строка 46 · function

```
void UE::Dataflow::GeometryCollectionClusteringNodes()
```

AST · строки 46–56

```
48 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FAutoClusterDataflowNode)
49 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FClusterFlattenDataflowNode)
50 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FClusterUnclusterDataflowNode)
51 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FClusterDataflowNode)
52 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FClusterMergeToNeighborsDataflowNode)
53 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FClusterMergeDataflowNode)
54 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FClusterIsolatedRootsDataflowNode)
55 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FClusterMagnetDataflowNode)
```

<a id="sym-247812"></a>

## FAutoClusterDataflowNode::FAutoClusterDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionClusteringNodes.cpp, строка 59 · function

```
FAutoClusterDataflowNode::FAutoClusterDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 59–92

```
60 Инициализирует — : FDataflowNode(InParam, InGuid)
62 Вызывает RegisterInputConnection(&Collection)
63 Вызывает RegisterInputConnection(&TransformSelection)
64 Вызывает RegisterInputConnection(&ClusterSites) .SetCanHidePin(true) .SetPinIsHidden(true)
67 Вызывает RegisterInputConnection(&ClusterFraction) .SetCanHidePin(true) .SetPinIsHidden(true)
70 Вызывает RegisterInputConnection(&SiteSize) .SetCanHidePin(true) .SetPinIsHidden(true)
73 Вызывает RegisterInputConnection(&ClusterGridWidth) .SetCanHidePin(true) .SetPinIsHidden(true)
76 Вызывает RegisterInputConnection(&ClusterGridDepth) .SetCanHidePin(true) .SetPinIsHidden(true)
79 Вызывает RegisterInputConnection(&ClusterGridHeight) .SetCanHidePin(true) .SetPinIsHidden(true)
82 Вызывает RegisterInputConnection(&MinimumSize) .SetCanHidePin(true) .SetPinIsHidden(true)
85 Вызывает RegisterInputConnection(&bPreferConvexity) .SetCanHidePin(true) .SetPinIsHidden(true)
88 Вызывает RegisterInputConnection(&ConcavityTolerance) .SetCanHidePin(true) .SetPinIsHidden(true)
91 Вызывает RegisterOutputConnection(&Collection, &Collection)
```

<a id="sym-247813"></a>

## FAutoClusterDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionClusteringNodes.cpp, строка 96 · function

```
void FAutoClusterDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 96–152

```
98 Если (Out->IsA<FManagedArrayCollection>(&Collection))
100   Объявляет — const FManagedArrayCollection& InCollection = GetValue<FManagedArrayCollection>(Context, &Collection);
101   Объявляет — const FDataflowTransformSelection& InTransformSelection = GetValue<FDataflowTransformSelection>(Context, &TransformSelection);
103   Если (TUniquePtr<FGeometryCollection> GeomCollection = TUniquePtr<FGeometryCollection>(InCollection.NewCopy<FGeometryCollection>()))
105     Объявляет — Chaos::Facades::FCollectionHierarchyFacade HierarchyFacade(*GeomCollection);
106     Вызывает HierarchyFacade.GenerateLevelAttribute()
108     Объявляет — EClusterSizeMethodEnum InClusterSizeMethod = ClusterSizeMethod;
109     Объявляет — int32 InClusterSites = GetValue<int32>(Context, &ClusterSites);
110     Объявляет — float InClusterFraction = GetValue<float>(Context, &ClusterFraction);
111     Объявляет — float InSiteSize = GetValue<float>(Context, &SiteSize);
112     Объявляет — bool InAutoCluster = AutoCluster;
113     Объявляет — bool InEnforceSiteParameters = EnforceSiteParameters;
114     Объявляет — bool InAvoidIsolated = AvoidIsolated;
115     Объявляет — int32 InGridX = GetValue<int32>(Context, &ClusterGridWidth);
116     Объявляет — int32 InGridY = GetValue<int32>(Context, &ClusterGridDepth);
117     Объявляет — int32 InGridZ = GetValue<int32>(Context, &ClusterGridHeight);
118     Объявляет — float InMinimumClusterSize = GetValue<float>(Context, &MinimumSize);
119     Объявляет — int32 InKMeansIterations = ClusterSizeMethod == EClusterSizeMethodEnum::Dataflow_ClusterSizeMethod_ByGrid ? DriftIterations : 500;
120     Объявляет — bool bInPreferConvexity = GetValue(Context, &bPreferConvexity);
121     Объявляет — float InConcavityTolerance = GetValue(Context, &ConcavityTolerance);
124     Если (InTransformSelection.Num() == GeomCollection->NumElements(FTransformCollection::TransformGroup))
126       Объявляет — TArray<int32> SelectedBones;
127       Вызывает InTransformSelection.AsArray(SelectedBones)
130       Вызывает FFractureEngineClustering::AutoCluster(*GeomCollection, SelectedBones, (EFractureEngineClusterSizeMethod)InClusterSizeMethod, InClusterSites, InClusterFraction, InSiteSize, InAutoCluster, InAvoidIsolated, InEnforceSiteParameters, InGridX, InGridY, InGridZ, InMinimumClusterSize, InKMeansIterations, bInPreferConvexity, InConcavityTolerance)
142       Объявляет — FGeometryCollectionProximityUtility ProximityUtility(GeomCollection.Get());
143       Вызывает ProximityUtility.UpdateProximity()
145     Иначе
147       Вызывает UE_LOGF(LogChaos, Warning, "Dataflow: AutoCluster Node input selection size does not match the collection size, skipping clustering")
149     Вызывает SetValue<const FManagedArrayCollection&>(Context, *GeomCollection, &Collection)
```

<a id="sym-247814"></a>

## FClusterFlattenDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionClusteringNodes.cpp, строка 156 · function

```
void FClusterFlattenDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 156–201

```
158 Если (Out->IsA(&Collection))
160   Объявляет — const FManagedArrayCollection& InCollection = GetValue(Context, &Collection);
161   Если (InCollection.NumElements(FTransformCollection::TransformAttribute) > 0)
163     Если (TUniquePtr<FGeometryCollection> GeomCollection = TUniquePtr<FGeometryCollection>(InCollection.NewCopy<FGeometryCollection>()))
165       Объявляет — Chaos::Facades::FCollectionHierarchyFacade HierarchyFacade(*GeomCollection);
166       Вызывает HierarchyFacade.GenerateLevelAttribute()
168       Объявляет — TArray<int32> ToFlatten;
169       Если (IsConnected(&OptionalTransformSelection))
171         Объявляет — const FDataflowTransformSelection& InTransformSelection = GetValue(Context, &OptionalTransformSelection);
172         Записывает в ToFlatten значение InTransformSelection.AsArray()
173         Объявляет — GeometryCollection::Facades::FCollectionTransformSelectionFacade SelectionFacade(*GeomCollection);
174         Вызывает SelectionFacade.Sanitize(ToFlatten)
175         Вызывает SelectionFacade.FilterSelectionBySimulationType(ToFlatten, FGeometryCollection::FST_Clustered)
177       Иначе
179         Объявляет — const int32 RootClusterIndex = HierarchyFacade.GetRootIndex();
180         Вызывает ToFlatten.Add(RootClusterIndex)
183       Перебор — for (int32 ToFlattenIdx : ToFlatten)
185         Объявляет — TArray<int32> LeafBones;
186         Вызывает FGeometryCollectionClusteringUtility::GetLeafBones(GeomCollection.Get(), ToFlattenIdx, true, LeafBones)
187         Вызывает FGeometryCollectionClusteringUtility::ClusterBonesUnderExistingNode(GeomCollection.Get(), ToFlattenIdx, LeafBones)
190       Вызывает FGeometryCollectionClusteringUtility::RemoveDanglingClusters(GeomCollection.Get())
192       Вызывает HierarchyFacade.GenerateLevelAttribute()
193       Вызывает SetValue(Context, (const FManagedArrayCollection&)(*GeomCollection), &Collection)
196   Иначе
198     Вызывает SetValue(Context, InCollection, &Collection)
```

<a id="sym-247815"></a>

## FClusterUnclusterDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionClusteringNodes.cpp, строка 204 · function

```
void FClusterUnclusterDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 204–236

```
206 Если (Out->IsA<FManagedArrayCollection>(&Collection))
208   Объявляет — const FManagedArrayCollection& InCollection = GetValue<FManagedArrayCollection>(Context, &Collection);
209   Если (InCollection.NumElements(FTransformCollection::TransformAttribute) > 0)
211     Объявляет — const FDataflowTransformSelection& InTransformSelection = GetValue<FDataflowTransformSelection>(Context, &TransformSelection);
212     Если (TUniquePtr<FGeometryCollection> GeomCollection = TUniquePtr<FGeometryCollection>(InCollection.NewCopy<FGeometryCollection>()))
214       Объявляет — Chaos::Facades::FCollectionHierarchyFacade HierarchyFacade(*GeomCollection);
215       Вызывает HierarchyFacade.GenerateLevelAttribute()
217       Объявляет — TArray<int32> Selection = InTransformSelection.AsArray();
218       Объявляет — GeometryCollection::Facades::FCollectionTransformSelectionFacade SelectionFacade(*GeomCollection);
219       Вызывает SelectionFacade.ConvertSelectionToClusterNodes(Selection, false)
220       Вызывает SelectionFacade.RemoveRootNodes(Selection)
221       Если (!Selection.IsEmpty())
223         Вызывает FGeometryCollectionClusteringUtility::CollapseHierarchyOneLevel(GeomCollection.Get(), Selection)
224         Вызывает FGeometryCollectionClusteringUtility::RemoveDanglingClusters(GeomCollection.Get())
226         Вызывает HierarchyFacade.GenerateLevelAttribute()
228       Вызывает SetValue<const FManagedArrayCollection&>(Context, *GeomCollection, &Collection)
231   Иначе
233     Вызывает SetValue(Context, InCollection, &Collection)
```

<a id="sym-247816"></a>

## FClusterDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionClusteringNodes.cpp, строка 239 · function

```
void FClusterDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 239–252

```
241 Если (Out->IsA(&Collection))
243   Объявляет — const FManagedArrayCollection& InCollection = GetValue(Context, &Collection);
244   Объявляет — const FDataflowTransformSelection& InTransformSelection = GetValue(Context, &TransformSelection);
245   Если (TUniquePtr<FGeometryCollection> GeomCollection = TUniquePtr<FGeometryCollection>(InCollection.NewCopy<FGeometryCollection>()))
247     Объявляет — TArray<int32> Selection = InTransformSelection.AsArray();
248     Вызывает FFractureEngineClustering::ClusterSelected(*GeomCollection, Selection)
249     Вызывает SetValue(Context, (const FManagedArrayCollection&)(*GeomCollection), &Collection)
```

<a id="sym-247817"></a>

## FClusterMergeToNeighborsDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionClusteringNodes.cpp, строка 254 · function

```
void FClusterMergeToNeighborsDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 254–299

```
256 Если (Out->IsA(&Collection))
258   Объявляет — const FManagedArrayCollection& InCollection = GetValue(Context, &Collection);
259   Объявляет — const FDataflowTransformSelection& InTransformSelection = GetValue(Context, &TransformSelection);
260   Если (InTransformSelection.NumSelected() == 0)
262     Вызывает SetValue(Context, InCollection, &Collection)
263     Завершает вызов без значения
265   Если (TUniquePtr<FGeometryCollection> GeomCollection = TUniquePtr<FGeometryCollection>(InCollection.NewCopy<FGeometryCollection>()))
267     Объявляет — Chaos::Facades::FCollectionHierarchyFacade HierarchyFacade(*GeomCollection);
268     Вызывает HierarchyFacade.GenerateLevelAttribute()
270     Объявляет — double InMinVolumeCubeRoot = (double)GetValue(Context, &MinVolumeCubeRoot);
271     Объявляет — double InMinVolume = InMinVolumeCubeRoot * InMinVolumeCubeRoot * InMinVolumeCubeRoot;
272     Объявляет — bool bInOnlyToConnected = GetValue(Context, &bOnlyToConnected);
273     Объявляет — bool bInOnlySameParent = GetValue(Context, &bOnlySameParent);
274     Объявляет — UE::PlanarCut::ENeighborSelectionMethod InNeighborSelectionMethod = NeighborSelectionMethod == EClusterNeighborSelectionMethodEnum::Dataflow_ClusterNeighborSelectionMethod_LargestNeighbor ? UE::PlanarCut::ENeighborSelectionMethod::LargestNeighbor : UE::PlanarCut::ENeighborSelectionMethod::NearestCenter;
278     Объявляет — TArray<int32> Selection = InTransformSelection.AsArrayValidated(*GeomCollection);
279     Объявляет — TArray<double> Volumes;
280     Вызывает FindBoneVolumes( *GeomCollection, TArrayView<const int32>(), Volumes, 1.0, true)
284     Вызывает MergeClusters( *GeomCollection, Volumes, InMinVolume, Selection, InNeighborSelectionMethod, bInOnlyToConnected, bInOnlySameParent )
293     Вызывает SetValue(Context, (const FManagedArrayCollection&)(*GeomCollection), &Collection)
294     Завершает вызов без значения
297   Вызывает SetValue(Context, InCollection, &Collection)
```

<a id="sym-247818"></a>

## FClusterMergeDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionClusteringNodes.cpp, строка 301 · function

```
void FClusterMergeDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 301–317

```
303 Если (Out->IsA(&Collection))
305   Объявляет — const FManagedArrayCollection& InCollection = GetValue(Context, &Collection);
306   Объявляет — const FDataflowTransformSelection& InTransformSelection = GetValue(Context, &TransformSelection);
307   Если (TUniquePtr<FGeometryCollection> GeomCollection = TUniquePtr<FGeometryCollection>(InCollection.NewCopy<FGeometryCollection>()))
309     Объявляет — Chaos::Facades::FCollectionHierarchyFacade HierarchyFacade(*GeomCollection);
310     Вызывает HierarchyFacade.GenerateLevelAttribute()
312     Объявляет — TArray<int32> Selection = InTransformSelection.AsArrayValidated(*GeomCollection);
313     Вызывает FFractureEngineClustering::MergeSelectedClusters(*GeomCollection, Selection)
314     Вызывает SetValue(Context, (const FManagedArrayCollection&)(*GeomCollection), &Collection)
```

<a id="sym-247819"></a>

## FClusterIsolatedRootsDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionClusteringNodes.cpp, строка 319 · function

```
void FClusterIsolatedRootsDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 319–337

```
321 Если (Out->IsA(&Collection))
323   Объявляет — const FManagedArrayCollection& InCollection = GetValue(Context, &Collection);
324   Объявляет — int32 NumTransforms = InCollection.NumElements(FGeometryCollection::TransformGroup);
326   Если (NumTransforms == 1)
328     Если (TUniquePtr<FGeometryCollection> GeomCollection = TUniquePtr<FGeometryCollection>(InCollection.NewCopy<FGeometryCollection>()))
330       Вызывает FGeometryCollectionClusteringUtility::ClusterAllBonesUnderNewRoot(GeomCollection.Get())
331       Вызывает SetValue(Context, (const FManagedArrayCollection&)(*GeomCollection), &Collection)
332       Завершает вызов без значения
335   Вызывает SetValue(Context, InCollection, &Collection)
```

<a id="sym-247820"></a>

## FClusterMagnetDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionClusteringNodes.cpp, строка 339 · function

```
void FClusterMagnetDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 339–357

```
341 Если (Out->IsA(&Collection))
343   Объявляет — const FManagedArrayCollection& InCollection = GetValue(Context, &Collection);
344   Если (TUniquePtr<FGeometryCollection> GeomCollection = TUniquePtr<FGeometryCollection>(InCollection.NewCopy<FGeometryCollection>()))
346     Объявляет — FDataflowTransformSelection InTransformSelection = GetValue(Context, &TransformSelection);
347     Объявляет — int32 InIterations = FMath::Max(1, GetValue(Context, &Iterations));
348     Объявляет — TArray<int32> InSelection = InTransformSelection.AsArray();
349     Если (FFractureEngineClustering::ClusterMagnet(*GeomCollection, InSelection, InIterations))
351       Вызывает SetValue(Context, (const FManagedArrayCollection&)(*GeomCollection), &Collection)
352       Завершает вызов без значения
355   Вызывает SetValue(Context, InCollection, &Collection)
```

<a id="sym-247821"></a>

## UE::Dataflow::GeometryCollectionConversionNodes

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionConversionNodes.cpp, строка 10 · function

```
void UE::Dataflow::GeometryCollectionConversionNodes()
```

AST с фрагментами · строки 10–22

```
12 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FVectorToStringDataflowNode)
13 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FFloatToStringDataflowNode)
14 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FIntToStringDataflowNode)
15 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FBoolToStringDataflowNode)
16 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FIntToFloatDataflowNode)
17 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FFloatToDoubleDataflowNode)
18 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FIntToDoubleDataflowNode)
19 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FFloatToIntDataflowNode)
20 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FIntToBoolDataflowNode)
21 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FBoolToIntDataflowNode)
```

<a id="sym-247822"></a>

## FVectorToStringDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionConversionNodes.cpp, строка 25 · function

```
void FVectorToStringDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 25–32

```
27 Если (Out->IsA<FString>(&String))
29   Объявляет — FString Value = GetValue<FVector>(Context, &Vector).ToString();
30   Вызывает SetValue(Context, Value, &String)
```

<a id="sym-247823"></a>

## FFloatToStringDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionConversionNodes.cpp, строка 34 · function

```
void FFloatToStringDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 34–41

```
36 Если (Out->IsA<FString>(&String))
38   Объявляет — FString Value = FString::Printf(TEXT("%f"), GetValue<float>(Context, &Float));
39   Вызывает SetValue(Context, Value, &String)
```

<a id="sym-247824"></a>

## FIntToStringDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionConversionNodes.cpp, строка 43 · function

```
void FIntToStringDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 43–50

```
45 Если (Out->IsA<FString>(&String))
47   Объявляет — FString Value = FString::Printf(TEXT("%d"), GetValue<int32>(Context, &Int));
48   Вызывает SetValue(Context, Value, &String)
```

<a id="sym-247825"></a>

## FBoolToStringDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionConversionNodes.cpp, строка 52 · function

```
void FBoolToStringDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 52–59

```
54 Если (Out->IsA<FString>(&String))
56   Объявляет — FString Value = FString::Printf(TEXT("%s"), GetValue<bool>(Context, &Bool) ? TEXT("true") : TEXT("false"));
57   Вызывает SetValue(Context, Value, &String)
```

<a id="sym-247826"></a>

## FIntToFloatDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionConversionNodes.cpp, строка 61 · function

```
void FIntToFloatDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 61–68

```
63 Если (Out->IsA(&Float))
65   Объявляет — float Value = float(GetValue<int32>(Context, &Int));
66   Вызывает SetValue(Context, Value, &Float)
```

<a id="sym-247827"></a>

## FIntToDoubleDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionConversionNodes.cpp, строка 70 · function

```
void FIntToDoubleDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 70–77

```
72 Если (Out->IsA(&Double))
74   Объявляет — double Value = double(GetValue<int32>(Context, &Int));
75   Вызывает SetValue(Context, Value, &Double)
```

<a id="sym-247828"></a>

## FFloatToDoubleDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionConversionNodes.cpp, строка 79 · function

```
void FFloatToDoubleDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 79–86

```
81 Если (Out->IsA(&Double))
83   Объявляет — double Value = double(GetValue<float>(Context, &Float));
84   Вызывает SetValue(Context, Value, &Double)
```

<a id="sym-247829"></a>

## FFloatToIntDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionConversionNodes.cpp, строка 88 · function

```
void FFloatToIntDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 88–110

```
90 Если (Out->IsA<int32>(&Int))
92   Объявляет — float FloatVal = GetValue<float>(Context, &Float);
93   Если (Function == EFloatToIntFunctionEnum::Dataflow_FloatToInt_Function_Floor)
95     Вызывает SetValue<int32>(Context, FMath::FloorToInt32(FloatVal), &Int)
97   Иначе
97     Если (Function == EFloatToIntFunctionEnum::Dataflow_FloatToInt_Function_Ceil)
99       Вызывает SetValue<int32>(Context, FMath::CeilToInt32(FloatVal), &Int)
101     Иначе
101       Если (Function == EFloatToIntFunctionEnum::Dataflow_FloatToInt_Function_Round)
103         Вызывает SetValue<int32>(Context, FMath::RoundToInt32(FloatVal), &Int)
105       Иначе
105         Если (Function == EFloatToIntFunctionEnum::Dataflow_FloatToInt_Function_Truncate)
107           Вызывает SetValue<int32>(Context, int32(FMath::TruncToFloat(FloatVal)), &Int)
```

<a id="sym-247830"></a>

## FIntToBoolDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionConversionNodes.cpp, строка 112 · function

```
void FIntToBoolDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 112–119

```
114 Если (Out->IsA<bool>(&Bool))
116   Объявляет — bool Value = GetValue<int32>(Context, &Int, Int) == 0 ? false : true;
117   Вызывает SetValue(Context, Value, &Bool)
```

<a id="sym-247831"></a>

## FBoolToIntDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionConversionNodes.cpp, строка 121 · function

```
void FBoolToIntDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 121–128

```
123 Если (Out->IsA<int32>(&Int))
125   Объявляет — int32 Value = (int32)GetValue<bool>(Context, &Bool, Bool);
126   Вызывает SetValue(Context, Value, &Int)
```

<a id="sym-247832"></a>

## UE::Dataflow::GeometryCollectionDebugNodes

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionDebugNodes.cpp, строка 19 · function

```
void UE::Dataflow::GeometryCollectionDebugNodes()
```

AST · строки 19–27

```
21 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FConvexHullToMeshDataflowNode)
22 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FSphereCoveringToMeshDataflowNode)
23 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FMeshToOBJStringDebugDataflowNode)
24 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FSphereCoveringCountSpheresNode)
25 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FWriteStringToFile)
26 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FSpheresToMeshDataflowNode)
```

<a id="sym-247833"></a>

## FConvexHullToMeshDataflowNode::FConvexHullToMeshDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionDebugNodes.cpp, строка 30 · function

```
FConvexHullToMeshDataflowNode::FConvexHullToMeshDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 30–37

```
31 Инициализирует — : FDataflowNode(InParam, InGuid)
33 Вызывает RegisterInputConnection(&Collection)
34 Вызывает RegisterInputConnection(&OptionalSelectionFilter)
35 Вызывает RegisterOutputConnection(&Mesh)
36 Вызывает RegisterOutputConnection(&Meshes)
```

<a id="sym-247834"></a>

## FConvexHullToMeshDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionDebugNodes.cpp, строка 39 · function

```
void FConvexHullToMeshDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 39–89

```
41 Объявляет — using namespace UE::Geometry;
43 Если (Out->IsA(&Mesh))
45   Объявляет — const FManagedArrayCollection& InCollection = GetValue<FManagedArrayCollection>(Context, &Collection);
47   Объявляет — TArray<int32> TransformSelection;
48   Объявляет — bool bHasSelection = IsConnected(&OptionalSelectionFilter);
49   Если (bHasSelection)
51     Объявляет — const FDataflowTransformSelection& InOptionalSelectionFilter = GetValue(Context, &OptionalSelectionFilter);
52     Записывает в TransformSelection значение InOptionalSelectionFilter.AsArray()
55   Объявляет — FDynamicMesh3 HullsMesh;
56   Вызывает UE::FractureEngine::Convex::GetConvexHullsAsDynamicMesh(InCollection, HullsMesh, bHasSelection, TransformSelection, bUseRobustHulls)
58   Объявляет — TObjectPtr<UDynamicMesh> NewMesh = NewObject<UDynamicMesh>();
59   Вызывает NewMesh->SetMesh(MoveTemp(HullsMesh))
60   Вызывает SetValue(Context, NewMesh, &Mesh)
62 Иначе
62   Если (Out->IsA(&Meshes))
64     Объявляет — const FManagedArrayCollection& InCollection = GetValue<FManagedArrayCollection>(Context, &Collection);
66     Объявляет — TArray<int32> TransformSelection;
67     Объявляет — bool bHasSelection = IsConnected(&OptionalSelectionFilter);
68     Если (bHasSelection)
70       Объявляет — const FDataflowTransformSelection& InOptionalSelectionFilter = GetValue(Context, &OptionalSelectionFilter);
71       Записывает в TransformSelection значение InOptionalSelectionFilter.AsArray()
74     Объявляет — TArray<FDynamicMesh3> HullsMeshes;
75     Вызывает UE::FractureEngine::Convex::GetConvexHullsAsDynamicMeshes(InCollection, HullsMeshes, bHasSelection, TransformSelection, bUseRobustHulls)
77     Объявляет — TArray<TObjectPtr<UDynamicMesh>> NewMeshes;
78     Вызывает NewMeshes.SetNum(HullsMeshes.Num())
80     Перебор — for (FDynamicMesh3& HullMesh : HullsMeshes)
82       Объявляет — TObjectPtr<UDynamicMesh> NewMesh = NewObject<UDynamicMesh>();
83       Вызывает NewMesh->SetMesh(MoveTemp(HullMesh))
84       Вызывает NewMeshes.Add(NewMesh)
86     Вызывает SetValue(Context, MoveTemp(NewMeshes), &Meshes)
```

<a id="sym-247835"></a>

## FSphereCoveringToMeshDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionDebugNodes.cpp, строка 91 · function

```
void FSphereCoveringToMeshDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 91–120

```
93 Объявляет — using namespace UE::Geometry;
95 Если (Out->IsA(&Mesh))
97   Объявляет — TObjectPtr<UDynamicMesh> NewMesh = NewObject<UDynamicMesh>();
98   Вызывает NewMesh->Reset()
100   Объявляет — FDynamicMesh3 Accum;
101   Объявляет — FDynamicMeshEditor Editor(&Accum);
102   Объявляет — FMeshIndexMappings IndexMaps_Unused;
103   Объявляет — FDataflowSphereCovering InSphereCovering = GetValue(Context, &SphereCovering);
104   Цикл — for (int32 SphereIdx = 0; SphereIdx < InSphereCovering.Spheres.Num(); ++SphereIdx)
106     Объявляет — FBoxSphereGenerator SphereGen;
107     Записывает в SphereGen.EdgeVertices.A значение SphereGen.EdgeVertices.B = SphereGen.EdgeVertices.C = FMath::Max(2, VerticesAlongEachSide)
108     Записывает в SphereGen.Radius значение InSphereCovering.Spheres.GetRadius(SphereIdx)
109     Объявляет — FVector Center = InSphereCovering.Spheres.GetCenter(SphereIdx);
110     Объявляет — FDynamicMesh3 Sphere(&SphereGen.Generate());
111     Вызывает Editor.AppendMesh(&Sphere, IndexMaps_Unused, [Center](int VID, const FVector3d& Pos) { return Pos + Center; })
113     Вызывает IndexMaps_Unused.Reset()
115   Вызывает NewMesh->SetMesh(MoveTemp(Accum))
117   Вызывает SetValue(Context, NewMesh, &Mesh)
```

<a id="sym-247836"></a>

## FSphereCoveringToMeshDataflowNode::Evaluate::__anonf30de15d0102

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionDebugNodes.cpp, строка 112 · function

```
FSphereCoveringToMeshDataflowNode::Evaluate::__anonf30de15d0102(int VID, const FVector3d& Pos)
```

Лямбда AST · строки 112–112

```
112 Захват лямбды — [Center]
112 Возвращает Pos + Center
```

<a id="sym-247837"></a>

## FMeshToOBJStringDebugDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionDebugNodes.cpp, строка 122 · function

```
void FMeshToOBJStringDebugDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 122–193

```
124 Если (Out->IsA(&StringOBJ))
126   Объявляет — const UDynamicMesh* InMesh = GetValue(Context, &Mesh);
127   Объявляет — const UE::Geometry::FDynamicMesh3& MeshRef = InMesh->GetMeshRef();
128   Объявляет — FString Build;
129   Вызывает Build.Reset(MeshRef.MaxVertexID() * 40 + MeshRef.TriangleCount() * 24)
130   Цикл — for (int32 VID = 0; VID < MeshRef.MaxVertexID(); ++VID)
132     Объявляет — FVector V = FVector::ZeroVector;
133     Если (MeshRef.IsVertex(VID))
135       Записывает в V значение MeshRef.GetVertex(VID)
137     Обновляет Build операцией += с FString::Printf(TEXT("v %f %f %f\n"), V.X, V.Y, V.Z)
141   Объявляет — const UE::Geometry::FDynamicMeshUVOverlay* UvOverlay = nullptr;
143   Если (MeshRef.HasVertexUVs())
145     Цикл — for (int32 VID = 0; VID < MeshRef.MaxVertexID(); ++VID)
147       Объявляет — const FVector2f Uv = MeshRef.GetVertexUV(VID);
148       Обновляет Build операцией += с FString::Printf(TEXT("vt %f %f\n"), Uv.X, Uv.Y)
151   Иначе
151     Если (MeshRef.Attributes()->NumUVLayers() > 0)
153       Записывает в UvOverlay значение MeshRef.Attributes()->GetUVLayer(0)
154       Если (UvOverlay)
156         Цикл — for (int32 UvIndex = 0; UvIndex < UvOverlay->ElementCount(); ++UvIndex)
158           Объявляет — const FVector2f Uv = UvOverlay->GetElement(UvIndex);
159           Обновляет Build операцией += с FString::Printf(TEXT("vt %f %f\n"), Uv.X, Uv.Y)
165   Объявляет — bool bInInvertFaces = GetValue(Context, &bInvertFaces);
166   Цикл — for (int32 TID = 0; TID < MeshRef.MaxTriangleID(); ++TID)
168     Если (MeshRef.IsTriangle(TID))
170       Объявляет — UE::Geometry::FIndex3i T = MeshRef.GetTriangle(TID);
172       Если (!bInInvertFaces)
174         Вызывает Swap(T.B, T.C)
176       Если (UvOverlay)
178         Объявляет — UE::Geometry::FIndex3i UvIndices = UvOverlay->GetTriangle(TID);
179         Если (!bInInvertFaces)
181           Вызывает Swap(UvIndices.B, UvIndices.C)
183         Обновляет Build операцией += с FString::Printf(TEXT("f %d/%d %d/%d %d/%d\n"), T.A + 1, UvIndices.A + 1, T.B + 1, UvIndices.B + 1, T.C + 1, UvIndices.C + 1)
185       Иначе
187         Обновляет Build операцией += с FString::Printf(TEXT("f %d %d %d\n"), T.A + 1, T.B + 1, T.C + 1)
191   Вызывает SetValue(Context, MoveTemp(Build), &StringOBJ)
```

<a id="sym-247838"></a>

## FWriteStringToFile::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionDebugNodes.cpp, строка 195 · function

```
void FWriteStringToFile::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 195–205

```
197 Объявляет — FString InContents = GetValue(Context, &FileContents);
198 Объявляет — FString InPath = GetValue(Context, &FilePath);
200 Объявляет — bool bSuccess = FFileHelper::SaveStringToFile(InContents, *InPath);
201 Если (!bSuccess)
203   Вызывает UE_LOGF(LogChaos, Warning, "Failed to write to file %ls:\n\n%ls", *InPath, *InContents)
```

<a id="sym-247839"></a>

## FSpheresToMeshDataflowNode::FSpheresToMeshDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionDebugNodes.cpp, строка 209 · function

```
FSpheresToMeshDataflowNode::FSpheresToMeshDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 209–215

```
210 Инициализирует — : FDataflowNode(InParam, InGuid)
212 Вызывает RegisterInputConnection(&Spheres)
213 Вызывает RegisterOutputConnection(&Mesh)
214 Вызывает RegisterOutputConnection(&Meshes)
```

<a id="sym-247840"></a>

## FSpheresToMeshDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionDebugNodes.cpp, строка 217 · function

```
void FSpheresToMeshDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 217–270

```
219 Объявляет — using namespace UE::Geometry;
221 Если (Out->IsA(&Mesh))
223   Объявляет — TArray<FSphere> InSphereArr = GetValue(Context, &Spheres);
225   Объявляет — TObjectPtr<UDynamicMesh> NewMesh = NewObject<UDynamicMesh>();
226   Вызывает NewMesh->Reset()
228   Объявляет — FDynamicMesh3 Accum;
229   Объявляет — FDynamicMeshEditor Editor(&Accum);
230   Объявляет — FMeshIndexMappings IndexMaps_Unused;
231   Цикл — for (int32 SphereIdx = 0; SphereIdx < InSphereArr.Num(); ++SphereIdx)
233     Объявляет — FBoxSphereGenerator SphereGen;
234     Записывает в SphereGen.EdgeVertices.A значение SphereGen.EdgeVertices.B = SphereGen.EdgeVertices.C = FMath::Max(2, VerticesAlongEachSide)
235     Записывает в SphereGen.Radius значение InSphereArr[SphereIdx].W
236     Объявляет — FVector Center = InSphereArr[SphereIdx].Center;
238     Объявляет — FDynamicMesh3 Sphere(&SphereGen.Generate());
239     Вызывает Editor.AppendMesh(&Sphere, IndexMaps_Unused, [Center](int VID, const FVector3d& Pos) { return Pos + Center; })
241     Вызывает IndexMaps_Unused.Reset()
243   Вызывает NewMesh->SetMesh(MoveTemp(Accum))
245   Вызывает SetValue(Context, NewMesh, &Mesh)
247 Иначе
247   Если (Out->IsA(&Meshes))
249     Объявляет — TArray<FSphere> InSphereArr = GetValue(Context, &Spheres);
251     Объявляет — TArray<TObjectPtr<UDynamicMesh>> NewMeshes;
252     Вызывает NewMeshes.SetNum(Spheres.Num())
254     Перебор — for (FSphere& Sphere : InSphereArr)
256       Объявляет — FBoxSphereGenerator SphereGen;
257       Записывает в SphereGen.EdgeVertices.A значение SphereGen.EdgeVertices.B = SphereGen.EdgeVertices.C = FMath::Max(2, VerticesAlongEachSide)
258       Записывает в SphereGen.Radius значение Sphere.W
259       Записывает в SphereGen.Box.Frame.Origin значение Sphere.Center
261       Объявляет — FDynamicMesh3 SphereMesh(&SphereGen.Generate());
263       Объявляет — TObjectPtr<UDynamicMesh> NewMesh = NewObject<UDynamicMesh>();
264       Вызывает NewMesh->SetMesh(MoveTemp(SphereMesh))
265       Вызывает NewMeshes.Add(NewMesh)
268     Вызывает SetValue(Context, MoveTemp(NewMeshes), &Meshes)
```

<a id="sym-247841"></a>

## FSpheresToMeshDataflowNode::Evaluate::__anonf30de15d0202

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionDebugNodes.cpp, строка 240 · function

```
FSpheresToMeshDataflowNode::Evaluate::__anonf30de15d0202(int VID, const FVector3d& Pos)
```

Лямбда AST · строки 240–240

```
240 Захват лямбды — [Center]
240 Возвращает Pos + Center
```

<a id="sym-247842"></a>

## UE::Dataflow::GeometryCollectionEditNodes

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionEditNodes.cpp, строка 36 · function

```
void UE::Dataflow::GeometryCollectionEditNodes()
```

AST · строки 36–41

```
38 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FPruneInCollectionDataflowNode)
39 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FSetVisibilityInCollectionDataflowNode)
40 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FMergeInCollectionDataflowNode)
```

<a id="sym-247843"></a>

## FPruneInCollectionDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionEditNodes.cpp, строка 45 · function

```
void FPruneInCollectionDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 45–78

```
47 Если (Out->IsA<FManagedArrayCollection>(&Collection))
49   Объявляет — const FManagedArrayCollection& InCollection = GetValue<FManagedArrayCollection>(Context, &Collection);
50   Объявляет — const FDataflowTransformSelection& InTransformSelection = GetValue<FDataflowTransformSelection>(Context, &TransformSelection);
52   Объявляет — const int32 NumTransforms = InCollection.NumElements(FGeometryCollection::TransformGroup);
53   Если (InTransformSelection.Num() == NumTransforms)
55     Если (InTransformSelection.AnySelected())
57       Если (TUniquePtr<FGeometryCollection> GeomCollection = TUniquePtr<FGeometryCollection>(InCollection.NewCopy<FGeometryCollection>()))
59         Объявляет — TArray<int32> BoneIndices;
60         Вызывает InTransformSelection.AsArray(BoneIndices)
62         Вызывает FFractureEngineEdit::DeleteBranch(*GeomCollection, BoneIndices)
64         Вызывает SetValue<const FManagedArrayCollection&>(Context, *GeomCollection, &Collection)
65         Завершает вызов без значения
69   Иначе
72     Объявляет — FString ErrorStr = "TransformSelection's number of elements doesn't match number of transforms in Collection.";
73     Вызывает UE_LOGF(LogTemp, Error, "[Dataflow ERROR] %ls", *ErrorStr)
76   Вызывает SetValue(Context, InCollection, &Collection)
```

<a id="sym-247844"></a>

## FSetVisibilityInCollectionDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionEditNodes.cpp, строка 81 · function

```
void FSetVisibilityInCollectionDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 81–148

```
83 Если (Out->IsA<FManagedArrayCollection>(&Collection))
85   Объявляет — const FDataflowTransformSelection& InTransformSelection = GetValue<FDataflowTransformSelection>(Context, &TransformSelection);
86   Объявляет — const FDataflowFaceSelection& InFaceSelection = GetValue<FDataflowFaceSelection>(Context, &FaceSelection);
88   Если (IsConnected<FDataflowTransformSelection>(&TransformSelection))
90     Объявляет — FManagedArrayCollection InCollection = GetValue<FManagedArrayCollection>(Context, &Collection);
91     Объявляет — const int32 NumTransforms = InCollection.NumElements(FGeometryCollection::TransformGroup);
93     Если (InTransformSelection.Num() == NumTransforms)
95       Если (InTransformSelection.AnySelected())
97         Объявляет — TArray<int32> BoneIndices;
98         Вызывает InTransformSelection.AsArray(BoneIndices)
100         Вызывает FFractureEngineEdit::SetVisibilityInCollectionFromTransformSelection(InCollection, BoneIndices, Visibility == EVisibiltyOptionsEnum::Dataflow_VisibilityOptions_Visible)
102         Вызывает SetValue(Context, MoveTemp(InCollection), &Collection)
103         Завершает вызов без значения
106     Иначе
109       Объявляет — FString ErrorStr = "TransformSelection's number of elements doesn't match number of transforms in Collection.";
110       Вызывает UE_LOGF(LogTemp, Error, "[Dataflow ERROR] %ls", *ErrorStr)
113   Иначе
113     Если (IsConnected<FDataflowFaceSelection>(&FaceSelection))
115       Объявляет — FManagedArrayCollection InCollection = GetValue<FManagedArrayCollection>(Context, &Collection);
116       Объявляет — const int32 NumFaces = InCollection.NumElements(FGeometryCollection::FacesGroup);
118       Если (InFaceSelection.Num() == NumFaces)
120         Если (InFaceSelection.AnySelected())
122           Объявляет — TArray<int32> FaceIndexArr;
123           Вызывает InFaceSelection.AsArray(FaceIndexArr)
125           Вызывает FFractureEngineEdit::SetVisibilityInCollectionFromFaceSelection(InCollection, FaceIndexArr, Visibility == EVisibiltyOptionsEnum::Dataflow_VisibilityOptions_Visible)
127           Вызывает SetValue(Context, MoveTemp(InCollection), &Collection)
128           Завершает вызов без значения
131       Иначе
134         Объявляет — FString ErrorStr = "TransformSelection's number of elements doesn't match number of transforms in Collection.";
135         Вызывает UE_LOGF(LogTemp, Error, "[Dataflow ERROR] %ls", *ErrorStr)
138     Иначе
141       Объявляет — FString ErrorStr = "A TransformSelection or a FaceSelection must be connected as input.";
142       Вызывает UE_LOGF(LogTemp, Error, "[Dataflow ERROR] %ls", *ErrorStr)
145   Объявляет — const FManagedArrayCollection& InCollection = GetValue<FManagedArrayCollection>(Context, &Collection);
146   Вызывает SetValue(Context, InCollection, &Collection)
```

<a id="sym-247845"></a>

## FMergeInCollectionDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionEditNodes.cpp, строка 151 · function

```
void FMergeInCollectionDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 151–184

```
153 Если (Out->IsA<FManagedArrayCollection>(&Collection))
155   Объявляет — const FManagedArrayCollection& InCollection = GetValue<FManagedArrayCollection>(Context, &Collection);
156   Объявляет — const FDataflowTransformSelection& InTransformSelection = GetValue<FDataflowTransformSelection>(Context, &TransformSelection);
158   Объявляет — const int32 NumTransforms = InCollection.NumElements(FGeometryCollection::TransformGroup);
159   Если (InTransformSelection.Num() == NumTransforms)
161     Если (InTransformSelection.AnySelected())
163       Если (TUniquePtr<FGeometryCollection> GeomCollection = TUniquePtr<FGeometryCollection>(InCollection.NewCopy<FGeometryCollection>()))
165         Объявляет — TArray<int32> BoneIndices;
166         Вызывает InTransformSelection.AsArray(BoneIndices)
168         Вызывает FFractureEngineEdit::Merge(*GeomCollection, BoneIndices)
170         Вызывает SetValue<const FManagedArrayCollection&>(Context, *GeomCollection, &Collection)
171         Завершает вызов без значения
175   Иначе
178     Объявляет — FString ErrorStr = "TransformSelection's number of elements doesn't match number of transforms in Collection.";
179     Вызывает UE_LOGF(LogTemp, Error, "[Dataflow ERROR] %ls", *ErrorStr)
182   Вызывает SetValue(Context, InCollection, &Collection)
```

<a id="sym-247846"></a>

## UE::Dataflow::GeometryCollectionEmbedNodes

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionEmbedNodes.cpp, строка 12 · function

```
void UE::Dataflow::GeometryCollectionEmbedNodes()
```

AST · строки 12–14

```
13 Пустое тело функции.
```

<a id="sym-247847"></a>

## UE::Dataflow::GeometryCollectionFieldNodes

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionFieldNodes.cpp, строка 54 · function

```
void UE::Dataflow::GeometryCollectionFieldNodes()
```

AST · строки 54–70

```
56 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FRadialFalloffFieldDataflowNode)
57 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FBoxFalloffFieldDataflowNode)
58 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FPlaneFalloffFieldDataflowNode)
59 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FRadialIntMaskFieldDataflowNode)
60 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FUniformScalarFieldDataflowNode)
61 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FUniformVectorFieldDataflowNode)
62 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FRadialVectorFieldDataflowNode)
63 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FRandomVectorFieldDataflowNode)
64 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FNoiseFieldDataflowNode)
65 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FUniformIntegerFieldDataflowNode)
66 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FWaveScalarFieldDataflowNode)
67 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FSumScalarFieldDataflowNode)
68 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FSumVectorFieldDataflowNode)
69 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FFieldMakeDenseFloatArrayDataflowNode)
```

<a id="sym-247848"></a>

## FieldComputeRemap

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionFieldNodes.cpp, строка 75 · function

```
void FieldComputeRemap(const TArray<FVector3f> & InSamplePositions,const FDataflowVertexSelection & InSampleIndices,TArray<FVector3f> & OutNewSamplePositions,TArray<int32> & OutRemapArray)
```

AST · строки 75–103

```
80 Объявляет — const int32 NumInSamplePositions = InSamplePositions.Num();
86 Вызывает OutNewSamplePositions.Init(FVector3f(0.f), NumInSamplePositions)
87 Вызывает OutRemapArray.Init(0, NumInSamplePositions)
89 Объявляет — int32 NewIdx = 0;
90 Цикл — for (int32 Idx = 0; Idx < NumInSamplePositions; ++Idx)
92   Если (InSampleIndices.IsSelected(Idx))
94     Записывает в OutNewSamplePositions[NewIdx] значение InSamplePositions[Idx]
95     Записывает в OutRemapArray[NewIdx] значение Idx
97     Операция — NewIdx++
101 Вызывает OutNewSamplePositions.SetNum(NewIdx, EAllowShrinking::Yes)
102 Вызывает OutRemapArray.SetNum(NewIdx, EAllowShrinking::Yes)
```

<a id="sym-247849"></a>

## RadialFalloffFieldEvaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionFieldNodes.cpp, строка 107 · function

```
void RadialFalloffFieldEvaluate(const TArray<FVector3f> & InSamplePositions,const FSphere & InSphere,const FVector & InTranslation,const float InMagnitude,const float InMinRange,const float InMaxRange,const float InDefault,const EDataflowFieldFalloffType InFalloffType,TFieldArrayView<float> & OutResultsView)
```

AST · строки 107–146

```
117 Объявляет — const int32 NumInSamplePositions = InSamplePositions.Num();
120 Объявляет — FFieldExecutionDatas ExecutionDatas;
122 Вызывает FFieldContextIndex::ContiguousIndices(ExecutionDatas.SampleIndices, NumInSamplePositions)
123 Вызывает ExecutionDatas.SamplePositions.Init(FVector(0.f), NumInSamplePositions)
125 Цикл — for (int32 Idx = 0; Idx < NumInSamplePositions; Idx++)
127   Записывает в ExecutionDatas.SamplePositions[Idx] значение (FVector)InSamplePositions[Idx]
130 Объявляет — FRadialFalloff RadialFalloffField(InMagnitude, InMinRange, InMaxRange, InDefault, InSphere.W, InSphere.Center + InTranslation, (EFieldFalloffType)InFalloffType);
138 Объявляет — FFieldContext FieldContext{ ExecutionDatas, FFieldContext::UniquePointerMap(), 0.0 };
145 Вызывает RadialFalloffField.Evaluate(FieldContext, OutResultsView)
```

<a id="sym-247850"></a>

## RadialFalloffFieldProcess

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionFieldNodes.cpp, строка 148 · function

```
void RadialFalloffFieldProcess(const TArray<FVector3f> & InSamplePositions,const FSphere & InSphere,const FVector & InTranslation,const float InMagnitude,const float InMinRange,const float InMaxRange,const float InDefault,const EDataflowFieldFalloffType InFalloffType,FDataflowVertexSelection & OutFieldSelectionMask,TArray<float> & OutFieldFloatOutput)
```

AST · строки 148–207

```
159 Объявляет — const int32 NumInSamplePositions = InSamplePositions.Num();
161 Объявляет — TArray<float> ResultsArray;
162 Вызывает ResultsArray.Init(false, NumInSamplePositions)
163 Объявляет — TFieldArrayView<float> ResultsViewTest(ResultsArray, 0, ResultsArray.Num());
169 Объявляет — const float NewDefault = InMinRange - 1000.f;
171 Вызывает RadialFalloffFieldEvaluate(InSamplePositions, InSphere, InTranslation, InMagnitude, InMinRange, InMaxRange, NewDefault, InFalloffType, ResultsViewTest)
181 Цикл — for (int32 Idx = 0; Idx < NumInSamplePositions; ++Idx)
183   Если (ResultsViewTest[Idx] != NewDefault)
185     Вызывает OutFieldSelectionMask.SetSelected(Idx)
190 Вызывает ResultsArray.Init(false, NumInSamplePositions)
191 Объявляет — TFieldArrayView<float> ResultsView(ResultsArray, 0, ResultsArray.Num());
193 Вызывает RadialFalloffFieldEvaluate(InSamplePositions, InSphere, InTranslation, InMagnitude, InMinRange, InMaxRange, InDefault, InFalloffType, ResultsView)
203 Цикл — for (int32 Idx = 0; Idx < NumInSamplePositions; ++Idx)
205   Записывает в OutFieldFloatOutput[Idx] значение ResultsView[Idx]
```

<a id="sym-247851"></a>

## FRadialFalloffFieldDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionFieldNodes.cpp, строка 209 · function

```
void FRadialFalloffFieldDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 209–313

```
211 Если (Out->IsA<TArray<float>>(&FieldFloatResult) || Out->IsA<TArray<int32>>(&FieldRemap) || Out->IsA<FDataflowVertexSelection>(&FieldSelectionMask) || Out->IsA<int32>(&NumSamplePositions))
216   Объявляет — const TArray<FVector3f>& InSamplePositions = GetValue<TArray<FVector3f>>(Context, &SamplePositions);
217   Объявляет — const FDataflowVertexSelection& InSampleIndices = GetValue<FDataflowVertexSelection>(Context, &SampleIndices);
218   Объявляет — const FSphere& InSphere = GetValue<FSphere>(Context, &Sphere);
219   Объявляет — const FVector& InTranslation = GetValue<FVector>(Context, &Translation);
220   Объявляет — const float InMagnitude = GetValue<float>(Context, &Magnitude);
221   Объявляет — const float InMinRange = GetValue<float>(Context, &MinRange);
222   Объявляет — const float InMaxRange = GetValue<float>(Context, &MaxRange);
223   Объявляет — const float InDefault = GetValue<float>(Context, &Default);
229   Если (!IsConnected<FDataflowVertexSelection>(&SampleIndices))
231     Объявляет — const int32 NumInSamplePositions = InSamplePositions.Num();
236     Объявляет — FDataflowVertexSelection NewFieldSelectionMask;
237     Вызывает NewFieldSelectionMask.Initialize(NumInSamplePositions, false)
239     Объявляет — TArray<float> NewFieldFloatResult;
240     Вызывает NewFieldFloatResult.Init(false, NumInSamplePositions)
242     Вызывает RadialFalloffFieldProcess(InSamplePositions, InSphere, InTranslation, InMagnitude, InMinRange, InMaxRange, InDefault, FalloffType, NewFieldSelectionMask, NewFieldFloatResult)
254     Вызывает SetValue<TArray<float>>(Context, MoveTemp(NewFieldFloatResult), &FieldFloatResult)
255     Вызывает SetValue<TArray<int32>>(Context, TArray<int32>(), &FieldRemap)
256     Вызывает SetValue<FDataflowVertexSelection>(Context, MoveTemp(NewFieldSelectionMask), &FieldSelectionMask)
257     Вызывает SetValue<int32>(Context, InSamplePositions.Num(), &NumSamplePositions)
259     Завершает вызов без значения
266   Иначе
268     Если (InSamplePositions.Num() == InSampleIndices.Num())
270       Объявляет — TArray<FVector3f> NewSamplePositions;
271       Объявляет — TArray<int32> NewRemapArray;
273       Вызывает FieldComputeRemap(InSamplePositions, InSampleIndices, NewSamplePositions, NewRemapArray)
275       Объявляет — const int32 NumNewSamplePositions = NewSamplePositions.Num();
280       Объявляет — FDataflowVertexSelection NewFieldSelectionMask;
281       Вызывает NewFieldSelectionMask.Initialize(NumNewSamplePositions, false)
283       Объявляет — TArray<float> NewFieldFloatResult;
284       Вызывает NewFieldFloatResult.Init(false, NumNewSamplePositions)
286       Вызывает RadialFalloffFieldProcess(NewSamplePositions, InSphere, InTranslation, InMagnitude, InMinRange, InMaxRange, InDefault, FalloffType, NewFieldSelectionMask, NewFieldFloatResult)
298       Вызывает SetValue<TArray<float>>(Context, MoveTemp(NewFieldFloatResult), &FieldFloatResult)
299       Вызывает SetValue<TArray<int32>>(Context, MoveTemp(NewRemapArray), &FieldRemap)
300       Вызывает SetValue<FDataflowVertexSelection>(Context, MoveTemp(NewFieldSelectionMask), &FieldSelectionMask)
301       Вызывает SetValue<int32>(Context, InSamplePositions.Num(), &NumSamplePositions)
303       Завершает вызов без значения
308   Вызывает SetValue<TArray<float>>(Context, TArray<float>(), &FieldFloatResult)
309   Вызывает SetValue<TArray<int32>>(Context, TArray<int32>(), &FieldRemap)
310   Вызывает SetValue<FDataflowVertexSelection>(Context, FDataflowVertexSelection(), &FieldSelectionMask)
311   Вызывает SetValue<int32>(Context, 0, &NumSamplePositions)
```

<a id="sym-247852"></a>

## BoxFalloffFieldEvaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionFieldNodes.cpp, строка 318 · function

```
void BoxFalloffFieldEvaluate(const TArray<FVector3f> & InSamplePositions,const FBox & InBox,FTransform InTransform,const float InMagnitude,const float InMinRange,const float InMaxRange,const float InDefault,const EDataflowFieldFalloffType InFalloffType,TFieldArrayView<float> & OutResultsView)
```

AST · строки 318–374

```
328 Объявляет — const int32 NumInSamplePositions = InSamplePositions.Num();
331 Объявляет — FFieldExecutionDatas ExecutionDatas;
333 Вызывает FFieldContextIndex::ContiguousIndices(ExecutionDatas.SampleIndices, NumInSamplePositions)
334 Вызывает ExecutionDatas.SamplePositions.Init(FVector(0.f), NumInSamplePositions)
336 Цикл — for (int32 Idx = 0; Idx < NumInSamplePositions; Idx++)
338   Записывает в ExecutionDatas.SamplePositions[Idx] значение (FVector)InSamplePositions[Idx]
344 Объявляет — FVector Center = InBox.GetCenter();
345 Объявляет — FVector Translation = InTransform.GetTranslation();
346 Обновляет Translation операцией -= с Center
348 Вызывает InTransform.SetTranslation(Translation)
350 Объявляет — FVector Extent(InBox.Max - InBox.Min);
351 Объявляет — FVector Scale = InTransform.GetScale3D();
353 Обновляет Scale.X операцией *= с 100.f / Extent.X
354 Обновляет Scale.Y операцией *= с 100.f / Extent.Y
355 Обновляет Scale.Z операцией *= с 100.f / Extent.Z
357 Вызывает InTransform.SetScale3D(Scale)
359 Объявляет — FBoxFalloff BoxFalloffField(InMagnitude, InMinRange, InMaxRange, InDefault, InTransform, (EFieldFalloffType)InFalloffType);
366 Объявляет — FFieldContext FieldContext{ ExecutionDatas, FFieldContext::UniquePointerMap(), 0.0 };
373 Вызывает BoxFalloffField.Evaluate(FieldContext, OutResultsView)
```

<a id="sym-247853"></a>

## BoxFalloffFieldProcess

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionFieldNodes.cpp, строка 376 · function

```
void BoxFalloffFieldProcess(const TArray<FVector3f> & InSamplePositions,const FBox & InBox,const FTransform & InTransform,const float InMagnitude,const float InMinRange,const float InMaxRange,const float InDefault,const EDataflowFieldFalloffType InFalloffType,FDataflowVertexSelection & OutFieldSelectionMask,TArray<float> & OutFieldFloatOutput)
```

AST · строки 376–435

```
387 Объявляет — const int32 NumInSamplePositions = InSamplePositions.Num();
389 Объявляет — TArray<float> ResultsArray;
390 Вызывает ResultsArray.Init(false, NumInSamplePositions)
391 Объявляет — TFieldArrayView<float> ResultsViewTest(ResultsArray, 0, ResultsArray.Num());
397 Объявляет — const float NewDefault = InMinRange - 1000.f;
399 Вызывает BoxFalloffFieldEvaluate(InSamplePositions, InBox, InTransform, InMagnitude, InMinRange, InMaxRange, NewDefault, InFalloffType, ResultsViewTest)
409 Цикл — for (int32 Idx = 0; Idx < NumInSamplePositions; ++Idx)
411   Если (ResultsViewTest[Idx] != NewDefault)
413     Вызывает OutFieldSelectionMask.SetSelected(Idx)
418 Вызывает ResultsArray.Init(false, NumInSamplePositions)
419 Объявляет — TFieldArrayView<float> ResultsView(ResultsArray, 0, ResultsArray.Num());
421 Вызывает BoxFalloffFieldEvaluate(InSamplePositions, InBox, InTransform, InMagnitude, InMinRange, InMaxRange, InDefault, InFalloffType, ResultsView)
431 Цикл — for (int32 Idx = 0; Idx < NumInSamplePositions; ++Idx)
433   Записывает в OutFieldFloatOutput[Idx] значение ResultsView[Idx]
```

<a id="sym-247854"></a>

## FBoxFalloffFieldDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionFieldNodes.cpp, строка 437 · function

```
void FBoxFalloffFieldDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 437–541

```
439 Если (Out->IsA<TArray<float>>(&FieldFloatResult) || Out->IsA<TArray<int32>>(&FieldRemap) || Out->IsA<FDataflowVertexSelection>(&FieldSelectionMask) || Out->IsA<int32>(&NumSamplePositions))
444   Объявляет — const TArray<FVector3f>& InSamplePositions = GetValue<TArray<FVector3f>>(Context, &SamplePositions);
445   Объявляет — const FDataflowVertexSelection& InSampleIndices = GetValue<FDataflowVertexSelection>(Context, &SampleIndices);
446   Объявляет — const FBox& InBox = GetValue<FBox>(Context, &Box);
447   Объявляет — const FTransform& InTransform = GetValue<FTransform>(Context, &Transform);
448   Объявляет — const float InMagnitude = GetValue<float>(Context, &Magnitude);
449   Объявляет — const float InMinRange = GetValue<float>(Context, &MinRange);
450   Объявляет — const float InMaxRange = GetValue<float>(Context, &MaxRange);
451   Объявляет — const float InDefault = GetValue<float>(Context, &Default);
457   Если (!IsConnected<FDataflowVertexSelection>(&SampleIndices))
459     Объявляет — const int32 NumInSamplePositions = InSamplePositions.Num();
464     Объявляет — FDataflowVertexSelection NewFieldSelectionMask;
465     Вызывает NewFieldSelectionMask.Initialize(NumInSamplePositions, false)
467     Объявляет — TArray<float> NewFieldFloatResult;
468     Вызывает NewFieldFloatResult.Init(false, NumInSamplePositions)
470     Вызывает BoxFalloffFieldProcess(InSamplePositions, InBox, InTransform, InMagnitude, InMinRange, InMaxRange, InDefault, FalloffType, NewFieldSelectionMask, NewFieldFloatResult)
482     Вызывает SetValue<TArray<float>>(Context, MoveTemp(NewFieldFloatResult), &FieldFloatResult)
483     Вызывает SetValue<TArray<int32>>(Context, TArray<int32>(), &FieldRemap)
484     Вызывает SetValue<FDataflowVertexSelection>(Context, MoveTemp(NewFieldSelectionMask), &FieldSelectionMask)
485     Вызывает SetValue<int32>(Context, InSamplePositions.Num(), &NumSamplePositions)
487     Завершает вызов без значения
494   Иначе
496     Если (InSamplePositions.Num() == InSampleIndices.Num())
498       Объявляет — TArray<FVector3f> NewSamplePositions;
499       Объявляет — TArray<int32> NewRemapArray;
501       Вызывает FieldComputeRemap(InSamplePositions, InSampleIndices, NewSamplePositions, NewRemapArray)
503       Объявляет — const int32 NumNewSamplePositions = NewSamplePositions.Num();
508       Объявляет — FDataflowVertexSelection NewFieldSelectionMask;
509       Вызывает NewFieldSelectionMask.Initialize(NumNewSamplePositions, false)
511       Объявляет — TArray<float> NewFieldFloatResult;
512       Вызывает NewFieldFloatResult.Init(false, NumNewSamplePositions)
514       Вызывает BoxFalloffFieldProcess(NewSamplePositions, InBox, InTransform, InMagnitude, InMinRange, InMaxRange, InDefault, FalloffType, NewFieldSelectionMask, NewFieldFloatResult)
526       Вызывает SetValue<TArray<float>>(Context, MoveTemp(NewFieldFloatResult), &FieldFloatResult)
527       Вызывает SetValue<TArray<int32>>(Context, MoveTemp(NewRemapArray), &FieldRemap)
528       Вызывает SetValue<FDataflowVertexSelection>(Context, MoveTemp(NewFieldSelectionMask), &FieldSelectionMask)
529       Вызывает SetValue<int32>(Context, InSamplePositions.Num(), &NumSamplePositions)
531       Завершает вызов без значения
536   Вызывает SetValue<TArray<float>>(Context, TArray<float>(), &FieldFloatResult)
537   Вызывает SetValue<TArray<int32>>(Context, TArray<int32>(), &FieldRemap)
538   Вызывает SetValue<FDataflowVertexSelection>(Context, FDataflowVertexSelection(), &FieldSelectionMask)
539   Вызывает SetValue<int32>(Context, 0, &NumSamplePositions)
```

<a id="sym-247855"></a>

## PlaneFalloffFieldEvaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionFieldNodes.cpp, строка 545 · function

```
void PlaneFalloffFieldEvaluate(const TArray<FVector3f> & InSamplePositions,const float InMagnitude,const float InMinRange,const float InMaxRange,const float InDefault,const float InDistance,const FVector & InPosition,const FVector & InNormal,const EDataflowFieldFalloffType InFalloffType,TFieldArrayView<float> & OutResultsView)
```

AST · строки 545–586

```
556 Объявляет — const int32 NumInSamplePositions = InSamplePositions.Num();
559 Объявляет — FFieldExecutionDatas ExecutionDatas;
561 Вызывает FFieldContextIndex::ContiguousIndices(ExecutionDatas.SampleIndices, NumInSamplePositions)
562 Вызывает ExecutionDatas.SamplePositions.Init(FVector(0.f), NumInSamplePositions)
564 Цикл — for (int32 Idx = 0; Idx < NumInSamplePositions; Idx++)
566   Записывает в ExecutionDatas.SamplePositions[Idx] значение (FVector)InSamplePositions[Idx]
569 Объявляет — FPlaneFalloff PlaneFalloffField(InMagnitude, InMinRange, InMaxRange, InDefault, InDistance, InPosition, InNormal, (EFieldFalloffType)InFalloffType);
578 Объявляет — FFieldContext FieldContext{ ExecutionDatas, FFieldContext::UniquePointerMap(), 0.0 };
585 Вызывает PlaneFalloffField.Evaluate(FieldContext, OutResultsView)
```

<a id="sym-247856"></a>

## PlaneFalloffFieldProcess

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionFieldNodes.cpp, строка 588 · function

```
void PlaneFalloffFieldProcess(const TArray<FVector3f> & InSamplePositions,const float InMagnitude,const float InMinRange,const float InMaxRange,const float InDefault,const float InDistance,const FVector & InPosition,const FVector & InTranslation,const FVector & InNormal,const EDataflowFieldFalloffType InFalloffType,FDataflowVertexSelection & OutFieldSelectionMask,TArray<float> & OutFieldFloatOutput)
```

AST · строки 588–651

```
601 Объявляет — const int32 NumInSamplePositions = InSamplePositions.Num();
603 Объявляет — TArray<float> ResultsArray;
604 Вызывает ResultsArray.Init(false, NumInSamplePositions)
605 Объявляет — TFieldArrayView<float> ResultsViewTest(ResultsArray, 0, ResultsArray.Num());
611 Объявляет — const float NewDefault = InMinRange - 1000.f;
613 Вызывает PlaneFalloffFieldEvaluate(InSamplePositions, InMagnitude, InMinRange, InMaxRange, NewDefault, InDistance, InPosition + InTranslation, InNormal, InFalloffType, ResultsViewTest)
624 Цикл — for (int32 Idx = 0; Idx < NumInSamplePositions; ++Idx)
626   Если (ResultsViewTest[Idx] != NewDefault)
628     Вызывает OutFieldSelectionMask.SetSelected(Idx)
633 Вызывает ResultsArray.Init(false, NumInSamplePositions)
634 Объявляет — TFieldArrayView<float> ResultsView(ResultsArray, 0, ResultsArray.Num());
636 Вызывает PlaneFalloffFieldEvaluate(InSamplePositions, InMagnitude, InMinRange, InMaxRange, InDefault, InDistance, InPosition + InTranslation, InNormal, InFalloffType, ResultsViewTest)
647 Цикл — for (int32 Idx = 0; Idx < NumInSamplePositions; ++Idx)
649   Записывает в OutFieldFloatOutput[Idx] значение ResultsView[Idx]
```

<a id="sym-247857"></a>

## FPlaneFalloffFieldDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionFieldNodes.cpp, строка 653 · function

```
void FPlaneFalloffFieldDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 653–763

```
655 Если (Out->IsA<TArray<float>>(&FieldFloatResult) || Out->IsA<TArray<int32>>(&FieldRemap) || Out->IsA<FDataflowVertexSelection>(&FieldSelectionMask) || Out->IsA<int32>(&NumSamplePositions))
660   Объявляет — const TArray<FVector3f>& InSamplePositions = GetValue<TArray<FVector3f>>(Context, &SamplePositions);
661   Объявляет — const FDataflowVertexSelection& InSampleIndices = GetValue<FDataflowVertexSelection>(Context, &SampleIndices);
662   Объявляет — const FVector& InPosition = GetValue<FVector>(Context, &Position);
663   Объявляет — const FVector& InNormal = GetValue<FVector>(Context, &Normal);
664   Объявляет — const float InDistance = GetValue<float>(Context, &Distance);
665   Объявляет — const FVector& InTranslation = GetValue<FVector>(Context, &Translation);
666   Объявляет — const float InMagnitude = GetValue<float>(Context, &Magnitude);
667   Объявляет — const float InMinRange = GetValue<float>(Context, &MinRange);
668   Объявляет — const float InMaxRange = GetValue<float>(Context, &MaxRange);
669   Объявляет — const float InDefault = GetValue<float>(Context, &Default);
675   Если (!IsConnected<FDataflowVertexSelection>(&SampleIndices))
677     Объявляет — const int32 NumInSamplePositions = InSamplePositions.Num();
682     Объявляет — FDataflowVertexSelection NewFieldSelectionMask;
683     Вызывает NewFieldSelectionMask.Initialize(NumInSamplePositions, false)
685     Объявляет — TArray<float> NewFieldFloatResult;
686     Вызывает NewFieldFloatResult.Init(false, NumInSamplePositions)
688     Вызывает PlaneFalloffFieldProcess(InSamplePositions, InMagnitude, InMinRange, InMaxRange, InDefault, InDistance, InPosition, InTranslation, InNormal, FalloffType, NewFieldSelectionMask, NewFieldFloatResult)
702     Вызывает SetValue<TArray<float>>(Context, MoveTemp(NewFieldFloatResult), &FieldFloatResult)
703     Вызывает SetValue<TArray<int32>>(Context, TArray<int32>(), &FieldRemap)
704     Вызывает SetValue<FDataflowVertexSelection>(Context, MoveTemp(NewFieldSelectionMask), &FieldSelectionMask)
705     Вызывает SetValue<int32>(Context, InSamplePositions.Num(), &NumSamplePositions)
707     Завершает вызов без значения
714   Иначе
716     Если (InSamplePositions.Num() == InSampleIndices.Num())
718       Объявляет — TArray<FVector3f> NewSamplePositions;
719       Объявляет — TArray<int32> NewRemapArray;
721       Вызывает FieldComputeRemap(InSamplePositions, InSampleIndices, NewSamplePositions, NewRemapArray)
723       Объявляет — const int32 NumNewSamplePositions = NewSamplePositions.Num();
728       Объявляет — FDataflowVertexSelection NewFieldSelectionMask;
729       Вызывает NewFieldSelectionMask.Initialize(NumNewSamplePositions, false)
731       Объявляет — TArray<float> NewFieldFloatResult;
732       Вызывает NewFieldFloatResult.Init(false, NumNewSamplePositions)
734       Вызывает PlaneFalloffFieldProcess(NewSamplePositions, InMagnitude, InMinRange, InMaxRange, InDefault, InDistance, InPosition, InTranslation, InNormal, FalloffType, NewFieldSelectionMask, NewFieldFloatResult)
748       Вызывает SetValue<TArray<float>>(Context, MoveTemp(NewFieldFloatResult), &FieldFloatResult)
749       Вызывает SetValue<TArray<int32>>(Context, MoveTemp(NewRemapArray), &FieldRemap)
750       Вызывает SetValue<FDataflowVertexSelection>(Context, MoveTemp(NewFieldSelectionMask), &FieldSelectionMask)
751       Вызывает SetValue<int32>(Context, InSamplePositions.Num(), &NumSamplePositions)
753       Завершает вызов без значения
758   Вызывает SetValue<TArray<float>>(Context, TArray<float>(), &FieldFloatResult)
759   Вызывает SetValue<TArray<int32>>(Context, TArray<int32>(), &FieldRemap)
760   Вызывает SetValue<FDataflowVertexSelection>(Context, FDataflowVertexSelection(), &FieldSelectionMask)
761   Вызывает SetValue<int32>(Context, 0, &NumSamplePositions)
```

<a id="sym-247858"></a>

## RadialIntMaskFieldEvaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionFieldNodes.cpp, строка 767 · function

```
void RadialIntMaskFieldEvaluate(const TArray<FVector3f> & InSamplePositions,float InRadius,const FVector InPosition,int32 InInteriorValue,int32 InExteriorValue,EDataflowSetMaskConditionType InSetMaskConditionType,TFieldArrayView<int32> & OutResultsView)
```

AST · строки 767–798

```
775 Объявляет — const int32 NumInSamplePositions = InSamplePositions.Num();
778 Объявляет — FFieldExecutionDatas ExecutionDatas;
780 Вызывает FFieldContextIndex::ContiguousIndices(ExecutionDatas.SampleIndices, NumInSamplePositions)
781 Вызывает ExecutionDatas.SamplePositions.Init(FVector(0.f), NumInSamplePositions)
783 Цикл — for (int32 Idx = 0; Idx < NumInSamplePositions; Idx++)
785   Записывает в ExecutionDatas.SamplePositions[Idx] значение (FVector)InSamplePositions[Idx]
788 Объявляет — FRadialIntMask RadialIntMaskField(InRadius, InPosition, InInteriorValue, InExteriorValue, (ESetMaskConditionType)InSetMaskConditionType);
790 Объявляет — FFieldContext FieldContext{ ExecutionDatas, FFieldContext::UniquePointerMap(), 0.0 };
797 Вызывает RadialIntMaskField.Evaluate(FieldContext, OutResultsView)
```

<a id="sym-247859"></a>

## RadialIntMaskFieldProcess

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionFieldNodes.cpp, строка 800 · function

```
void RadialIntMaskFieldProcess(const TArray<FVector3f> & InSamplePositions,float InRadius,const FVector InPosition,const FVector InTranslation,int32 InInteriorValue,int32 InExteriorValue,EDataflowSetMaskConditionType InSetMaskConditionType,TArray<int32> & OutFieldFloatResult)
```

AST · строки 800–831

```
809 Объявляет — const int32 NumInSamplePositions = InSamplePositions.Num();
812 Объявляет — TArray<int32> ResultsArray;
813 Вызывает ResultsArray.Init(0, NumInSamplePositions)
814 Объявляет — TFieldArrayView<int32> ResultsView(ResultsArray, 0, ResultsArray.Num());
816 Вызывает RadialIntMaskFieldEvaluate(InSamplePositions, InRadius, InPosition + InTranslation, InInteriorValue, InExteriorValue, InSetMaskConditionType, ResultsView)
825 Вызывает OutFieldFloatResult.Init(0, NumInSamplePositions)
827 Цикл — for (int32 Idx = 0; Idx < NumInSamplePositions; ++Idx)
829   Записывает в OutFieldFloatResult[Idx] значение ResultsView[Idx]
```

<a id="sym-247860"></a>

## FRadialIntMaskFieldDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionFieldNodes.cpp, строка 833 · function

```
void FRadialIntMaskFieldDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 833–908

```
835 Если (Out->IsA<TArray<int32>>(&FieldIntResult) || Out->IsA<TArray<int32>>(&FieldRemap) || Out->IsA<int32>(&NumSamplePositions))
839   Объявляет — const TArray<FVector3f>& InSamplePositions = GetValue<TArray<FVector3f>>(Context, &SamplePositions);
840   Объявляет — const FDataflowVertexSelection& InSampleIndices = GetValue<FDataflowVertexSelection>(Context, &SampleIndices);
841   Объявляет — const FSphere& InSphere = GetValue<FSphere>(Context, &Sphere);
842   Объявляет — const FVector InTranslation = GetValue<FVector>(Context, &Translation);
843   Объявляет — const int32 InInteriorValue = GetValue<int32>(Context, &InteriorValue);
844   Объявляет — const int32 InExteriorValue = GetValue<int32>(Context, &ExteriorValue);
850   Если (!IsConnected<FDataflowVertexSelection>(&SampleIndices))
853     Объявляет — TArray<int32> NewFieldIntResult;
854     Вызывает RadialIntMaskFieldProcess(InSamplePositions, InSphere.W, InSphere.Center, InTranslation, InInteriorValue, InExteriorValue, SetMaskConditionType, NewFieldIntResult)
864     Вызывает SetValue<TArray<int32>>(Context, MoveTemp(NewFieldIntResult), &FieldIntResult)
865     Вызывает SetValue<TArray<int32>>(Context, TArray<int32>(), &FieldRemap)
866     Вызывает SetValue<int32>(Context, InSamplePositions.Num(), &NumSamplePositions)
868     Завершает вызов без значения
875   Иначе
877     Если (InSamplePositions.Num() == InSampleIndices.Num())
879       Объявляет — TArray<FVector3f> NewSamplePositions;
880       Объявляет — TArray<int32> NewRemapArray;
882       Вызывает FieldComputeRemap(InSamplePositions, InSampleIndices, NewSamplePositions, NewRemapArray)
885       Объявляет — TArray<int32> NewFieldIntResult;
886       Вызывает RadialIntMaskFieldProcess(NewSamplePositions, InSphere.W, InSphere.Center, InTranslation, InInteriorValue, InExteriorValue, SetMaskConditionType, NewFieldIntResult)
896       Вызывает SetValue<TArray<int32>>(Context, MoveTemp(NewFieldIntResult), &FieldIntResult)
897       Вызывает SetValue<TArray<int32>>(Context, MoveTemp(NewRemapArray), &FieldRemap)
898       Вызывает SetValue<int32>(Context, InSamplePositions.Num(), &NumSamplePositions)
900       Завершает вызов без значения
904   Вызывает SetValue<TArray<int32>>(Context, TArray<int32>(), &FieldIntResult)
905   Вызывает SetValue<TArray<int32>>(Context, TArray<int32>(), &FieldRemap)
906   Вызывает SetValue<int32>(Context, 0, &NumSamplePositions)
```

<a id="sym-247861"></a>

## UniformScalarFieldEvaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionFieldNodes.cpp, строка 912 · function

```
void UniformScalarFieldEvaluate(const TArray<FVector3f> & InSamplePositions,float InMagnitude,TFieldArrayView<float> & OutResultsView)
```

AST · строки 912–939

```
916 Объявляет — const int32 NumInSamplePositions = InSamplePositions.Num();
919 Объявляет — FFieldExecutionDatas ExecutionDatas;
921 Вызывает FFieldContextIndex::ContiguousIndices(ExecutionDatas.SampleIndices, NumInSamplePositions)
922 Вызывает ExecutionDatas.SamplePositions.Init(FVector(0.f), NumInSamplePositions)
924 Цикл — for (int32 Idx = 0; Idx < NumInSamplePositions; Idx++)
926   Записывает в ExecutionDatas.SamplePositions[Idx] значение (FVector)InSamplePositions[Idx]
929 Объявляет — FUniformScalar UniformScalarField(InMagnitude);
931 Объявляет — FFieldContext FieldContext{ ExecutionDatas, FFieldContext::UniquePointerMap(), 0.0 };
938 Вызывает UniformScalarField.Evaluate(FieldContext, OutResultsView)
```

<a id="sym-247862"></a>

## UniformScalarFieldProcess

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionFieldNodes.cpp, строка 941 · function

```
void UniformScalarFieldProcess(const TArray<FVector3f> & InSamplePositions,float InMagnitude,TArray<float> & OutFieldFloatResult)
```

AST · строки 941–961

```
945 Объявляет — const int32 NumInSamplePositions = InSamplePositions.Num();
948 Объявляет — TArray<float> ResultsArray;
949 Вызывает ResultsArray.Init(0.f, NumInSamplePositions)
950 Объявляет — TFieldArrayView<float> ResultsView(ResultsArray, 0, ResultsArray.Num());
952 Вызывает UniformScalarFieldEvaluate(InSamplePositions, InMagnitude, ResultsView)
955 Вызывает OutFieldFloatResult.Init(0.f, NumInSamplePositions)
957 Цикл — for (int32 Idx = 0; Idx < NumInSamplePositions; ++Idx)
959   Записывает в OutFieldFloatResult[Idx] значение ResultsView[Idx]
```

<a id="sym-247863"></a>

## FUniformScalarFieldDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionFieldNodes.cpp, строка 963 · function

```
void FUniformScalarFieldDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 963–1021

```
965 Если (Out->IsA<TArray<float>>(&FieldFloatResult) || Out->IsA<TArray<int32>>(&FieldRemap) || Out->IsA<int32>(&NumSamplePositions))
969   Объявляет — const TArray<FVector3f>& InSamplePositions = GetValue<TArray<FVector3f>>(Context, &SamplePositions);
970   Объявляет — const FDataflowVertexSelection& InSampleIndices = GetValue<FDataflowVertexSelection>(Context, &SampleIndices);
971   Объявляет — const float InMagnitude = GetValue<float>(Context, &Magnitude);
977   Если (!IsConnected<FDataflowVertexSelection>(&SampleIndices))
980     Объявляет — TArray<float> NewFieldFloatResult;
981     Вызывает UniformScalarFieldProcess(InSamplePositions, InMagnitude, NewFieldFloatResult)
984     Вызывает SetValue<TArray<float>>(Context, MoveTemp(NewFieldFloatResult), &FieldFloatResult)
985     Вызывает SetValue<TArray<int32>>(Context, TArray<int32>(), &FieldRemap)
986     Вызывает SetValue<int32>(Context, InSamplePositions.Num(), &NumSamplePositions)
988     Завершает вызов без значения
995   Иначе
997     Если (InSamplePositions.Num() == InSampleIndices.Num())
999       Объявляет — TArray<FVector3f> NewSamplePositions;
1000       Объявляет — TArray<int32> NewRemapArray;
1002       Вызывает FieldComputeRemap(InSamplePositions, InSampleIndices, NewSamplePositions, NewRemapArray)
1005       Объявляет — TArray<float> NewFieldFloatResult;
1006       Вызывает UniformScalarFieldProcess(NewSamplePositions, InMagnitude, NewFieldFloatResult)
1009       Вызывает SetValue<TArray<float>>(Context, MoveTemp(NewFieldFloatResult), &FieldFloatResult)
1010       Вызывает SetValue<TArray<int32>>(Context, MoveTemp(NewRemapArray), &FieldRemap)
1011       Вызывает SetValue<int32>(Context, InSamplePositions.Num(), &NumSamplePositions)
1013       Завершает вызов без значения
1017   Вызывает SetValue<TArray<float>>(Context, TArray<float>(), &FieldFloatResult)
1018   Вызывает SetValue<TArray<int32>>(Context, TArray<int32>(), &FieldRemap)
1019   Вызывает SetValue<int32>(Context, 0, &NumSamplePositions)
```

<a id="sym-247864"></a>

## UniformVectorFieldEvaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionFieldNodes.cpp, строка 1025 · function

```
void UniformVectorFieldEvaluate(const TArray<FVector3f> & InSamplePositions,const float InMagnitude,const FVector InDirection,TFieldArrayView<FVector> & OutResultsView)
```

AST · строки 1025–1053

```
1030 Объявляет — const int32 NumInSamplePositions = InSamplePositions.Num();
1033 Объявляет — FFieldExecutionDatas ExecutionDatas;
1035 Вызывает FFieldContextIndex::ContiguousIndices(ExecutionDatas.SampleIndices, NumInSamplePositions)
1036 Вызывает ExecutionDatas.SamplePositions.Init(FVector(0.f), NumInSamplePositions)
1038 Цикл — for (int32 Idx = 0; Idx < NumInSamplePositions; Idx++)
1040   Записывает в ExecutionDatas.SamplePositions[Idx] значение (FVector)InSamplePositions[Idx]
1043 Объявляет — FUniformVector UniformVectorField(InMagnitude, InDirection);
1045 Объявляет — FFieldContext FieldContext{ ExecutionDatas, FFieldContext::UniquePointerMap(), 0.0 };
1052 Вызывает UniformVectorField.Evaluate(FieldContext, OutResultsView)
```

<a id="sym-247865"></a>

## UniformVectorFieldProcess

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionFieldNodes.cpp, строка 1055 · function

```
void UniformVectorFieldProcess(const TArray<FVector3f> & InSamplePositions,float InMagnitude,const FVector InDirection,TArray<FVector> & OutFieldFloatResult)
```

AST · строки 1055–1076

```
1060 Объявляет — const int32 NumInSamplePositions = InSamplePositions.Num();
1063 Объявляет — TArray<FVector> ResultsArray;
1064 Вызывает ResultsArray.Init(FVector(0.f), NumInSamplePositions)
1065 Объявляет — TFieldArrayView<FVector> ResultsView(ResultsArray, 0, ResultsArray.Num());
1067 Вызывает UniformVectorFieldEvaluate(InSamplePositions, InMagnitude, InDirection, ResultsView)
1070 Вызывает OutFieldFloatResult.Init(FVector(0.f), NumInSamplePositions)
1072 Цикл — for (int32 Idx = 0; Idx < NumInSamplePositions; ++Idx)
1074   Записывает в OutFieldFloatResult[Idx] значение ResultsView[Idx]
```

<a id="sym-247866"></a>

## FUniformVectorFieldDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionFieldNodes.cpp, строка 1078 · function

```
void FUniformVectorFieldDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 1078–1138

```
1080 Если (Out->IsA<TArray<FVector>>(&FieldVectorResult) || Out->IsA<TArray<int32>>(&FieldRemap) || Out->IsA<int32>(&NumSamplePositions))
1084   Объявляет — const TArray<FVector3f>& InSamplePositions = GetValue<TArray<FVector3f>>(Context, &SamplePositions);
1085   Объявляет — const FDataflowVertexSelection& InSampleIndices = GetValue<FDataflowVertexSelection>(Context, &SampleIndices);
1086   Объявляет — const float InMagnitude = GetValue<float>(Context, &Magnitude);
1087   Объявляет — const FVector InDirection = GetValue<FVector>(Context, &Direction);
1093   Если (!IsConnected<FDataflowVertexSelection>(&SampleIndices))
1096     Объявляет — TArray<FVector> NewFieldVectorResult;
1097     Вызывает UniformVectorFieldProcess(InSamplePositions, InMagnitude, InDirection, NewFieldVectorResult)
1100     Вызывает SetValue<TArray<FVector>>(Context, MoveTemp(NewFieldVectorResult), &FieldVectorResult)
1101     Вызывает SetValue<TArray<int32>>(Context, TArray<int32>(), &FieldRemap)
1102     Вызывает SetValue<int32>(Context, InSamplePositions.Num(), &NumSamplePositions)
1104     Завершает вызов без значения
1111   Иначе
1113     Если (InSamplePositions.Num() == InSampleIndices.Num())
1115       Объявляет — TArray<FVector3f> NewSamplePositions;
1116       Объявляет — TArray<int32> NewRemapArray;
1118       Вызывает FieldComputeRemap(InSamplePositions, InSampleIndices, NewSamplePositions, NewRemapArray)
1121       Объявляет — TArray<FVector> NewFieldVectorResult;
1122       Вызывает UniformVectorFieldProcess(NewSamplePositions, InMagnitude, InDirection, NewFieldVectorResult)
1125       Вызывает SetValue<TArray<FVector>>(Context, MoveTemp(NewFieldVectorResult), &FieldVectorResult)
1126       Вызывает SetValue<TArray<int32>>(Context, MoveTemp(NewRemapArray), &FieldRemap)
1127       Вызывает SetValue<int32>(Context, InSamplePositions.Num(), &NumSamplePositions)
1129       Завершает вызов без значения
1133   Вызывает SetValue<TArray<FVector>>(Context, TArray<FVector>(), &FieldVectorResult)
1134   Вызывает SetValue<TArray<int32>>(Context, TArray<int32>(), &FieldRemap)
1135   Вызывает SetValue<int32>(Context, 0, &NumSamplePositions)
```

<a id="sym-247867"></a>

## RadialVectorFieldEvaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionFieldNodes.cpp, строка 1142 · function

```
void RadialVectorFieldEvaluate(const TArray<FVector3f> & InSamplePositions,const float InMagnitude,const FVector InPosition,TFieldArrayView<FVector> & OutResultsView)
```

AST · строки 1142–1170

```
1147 Объявляет — const int32 NumInSamplePositions = InSamplePositions.Num();
1150 Объявляет — FFieldExecutionDatas ExecutionDatas;
1152 Вызывает FFieldContextIndex::ContiguousIndices(ExecutionDatas.SampleIndices, NumInSamplePositions)
1153 Вызывает ExecutionDatas.SamplePositions.Init(FVector(0.f), NumInSamplePositions)
1155 Цикл — for (int32 Idx = 0; Idx < NumInSamplePositions; Idx++)
1157   Записывает в ExecutionDatas.SamplePositions[Idx] значение (FVector)InSamplePositions[Idx]
1160 Объявляет — FRadialVector RadialVectorField(InMagnitude, InPosition);
1162 Объявляет — FFieldContext FieldContext{ ExecutionDatas, FFieldContext::UniquePointerMap(), 0.0 };
1169 Вызывает RadialVectorField.Evaluate(FieldContext, OutResultsView)
```

<a id="sym-247868"></a>

## RadialVectorFieldProcess

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionFieldNodes.cpp, строка 1172 · function

```
void RadialVectorFieldProcess(const TArray<FVector3f> & InSamplePositions,float InMagnitude,const FVector InPosition,TArray<FVector> & OutFieldFloatResult)
```

AST · строки 1172–1193

```
1177 Объявляет — const int32 NumInSamplePositions = InSamplePositions.Num();
1180 Объявляет — TArray<FVector> ResultsArray;
1181 Вызывает ResultsArray.Init(FVector(0.f), NumInSamplePositions)
1182 Объявляет — TFieldArrayView<FVector> ResultsView(ResultsArray, 0, ResultsArray.Num());
1184 Вызывает RadialVectorFieldEvaluate(InSamplePositions, InMagnitude, InPosition, ResultsView)
1187 Вызывает OutFieldFloatResult.Init(FVector(0.f), NumInSamplePositions)
1189 Цикл — for (int32 Idx = 0; Idx < NumInSamplePositions; ++Idx)
1191   Записывает в OutFieldFloatResult[Idx] значение ResultsView[Idx]
```

<a id="sym-247869"></a>

## FRadialVectorFieldDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionFieldNodes.cpp, строка 1194 · function

```
void FRadialVectorFieldDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 1194–1253

```
1196 Если (Out->IsA<TArray<FVector>>(&FieldVectorResult) || Out->IsA<TArray<int32>>(&FieldRemap) || Out->IsA<int32>(&NumSamplePositions))
1200   Объявляет — const TArray<FVector3f>& InSamplePositions = GetValue<TArray<FVector3f>>(Context, &SamplePositions);
1201   Объявляет — const FDataflowVertexSelection& InSampleIndices = GetValue<FDataflowVertexSelection>(Context, &SampleIndices);
1202   Объявляет — const float InMagnitude = GetValue<float>(Context, &Magnitude);
1203   Объявляет — const FVector InPosition = GetValue<FVector>(Context, &Position);
1209   Если (!IsConnected<FDataflowVertexSelection>(&SampleIndices))
1212     Объявляет — TArray<FVector> NewFieldVectorResult;
1213     Вызывает RadialVectorFieldProcess(InSamplePositions, InMagnitude, InPosition, NewFieldVectorResult)
1216     Вызывает SetValue<TArray<FVector>>(Context, MoveTemp(NewFieldVectorResult), &FieldVectorResult)
1217     Вызывает SetValue<TArray<int32>>(Context, TArray<int32>(), &FieldRemap)
1218     Вызывает SetValue<int32>(Context, InSamplePositions.Num(), &NumSamplePositions)
1220     Завершает вызов без значения
1227   Иначе
1229     Если (InSamplePositions.Num() == InSampleIndices.Num())
1231       Объявляет — TArray<FVector3f> NewSamplePositions;
1232       Объявляет — TArray<int32> NewRemapArray;
1234       Вызывает FieldComputeRemap(InSamplePositions, InSampleIndices, NewSamplePositions, NewRemapArray)
1237       Объявляет — TArray<FVector> NewFieldVectorResult;
1238       Вызывает RadialVectorFieldProcess(NewSamplePositions, InMagnitude, InPosition, NewFieldVectorResult)
1241       Вызывает SetValue<TArray<FVector>>(Context, MoveTemp(NewFieldVectorResult), &FieldVectorResult)
1242       Вызывает SetValue<TArray<int32>>(Context, MoveTemp(NewRemapArray), &FieldRemap)
1243       Вызывает SetValue<int32>(Context, InSamplePositions.Num(), &NumSamplePositions)
1245       Завершает вызов без значения
1249   Вызывает SetValue<TArray<FVector>>(Context, TArray<FVector>(), &FieldVectorResult)
1250   Вызывает SetValue<TArray<int32>>(Context, TArray<int32>(), &FieldRemap)
1251   Вызывает SetValue<int32>(Context, 0, &NumSamplePositions)
```

<a id="sym-247870"></a>

## RandomVectorFieldEvaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionFieldNodes.cpp, строка 1257 · function

```
void RandomVectorFieldEvaluate(const TArray<FVector3f> & InSamplePositions,const float InMagnitude,TFieldArrayView<FVector> & OutResultsView)
```

AST · строки 1257–1284

```
1261 Объявляет — const int32 NumInSamplePositions = InSamplePositions.Num();
1264 Объявляет — FFieldExecutionDatas ExecutionDatas;
1266 Вызывает FFieldContextIndex::ContiguousIndices(ExecutionDatas.SampleIndices, NumInSamplePositions)
1267 Вызывает ExecutionDatas.SamplePositions.Init(FVector(0.f), NumInSamplePositions)
1269 Цикл — for (int32 Idx = 0; Idx < NumInSamplePositions; Idx++)
1271   Записывает в ExecutionDatas.SamplePositions[Idx] значение (FVector)InSamplePositions[Idx]
1274 Объявляет — FRandomVector RandomVectorField(InMagnitude);
1276 Объявляет — FFieldContext FieldContext{ ExecutionDatas, FFieldContext::UniquePointerMap(), 0.0 };
1283 Вызывает RandomVectorField.Evaluate(FieldContext, OutResultsView)
```

<a id="sym-247871"></a>

## RandomVectorFieldProcess

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionFieldNodes.cpp, строка 1286 · function

```
void RandomVectorFieldProcess(const TArray<FVector3f> & InSamplePositions,float InMagnitude,TArray<FVector> & OutFieldFloatResult)
```

AST · строки 1286–1306

```
1290 Объявляет — const int32 NumInSamplePositions = InSamplePositions.Num();
1293 Объявляет — TArray<FVector> ResultsArray;
1294 Вызывает ResultsArray.Init(FVector(0.f), NumInSamplePositions)
1295 Объявляет — TFieldArrayView<FVector> ResultsView(ResultsArray, 0, ResultsArray.Num());
1297 Вызывает RandomVectorFieldEvaluate(InSamplePositions, InMagnitude, ResultsView)
1300 Вызывает OutFieldFloatResult.Init(FVector(0.f), NumInSamplePositions)
1302 Цикл — for (int32 Idx = 0; Idx < NumInSamplePositions; ++Idx)
1304   Записывает в OutFieldFloatResult[Idx] значение ResultsView[Idx]
```

<a id="sym-247872"></a>

## FRandomVectorFieldDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionFieldNodes.cpp, строка 1308 · function

```
void FRandomVectorFieldDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 1308–1366

```
1310 Если (Out->IsA<TArray<FVector>>(&FieldVectorResult) || Out->IsA<TArray<int32>>(&FieldRemap) || Out->IsA<int32>(&NumSamplePositions))
1314   Объявляет — const TArray<FVector3f>& InSamplePositions = GetValue<TArray<FVector3f>>(Context, &SamplePositions);
1315   Объявляет — const FDataflowVertexSelection& InSampleIndices = GetValue<FDataflowVertexSelection>(Context, &SampleIndices);
1316   Объявляет — const float InMagnitude = GetValue<float>(Context, &Magnitude);
1322   Если (!IsConnected<FDataflowVertexSelection>(&SampleIndices))
1325     Объявляет — TArray<FVector> NewFieldVectorResult;
1326     Вызывает RandomVectorFieldProcess(InSamplePositions, InMagnitude, NewFieldVectorResult)
1329     Вызывает SetValue<TArray<FVector>>(Context, MoveTemp(NewFieldVectorResult), &FieldVectorResult)
1330     Вызывает SetValue<TArray<int32>>(Context, TArray<int32>(), &FieldRemap)
1331     Вызывает SetValue<int32>(Context, InSamplePositions.Num(), &NumSamplePositions)
1333     Завершает вызов без значения
1340   Иначе
1342     Если (InSamplePositions.Num() == InSampleIndices.Num())
1344       Объявляет — TArray<FVector3f> NewSamplePositions;
1345       Объявляет — TArray<int32> NewRemapArray;
1347       Вызывает FieldComputeRemap(InSamplePositions, InSampleIndices, NewSamplePositions, NewRemapArray)
1350       Объявляет — TArray<FVector> NewFieldVectorResult;
1351       Вызывает RandomVectorFieldProcess(NewSamplePositions, InMagnitude, NewFieldVectorResult)
1354       Вызывает SetValue<TArray<FVector>>(Context, MoveTemp(NewFieldVectorResult), &FieldVectorResult)
1355       Вызывает SetValue<TArray<int32>>(Context, MoveTemp(NewRemapArray), &FieldRemap)
1356       Вызывает SetValue<int32>(Context, InSamplePositions.Num(), &NumSamplePositions)
1358       Завершает вызов без значения
1362   Вызывает SetValue<TArray<FVector>>(Context, TArray<FVector>(), &FieldVectorResult)
1363   Вызывает SetValue<TArray<int32>>(Context, TArray<int32>(), &FieldRemap)
1364   Вызывает SetValue<int32>(Context, 0, &NumSamplePositions)
```

<a id="sym-247873"></a>

## NoiseFieldEvaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionFieldNodes.cpp, строка 1370 · function

```
void NoiseFieldEvaluate(const TArray<FVector3f> & InSamplePositions,float InMinRange,float InMaxRange,const FTransform & InTransform,TFieldArrayView<float> & OutResultsView)
```

AST · строки 1370–1399

```
1376 Объявляет — const int32 NumInSamplePositions = InSamplePositions.Num();
1379 Объявляет — FFieldExecutionDatas ExecutionDatas;
1381 Вызывает FFieldContextIndex::ContiguousIndices(ExecutionDatas.SampleIndices, NumInSamplePositions)
1382 Вызывает ExecutionDatas.SamplePositions.Init(FVector(0.f), NumInSamplePositions)
1384 Цикл — for (int32 Idx = 0; Idx < NumInSamplePositions; Idx++)
1386   Записывает в ExecutionDatas.SamplePositions[Idx] значение (FVector)InSamplePositions[Idx]
1389 Объявляет — FNoiseField NoiseField(InMinRange, InMaxRange, InTransform);
1391 Объявляет — FFieldContext FieldContext{ ExecutionDatas, FFieldContext::UniquePointerMap(), 0.0 };
1398 Вызывает NoiseField.Evaluate(FieldContext, OutResultsView)
```

<a id="sym-247874"></a>

## NoiseFieldProcess

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionFieldNodes.cpp, строка 1401 · function

```
void NoiseFieldProcess(const TArray<FVector3f> & InSamplePositions,float InMinRange,float InMaxRange,const FTransform & InTransform,TArray<float> & OutFieldFloatResult)
```

AST · строки 1401–1423

```
1407 Объявляет — const int32 NumInSamplePositions = InSamplePositions.Num();
1410 Объявляет — TArray<float> ResultsArray;
1411 Вызывает ResultsArray.Init(0.f, NumInSamplePositions)
1412 Объявляет — TFieldArrayView<float> ResultsView(ResultsArray, 0, ResultsArray.Num());
1414 Вызывает NoiseFieldEvaluate(InSamplePositions, InMinRange, InMaxRange, InTransform, ResultsView)
1417 Вызывает OutFieldFloatResult.Init(0.f, NumInSamplePositions)
1419 Цикл — for (int32 Idx = 0; Idx < NumInSamplePositions; ++Idx)
1421   Записывает в OutFieldFloatResult[Idx] значение ResultsView[Idx]
```

<a id="sym-247875"></a>

## FNoiseFieldDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionFieldNodes.cpp, строка 1425 · function

```
void FNoiseFieldDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 1425–1485

```
1427 Если (Out->IsA<TArray<float>>(&FieldFloatResult) || Out->IsA<TArray<int32>>(&FieldRemap) || Out->IsA<int32>(&NumSamplePositions))
1431   Объявляет — const TArray<FVector3f>& InSamplePositions = GetValue<TArray<FVector3f>>(Context, &SamplePositions);
1432   Объявляет — const FDataflowVertexSelection& InSampleIndices = GetValue<FDataflowVertexSelection>(Context, &SampleIndices);
1433   Объявляет — const float InMinRange = GetValue<float>(Context, &MinRange);
1434   Объявляет — const float InMaxRange = GetValue<float>(Context, &MaxRange);
1435   Объявляет — const FTransform InTransform = GetValue<FTransform>(Context, &Transform);
1441   Если (!IsConnected<FDataflowVertexSelection>(&SampleIndices))
1444     Объявляет — TArray<float> NewFieldFloatResult;
1445     Вызывает NoiseFieldProcess(InSamplePositions, InMinRange, InMaxRange, InTransform, NewFieldFloatResult)
1448     Вызывает SetValue<TArray<float>>(Context, MoveTemp(NewFieldFloatResult), &FieldFloatResult)
1449     Вызывает SetValue<TArray<int32>>(Context, TArray<int32>(), &FieldRemap)
1450     Вызывает SetValue<int32>(Context, InSamplePositions.Num(), &NumSamplePositions)
1452     Завершает вызов без значения
1459   Иначе
1461     Если (InSamplePositions.Num() == InSampleIndices.Num())
1463       Объявляет — TArray<FVector3f> NewSamplePositions;
1464       Объявляет — TArray<int32> NewRemapArray;
1466       Вызывает FieldComputeRemap(InSamplePositions, InSampleIndices, NewSamplePositions, NewRemapArray)
1469       Объявляет — TArray<float> NewFieldFloatResult;
1470       Вызывает NoiseFieldProcess(NewSamplePositions, InMinRange, InMaxRange, InTransform, NewFieldFloatResult)
1473       Вызывает SetValue<TArray<float>>(Context, MoveTemp(NewFieldFloatResult), &FieldFloatResult)
1474       Вызывает SetValue<TArray<int32>>(Context, MoveTemp(NewRemapArray), &FieldRemap)
1475       Вызывает SetValue<int32>(Context, InSamplePositions.Num(), &NumSamplePositions)
1477       Завершает вызов без значения
1481   Вызывает SetValue<TArray<float>>(Context, TArray<float>(), &FieldFloatResult)
1482   Вызывает SetValue<TArray<int32>>(Context, TArray<int32>(), &FieldRemap)
1483   Вызывает SetValue<int32>(Context, 0, &NumSamplePositions)
```

<a id="sym-247876"></a>

## UniformIntegerFieldEvaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionFieldNodes.cpp, строка 1489 · function

```
void UniformIntegerFieldEvaluate(const TArray<FVector3f> & InSamplePositions,const int32 InMagnitude,TFieldArrayView<int32> & OutResultsView)
```

AST · строки 1489–1516

```
1493 Объявляет — const int32 NumInSamplePositions = InSamplePositions.Num();
1496 Объявляет — FFieldExecutionDatas ExecutionDatas;
1498 Вызывает FFieldContextIndex::ContiguousIndices(ExecutionDatas.SampleIndices, NumInSamplePositions)
1499 Вызывает ExecutionDatas.SamplePositions.Init(FVector(0.f), NumInSamplePositions)
1501 Цикл — for (int32 Idx = 0; Idx < NumInSamplePositions; Idx++)
1503   Записывает в ExecutionDatas.SamplePositions[Idx] значение (FVector)InSamplePositions[Idx]
1506 Объявляет — FUniformInteger UniformIntegerField(InMagnitude);
1508 Объявляет — FFieldContext FieldContext{ ExecutionDatas, FFieldContext::UniquePointerMap(), 0.0 };
1515 Вызывает UniformIntegerField.Evaluate(FieldContext, OutResultsView)
```

<a id="sym-247877"></a>

## UniformIntegerFieldProcess

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionFieldNodes.cpp, строка 1518 · function

```
void UniformIntegerFieldProcess(const TArray<FVector3f> & InSamplePositions,int32 InMagnitude,TArray<int32> & OutFieldFloatResult)
```

AST · строки 1518–1538

```
1522 Объявляет — const int32 NumInSamplePositions = InSamplePositions.Num();
1525 Объявляет — TArray<int32> ResultsArray;
1526 Вызывает ResultsArray.Init(0, NumInSamplePositions)
1527 Объявляет — TFieldArrayView<int32> ResultsView(ResultsArray, 0, ResultsArray.Num());
1529 Вызывает UniformIntegerFieldEvaluate(InSamplePositions, InMagnitude, ResultsView)
1532 Вызывает OutFieldFloatResult.Init(0, NumInSamplePositions)
1534 Цикл — for (int32 Idx = 0; Idx < NumInSamplePositions; ++Idx)
1536   Записывает в OutFieldFloatResult[Idx] значение ResultsView[Idx]
```

<a id="sym-247878"></a>

## FUniformIntegerFieldDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionFieldNodes.cpp, строка 1540 · function

```
void FUniformIntegerFieldDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 1540–1598

```
1542 Если (Out->IsA<TArray<int32>>(&FieldIntResult) || Out->IsA<TArray<int32>>(&FieldRemap) || Out->IsA<int32>(&NumSamplePositions))
1546   Объявляет — const TArray<FVector3f>& InSamplePositions = GetValue<TArray<FVector3f>>(Context, &SamplePositions);
1547   Объявляет — const FDataflowVertexSelection& InSampleIndices = GetValue<FDataflowVertexSelection>(Context, &SampleIndices);
1548   Объявляет — const int32 InMagnitude = GetValue<int32>(Context, &Magnitude);
1554   Если (!IsConnected<FDataflowVertexSelection>(&SampleIndices))
1557     Объявляет — TArray<int32> NewFieldIntResult;
1558     Вызывает UniformIntegerFieldProcess(InSamplePositions, InMagnitude, NewFieldIntResult)
1561     Вызывает SetValue<TArray<int32>>(Context, MoveTemp(NewFieldIntResult), &FieldIntResult)
1562     Вызывает SetValue<TArray<int32>>(Context, TArray<int32>(), &FieldRemap)
1563     Вызывает SetValue<int32>(Context, InSamplePositions.Num(), &NumSamplePositions)
1565     Завершает вызов без значения
1572   Иначе
1574     Если (InSamplePositions.Num() == InSampleIndices.Num())
1576       Объявляет — TArray<FVector3f> NewSamplePositions;
1577       Объявляет — TArray<int32> NewRemapArray;
1579       Вызывает FieldComputeRemap(InSamplePositions, InSampleIndices, NewSamplePositions, NewRemapArray)
1582       Объявляет — TArray<int32> NewFieldIntResult;
1583       Вызывает UniformIntegerFieldProcess(NewSamplePositions, InMagnitude, NewFieldIntResult)
1586       Вызывает SetValue<TArray<int32>>(Context, MoveTemp(NewFieldIntResult), &FieldIntResult)
1587       Вызывает SetValue<TArray<int32>>(Context, MoveTemp(NewRemapArray), &FieldRemap)
1588       Вызывает SetValue<int32>(Context, InSamplePositions.Num(), &NumSamplePositions)
1590       Завершает вызов без значения
1594   Вызывает SetValue<TArray<int32>>(Context, TArray<int32>(), &FieldIntResult)
1595   Вызывает SetValue<TArray<int32>>(Context, TArray<int32>(), &FieldRemap)
1596   Вызывает SetValue<int32>(Context, 0, &NumSamplePositions)
```

<a id="sym-247879"></a>

## WaveScalarFieldEvaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionFieldNodes.cpp, строка 1602 · function

```
void WaveScalarFieldEvaluate(const TArray<FVector3f> & InSamplePositions,float InMagnitude,const FVector InPosition,float InWavelength,float InPeriod,const EDataflowWaveFunctionType InFunctionType,const EDataflowFieldFalloffType InFalloffType,TFieldArrayView<float> & OutResultsView)
```

AST · строки 1602–1634

```
1611 Объявляет — const int32 NumInSamplePositions = InSamplePositions.Num();
1614 Объявляет — FFieldExecutionDatas ExecutionDatas;
1616 Вызывает FFieldContextIndex::ContiguousIndices(ExecutionDatas.SampleIndices, NumInSamplePositions)
1617 Вызывает ExecutionDatas.SamplePositions.Init(FVector(0.f), NumInSamplePositions)
1619 Цикл — for (int32 Idx = 0; Idx < NumInSamplePositions; Idx++)
1621   Записывает в ExecutionDatas.SamplePositions[Idx] значение (FVector)InSamplePositions[Idx]
1624 Объявляет — FWaveScalar WaveScalarField(InMagnitude, InPosition, InWavelength, InPeriod, (EWaveFunctionType)InFunctionType, (EFieldFalloffType)InFalloffType);
1626 Объявляет — FFieldContext FieldContext{ ExecutionDatas, FFieldContext::UniquePointerMap(), 0.0 };
1633 Вызывает WaveScalarField.Evaluate(FieldContext, OutResultsView)
```

<a id="sym-247880"></a>

## WaveScalarFieldProcess

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionFieldNodes.cpp, строка 1636 · function

```
void WaveScalarFieldProcess(const TArray<FVector3f> & InSamplePositions,float InMagnitude,const FVector InPosition,const FVector InTranslation,float InWavelength,float InPeriod,const EDataflowWaveFunctionType InFunctionType,const EDataflowFieldFalloffType InFalloffType,TArray<float> & OutFieldFloatResult)
```

AST · строки 1636–1669

```
1646 Объявляет — const int32 NumInSamplePositions = InSamplePositions.Num();
1649 Объявляет — TArray<float> ResultsArray;
1650 Вызывает ResultsArray.Init(0.f, NumInSamplePositions)
1651 Объявляет — TFieldArrayView<float> ResultsView(ResultsArray, 0, ResultsArray.Num());
1653 Вызывает WaveScalarFieldEvaluate(InSamplePositions, InMagnitude, InPosition + InTranslation, InWavelength, InPeriod, InFunctionType, InFalloffType, ResultsView)
1663 Вызывает OutFieldFloatResult.Init(0.f, NumInSamplePositions)
1665 Цикл — for (int32 Idx = 0; Idx < NumInSamplePositions; ++Idx)
1667   Записывает в OutFieldFloatResult[Idx] значение ResultsView[Idx]
```

<a id="sym-247881"></a>

## FWaveScalarFieldDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionFieldNodes.cpp, строка 1671 · function

```
void FWaveScalarFieldDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 1671–1749

```
1673 Если (Out->IsA<TArray<float>>(&FieldFloatResult) || Out->IsA<TArray<int32>>(&FieldRemap) || Out->IsA<int32>(&NumSamplePositions))
1677   Объявляет — const TArray<FVector3f>& InSamplePositions = GetValue<TArray<FVector3f>>(Context, &SamplePositions);
1678   Объявляет — const FDataflowVertexSelection& InSampleIndices = GetValue<FDataflowVertexSelection>(Context, &SampleIndices);
1679   Объявляет — const float InMagnitude = GetValue<float>(Context, &Magnitude);
1680   Объявляет — const FVector InPosition = GetValue<FVector>(Context, &Position);
1681   Объявляет — const FVector InTranslation = GetValue<FVector>(Context, &Translation);
1682   Объявляет — const float InWavelength = GetValue<float>(Context, &Wavelength);
1683   Объявляет — const float InPeriod = GetValue<float>(Context, &Period);
1689   Если (!IsConnected<FDataflowVertexSelection>(&SampleIndices))
1692     Объявляет — TArray<float> NewFieldFloatResult;
1693     Вызывает WaveScalarFieldProcess(InSamplePositions, InMagnitude, InPosition, InTranslation, InWavelength, InPeriod, FunctionType, FalloffType, NewFieldFloatResult)
1704     Вызывает SetValue<TArray<float>>(Context, MoveTemp(NewFieldFloatResult), &FieldFloatResult)
1705     Вызывает SetValue<TArray<int32>>(Context, TArray<int32>(), &FieldRemap)
1706     Вызывает SetValue<int32>(Context, InSamplePositions.Num(), &NumSamplePositions)
1708     Завершает вызов без значения
1715   Иначе
1717     Если (InSamplePositions.Num() == InSampleIndices.Num())
1719       Объявляет — TArray<FVector3f> NewSamplePositions;
1720       Объявляет — TArray<int32> NewRemapArray;
1722       Вызывает FieldComputeRemap(InSamplePositions, InSampleIndices, NewSamplePositions, NewRemapArray)
1725       Объявляет — TArray<float> NewFieldFloatResult;
1726       Вызывает WaveScalarFieldProcess(NewSamplePositions, InMagnitude, InPosition, InTranslation, InWavelength, InPeriod, FunctionType, FalloffType, NewFieldFloatResult)
1737       Вызывает SetValue<TArray<float>>(Context, MoveTemp(NewFieldFloatResult), &FieldFloatResult)
1738       Вызывает SetValue<TArray<int32>>(Context, MoveTemp(NewRemapArray), &FieldRemap)
1739       Вызывает SetValue<int32>(Context, InSamplePositions.Num(), &NumSamplePositions)
1741       Завершает вызов без значения
1745   Вызывает SetValue<TArray<float>>(Context, TArray<float>(), &FieldFloatResult)
1746   Вызывает SetValue<TArray<int32>>(Context, TArray<int32>(), &FieldRemap)
1747   Вызывает SetValue<int32>(Context, 0, &NumSamplePositions)
```

<a id="sym-247882"></a>

## SumScalarEvaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionFieldNodes.cpp, строка 1753 · function

```
void SumScalarEvaluate(const TArray<float> & InFieldFloatLeft,const TArray<float> & InFieldFloatRight,TArray<float> & OutNewFieldFloatOutput,const int32 InNumSamplePositions,const EDataflowFloatFieldOperationType InOperation,const float InMagnitude,const bool bInSwapInputs)
```

AST · строки 1753–1835

```
1761 Выбор ветви — switch (InOperation)
1763   Ветка EDataflowFloatFieldOperationType::Dataflow_FloatFieldOperationType_Multiply
1764     Цикл — for (int32 Idx = 0; Idx < InNumSamplePositions; ++Idx)
1766       Записывает в OutNewFieldFloatOutput[Idx] значение InFieldFloatLeft[Idx] * InFieldFloatRight[Idx]
1768     Выходит из ближайшего цикла или switch — break;
1769   Ветка EDataflowFloatFieldOperationType::Dataflow_FloatFieldFalloffType_Divide
1770     Если (!bInSwapInputs)
1772       Цикл — for (int32 Idx = 0; Idx < InNumSamplePositions; ++Idx)
1774         Если (!FMath::IsNearlyZero(InFieldFloatRight[Idx]))
1776           Записывает в OutNewFieldFloatOutput[Idx] значение InFieldFloatLeft[Idx] / InFieldFloatRight[Idx]
1780     Иначе
1782       Цикл — for (int32 Idx = 0; Idx < InNumSamplePositions; ++Idx)
1784         Если (!FMath::IsNearlyZero(InFieldFloatLeft[Idx]))
1786           Записывает в OutNewFieldFloatOutput[Idx] значение InFieldFloatRight[Idx] / InFieldFloatLeft[Idx]
1790     Выходит из ближайшего цикла или switch — break;
1791   Ветка EDataflowFloatFieldOperationType::Dataflow_FloatFieldFalloffType_Add
1792     Цикл — for (int32 Idx = 0; Idx < InNumSamplePositions; ++Idx)
1794       Записывает в OutNewFieldFloatOutput[Idx] значение InFieldFloatLeft[Idx] + InFieldFloatRight[Idx]
1796     Выходит из ближайшего цикла или switch — break;
1797   Ветка EDataflowFloatFieldOperationType::Dataflow_FloatFieldFalloffType_Substract
1798     Если (!bInSwapInputs)
1800       Цикл — for (int32 Idx = 0; Idx < InNumSamplePositions; ++Idx)
1802         Записывает в OutNewFieldFloatOutput[Idx] значение InFieldFloatLeft[Idx] - InFieldFloatRight[Idx]
1805     Иначе
1807       Цикл — for (int32 Idx = 0; Idx < InNumSamplePositions; ++Idx)
1809         Записывает в OutNewFieldFloatOutput[Idx] значение InFieldFloatRight[Idx] - InFieldFloatLeft[Idx]
1812     Выходит из ближайшего цикла или switch — break;
1813   Ветка EDataflowFloatFieldOperationType::Dataflow_FloatFieldFalloffType_Min
1814     Цикл — for (int32 Idx = 0; Idx < InNumSamplePositions; ++Idx)
1816       Записывает в OutNewFieldFloatOutput[Idx] значение FMath::Min(InFieldFloatLeft[Idx], InFieldFloatRight[Idx])
1818     Выходит из ближайшего цикла или switch — break;
1819   Ветка EDataflowFloatFieldOperationType::Dataflow_FloatFieldFalloffType_Max
1821     Цикл — for (int32 Idx = 0; Idx < InNumSamplePositions; ++Idx)
1823       Записывает в OutNewFieldFloatOutput[Idx] значение FMath::Max(InFieldFloatLeft[Idx], InFieldFloatRight[Idx])
1825     Выходит из ближайшего цикла или switch — break;
1828 Если (InMagnitude != 1.0)
1830   Цикл — for (int32 Idx = 0; Idx < InNumSamplePositions; ++Idx)
1832     Обновляет OutNewFieldFloatOutput[Idx] операцией *= с InMagnitude
```

<a id="sym-247883"></a>

## FSumScalarFieldDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionFieldNodes.cpp, строка 1838 · function

```
void FSumScalarFieldDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 1838–1943

```
1840 Если (Out->IsA<TArray<float>>(&FieldFloatResult) || Out->IsA<TArray<int32>>(&FieldRemap))
1843   Объявляет — const TArray<float>& InFieldFloatLeft = GetValue<TArray<float>>(Context, &FieldFloatLeft);
1844   Объявляет — const TArray<int32>& InFieldRemapLeft = GetValue<TArray<int32>>(Context, &FieldRemapLeft);
1845   Объявляет — const TArray<float>& InFieldFloatRight = GetValue<TArray<float>>(Context, &FieldFloatRight);
1846   Объявляет — const TArray<int32>& InFieldRemapRight = GetValue<TArray<int32>>(Context, &FieldRemapRight);
1848   Объявляет — const int32 NumFieldFloatLeft = InFieldFloatLeft.Num();
1849   Объявляет — const int32 NumFieldRemapLeft = InFieldRemapLeft.Num();
1850   Объявляет — const int32 NumFieldFloatRight = InFieldFloatRight.Num();
1851   Объявляет — const int32 NumFieldRemapRight = InFieldRemapRight.Num();
1853   Объявляет — const bool IsFieldRemapLeftConnected = IsConnected<TArray<int32>>(&FieldRemapLeft);
1854   Объявляет — const bool IsFieldRemapRightConnected = IsConnected<TArray<int32>>(&FieldRemapRight);
1856   Объявляет — TArray<float> NewFieldFloatOutput;
1860   Если (IsFieldRemapLeftConnected && IsFieldRemapRightConnected)
1862     Если (NumFieldFloatLeft == NumFieldRemapLeft && NumFieldFloatRight == NumFieldRemapRight)
1865       Объявляет — int32 NewArraySize = FMath::Max(NumFieldFloatLeft, NumFieldFloatRight);
1867       Вызывает NewFieldFloatOutput.Init(false, NewArraySize)
1869       Объявляет — TArray<int32> NewRemapArray;
1870       Вызывает NewRemapArray.Init(false, NewArraySize)
1872       Объявляет — TArray<float> NewFloatArrayLeft, NewFloatArrayRight;
1873       Вызывает NewFloatArrayLeft.Init(false, NewArraySize)
1874       Вызывает NewFloatArrayRight.Init(false, NewArraySize)
1876       Объявляет — int32 NewSampleCount = 0;
1878       Цикл — for (int32 IndexLeft = 0; IndexLeft < NumFieldFloatLeft; ++IndexLeft)
1880         Объявляет — int32 SampleIndex = InFieldRemapLeft[IndexLeft];
1882         Если (InFieldRemapRight.Contains(SampleIndex))
1884           Объявляет — int32 IndexRight = InFieldRemapRight.Find(SampleIndex);
1886           Записывает в NewRemapArray[NewSampleCount] значение SampleIndex
1888           Записывает в NewFloatArrayLeft[NewSampleCount] значение InFieldFloatLeft[IndexLeft]
1889           Записывает в NewFloatArrayRight[NewSampleCount] значение InFieldFloatRight[IndexRight]
1891           Операция — NewSampleCount++
1895       Вызывает NewRemapArray.SetNum(NewSampleCount, EAllowShrinking::Yes)
1896       Вызывает NewFloatArrayLeft.SetNum(NewSampleCount, EAllowShrinking::Yes)
1897       Вызывает NewFloatArrayRight.SetNum(NewSampleCount, EAllowShrinking::Yes)
1898       Вызывает NewFieldFloatOutput.SetNum(NewSampleCount, EAllowShrinking::Yes)
1900       Вызывает SumScalarEvaluate(NewFloatArrayLeft, NewFloatArrayRight, NewFieldFloatOutput, NewSampleCount, Operation, Magnitude, bSwapInputs)
1908       Вызывает SetValue<TArray<float>>(Context, MoveTemp(NewFieldFloatOutput), &FieldFloatResult)
1909       Вызывает SetValue<TArray<int32>>(Context, MoveTemp(NewRemapArray), &FieldRemap)
1911       Завершает вызов без значения
1917   Иначе
1919     Если (NumFieldFloatLeft == NumFieldFloatRight)
1921       Объявляет — const int32 NumSamplePositions = NumFieldFloatLeft;
1923       Вызывает NewFieldFloatOutput.Init(false, NumSamplePositions)
1925       Вызывает SumScalarEvaluate(InFieldFloatLeft, InFieldFloatRight, NewFieldFloatOutput, NumSamplePositions, Operation, Magnitude, bSwapInputs)
1933       Вызывает SetValue<TArray<float>>(Context, MoveTemp(NewFieldFloatOutput), &FieldFloatResult)
1934       Вызывает SetValue<TArray<int32>>(Context, TArray<int32>(), &FieldRemap)
1936       Завершает вызов без значения
1940   Вызывает SetValue<TArray<float>>(Context, TArray<float>(), &FieldFloatResult)
1941   Вызывает SetValue<TArray<int32>>(Context, TArray<int32>(), &FieldRemap)
```

<a id="sym-247884"></a>

## SumVectorEvaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionFieldNodes.cpp, строка 1947 · function

```
void SumVectorEvaluate(const TArray<float> * InFieldFloat,const TArray<FVector> * InFieldVectorLeft,const TArray<FVector> * InFieldVectorRight,TArray<FVector> & OutNewFieldVectorResult,const int32 InNumSamplePositions,const EDataflowVectorFieldOperationType InOperation,const float InMagnitude,const bool bSwapVectorInputs)
```

AST · строки 1947–2065

```
1956 Если (InFieldVectorLeft != nullptr && InFieldVectorRight != nullptr)
1958   Выбор ветви — switch (InOperation)
1960     Ветка EDataflowVectorFieldOperationType::Dataflow_VectorFieldOperationType_Multiply
1961       Цикл — for (int32 Idx = 0; Idx < InNumSamplePositions; ++Idx)
1963         Записывает в OutNewFieldVectorResult[Idx] значение (*InFieldVectorLeft)[Idx] * (*InFieldVectorRight)[Idx]
1965       Выходит из ближайшего цикла или switch — break;
1966     Ветка EDataflowVectorFieldOperationType::Dataflow_VectorFieldFalloffType_Divide
1967       Если (!bSwapVectorInputs)
1969         Цикл — for (int32 Idx = 0; Idx < InNumSamplePositions; ++Idx)
1971           Если (!FMath::IsNearlyZero((*InFieldVectorRight)[Idx].X) && !FMath::IsNearlyZero((*InFieldVectorRight)[Idx].Y) && !FMath::IsNearlyZero((*InFieldVectorRight)[Idx].Z))
1975             Записывает в OutNewFieldVectorResult[Idx] значение (*InFieldVectorLeft)[Idx] / (*InFieldVectorRight)[Idx]
1979       Иначе
1981         Цикл — for (int32 Idx = 0; Idx < InNumSamplePositions; ++Idx)
1983           Если (!FMath::IsNearlyZero((*InFieldVectorLeft)[Idx].X) && !FMath::IsNearlyZero((*InFieldVectorLeft)[Idx].Y) && !FMath::IsNearlyZero((*InFieldVectorLeft)[Idx].Z))
1987             Записывает в OutNewFieldVectorResult[Idx] значение (*InFieldVectorRight)[Idx] / (*InFieldVectorLeft)[Idx]
1992       Выходит из ближайшего цикла или switch — break;
1993     Ветка EDataflowVectorFieldOperationType::Dataflow_VectorFieldFalloffType_Add
1994       Цикл — for (int32 Idx = 0; Idx < InNumSamplePositions; ++Idx)
1996         Записывает в OutNewFieldVectorResult[Idx] значение (*InFieldVectorLeft)[Idx] + (*InFieldVectorRight)[Idx]
1998       Выходит из ближайшего цикла или switch — break;
1999     Ветка EDataflowVectorFieldOperationType::Dataflow_VectorFieldFalloffType_Substract
2000       Если (!bSwapVectorInputs)
2002         Цикл — for (int32 Idx = 0; Idx < InNumSamplePositions; ++Idx)
2004           Записывает в OutNewFieldVectorResult[Idx] значение (*InFieldVectorLeft)[Idx] - (*InFieldVectorRight)[Idx]
2007       Иначе
2009         Цикл — for (int32 Idx = 0; Idx < InNumSamplePositions; ++Idx)
2011           Записывает в OutNewFieldVectorResult[Idx] значение (*InFieldVectorRight)[Idx] - (*InFieldVectorLeft)[Idx]
2015       Выходит из ближайшего цикла или switch — break;
2016     Ветка EDataflowVectorFieldOperationType::Dataflow_VectorFieldFalloffType_CrossProduct
2017       Если (!bSwapVectorInputs)
2019         Цикл — for (int32 Idx = 0; Idx < InNumSamplePositions; ++Idx)
2021           Записывает в OutNewFieldVectorResult[Idx] значение (*InFieldVectorLeft)[Idx] ^ (*InFieldVectorRight)[Idx]
2024       Иначе
2026         Цикл — for (int32 Idx = 0; Idx < InNumSamplePositions; ++Idx)
2028           Записывает в OutNewFieldVectorResult[Idx] значение (*InFieldVectorRight)[Idx] ^ (*InFieldVectorLeft)[Idx]
2032       Выходит из ближайшего цикла или switch — break;
2035 Иначе
2035   Если (InFieldVectorLeft != nullptr)
2037     Цикл — for (int32 Idx = 0; Idx < InNumSamplePositions; ++Idx)
2039       Записывает в OutNewFieldVectorResult[Idx] значение (*InFieldVectorLeft)[Idx]
2042   Иначе
2042     Если (InFieldVectorRight != nullptr)
2044       Цикл — for (int32 Idx = 0; Idx < InNumSamplePositions; ++Idx)
2046         Записывает в OutNewFieldVectorResult[Idx] значение (*InFieldVectorRight)[Idx]
2050 Если (InFieldFloat != nullptr)
2052   Цикл — for (int32 Idx = 0; Idx < InNumSamplePositions; ++Idx)
2054     Обновляет OutNewFieldVectorResult[Idx] операцией *= с (*InFieldFloat)[Idx]
2058 Если (InMagnitude != 1.0)
2060   Цикл — for (int32 Idx = 0; Idx < InNumSamplePositions; ++Idx)
2062     Обновляет OutNewFieldVectorResult[Idx] операцией *= с InMagnitude
```

<a id="sym-247885"></a>

## FSumVectorFieldDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionFieldNodes.cpp, строка 2067 · function

```
void FSumVectorFieldDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 2067–2453

```
2069 Если (Out->IsA<TArray<FVector>>(&FieldVectorResult) || Out->IsA<TArray<int32>>(&FieldRemap))
2072   Объявляет — const TArray<float>& InFieldFloat = GetValue<TArray<float>>(Context, &FieldFloat);
2073   Объявляет — const TArray<int32>& InFieldFloatRemap = GetValue<TArray<int32>>(Context, &FieldFloatRemap);
2074   Объявляет — const TArray<FVector>& InFieldVectorLeft = GetValue<TArray<FVector>>(Context, &FieldVectorLeft);
2075   Объявляет — const TArray<int32>& InFieldRemapLeft = GetValue<TArray<int32>>(Context, &FieldRemapLeft);
2076   Объявляет — const TArray<FVector>& InFieldVectorRight = GetValue<TArray<FVector>>(Context, &FieldVectorRight);
2077   Объявляет — const TArray<int32>& InFieldRemapRight = GetValue<TArray<int32>>(Context, &FieldRemapRight);
2079   Объявляет — const int32 NumFieldFloat = InFieldFloat.Num();
2080   Объявляет — const int32 NumFieldFloatRemap = InFieldFloatRemap.Num();
2081   Объявляет — const int32 NumFieldVectorLeft = InFieldVectorLeft.Num();
2082   Объявляет — const int32 NumFieldRemapLeft = InFieldRemapLeft.Num();
2083   Объявляет — const int32 NumFieldVectorRight = InFieldVectorRight.Num();
2084   Объявляет — const int32 NumFieldRemapRight = InFieldRemapRight.Num();
2086   Объявляет — const bool IsFieldFloatConnected = IsConnected<TArray<float>>(&FieldFloat);
2087   Объявляет — const bool IsFieldFloatRemapConnected = IsConnected<TArray<int32>>(&FieldFloatRemap);
2088   Объявляет — const bool IsFieldVectorLeftConnected = IsConnected<TArray<FVector>>(&FieldVectorLeft);
2089   Объявляет — const bool IsFieldRemapLeftConnected = IsConnected<TArray<int32>>(&FieldRemapLeft);
2090   Объявляет — const bool IsFieldVectorRightConnected = IsConnected<TArray<FVector>>(&FieldVectorRight);
2091   Объявляет — const bool IsFieldRemapRightConnected = IsConnected<TArray<int32>>(&FieldRemapRight);
2093   Объявляет — TArray<FVector> NewFieldVectorResult;
2095   Если (IsFieldFloatConnected && IsFieldVectorLeftConnected && !IsFieldVectorRightConnected)
2099     Если (IsFieldFloatRemapConnected && IsFieldRemapLeftConnected)
2101       Если (NumFieldFloat == NumFieldFloatRemap && NumFieldVectorLeft == NumFieldRemapLeft)
2104         Объявляет — int32 NewArraySize = FMath::Max(NumFieldFloat, NumFieldVectorLeft);
2106         Вызывает NewFieldVectorResult.Init(FVector(0.f), NewArraySize)
2108         Объявляет — TArray<int32> NewRemapArray;
2109         Вызывает NewRemapArray.Init(false, NewArraySize)
2111         Объявляет — TArray<float> NewFloatArray;
2112         Объявляет — TArray<FVector> NewVectorArrayLeft;
2113         Вызывает NewFloatArray.Init(false, NewArraySize)
2114         Вызывает NewVectorArrayLeft.Init(FVector(0.f), NewArraySize)
2116         Объявляет — int32 NewSampleCount = 0;
2118         Цикл — for (int32 IndexLeft = 0; IndexLeft < NumFieldFloat; ++IndexLeft)
2120           Объявляет — int32 SampleIndex = InFieldFloatRemap[IndexLeft];
2122           Если (InFieldRemapLeft.Contains(SampleIndex))
2124             Объявляет — int32 IndexRight = InFieldRemapLeft.Find(SampleIndex);
2126             Записывает в NewRemapArray[NewSampleCount] значение SampleIndex
2128             Записывает в NewFloatArray[NewSampleCount] значение InFieldFloat[IndexLeft]
2129             Записывает в NewVectorArrayLeft[NewSampleCount] значение InFieldVectorLeft[IndexRight]
2131             Операция — NewSampleCount++
2135         Вызывает NewRemapArray.SetNum(NewSampleCount, EAllowShrinking::Yes)
2136         Вызывает NewFloatArray.SetNum(NewSampleCount, EAllowShrinking::Yes)
2137         Вызывает NewVectorArrayLeft.SetNum(NewSampleCount, EAllowShrinking::Yes)
2138         Вызывает NewFieldVectorResult.SetNum(NewSampleCount, EAllowShrinking::Yes)
2140         Вызывает SumVectorEvaluate(&NewFloatArray, &NewVectorArrayLeft, nullptr, NewFieldVectorResult, NewSampleCount, Operation, Magnitude, bSwapVectorInputs)
2149         Вызывает SetValue<TArray<FVector>>(Context, MoveTemp(NewFieldVectorResult), &FieldVectorResult)
2150         Вызывает SetValue<TArray<int32>>(Context, MoveTemp(NewRemapArray), &FieldRemap)
2152         Завершает вызов без значения
2158     Иначе
2160       Если (NumFieldFloat == NumFieldVectorLeft)
2162         Объявляет — const int32 NumSamplePositions = NumFieldFloat;
2164         Вызывает NewFieldVectorResult.Init(FVector(0.f), NumSamplePositions)
2166         Вызывает SumVectorEvaluate(&InFieldFloat, &InFieldVectorLeft, nullptr, NewFieldVectorResult, NumSamplePositions, Operation, Magnitude, bSwapVectorInputs)
2175         Вызывает SetValue<TArray<FVector>>(Context, MoveTemp(NewFieldVectorResult), &FieldVectorResult)
2176         Вызывает SetValue<TArray<int32>>(Context, TArray<int32>(), &FieldRemap)
2178         Завершает вызов без значения
2182   Иначе
2182     Если (IsFieldFloatConnected && !IsFieldVectorLeftConnected && IsFieldVectorRightConnected)
2186       Если (IsFieldFloatRemapConnected && IsFieldRemapRightConnected)
2188         Если (NumFieldFloat == NumFieldFloatRemap && NumFieldVectorRight == NumFieldRemapRight)
2191           Объявляет — int32 NewArraySize = FMath::Max(NumFieldFloat, NumFieldVectorRight);
2193           Вызывает NewFieldVectorResult.Init(FVector(0.f), NewArraySize)
2195           Объявляет — TArray<int32> NewRemapArray;
2196           Вызывает NewRemapArray.Init(false, NewArraySize)
2198           Объявляет — TArray<float> NewFloatArray;
2199           Объявляет — TArray<FVector> NewVectorArrayRight;
2200           Вызывает NewFloatArray.Init(false, NewArraySize)
2201           Вызывает NewVectorArrayRight.Init(FVector(0.f), NewArraySize)
2203           Объявляет — int32 NewSampleCount = 0;
2205           Цикл — for (int32 IndexLeft = 0; IndexLeft < NumFieldFloat; ++IndexLeft)
2207             Объявляет — int32 SampleIndex = InFieldFloatRemap[IndexLeft];
2209             Если (InFieldRemapRight.Contains(SampleIndex))
2211               Объявляет — int32 IndexRight = InFieldRemapRight.Find(SampleIndex);
2213               Записывает в NewRemapArray[NewSampleCount] значение SampleIndex
2215               Записывает в NewFloatArray[NewSampleCount] значение InFieldFloat[IndexLeft]
2216               Записывает в NewVectorArrayRight[NewSampleCount] значение InFieldVectorRight[IndexRight]
2218               Операция — NewSampleCount++
2222           Вызывает NewRemapArray.SetNum(NewSampleCount, EAllowShrinking::Yes)
2223           Вызывает NewFloatArray.SetNum(NewSampleCount, EAllowShrinking::Yes)
2224           Вызывает NewVectorArrayRight.SetNum(NewSampleCount, EAllowShrinking::Yes)
2225           Вызывает NewFieldVectorResult.SetNum(NewSampleCount, EAllowShrinking::Yes)
2227           Вызывает SumVectorEvaluate(&NewFloatArray, nullptr, &NewVectorArrayRight, NewFieldVectorResult, NewSampleCount, Operation, Magnitude, bSwapVectorInputs)
2236           Вызывает SetValue<TArray<FVector>>(Context, MoveTemp(NewFieldVectorResult), &FieldVectorResult)
2237           Вызывает SetValue<TArray<int32>>(Context, MoveTemp(NewRemapArray), &FieldRemap)
2239           Завершает вызов без значения
2245       Иначе
2247         Если (NumFieldFloat == NumFieldVectorRight)
2249           Объявляет — const int32 NumSamplePositions = NumFieldFloat;
2251           Вызывает NewFieldVectorResult.Init(FVector(0.f), NumSamplePositions)
2253           Вызывает SumVectorEvaluate(&InFieldFloat, nullptr, &InFieldVectorRight, NewFieldVectorResult, NumSamplePositions, Operation, Magnitude, bSwapVectorInputs)
2262           Вызывает SetValue<TArray<FVector>>(Context, MoveTemp(NewFieldVectorResult), &FieldVectorResult)
2263           Вызывает SetValue<TArray<int32>>(Context, TArray<int32>(), &FieldRemap)
2265           Завершает вызов без значения
2269     Иначе
2269       Если (!IsFieldFloatConnected && IsFieldVectorLeftConnected && IsFieldVectorRightConnected)
2273         Если (IsFieldRemapLeftConnected && IsFieldRemapRightConnected)
2275           Если (NumFieldVectorLeft == NumFieldRemapLeft && NumFieldVectorRight == NumFieldRemapRight)
2278             Объявляет — int32 NewArraySize = FMath::Max(NumFieldVectorLeft, NumFieldVectorRight);
2280             Вызывает NewFieldVectorResult.Init(FVector(0.f), NewArraySize)
2282             Объявляет — TArray<int32> NewRemapArray;
2283             Вызывает NewRemapArray.Init(false, NewArraySize)
2285             Объявляет — TArray<FVector> NewVectorArrayLeft, NewVectorArrayRight;
2286             Вызывает NewVectorArrayLeft.Init(FVector(0.f), NewArraySize)
2287             Вызывает NewVectorArrayLeft.Init(FVector(0.f), NewArraySize)
2289             Объявляет — int32 NewSampleCount = 0;
2291             Цикл — for (int32 IndexLeft = 0; IndexLeft < NumFieldVectorLeft; ++IndexLeft)
2293               Объявляет — int32 SampleIndex = InFieldRemapLeft[IndexLeft];
2295               Если (InFieldRemapRight.Contains(SampleIndex))
2297                 Объявляет — int32 IndexRight = InFieldRemapRight.Find(SampleIndex);
2299                 Записывает в NewRemapArray[NewSampleCount] значение SampleIndex
2301                 Записывает в NewVectorArrayLeft[NewSampleCount] значение InFieldVectorLeft[IndexLeft]
2302                 Записывает в NewVectorArrayRight[NewSampleCount] значение InFieldVectorRight[IndexRight]
2304                 Операция — NewSampleCount++
2308             Вызывает NewRemapArray.SetNum(NewSampleCount, EAllowShrinking::Yes)
2309             Вызывает NewVectorArrayLeft.SetNum(NewSampleCount, EAllowShrinking::Yes)
2310             Вызывает NewVectorArrayRight.SetNum(NewSampleCount, EAllowShrinking::Yes)
2311             Вызывает NewFieldVectorResult.SetNum(NewSampleCount, EAllowShrinking::Yes)
2313             Вызывает SumVectorEvaluate(nullptr, &NewVectorArrayLeft, &NewVectorArrayRight, NewFieldVectorResult, NewSampleCount, Operation, Magnitude, bSwapVectorInputs)
2322             Вызывает SetValue<TArray<FVector>>(Context, MoveTemp(NewFieldVectorResult), &FieldVectorResult)
2323             Вызывает SetValue<TArray<int32>>(Context, MoveTemp(NewRemapArray), &FieldRemap)
2325             Завершает вызов без значения
2331         Иначе
2333           Если (NumFieldVectorLeft == NumFieldVectorRight)
2335             Объявляет — const int32 NumSamplePositions = NumFieldVectorLeft;
2337             Вызывает NewFieldVectorResult.Init(FVector(0.f), NumSamplePositions)
2339             Вызывает SumVectorEvaluate(nullptr, &InFieldVectorLeft, &InFieldVectorRight, NewFieldVectorResult, NumSamplePositions, Operation, Magnitude, bSwapVectorInputs)
2348             Вызывает SetValue<TArray<FVector>>(Context, MoveTemp(NewFieldVectorResult), &FieldVectorResult)
2349             Вызывает SetValue<TArray<int32>>(Context, TArray<int32>(), &FieldRemap)
2351             Завершает вызов без значения
2355       Иначе
2355         Если (IsFieldFloatConnected && IsFieldVectorLeftConnected && IsFieldVectorRightConnected)
2359           Если (IsFieldFloatRemapConnected && IsFieldRemapLeftConnected && IsFieldRemapRightConnected)
2361             Если (NumFieldFloat == NumFieldFloatRemap && NumFieldVectorLeft == NumFieldRemapLeft && NumFieldVectorRight == NumFieldRemapRight)
2365               Объявляет — int32 NewArraySize = FMath::Max3(NumFieldFloat, NumFieldVectorLeft, NumFieldVectorRight);
2367               Вызывает NewFieldVectorResult.Init(FVector(0.f), NewArraySize)
2369               Объявляет — TArray<int32> NewRemapArray;
2370               Вызывает NewRemapArray.Init(false, NewArraySize)
2372               Объявляет — TArray<float> NewFloatArray;
2373               Объявляет — TArray<FVector> NewVectorArrayLeft, NewVectorArrayRight;
2374               Вызывает NewFloatArray.Init(false, NewArraySize)
2375               Вызывает NewVectorArrayLeft.Init(FVector(0.f), NewArraySize)
2376               Вызывает NewVectorArrayRight.Init(FVector(0.f), NewArraySize)
2378               Объявляет — int32 NewSampleCount = 0;
2380               Цикл — for (int32 IndexLeft = 0; IndexLeft < NumFieldFloat; ++IndexLeft)
2382                 Объявляет — int32 SampleIndex = InFieldFloatRemap[IndexLeft];
2384                 Если (InFieldRemapLeft.Contains(SampleIndex) && InFieldRemapRight.Contains(SampleIndex))
2387                   Объявляет — int32 IndexRight1 = InFieldRemapLeft.Find(SampleIndex);
2388                   Объявляет — int32 IndexRight2 = InFieldRemapRight.Find(SampleIndex);
2390                   Записывает в NewRemapArray[NewSampleCount] значение SampleIndex
2392                   Записывает в NewFloatArray[NewSampleCount] значение InFieldFloat[IndexLeft]
2393                   Записывает в NewVectorArrayLeft[NewSampleCount] значение InFieldVectorLeft[IndexRight1]
2394                   Записывает в NewVectorArrayRight[NewSampleCount] значение InFieldVectorRight[IndexRight2]
2396                   Операция — NewSampleCount++
2400               Вызывает NewRemapArray.SetNum(NewSampleCount, EAllowShrinking::Yes)
2401               Вызывает NewFloatArray.SetNum(NewSampleCount, EAllowShrinking::Yes)
2402               Вызывает NewVectorArrayLeft.SetNum(NewSampleCount, EAllowShrinking::Yes)
2403               Вызывает NewVectorArrayRight.SetNum(NewSampleCount, EAllowShrinking::Yes)
2404               Вызывает NewFieldVectorResult.SetNum(NewSampleCount, EAllowShrinking::Yes)
2406               Вызывает SumVectorEvaluate(&NewFloatArray, &NewVectorArrayLeft, &NewVectorArrayRight, NewFieldVectorResult, NewSampleCount, Operation, Magnitude, bSwapVectorInputs)
2415               Вызывает SetValue<TArray<FVector>>(Context, MoveTemp(NewFieldVectorResult), &FieldVectorResult)
2416               Вызывает SetValue<TArray<int32>>(Context, MoveTemp(NewRemapArray), &FieldRemap)
2418               Завершает вызов без значения
2424           Иначе
2426             Если (NumFieldFloat == NumFieldVectorLeft && NumFieldFloat == NumFieldVectorRight)
2429               Объявляет — const int32 NumSamplePositions = NumFieldFloat;
2431               Вызывает NewFieldVectorResult.Init(FVector(0.f), NumSamplePositions)
2433               Вызывает SumVectorEvaluate(&InFieldFloat, &InFieldVectorLeft, &InFieldVectorRight, NewFieldVectorResult, NumSamplePositions, Operation, Magnitude, bSwapVectorInputs)
2442               Вызывает SetValue<TArray<FVector>>(Context, MoveTemp(NewFieldVectorResult), &FieldVectorResult)
2443               Вызывает SetValue<TArray<int32>>(Context, TArray<int32>(), &FieldRemap)
2445               Завершает вызов без значения
2450   Вызывает SetValue<TArray<FVector>>(Context, TArray<FVector>(), &FieldVectorResult)
2451   Вызывает SetValue<TArray<int32>>(Context, TArray<int32>(), &FieldRemap)
```

<a id="sym-247886"></a>

## FFieldMakeDenseFloatArrayDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionFieldNodes.cpp, строка 2457 · function

```
void FFieldMakeDenseFloatArrayDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 2457–2486

```
2459 Если (Out->IsA<TArray<float>>(&FieldFloatResult))
2461   Объявляет — const TArray<float>& InFieldFloatInput = GetValue<TArray<float>>(Context, &FieldFloatInput);
2462   Объявляет — const TArray<int32>& InFieldRemap = GetValue<TArray<int32>>(Context, &FieldRemap);
2463   Объявляет — const int32 InNumSamplePositions = GetValue<int32>(Context, &NumSamplePositions);
2465   Если (InFieldFloatInput.Num() == InFieldRemap.Num() && InNumSamplePositions > 0)
2467     Объявляет — TArray<float> NewFieldFloatOutput;
2468     Вызывает NewFieldFloatOutput.Init(Default, InNumSamplePositions)
2470     Цикл — for (int32 Idx = 0; Idx < InFieldRemap.Num(); ++Idx)
2472       Объявляет — int32 RemapIdx = InFieldRemap[Idx];
2473       Если (RemapIdx < InNumSamplePositions)
2475         Записывает в NewFieldFloatOutput[InFieldRemap[Idx]] значение InFieldFloatInput[Idx]
2479     Вызывает SetValue<TArray<float>>(Context, MoveTemp(NewFieldFloatOutput), &FieldFloatResult)
2481     Завершает вызов без значения
2484   Вызывает SetValue<TArray<float>>(Context, TArray<float>(), &FieldFloatResult)
```

<a id="sym-247887"></a>

## UE::Dataflow::GeometryCollectionFracturingNodes

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionFracturingNodes.cpp, строка 49 · function

```
void UE::Dataflow::GeometryCollectionFracturingNodes()
```

AST с фрагментами · строки 49–72

```
51 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FUniformScatterPointsDataflowNode)
52 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FUniformScatterPointsDataflowNode_v2)
53 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FRadialScatterPointsDataflowNode)
54 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FRadialScatterPointsDataflowNode_v2)
55 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FGridScatterPointsDataflowNode)
56 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FClusterScatterPointsDataflowNode)
57 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FVoronoiFractureDataflowNode)
58 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FVoronoiFractureDataflowNode_v2)
59 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FPlaneCutterDataflowNode)
60 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FPlaneCutterDataflowNode_v2)
61 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FExplodedViewDataflowNode)
62 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FSliceCutterDataflowNode)
63 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FBrickCutterDataflowNode)
64 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FMeshCutterDataflowNode)
65 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FUniformFractureDataflowNode)
66 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FVisualizeFractureDataflowNode)
67 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FTransformPointsDataflowNode)
68 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FAppendPointsDataflowNode)
```

<a id="sym-247888"></a>

## FClusterScatterPointsDataflowNode::FClusterScatterPointsDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionFracturingNodes.cpp, строка 75 · function

```
FClusterScatterPointsDataflowNode::FClusterScatterPointsDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 75–90

```
76 Инициализирует — : FDataflowNode(InParam, InGuid)
78 Вызывает RegisterInputConnection(&BoundingBox)
80 Вызывает RegisterInputConnection(&NumberClustersMin).SetCanHidePin(true).SetPinIsHidden(true)
81 Вызывает RegisterInputConnection(&NumberClustersMax).SetCanHidePin(true).SetPinIsHidden(true)
82 Вызывает RegisterInputConnection(&PointsPerClusterMin).SetCanHidePin(true).SetPinIsHidden(true)
83 Вызывает RegisterInputConnection(&PointsPerClusterMax).SetCanHidePin(true).SetPinIsHidden(true)
84 Вызывает RegisterInputConnection(&ClusterRadiusFractionMin).SetCanHidePin(true).SetPinIsHidden(true)
85 Вызывает RegisterInputConnection(&ClusterRadiusFractionMax).SetCanHidePin(true).SetPinIsHidden(true)
86 Вызывает RegisterInputConnection(&ClusterRadiusOffset).SetCanHidePin(true).SetPinIsHidden(true)
87 Вызывает RegisterInputConnection(&RandomSeed).SetCanHidePin(true).SetPinIsHidden(true)
89 Вызывает RegisterOutputConnection(&Points)
```

<a id="sym-247889"></a>

## FClusterScatterPointsDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionFracturingNodes.cpp, строка 92 · function

```
void FClusterScatterPointsDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 92–146

```
94 Если (Out->IsA(&Points))
96   Объявляет — const FBox& Bounds = GetValue<FBox>(Context, &BoundingBox);
97   Если (Bounds.GetVolume() > 0.f)
99     Объявляет — FRandomStream RandStream(GetValue(Context, &RandomSeed));
101     Объявляет — const int32 InNumberClustersMin = FMath::Max(1, GetValue(Context, &NumberClustersMin));
102     Объявляет — const int32 InNumberClustersMax = FMath::Max(InNumberClustersMin, GetValue(Context, &NumberClustersMax));
103     Объявляет — const int32 ClusterCount = RandStream.RandRange(InNumberClustersMin, InNumberClustersMax);
104     Объявляет — const FVector Extent(Bounds.Max - Bounds.Min);
106     Объявляет — TArray<FVector> ClusterCenters;
107     Вызывает ClusterCenters.Reserve(ClusterCount)
108     Цикл — for (int32 ClusterIdx = 0; ClusterIdx < ClusterCount; ++ClusterIdx)
110       Вызывает ClusterCenters.Emplace(Bounds.Min + FVector(RandStream.FRand(), RandStream.FRand(), RandStream.FRand()) * Extent)
115     Объявляет — const int32 InPointsPerClusterMin = FMath::Max(0, GetValue(Context, &PointsPerClusterMin));
116     Объявляет — const int32 InPointsPerClusterMax = FMath::Max(InPointsPerClusterMin, GetValue(Context, &PointsPerClusterMax));
117     Объявляет — const double InClusterRadiusOffset = (double)GetValue(Context, &ClusterRadiusOffset);
118     Объявляет — const double InClusterRadiusFractionMin = FMath::Max(0, (double)GetValue(Context, &ClusterRadiusFractionMin));
119     Объявляет — const double InClusterRadiusFractionMax = FMath::Max(InClusterRadiusFractionMin, (double)GetValue(Context, &ClusterRadiusFractionMax));
120     Объявляет — const double BoundsSize = Bounds.GetExtent().GetAbsMax();
122     Объявляет — TArray<FVector> NewPoints;
123     Вызывает NewPoints.Reserve(ClusterCount * FMath::CeilToInt32(double(InPointsPerClusterMin + InPointsPerClusterMax) * .5))
124     Цикл — for (int32 CenterIdx = 0; CenterIdx < ClusterCenters.Num(); ++CenterIdx)
126       Объявляет — const int32 SubPointCount = RandStream.RandRange(InPointsPerClusterMin, InPointsPerClusterMax);
128       Цикл — for (int32 SubPointIdx = 0; SubPointIdx < SubPointCount; ++SubPointIdx)
130         Объявляет — FVector V(RandStream.VRand());
131         Вызывает V.Normalize()
132         Обновляет V операцией *= с InClusterRadiusOffset + (RandStream.FRandRange(InClusterRadiusFractionMin, InClusterRadiusFractionMax) * BoundsSize)
133         Обновляет V операцией += с ClusterCenters[CenterIdx]
134         Вызывает NewPoints.Emplace(V)
138     Вызывает SetValue(Context, MoveTemp(NewPoints), &Points)
140   Иначе
143     Вызывает SetValue(Context, TArray<FVector>(), &Points)
```

<a id="sym-247890"></a>

## FUniformScatterPointsDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionFracturingNodes.cpp, строка 148 · function

```
void FUniformScatterPointsDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 148–175

```
150 Если (Out->IsA<TArray<FVector>>(&Points))
152   Объявляет — const FBox& BBox = GetValue<FBox>(Context, &BoundingBox);
153   Если (BBox.GetVolume() > 0.f)
155     Объявляет — FRandomStream RandStream(GetValue<float>(Context, &RandomSeed));
157     Объявляет — const FVector Extent(BBox.Max - BBox.Min);
158     Объявляет — const int32 NumPoints = RandStream.RandRange(GetValue<int32>(Context, &MinNumberOfPoints), GetValue<int32>(Context, &MaxNumberOfPoints));
160     Объявляет — TArray<FVector> PointsArr;
161     Вызывает PointsArr.Reserve(NumPoints)
162     Цикл — for (int32 Idx = 0; Idx < NumPoints; ++Idx)
164       Вызывает PointsArr.Emplace(BBox.Min + FVector(RandStream.FRand(), RandStream.FRand(), RandStream.FRand()) * Extent)
167     Вызывает SetValue(Context, MoveTemp(PointsArr), &Points)
169   Иначе
172     Вызывает SetValue(Context, TArray<FVector>(), &Points)
```

<a id="sym-247891"></a>

## FUniformScatterPointsDataflowNode_v2::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionFracturingNodes.cpp, строка 177 · function

```
void FUniformScatterPointsDataflowNode_v2::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 177–204

```
179 Если (Out->IsA<TArray<FVector>>(&Points))
181   Объявляет — const FBox& BBox = GetValue<FBox>(Context, &BoundingBox);
182   Если (BBox.GetVolume() > 0.f)
184     Объявляет — FRandomStream RandStream(GetValue<int32>(Context, &RandomSeed));
186     Объявляет — const FVector Extent(BBox.Max - BBox.Min);
187     Объявляет — const int32 NumPoints = RandStream.RandRange(GetValue<int32>(Context, &MinNumberOfPoints), GetValue<int32>(Context, &MaxNumberOfPoints));
189     Объявляет — TArray<FVector> PointsArr;
190     Вызывает PointsArr.Reserve(NumPoints)
191     Цикл — for (int32 Idx = 0; Idx < NumPoints; ++Idx)
193       Вызывает PointsArr.Emplace(BBox.Min + FVector(RandStream.FRand(), RandStream.FRand(), RandStream.FRand()) * Extent)
196     Вызывает SetValue(Context, MoveTemp(PointsArr), &Points)
198   Иначе
201     Вызывает SetValue(Context, TArray<FVector>(), &Points)
```

<a id="sym-247892"></a>

## FRadialScatterPointsDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionFracturingNodes.cpp, строка 206 · function

```
void FRadialScatterPointsDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 206–234

```
208 Если (Out->IsA<TArray<FVector>>(&Points))
210   Объявляет — const FVector::FReal RadialStep = GetValue<float>(Context, &Radius) / GetValue<int32>(Context, &RadialSteps);
211   Объявляет — const FVector::FReal AngularStep = 2 * PI / GetValue<int32>(Context, &AngularSteps);
213   Объявляет — FRandomStream RandStream(GetValue<float>(Context, &RandomSeed));
214   Объявляет — FVector UpVector(GetValue<FVector>(Context, &Normal));
215   Вызывает UpVector.Normalize()
216   Объявляет — FVector BasisX, BasisY;
217   Вызывает UpVector.FindBestAxisVectors(BasisX, BasisY)
219   Объявляет — TArray<FVector> PointsArr;
221   Объявляет — FVector::FReal Len = RadialStep * .5;
222   Цикл — for (int32 ii = 0; ii < GetValue<int32>(Context, &RadialSteps); ++ii, Len += RadialStep)
224     Объявляет — FVector::FReal Angle = FMath::DegreesToRadians(GetValue<float>(Context, &AngleOffset));
225     Цикл — for (int32 kk = 0; kk < AngularSteps; ++kk, Angle += AngularStep)
227       Объявляет — FVector RotatingOffset = Len * (FMath::Cos(Angle) * BasisX + FMath::Sin(Angle) * BasisY);
228       Вызывает PointsArr.Emplace(GetValue<FVector>(Context, &Center) + RotatingOffset + (RandStream.VRand() * RandStream.FRand() * Variability))
232   Вызывает SetValue(Context, MoveTemp(PointsArr), &Points)
```

<a id="sym-247893"></a>

## FRadialScatterPointsDataflowNode_v2::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionFracturingNodes.cpp, строка 236 · function

```
void FRadialScatterPointsDataflowNode_v2::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 236–348

```
238 Если (Out->IsA<TArray<FVector>>(&Points))
240   Объявляет — const FBox InBoundingBox = GetValue<FBox>(Context, &BoundingBox);
241   Объявляет — const FVector InCenter = GetValue<FVector>(Context, &Center);
242   Объявляет — const FVector InNormal = GetValue<FVector>(Context, &Normal);
243   Объявляет — const int32 InRandomSeed = GetValue<int32>(Context, &RandomSeed);
244   Объявляет — const int32 InAngularSteps = GetValue<int32>(Context, &AngularSteps);
245   Объявляет — const float InAngleOffset = GetValue<float>(Context, &AngleOffset);
246   Объявляет — const float InAngularNoise = GetValue<float>(Context, &AngularNoise);
247   Объявляет — const float InRadius = GetValue<float>(Context, &Radius);
248   Объявляет — const int32 InRadialSteps = GetValue<int32>(Context, &RadialSteps);
249   Объявляет — const float InRadialStepExponent = GetValue<float>(Context, &RadialStepExponent);
250   Объявляет — const float InRadialMinStep = GetValue<float>(Context, &RadialMinStep);
251   Объявляет — const float InRadialNoise = GetValue<float>(Context, &RadialNoise);
252   Объявляет — const float InRadialVariability = GetValue<float>(Context, &RadialVariability);
253   Объявляет — const float InAngularVariability = GetValue<float>(Context, &AngularVariability);
254   Объявляет — const float InAxialVariability = GetValue<float>(Context, &AxialVariability);
256   Объявляет — TArray<FVector> PointsArr;
258   Объявляет — const FVector::FReal AngularStep = 2 * PI / InAngularSteps;
260   Объявляет — FVector CenterVal(InBoundingBox.GetCenter() + InCenter);
262   Объявляет — FRandomStream RandStream(InRandomSeed);
263   Объявляет — FVector UpVector(InNormal);
264   Вызывает UpVector.Normalize()
265   Объявляет — FVector BasisX, BasisY;
266   Вызывает UpVector.FindBestAxisVectors(BasisX, BasisY)
269   Объявляет — TArray<FVector::FReal> AngleStepOffsets;
270   Вызывает AngleStepOffsets.SetNumUninitialized(InAngularSteps)
271   Цикл — for (int32 AngleIdx = 0; AngleIdx < InAngularSteps; ++AngleIdx)
273     Записывает в AngleStepOffsets[AngleIdx] значение FMath::DegreesToRadians(RandStream.FRandRange(-1, 1) * InAngularNoise)
277   Объявляет — TArray<FVector::FReal> RadialPositions;
278   Вызывает RadialPositions.SetNumUninitialized(InRadialSteps)
279   Объявляет — FVector::FReal StepOffset = 0;
280   Цикл — for (int32 RadIdx = 0; RadIdx < InRadialSteps; ++RadIdx)
282     Объявляет — FVector::FReal RadialPos = FMath::Pow(RadIdx + 1, InRadialStepExponent) + StepOffset;
283     Если (RadIdx == 0)
288       Обновляет RadialPos операцией *= с .5
289       Записывает в StepOffset значение -RadialPos
292     Записывает в RadialPositions[RadIdx] значение RadialPos
295   Объявляет — FVector::FReal RadialPosNorm = InRadius / RadialPositions.Last();
296   Перебор — for (FVector::FReal& RadialPos : RadialPositions)
298     Записывает в RadialPos значение RadialPos * RadialPosNorm
301   Цикл — for (int32 RadIdx = 0; RadIdx < InRadialSteps; ++RadIdx)
303     Объявляет — FVector::FReal& RadialPos = RadialPositions[RadIdx];
305     Обновляет RadialPos операцией += с RandStream.FRandRange(-FMath::Min(RadialPos, InRadialNoise), InRadialNoise)
308   Вызывает RadialPositions.Sort()
310   Объявляет — FVector::FReal LastRadialPos = 0;
311   Цикл — for (int32 RadIdx = 0; RadIdx < InRadialSteps; ++RadIdx)
313     Объявляет — FVector::FReal MinStep = InRadialMinStep;
314     Если (RadIdx == 0)
316       Обновляет MinStep операцией *= с .5
318     Если (RadialPositions[RadIdx] - LastRadialPos < MinStep)
320       Записывает в RadialPositions[RadIdx] значение LastRadialPos + MinStep
322     Записывает в LastRadialPos значение RadialPositions[RadIdx]
327   Объявляет — float MinRadialVariability = InRadius > 1.f ? .0001f : 0.f;
328   Объявляет — float UseRadialVariability = FMath::Max(MinRadialVariability, InRadialVariability);
331   Цикл — for (int32 ii = 0; ii < InRadialSteps; ++ii)
333     Объявляет — FVector::FReal Len = RadialPositions[ii];
334     Объявляет — FVector::FReal Angle = FMath::DegreesToRadians(InAngleOffset);
335     Цикл — for (int32 kk = 0; kk < InAngularSteps; ++kk, Angle += AngularStep)
338       Объявляет — FVector::FReal UseAngle = Angle + AngleStepOffsets[kk] + FMath::DegreesToRadians(RandStream.FRand() * InAngularVariability);
340       Объявляет — FVector::FReal UseRadius = Len + FVector::FReal(RandStream.FRand() * UseRadialVariability);
341       Объявляет — FVector RotatingOffset = UseRadius * (FMath::Cos(UseAngle) * BasisX + FMath::Sin(UseAngle) * BasisY);
342       Вызывает PointsArr.Emplace(CenterVal + RotatingOffset + UpVector * (RandStream.FRandRange(-1, 1) * InAxialVariability))
346   Вызывает SetValue(Context, MoveTemp(PointsArr), &Points)
```

<a id="sym-247894"></a>

## FGridScatterPointsDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionFracturingNodes.cpp, строка 350 · function

```
void FGridScatterPointsDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 350–407

```
352 Если (Out->IsA<TArray<FVector>>(&Points))
354   Объявляет — const FBox& BBox = GetValue<FBox>(Context, &BoundingBox);
355   Если (BBox.GetVolume() > 0.f)
357     Объявляет — const FVector Extent(BBox.Max - BBox.Min);
360     Объявляет — constexpr int32 MaxPointsPerDim = 200;
361     Объявляет — const int32 NumPointsInX = FMath::Clamp(GetValue<int32>(Context, &NumberOfPointsInX), 0, MaxPointsPerDim);
362     Объявляет — const int32 NumPointsInY = FMath::Clamp(GetValue<int32>(Context, &NumberOfPointsInY), 0, MaxPointsPerDim);
363     Объявляет — const int32 NumPointsInZ = FMath::Clamp(GetValue<int32>(Context, &NumberOfPointsInZ), 0, MaxPointsPerDim);
365     Если (NumPointsInX >= 1 && NumPointsInY >= 1 && NumPointsInZ >= 1)
367       Объявляет — const int32 NumPoints = NumPointsInX * NumPointsInY * NumPointsInZ;
368       Объявляет — const float dX = Extent.X / (float)NumPointsInX;
369       Объявляет — const float dY = Extent.Y / (float)NumPointsInY;
370       Объявляет — const float dZ = Extent.Z / (float)NumPointsInZ;
372       Объявляет — FRandomStream RandStream(GetValue<int32>(Context, &RandomSeed));
374       Объявляет — TArray<FVector> PointsArr;
375       Вызывает PointsArr.Reserve(NumPoints)
376       Цикл — for (int32 Idx_X = 0; Idx_X < NumPointsInX; ++Idx_X)
378         Цикл — for (int32 Idx_Y = 0; Idx_Y < NumPointsInY; ++Idx_Y)
380           Цикл — for (int32 Idx_Z = 0; Idx_Z < NumPointsInZ; ++Idx_Z)
382             Объявляет — FVector RandomDisplacement = FVector(RandStream.FRandRange(-1.f, 1.f) * GetValue<float>(Context, &MaxRandomDisplacementX), RandStream.FRandRange(-1.f, 1.f) * GetValue<float>(Context, &MaxRandomDisplacementY), RandStream.FRandRange(-1.f, 1.f) * GetValue<float>(Context, &MaxRandomDisplacementZ));
386             Вызывает PointsArr.Emplace(BBox.Min.X + 0.5f * dX + (float)Idx_X * dX + RandomDisplacement.X, BBox.Min.Y + 0.5f * dY + (float)Idx_Y * dY + RandomDisplacement.Y, BBox.Min.Z + 0.5f * dZ + (float)Idx_Z * dZ + RandomDisplacement.Z)
393       Вызывает SetValue(Context, MoveTemp(PointsArr), &Points)
395     Иначе
398       Вызывает SetValue(Context, TArray<FVector>(), &Points)
401   Иначе
404     Вызывает SetValue(Context, TArray<FVector>(), &Points)
```

<a id="sym-247895"></a>

## FTransformPointsDataflowNode::FTransformPointsDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionFracturingNodes.cpp, строка 411 · function

```
FTransformPointsDataflowNode::FTransformPointsDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 411–417

```
412 Инициализирует — : FDataflowNode(InParam, InGuid)
414 Вызывает RegisterInputConnection(&Points)
415 Вызывает RegisterInputConnection(&Transform)
416 Вызывает RegisterOutputConnection(&Points, &Points)
```

<a id="sym-247896"></a>

## FTransformPointsDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionFracturingNodes.cpp, строка 419 · function

```
void FTransformPointsDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 419–431

```
421 Если (Out->IsA(&Points))
423   Объявляет — const FTransform& InTransform = GetValue(Context, &Transform);
424   Объявляет — TArray<FVector> OutPoints = GetValue(Context, &Points);
425   Перебор — for (FVector& Point : OutPoints)
427     Записывает в Point значение InTransform.TransformPosition(Point)
429   Вызывает SetValue(Context, MoveTemp(OutPoints), &Points)
```

<a id="sym-247897"></a>

## FAppendPointsDataflowNode::FAppendPointsDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionFracturingNodes.cpp, строка 435 · function

```
FAppendPointsDataflowNode::FAppendPointsDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 435–441

```
436 Инициализирует — : FDataflowNode(InParam, InGuid)
438 Вызывает RegisterInputConnection(&PointsA)
439 Вызывает RegisterInputConnection(&PointsB)
440 Вызывает RegisterOutputConnection(&Points, &PointsA)
```

<a id="sym-247898"></a>

## FAppendPointsDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionFracturingNodes.cpp, строка 443 · function

```
void FAppendPointsDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 443–454

```
445 Если (Out->IsA(&Points))
447   Объявляет — const TArray<FVector>& InPointsA = GetValue(Context, &PointsA);
448   Объявляет — const TArray<FVector>& InPointsB = GetValue(Context, &PointsB);
449   Объявляет — TArray<FVector> OutPoints;
450   Вызывает OutPoints.Append(InPointsA)
451   Вызывает OutPoints.Append(InPointsB)
452   Вызывает SetValue(Context, MoveTemp(OutPoints), &Points)
```

<a id="sym-247899"></a>

## FVoronoiFractureDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionFracturingNodes.cpp, строка 457 · function

```
void FVoronoiFractureDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 457–495

```
459 Если (Out->IsA<FManagedArrayCollection>(&Collection))
461   Объявляет — const FDataflowTransformSelection& InTransformSelection = GetValue<FDataflowTransformSelection>(Context, &TransformSelection);
463   Если (IsConnected<FDataflowTransformSelection>(&TransformSelection))
465     Если (InTransformSelection.AnySelected())
467       Объявляет — FManagedArrayCollection InCollection = GetValue<FManagedArrayCollection>(Context, &Collection);
469       Вызывает FFractureEngineFracturing::VoronoiFracture(InCollection, InTransformSelection, GetValue<TArray<FVector>>(Context, &Points), FTransform::Identity, (int32)GetValue<float>(Context, &RandomSeed), GetValue<float>(Context, &ChanceToFracture), true, GetValue<float>(Context, &Grout), GetValue<float>(Context, &Amplitude), GetValue<float>(Context, &Frequency), GetValue<float>(Context, &Persistence), GetValue<float>(Context, &Lacunarity), GetValue<int32>(Context, &OctaveNumber), GetValue<float>(Context, &PointSpacing), AddSamplesForCollision, GetValue<float>(Context, &CollisionSampleSpacing))
486       Вызывает SetValue(Context, MoveTemp(InCollection), &Collection)
488       Завершает вызов без значения
492   Объявляет — const FManagedArrayCollection& InCollection = GetValue<FManagedArrayCollection>(Context, &Collection);
493   Вызывает SetValue(Context, InCollection, &Collection)
```

<a id="sym-247900"></a>

## FVoronoiFractureDataflowNode_v2::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionFracturingNodes.cpp, строка 497 · function

```
void FVoronoiFractureDataflowNode_v2::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 497–583

```
499 Если (Out->IsA<FManagedArrayCollection>(&Collection) || Out->IsA<FDataflowTransformSelection>(&TransformSelection) || Out->IsA<FDataflowTransformSelection>(&NewGeometryTransformSelection))
503   Объявляет — FDataflowTransformSelection InTransformSelection = GetValue<FDataflowTransformSelection>(Context, &TransformSelection);
508   Если (!IsConnected<FDataflowTransformSelection>(&TransformSelection))
510     Объявляет — const FManagedArrayCollection& InCollection = GetValue<FManagedArrayCollection>(Context, &Collection);
512     Объявляет — GeometryCollection::Facades::FCollectionTransformSelectionFacade TransformSelectionFacade(InCollection);
513     Объявляет — const TArray<int32>& SelectionArr = TransformSelectionFacade.SelectAll();
515     Объявляет — FDataflowTransformSelection NewTransformSelection;
516     Вызывает NewTransformSelection.InitializeFromCollection(InCollection, false)
517     Вызывает NewTransformSelection.SetFromArray(SelectionArr)
519     Записывает в InTransformSelection значение NewTransformSelection
522   Если (InTransformSelection.AnySelected())
524     Объявляет — FManagedArrayCollection InCollection = GetValue<FManagedArrayCollection>(Context, &Collection);
526     Объявляет — int32 ResultGeometryIndex = FFractureEngineFracturing::VoronoiFracture(InCollection, InTransformSelection, GetValue<TArray<FVector>>(Context, &Points), GetValue<FTransform>(Context, &Transform), 0, // RandomSeed is not used in Voronoi fracture, it is used in the source point generation GetValue<float>(Context, &ChanceToFracture), FIslandSplitSettings(SplitIslands, (double)CloseVertexDistance, (double)VertexToSurfaceBridgeDistance), GetValue<float>(Context, &Grout), GetValue<float>(Context, &Amplitude), GetValue<float>(Context, &Frequency), GetValue<float>(Context, &Persistence), GetValue<float>(Context, &Lacunarity), GetValue<int32>(Context, &OctaveNumber), GetValue<float>(Context, &PointSpacing), AddSamplesForCollision, GetValue<float>(Context, &CollisionSampleSpacing));
543     Объявляет — FDataflowTransformSelection NewSelection;
544     Объявляет — FDataflowTransformSelection OriginalSelection;
546     Если (ResultGeometryIndex != INDEX_NONE)
548       Если (InCollection.HasAttribute("TransformIndex", FGeometryCollection::GeometryGroup))
550         Объявляет — const TManagedArray<int32>& GeometryToTransformIndices = InCollection.GetAttribute<int32>("TransformIndex", FGeometryCollection::GeometryGroup);
552         Вызывает NewSelection.InitializeFromCollection(InCollection, false)
553         Вызывает OriginalSelection.InitializeFromCollection(InCollection, false)
556         Цикл — for (int32 GeometryIdx = ResultGeometryIndex; GeometryIdx < GeometryToTransformIndices.Num(); ++GeometryIdx)
558           Объявляет — const int32 TransformIdx = GeometryToTransformIndices[GeometryIdx];
559           Вызывает NewSelection.SetSelected(TransformIdx)
562         Цикл — for (int32 TransformIdx = 0; TransformIdx < InTransformSelection.Num(); ++TransformIdx)
564           Если (InTransformSelection.IsSelected(TransformIdx))
566             Вызывает OriginalSelection.SetSelected(TransformIdx)
572     Вызывает SetValue(Context, MoveTemp(InCollection), &Collection)
573     Вызывает SetValue(Context, OriginalSelection, &TransformSelection)
574     Вызывает SetValue(Context, NewSelection, &NewGeometryTransformSelection)
576     Завершает вызов без значения
579   Вызывает SafeForwardInput(Context, &Collection, &Collection)
580   Вызывает SetValue(Context, InTransformSelection, &TransformSelection)
581   Вызывает SetValue(Context, FDataflowTransformSelection(), &NewGeometryTransformSelection)
```

<a id="sym-247901"></a>

## FPlaneCutterDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionFracturingNodes.cpp, строка 585 · function

```
void FPlaneCutterDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 585–624

```
587 Если (Out->IsA<FManagedArrayCollection>(&Collection))
589   Объявляет — const FDataflowTransformSelection& InTransformSelection = GetValue<FDataflowTransformSelection>(Context, &TransformSelection);
591   Если (IsConnected<FDataflowTransformSelection>(&TransformSelection))
593     Если (InTransformSelection.AnySelected())
595       Объявляет — FManagedArrayCollection InCollection = GetValue<FManagedArrayCollection>(Context, &Collection);
597       Вызывает FFractureEngineFracturing::PlaneCutter(InCollection, InTransformSelection, GetValue<FBox>(Context, &BoundingBox), FTransform::Identity, NumPlanes, (int32)GetValue<float>(Context, &RandomSeed), 1.f, true, GetValue<float>(Context, &Grout), GetValue<float>(Context, &Amplitude), GetValue<float>(Context, &Frequency), GetValue<float>(Context, &Persistence), GetValue<float>(Context, &Lacunarity), GetValue<int32>(Context, &OctaveNumber), GetValue<float>(Context, &PointSpacing), GetValue<bool>(Context, &AddSamplesForCollision), GetValue<float>(Context, &CollisionSampleSpacing))
615       Вызывает SetValue(Context, MoveTemp(InCollection), &Collection)
617       Завершает вызов без значения
621   Объявляет — const FManagedArrayCollection& InCollection = GetValue<FManagedArrayCollection>(Context, &Collection);
622   Вызывает SetValue(Context, InCollection, &Collection)
```

<a id="sym-247902"></a>

## GetRandomColor

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionFracturingNodes.cpp, строка 628 · function

```
FLinearColor GetRandomColor(const int32 RandomSeed,int32 Idx)
```

AST · строки 628–637

```
630 Объявляет — FRandomStream RandomStream(RandomSeed * 23 + Idx * 4078);
632 Объявляет — const uint8 R = static_cast<uint8>(RandomStream.FRandRange(128, 255));
633 Объявляет — const uint8 G = static_cast<uint8>(RandomStream.FRandRange(128, 255));
634 Объявляет — const uint8 B = static_cast<uint8>(RandomStream.FRandRange(128, 255));
636 Возвращает FLinearColor(FColor(R, G, B, 255))
```

<a id="sym-247903"></a>

## FPlaneCutterDataflowNode_v2::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionFracturingNodes.cpp, строка 639 · function

```
void FPlaneCutterDataflowNode_v2::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 639–740

```
641 Если (Out->IsA(&Collection) || Out->IsA(&TransformSelection) || Out->IsA(&NewGeometryTransformSelection))
645   Объявляет — FManagedArrayCollection InCollection = GetValue(Context, &Collection);
646   Объявляет — FBox InBoundingBox = GetValue(Context, &BoundingBox);
651   Если (!IsConnected(&BoundingBox))
653     Объявляет — GeometryCollection::Facades::FBoundsFacade BoundsFacade(InCollection);
654     Объявляет — const FBox& BoundingBoxInCollectionSpace = BoundsFacade.GetBoundingBoxInCollectionSpace();
656     Записывает в InBoundingBox значение BoundingBoxInCollectionSpace
659   Объявляет — FDataflowTransformSelection InTransformSelection = GetValue(Context, &TransformSelection);
664   Если (!IsConnected<FDataflowTransformSelection>(&TransformSelection))
666     Объявляет — GeometryCollection::Facades::FCollectionTransformSelectionFacade TransformSelectionFacade(InCollection);
667     Объявляет — const TArray<int32>& SelectionArr = TransformSelectionFacade.SelectAll();
669     Объявляет — FDataflowTransformSelection NewTransformSelection;
670     Вызывает NewTransformSelection.InitializeFromCollection(InCollection, false)
671     Вызывает NewTransformSelection.SetFromArray(SelectionArr)
673     Записывает в InTransformSelection значение NewTransformSelection
676   Объявляет — const int32 InNumPlanes = GetValue(Context, &NumPlanes);
677   Объявляет — const TArray<FTransform>& InCutPlaneTransforms = GetValue(Context, &CutPlanes);
679   Если (InTransformSelection.AnySelected())
681     Объявляет — int32 ResultGeometryIndex = FFractureEngineFracturing::PlaneCutter(InCollection, InTransformSelection, InBoundingBox, GetValue(Context, &Transform), InNumPlanes, GetValue(Context, &RandomSeed), GetValue(Context, &ChanceToFracture), FIslandSplitSettings(SplitIslands, (double)CloseVertexDistance, (double)VertexToSurfaceBridgeDistance), GetValue(Context, &Grout), GetValue(Context, &Amplitude), GetValue(Context, &Frequency), GetValue(Context, &Persistence), GetValue(Context, &Lacunarity), GetValue(Context, &OctaveNumber), GetValue(Context, &PointSpacing), AddSamplesForCollision, GetValue(Context, &CollisionSampleSpacing), InCutPlaneTransforms);
700     Объявляет — FDataflowTransformSelection NewSelection;
701     Объявляет — FDataflowTransformSelection OriginalSelection;
703     Если (ResultGeometryIndex != INDEX_NONE)
705       Если (InCollection.HasAttribute("TransformIndex", FGeometryCollection::GeometryGroup))
707         Объявляет — const TManagedArray<int32>& TransformIndices = InCollection.GetAttribute<int32>("TransformIndex", FGeometryCollection::GeometryGroup);
709         Вызывает NewSelection.InitializeFromCollection(InCollection, false)
710         Вызывает OriginalSelection.InitializeFromCollection(InCollection, false)
713         Цикл — for (int32 Idx = ResultGeometryIndex; Idx < TransformIndices.Num(); ++Idx)
715           Объявляет — int32 BoneIdx = TransformIndices[Idx];
716           Вызывает NewSelection.SetSelected(BoneIdx)
719         Цикл — for (int32 Idx = 0; Idx < InTransformSelection.Num(); ++Idx)
721           Если (InTransformSelection.IsSelected(Idx))
723             Вызывает OriginalSelection.SetSelected(Idx)
729     Вызывает SetValue(Context, MoveTemp(InCollection), &Collection)
730     Вызывает SetValue(Context, OriginalSelection, &TransformSelection)
731     Вызывает SetValue(Context, NewSelection, &NewGeometryTransformSelection)
733     Завершает вызов без значения
736   Вызывает SafeForwardInput(Context, &Collection, &Collection)
737   Вызывает SetValue(Context, InTransformSelection, &TransformSelection)
738   Вызывает SetValue(Context, FDataflowTransformSelection(), &NewGeometryTransformSelection)
```

<a id="sym-247904"></a>

## FPlaneCutterDataflowNode_v2::CanDebugDrawViewMode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionFracturingNodes.cpp, строка 743 · function

```
bool FPlaneCutterDataflowNode_v2::CanDebugDrawViewMode(const FName & ViewModeName) const
```

Результат определяет оператор == для левого операнда ViewModeName и правого операнда UE::Dataflow::FDataflowConstruction3DViewMode::Name.

AST · строки 743–746

```
745 Возвращает ViewModeName == UE::Dataflow::FDataflowConstruction3DViewMode::Name
```

<a id="sym-247905"></a>

## FPlaneCutterDataflowNode_v2::DebugDraw

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionFracturingNodes.cpp, строка 748 · function

```
void FPlaneCutterDataflowNode_v2::DebugDraw(UE::Dataflow::FContext & Context,IDataflowDebugDrawInterface & DataflowRenderingInterface,const FDebugDrawParameters & DebugDrawParameters) const
```

AST · строки 748–846

```
750 Если ((DebugDrawParameters.bNodeIsSelected || DebugDrawParameters.bNodeIsPinned))
752   Объявляет — FManagedArrayCollection InCollection = GetValue<FManagedArrayCollection>(Context, &Collection);
753   Объявляет — FBox InBoundingBox = GetValue(Context, &BoundingBox);
755   Если (!IsConnected(&BoundingBox))
757     Объявляет — GeometryCollection::Facades::FBoundsFacade BoundsFacade(InCollection);
758     Объявляет — const FBox& BoundingBoxInCollectionSpace = BoundsFacade.GetBoundingBoxInCollectionSpace();
760     Записывает в InBoundingBox значение BoundingBoxInCollectionSpace
763   Объявляет — float PrincipalAxisLength = 2.f * FMath::Max3(InBoundingBox.GetExtent().X, InBoundingBox.GetExtent().Y, InBoundingBox.GetExtent().Z);
764   Объявляет — float PlaneSize = PrincipalAxisLength * PlaneSizeMultiplier;
766   Объявляет — const int32 InNumPlanes = GetValue(Context, &NumPlanes);
768   Объявляет — FNoiseSettings NoiseSettings;
769   Записывает в NoiseSettings.Amplitude значение GetValue(Context, &Amplitude)
770   Записывает в NoiseSettings.Frequency значение GetValue(Context, &Frequency)
771   Записывает в NoiseSettings.Lacunarity значение GetValue(Context, &Lacunarity)
772   Записывает в NoiseSettings.Persistence значение GetValue(Context, &Persistence)
773   Записывает в NoiseSettings.Octaves значение GetValue(Context, &OctaveNumber)
774   Записывает в NoiseSettings.PointSpacing значение GetValue(Context, &PointSpacing)
776   Объявляет — const int32 InRandomSeed = GetValue<int32>(Context, &RandomSeed);
778   Объявляет — TArray<FTransform> PlaneTransforms = GetValue(Context, &CutPlanes);
780   Вызывает FFractureEngineFracturing::GenerateSliceTransforms(InBoundingBox, InRandomSeed, InNumPlanes, PlaneTransforms)
782   Если (PlaneTransforms.IsEmpty())
784     Завершает вызов без значения
787   Объявляет — FVector Center(0, 0, 0);
789   Вызывает DataflowRenderingInterface.SetLineWidth(LineWidthMultiplier)
790   Если (RenderType == EDataflowDebugDrawRenderType::Shaded)
792     Вызывает DataflowRenderingInterface.SetShaded(true)
793     Вызывает DataflowRenderingInterface.SetTranslucent(bTranslucent)
794     Вызывает DataflowRenderingInterface.SetWireframe(true)
796   Иначе
798     Вызывает DataflowRenderingInterface.SetShaded(false)
799     Вызывает DataflowRenderingInterface.SetWireframe(true)
801   Вызывает DataflowRenderingInterface.SetWorldPriority()
802   Вызывает DataflowRenderingInterface.SetColor(FLinearColor::Gray)
804   Объявляет — FRandomStream RandomStream(InRandomSeed);
805   Объявляет — FNoiseOffsets NoiseOffset(RandomStream);
807   Объявляет — TArray<FSimpleDebugDrawMesh> DebugMeshes;
808   Вызывает DebugMeshes.SetNum(PlaneTransforms.Num())
810   Объявляет — FTransform CollectionTransform = GetValue(Context, &Transform);
812   Цикл — for (int32 PlaneIdx = 0; PlaneIdx < PlaneTransforms.Num(); ++PlaneIdx)
814     Если (bRandomizeColors)
816       Вызывает DataflowRenderingInterface.SetColor(GetRandomColor(ColorRandomSeed, PlaneIdx))
819     Объявляет — const float Width = PlaneSize;
820     Объявляет — const float Height = PlaneSize;
822     Объявляет — constexpr int32 MaxCountPerDim = 2000;
823     Объявляет — const int32 WidthVertexCount = FMath::Min(MaxCountPerDim, Width / NoiseSettings.PointSpacing);
824     Объявляет — const int32 HeightVertexCount = FMath::Min(MaxCountPerDim, Height / NoiseSettings.PointSpacing);
826     Объявляет — const FTransform& PlaneTransform = PlaneTransforms[PlaneIdx];
827     Объявляет — const FVector NoisePivot = CollectionTransform.GetLocation();
828     Объявляет — FVector Normal = PlaneTransform.GetUnitAxis(EAxis::Z);
830     Объявляет — FSimpleDebugDrawMesh Mesh;
831     Записывает в DebugMeshes[PlaneIdx] значение Mesh
833     Вызывает DebugMeshes[PlaneIdx].MakeRectangleMesh(Center, Width, Height, WidthVertexCount, HeightVertexCount)
835     Цикл — for (int32 VertexIdx = 0; VertexIdx < DebugMeshes[PlaneIdx].GetMaxVertexIndex(); ++VertexIdx)
837       Объявляет — FVector WorldPos = PlaneTransforms[PlaneIdx].TransformPosition(DebugMeshes[PlaneIdx].Vertices[VertexIdx]);
838       Объявляет — FVector NewWorldPos = WorldPos + NoiseSettings.NoiseVector(WorldPos - NoisePivot, NoiseOffset).Dot(Normal) * Normal;
840       Записывает в DebugMeshes[PlaneIdx].Vertices[VertexIdx] значение CollectionTransform.InverseTransformPosition(NewWorldPos)
843     Вызывает DataflowRenderingInterface.DrawMesh(DebugMeshes[PlaneIdx])
```

<a id="sym-247906"></a>

## FExplodedViewDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionFracturingNodes.cpp, строка 851 · function

```
void FExplodedViewDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 851–872

```
853 Если (Out->IsA<FManagedArrayCollection>(&Collection))
855   Объявляет — FManagedArrayCollection InCollection = GetValue<FManagedArrayCollection>(Context, &Collection);
858   Объявляет — FVector InOffset = GetValue(Context, &Offset);
859   Если (InOffset.Length() > UE_KINDA_SMALL_NUMBER)
861     Объявляет — TManagedArray<FVector3f>& Vertex = InCollection.ModifyAttribute<FVector3f>("Vertex", FGeometryCollection::VerticesGroup);
862     Цикл — for (int32 VertexIdx = 0; VertexIdx < Vertex.Num(); ++VertexIdx)
864       Обновляет Vertex[VertexIdx] операцией += с FVector3f(InOffset)
868   Вызывает FFractureEngineFracturing::GenerateExplodedViewAttribute(InCollection, GetValue<FVector>(Context, &Scale), GetValue<float>(Context, &UniformScale))
870   Вызывает SetValue(Context, MoveTemp(InCollection), &Collection)
```

<a id="sym-247907"></a>

## FSliceCutterDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionFracturingNodes.cpp, строка 874 · function

```
void FSliceCutterDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 874–964

```
876 Если (Out->IsA<FManagedArrayCollection>(&Collection) || Out->IsA<FDataflowTransformSelection>(&TransformSelection) || Out->IsA<FDataflowTransformSelection>(&NewGeometryTransformSelection))
880   Объявляет — FDataflowTransformSelection InTransformSelection = GetValue<FDataflowTransformSelection>(Context, &TransformSelection);
885   Если (!IsConnected<FDataflowTransformSelection>(&TransformSelection))
887     Объявляет — const FManagedArrayCollection& InCollection = GetValue<FManagedArrayCollection>(Context, &Collection);
889     Объявляет — GeometryCollection::Facades::FCollectionTransformSelectionFacade TransformSelectionFacade(InCollection);
890     Объявляет — const TArray<int32>& SelectionArr = TransformSelectionFacade.SelectAll();
892     Объявляет — FDataflowTransformSelection NewTransformSelection;
893     Вызывает NewTransformSelection.InitializeFromCollection(InCollection, false)
894     Вызывает NewTransformSelection.SetFromArray(SelectionArr)
896     Записывает в InTransformSelection значение NewTransformSelection
899   Если (InTransformSelection.AnySelected())
901     Объявляет — FManagedArrayCollection InCollection = GetValue<FManagedArrayCollection>(Context, &Collection);
903     Объявляет — int32 ResultGeometryIndex = FFractureEngineFracturing::SliceCutter(InCollection, InTransformSelection, GetValue<FBox>(Context, &BoundingBox), GetValue<int32>(Context, &SlicesX), GetValue<int32>(Context, &SlicesY), GetValue<int32>(Context, &SlicesZ), GetValue<float>(Context, &SliceAngleVariation), GetValue<float>(Context, &SliceOffsetVariation), GetValue<int32>(Context, &RandomSeed), GetValue<float>(Context, &ChanceToFracture), FIslandSplitSettings(SplitIslands, (double)CloseVertexDistance, (double)VertexToSurfaceBridgeDistance), GetValue<float>(Context, &Grout), GetValue<float>(Context, &Amplitude), GetValue<float>(Context, &Frequency), GetValue<float>(Context, &Persistence), GetValue<float>(Context, &Lacunarity), GetValue<int32>(Context, &OctaveNumber), GetValue<float>(Context, &PointSpacing), AddSamplesForCollision, GetValue<float>(Context, &CollisionSampleSpacing));
924     Объявляет — FDataflowTransformSelection NewSelection;
925     Объявляет — FDataflowTransformSelection OriginalSelection;
927     Если (ResultGeometryIndex != INDEX_NONE)
929       Если (InCollection.HasAttribute("TransformIndex", FGeometryCollection::GeometryGroup))
931         Объявляет — const TManagedArray<int32>& TransformIndices = InCollection.GetAttribute<int32>("TransformIndex", FGeometryCollection::GeometryGroup);
933         Вызывает NewSelection.InitializeFromCollection(InCollection, false)
934         Вызывает OriginalSelection.InitializeFromCollection(InCollection, false)
937         Цикл — for (int32 Idx = ResultGeometryIndex; Idx < TransformIndices.Num(); ++Idx)
939           Объявляет — int32 BoneIdx = TransformIndices[Idx];
940           Вызывает NewSelection.SetSelected(BoneIdx)
943         Цикл — for (int32 Idx = 0; Idx < InTransformSelection.Num(); ++Idx)
945           Если (InTransformSelection.IsSelected(Idx))
947             Вызывает OriginalSelection.SetSelected(Idx)
953     Вызывает SetValue(Context, MoveTemp(InCollection), &Collection)
954     Вызывает SetValue(Context, OriginalSelection, &TransformSelection)
955     Вызывает SetValue(Context, NewSelection, &NewGeometryTransformSelection)
957     Завершает вызов без значения
960   Вызывает SafeForwardInput(Context, &Collection, &Collection)
961   Вызывает SetValue(Context, InTransformSelection, &TransformSelection)
962   Вызывает SetValue(Context, FDataflowTransformSelection(), &NewGeometryTransformSelection)
```

<a id="sym-247908"></a>

## FBrickCutterDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionFracturingNodes.cpp, строка 966 · function

```
void FBrickCutterDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 966–1069

```
968 Если (Out->IsA<FManagedArrayCollection>(&Collection) || Out->IsA<FDataflowTransformSelection>(&TransformSelection) || Out->IsA<FDataflowTransformSelection>(&NewGeometryTransformSelection))
972   Объявляет — FDataflowTransformSelection InTransformSelection = GetValue<FDataflowTransformSelection>(Context, &TransformSelection);
976   Если (!IsConnected<FDataflowTransformSelection>(&TransformSelection))
978     Объявляет — const FManagedArrayCollection& InCollection = GetValue<FManagedArrayCollection>(Context, &Collection);
980     Объявляет — GeometryCollection::Facades::FCollectionTransformSelectionFacade TransformSelectionFacade(InCollection);
981     Объявляет — const TArray<int32>& SelectionArr = TransformSelectionFacade.SelectAll();
983     Объявляет — FDataflowTransformSelection NewTransformSelection;
984     Вызывает NewTransformSelection.InitializeFromCollection(InCollection, false)
985     Вызывает NewTransformSelection.SetFromArray(SelectionArr)
987     Записывает в InTransformSelection значение NewTransformSelection
990   Объявляет — FBox InBoundingBox = GetValue<FBox>(Context, &BoundingBox);
994   Если (!IsConnected<FBox>(&BoundingBox))
996     Объявляет — const FManagedArrayCollection& InCollection = GetValue<FManagedArrayCollection>(Context, &Collection);
998     Объявляет — GeometryCollection::Facades::FBoundsFacade BoundsFacade(InCollection);
999     Объявляет — const FBox& BoundingBoxInCollectionSpace = BoundsFacade.GetBoundingBoxInCollectionSpace();
1001     Записывает в InBoundingBox значение BoundingBoxInCollectionSpace
1004   Если (InTransformSelection.AnySelected())
1006     Объявляет — FManagedArrayCollection InCollection = GetValue<FManagedArrayCollection>(Context, &Collection);
1008     Объявляет — int32 ResultGeometryIndex = FFractureEngineFracturing::BrickCutter(InCollection, InTransformSelection, InBoundingBox, GetValue<FTransform>(Context, &Transform), Bond, GetValue<float>(Context, &BrickLength), GetValue<float>(Context, &BrickHeight), GetValue<float>(Context, &BrickDepth), GetValue<int32>(Context, &RandomSeed), GetValue<float>(Context, &ChanceToFracture), FIslandSplitSettings(SplitIslands, (double)CloseVertexDistance, (double)VertexToSurfaceBridgeDistance), GetValue<float>(Context, &Grout), GetValue<float>(Context, &Amplitude), GetValue<float>(Context, &Frequency), GetValue<float>(Context, &Persistence), GetValue<float>(Context, &Lacunarity), GetValue<int32>(Context, &OctaveNumber), GetValue<float>(Context, &PointSpacing), AddSamplesForCollision, GetValue<float>(Context, &CollisionSampleSpacing));
1029     Объявляет — FDataflowTransformSelection NewSelection;
1030     Объявляет — FDataflowTransformSelection OriginalSelection;
1032     Если (ResultGeometryIndex != INDEX_NONE)
1034       Если (InCollection.HasAttribute("TransformIndex", FGeometryCollection::GeometryGroup))
1036         Объявляет — const TManagedArray<int32>& TransformIndices = InCollection.GetAttribute<int32>("TransformIndex", FGeometryCollection::GeometryGroup);
1038         Вызывает NewSelection.InitializeFromCollection(InCollection, false)
1039         Вызывает OriginalSelection.InitializeFromCollection(InCollection, false)
1042         Цикл — for (int32 Idx = ResultGeometryIndex; Idx < TransformIndices.Num(); ++Idx)
1044           Объявляет — int32 BoneIdx = TransformIndices[Idx];
1045           Вызывает NewSelection.SetSelected(BoneIdx)
1048         Цикл — for (int32 Idx = 0; Idx < InTransformSelection.Num(); ++Idx)
1050           Если (InTransformSelection.IsSelected(Idx))
1052             Вызывает OriginalSelection.SetSelected(Idx)
1058     Вызывает SetValue(Context, MoveTemp(InCollection), &Collection)
1059     Вызывает SetValue(Context, OriginalSelection, &TransformSelection)
1060     Вызывает SetValue(Context, NewSelection, &NewGeometryTransformSelection)
1062     Завершает вызов без значения
1065   Вызывает SafeForwardInput(Context, &Collection, &Collection)
1066   Вызывает SetValue(Context, InTransformSelection, &TransformSelection)
1067   Вызывает SetValue(Context, FDataflowTransformSelection(), &NewGeometryTransformSelection)
```

<a id="sym-247909"></a>

## FMeshCutterDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionFracturingNodes.cpp, строка 1071 · function

```
void FMeshCutterDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 1071–1246

```
1073 Если (Out->IsA(&Collection) || Out->IsA(&TransformSelection) || Out->IsA(&NewGeometryTransformSelection))
1077   Объявляет — FDataflowTransformSelection InTransformSelection = GetValue(Context, &TransformSelection);
1081   Если (!IsConnected(&TransformSelection))
1083     Объявляет — const FManagedArrayCollection& InCollection = GetValue(Context, &Collection);
1085     Объявляет — GeometryCollection::Facades::FCollectionTransformSelectionFacade TransformSelectionFacade(InCollection);
1086     Объявляет — const TArray<int32>& SelectionArr = TransformSelectionFacade.SelectAll();
1088     Объявляет — FDataflowTransformSelection NewTransformSelection;
1089     Вызывает NewTransformSelection.InitializeFromCollection(InCollection, false)
1090     Вызывает NewTransformSelection.SetFromArray(SelectionArr)
1092     Записывает в InTransformSelection значение NewTransformSelection
1095   Объявляет — FBox InBoundingBox = GetValue(Context, &BoundingBox);
1099   Если (!IsConnected(&BoundingBox))
1101     Объявляет — const FManagedArrayCollection& InCollection = GetValue(Context, &Collection);
1103     Объявляет — GeometryCollection::Facades::FBoundsFacade BoundsFacade(InCollection);
1104     Объявляет — const FBox& BoundingBoxInCollectionSpace = BoundsFacade.GetBoundingBoxInCollectionSpace();
1106     Записывает в InBoundingBox значение BoundingBoxInCollectionSpace
1109   Если (InTransformSelection.AnySelected())
1111     Объявляет — FManagedArrayCollection InCollection = GetValue(Context, &Collection);
1113     Объявляет — FDynamicMesh3 LocalMesh;
1114     Объявляет — TArray<const FDynamicMesh3*> UseMeshes;
1116     Если (TObjectPtr<UStaticMesh> InCuttingMesh = GetValue(Context, &CuttingStaticMesh))
1118       Ветка препроцессора — #if WITH_EDITORONLY_DATA
1119         Если (FMeshDescription* MeshDescription = bUseHiRes ? InCuttingMesh->GetHiResMeshDescription() : InCuttingMesh->GetMeshDescription(LODLevel))
1122           Если (bUseHiRes && MeshDescription->Vertices().Num() == 0)
1124             Записывает в MeshDescription значение InCuttingMesh->GetMeshDescription(LODLevel)
1127           Если (MeshDescription->Vertices().Num() > 0)
1129             Объявляет — int32 NumUVLayers = GeometryCollection::UV::GetNumUVLayers(InCollection);
1130             Записывает в LocalMesh значение ConvertMeshDescriptionToCuttingDynamicMesh(MeshDescription, NumUVLayers)
1131             Вызывает UseMeshes.Add(&LocalMesh)
1135         Ветка препроцессора — #else
1137           Вызывает ensureMsgf(false, TEXT("FMeshCutterDataflowNode's Static Mesh support is currently editor-only."))
1141     Объявляет — const TArray<TObjectPtr<UDynamicMesh>>& InDynamicMeshes = GetValue(Context, &CuttingDynamicMeshes);
1142     Перебор — for (TObjectPtr<UDynamicMesh> MeshObj : InDynamicMeshes)
1144       Если (MeshObj && MeshObj->GetMeshPtr())
1146         Вызывает UseMeshes.Add(MeshObj->GetMeshPtr())
1150     Если (UseMeshes.Num() > 0)
1152       Объявляет — const int32 InRandomSeed = GetValue(Context, &RandomSeed);
1153       Объявляет — const int32 InNumberToScatter = GetValue(Context, &NumberToScatter);
1154       Объявляет — const int32 InGridX = GetValue(Context, &GridX);
1155       Объявляет — const int32 InGridY = GetValue(Context, &GridY);
1156       Объявляет — const int32 InGridZ = GetValue(Context, &GridZ);
1157       Объявляет — const float InVariability = GetValue(Context, &Variability);
1158       Объявляет — const float InMinScaleFactor = GetValue(Context, &MinScaleFactor);
1159       Объявляет — const float InMaxScaleFactor = GetValue(Context, &MaxScaleFactor);
1160       Объявляет — const float InRollRange = GetValue(Context, &RollRange);
1161       Объявляет — const float InPitchRange = GetValue(Context, &PitchRange);
1162       Объявляет — const float InYawRange = GetValue(Context, &YawRange);
1163       Объявляет — const FTransform InTransform = GetValue(Context, &Transform);
1164       Объявляет — const float InChanceToFracture = GetValue(Context, &ChanceToFracture);
1165       Объявляет — const float InCollisionSampleSpacing = AddSamplesForCollision ? GetValue(Context, &CollisionSampleSpacing) : 0.f;
1168       Объявляет — const EMeshCutterPerCutMeshSelection InPerCutMeshSelection = PerCutMeshSelection;
1170       Объявляет — TArray<FTransform> MeshTransforms;
1172       Если (CutDistribution == EMeshCutterCutDistribution::SingleCut)
1174         Вызывает MeshTransforms.Add(InTransform)
1176       Иначе
1178         Вызывает FFractureEngineFracturing::GenerateMeshTransforms(MeshTransforms, InBoundingBox, InRandomSeed, CutDistribution, InNumberToScatter, InGridX, InGridY, InGridZ, InVariability, InMinScaleFactor, InMaxScaleFactor, bRandomOrientation, InRollRange, InPitchRange, InYawRange)
1195       Объявляет — int32 ResultGeometryIndex = FFractureEngineFracturing::MeshArrayCutter(MeshTransforms, InCollection, InTransformSelection, UseMeshes, InPerCutMeshSelection, InRandomSeed, InChanceToFracture, FIslandSplitSettings(SplitIslands, (double)CloseVertexDistance, (double)VertexToSurfaceBridgeDistance), InCollisionSampleSpacing);
1205       Объявляет — FDataflowTransformSelection NewSelection;
1206       Объявляет — FDataflowTransformSelection OriginalSelection;
1208       Если (ResultGeometryIndex != INDEX_NONE)
1210         Если (InCollection.HasAttribute("TransformIndex", FGeometryCollection::GeometryGroup))
1212           Объявляет — const TManagedArray<int32>& TransformIndices = InCollection.GetAttribute<int32>("TransformIndex", FGeometryCollection::GeometryGroup);
1214           Вызывает NewSelection.InitializeFromCollection(InCollection, false)
1215           Вызывает OriginalSelection.InitializeFromCollection(InCollection, false)
1218           Цикл — for (int32 Idx = ResultGeometryIndex; Idx < TransformIndices.Num(); ++Idx)
1220             Объявляет — int32 BoneIdx = TransformIndices[Idx];
1221             Вызывает NewSelection.SetSelected(BoneIdx)
1224           Цикл — for (int32 Idx = 0; Idx < InTransformSelection.Num(); ++Idx)
1226             Если (InTransformSelection.IsSelected(Idx))
1228               Вызывает OriginalSelection.SetSelected(Idx)
1234       Вызывает SetValue(Context, MoveTemp(InCollection), &Collection)
1235       Вызывает SetValue(Context, OriginalSelection, &TransformSelection)
1236       Вызывает SetValue(Context, NewSelection, &NewGeometryTransformSelection)
1238       Завершает вызов без значения
1242   Вызывает SafeForwardInput(Context, &Collection, &Collection)
1243   Вызывает SetValue(Context, InTransformSelection, &TransformSelection)
1244   Вызывает SetValue(Context, FDataflowTransformSelection(), &NewGeometryTransformSelection)
```

<a id="sym-247910"></a>

## FUniformFractureDataflowNode::FUniformFractureDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionFracturingNodes.cpp, строка 1248 · function

```
FUniformFractureDataflowNode::FUniformFractureDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 1248–1294

```
1249 Инициализирует — : FDataflowNode(InParam, InGuid)
1251 Вызывает RegisterInputConnection(&Collection)
1252 Вызывает RegisterInputConnection(&TransformSelection)
1253 Вызывает RegisterInputConnection(&Transform)
1254 Вызывает RegisterInputConnection(&MinVoronoiSites) .SetCanHidePin(true) .SetPinIsHidden(true)
1257 Вызывает RegisterInputConnection(&MaxVoronoiSites) .SetCanHidePin(true) .SetPinIsHidden(true)
1260 Вызывает RegisterInputConnection(&InternalMaterialID)
1261 Вызывает RegisterInputConnection(&RandomSeed) .SetCanHidePin(true) .SetPinIsHidden(true)
1264 Вызывает RegisterInputConnection(&ChanceToFracture) .SetCanHidePin(true) .SetPinIsHidden(true)
1267 Вызывает RegisterInputConnection(&Grout) .SetCanHidePin(true) .SetPinIsHidden(true)
1270 Вызывает RegisterInputConnection(&Amplitude) .SetCanHidePin(true) .SetPinIsHidden(true)
1273 Вызывает RegisterInputConnection(&Frequency) .SetCanHidePin(true) .SetPinIsHidden(true)
1276 Вызывает RegisterInputConnection(&Persistence) .SetCanHidePin(true) .SetPinIsHidden(true)
1279 Вызывает RegisterInputConnection(&Lacunarity) .SetCanHidePin(true) .SetPinIsHidden(true)
1282 Вызывает RegisterInputConnection(&OctaveNumber) .SetCanHidePin(true) .SetPinIsHidden(true)
1285 Вызывает RegisterInputConnection(&PointSpacing) .SetCanHidePin(true) .SetPinIsHidden(true)
1288 Вызывает RegisterInputConnection(&CollisionSampleSpacing) .SetCanHidePin(true) .SetPinIsHidden(true)
1291 Вызывает RegisterOutputConnection(&Collection, &Collection)
1292 Вызывает RegisterOutputConnection(&TransformSelection, &TransformSelection)
1293 Вызывает RegisterOutputConnection(&NewGeometryTransformSelection)
```

<a id="sym-247911"></a>

## FUniformFractureDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionFracturingNodes.cpp, строка 1296 · function

```
void FUniformFractureDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 1296–1391

```
1298 Если (Out->IsA(&Collection) || Out->IsA(&TransformSelection) || Out->IsA(&NewGeometryTransformSelection))
1302   Объявляет — FDataflowTransformSelection InTransformSelection = GetValue(Context, &TransformSelection);
1307   Если (!IsConnected(&TransformSelection))
1309     Объявляет — const FManagedArrayCollection& InCollection = GetValue<FManagedArrayCollection>(Context, &Collection);
1311     Объявляет — GeometryCollection::Facades::FCollectionTransformSelectionFacade TransformSelectionFacade(InCollection);
1312     Объявляет — const TArray<int32>& SelectionArr = TransformSelectionFacade.SelectAll();
1314     Объявляет — FDataflowTransformSelection NewTransformSelection;
1315     Вызывает NewTransformSelection.InitializeFromCollection(InCollection, false)
1316     Вызывает NewTransformSelection.SetFromArray(SelectionArr)
1318     Записывает в InTransformSelection значение NewTransformSelection
1321   Если (InTransformSelection.AnySelected())
1323     Объявляет — FManagedArrayCollection InCollection = GetValue<FManagedArrayCollection>(Context, &Collection);
1325     Объявляет — FUniformFractureSettings UniformFractureSettings;
1326     Записывает в UniformFractureSettings.Transform значение GetValue(Context, &Transform)
1327     Записывает в UniformFractureSettings.MinVoronoiSites значение GetValue(Context, &MinVoronoiSites)
1328     Записывает в UniformFractureSettings.MaxVoronoiSites значение GetValue(Context, &MaxVoronoiSites)
1329     Записывает в UniformFractureSettings.InternalMaterialID значение InternalMaterialID
1330     Записывает в UniformFractureSettings.RandomSeed значение GetValue(Context, &RandomSeed)
1331     Записывает в UniformFractureSettings.ChanceToFracture значение GetValue(Context, &ChanceToFracture)
1332     Записывает в UniformFractureSettings.GroupFracture значение GroupFracture
1333     Записывает в UniformFractureSettings.SplitIslands значение SplitIslands
1334     Записывает в UniformFractureSettings.CloseVertexDistance значение (double)CloseVertexDistance
1335     Записывает в UniformFractureSettings.VertexToSurfaceBridgeDistance значение (double)VertexToSurfaceBridgeDistance
1336     Записывает в UniformFractureSettings.Grout значение GetValue(Context, &Grout)
1337     Записывает в UniformFractureSettings.NoiseSettings.Amplitude значение GetValue(Context, &Amplitude)
1338     Записывает в UniformFractureSettings.NoiseSettings.Frequency значение GetValue(Context, &Frequency)
1339     Записывает в UniformFractureSettings.NoiseSettings.Persistence значение GetValue(Context, &Persistence)
1340     Записывает в UniformFractureSettings.NoiseSettings.Lacunarity значение GetValue(Context, &Lacunarity)
1341     Записывает в UniformFractureSettings.NoiseSettings.Octaves значение GetValue(Context, &OctaveNumber)
1342     Записывает в UniformFractureSettings.NoiseSettings.PointSpacing значение GetValue(Context, &PointSpacing)
1343     Записывает в UniformFractureSettings.AddSamplesForCollision значение AddSamplesForCollision
1344     Записывает в UniformFractureSettings.CollisionSampleSpacing значение GetValue(Context, &CollisionSampleSpacing)
1346     Объявляет — int32 ResultGeometryIndex = FFractureEngineFracturing::UniformFracture( InCollection, InTransformSelection, UniformFractureSettings);
1351     Объявляет — FDataflowTransformSelection NewSelection;
1352     Объявляет — FDataflowTransformSelection OriginalSelection;
1354     Если (ResultGeometryIndex != INDEX_NONE)
1356       Если (InCollection.HasAttribute("TransformIndex", FGeometryCollection::GeometryGroup))
1358         Объявляет — const TManagedArray<int32>& GeometryToTransformIndices = InCollection.GetAttribute<int32>("TransformIndex", FGeometryCollection::GeometryGroup);
1360         Вызывает NewSelection.InitializeFromCollection(InCollection, false)
1361         Вызывает OriginalSelection.InitializeFromCollection(InCollection, false)
1364         Цикл — for (int32 GeometryIdx = ResultGeometryIndex; GeometryIdx < GeometryToTransformIndices.Num(); ++GeometryIdx)
1366           Объявляет — const int32 TransformIdx = GeometryToTransformIndices[GeometryIdx];
1367           Вызывает NewSelection.SetSelected(TransformIdx)
1370         Цикл — for (int32 TransformIdx = 0; TransformIdx < InTransformSelection.Num(); ++TransformIdx)
1372           Если (InTransformSelection.IsSelected(TransformIdx))
1374             Вызывает OriginalSelection.SetSelected(TransformIdx)
1380     Вызывает SetValue(Context, MoveTemp(InCollection), &Collection)
1381     Вызывает SetValue(Context, OriginalSelection, &TransformSelection)
1382     Вызывает SetValue(Context, NewSelection, &NewGeometryTransformSelection)
1384     Завершает вызов без значения
1387   Вызывает SafeForwardInput(Context, &Collection, &Collection)
1388   Вызывает SetValue(Context, InTransformSelection, &TransformSelection)
1389   Вызывает SetValue(Context, FDataflowTransformSelection(), &NewGeometryTransformSelection)
```

<a id="sym-247912"></a>

## FVisualizeFractureDataflowNode::FVisualizeFractureDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionFracturingNodes.cpp, строка 1395 · function

```
FVisualizeFractureDataflowNode::FVisualizeFractureDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 1395–1415

```
1396 Инициализирует — : FDataflowNode(InParam, InGuid)
1398 Вызывает RegisterInputConnection(&Collection)
1399 Вызывает RegisterInputConnection(&RandomSeed) .SetCanHidePin(true) .SetPinIsHidden(true)
1402 Вызывает RegisterInputConnection(&Level) .SetCanHidePin(true) .SetPinIsHidden(true)
1405 Вызывает RegisterInputConnection(&ExplodeAmount) .SetCanHidePin(true) .SetPinIsHidden(true)
1408 Вызывает RegisterInputConnection(&Scale) .SetCanHidePin(true) .SetPinIsHidden(true)
1411 Вызывает RegisterInputConnection(&Offset) .SetCanHidePin(true) .SetPinIsHidden(true)
1414 Вызывает RegisterOutputConnection(&Collection, &Collection)
```

<a id="sym-247913"></a>

## FVisualizeFractureDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionFracturingNodes.cpp, строка 1417 · function

```
void FVisualizeFractureDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 1417–1506

```
1419 Если (Out->IsA(&Collection))
1421   Объявляет — FManagedArrayCollection InCollection = GetValue(Context, &Collection);
1424   Объявляет — FVector InOffset = GetValue(Context, &Offset);
1425   Если (InOffset.Length() > UE_KINDA_SMALL_NUMBER)
1427     Объявляет — TManagedArray<FVector3f>& Vertex = InCollection.ModifyAttribute<FVector3f>("Vertex", FGeometryCollection::VerticesGroup);
1428     Цикл — for (int32 VertexIdx = 0; VertexIdx < Vertex.Num(); ++VertexIdx)
1430       Обновляет Vertex[VertexIdx] операцией += с FVector3f(InOffset)
1434   Объявляет — const int32 InLevel = GetValue(Context, &Level);
1435   Вызывает check(InLevel >= 0)
1437   Если (bApplyExplodedView)
1439     Вызывает FFractureEngineFracturing::GenerateExplodedViewAttribute( InCollection, GetValue(Context, &Scale), GetValue(Context, &ExplodeAmount), InLevel)
1446   Если (bApplyColor)
1448     Если (InCollection.HasAttribute("BoneColor", FGeometryCollection::TransformGroup))
1450       Объявляет — TManagedArray<FLinearColor>& BoneColors = InCollection.ModifyAttribute<FLinearColor>("BoneColor", FGeometryCollection::TransformGroup);
1452       Объявляет — const int32 NumBones = BoneColors.Num();
1453       Объявляет — const int32 InRandomSeed = GetValue(Context, &RandomSeed);
1455       Объявляет — FRandomStream RandomStream(NumBones + InRandomSeed);
1458       Вызывает FFractureEngineFracturing::InitColors(InCollection)
1460       Если (ColoringType == EDataflowVisualizeFractureColoringType::ColorByParent && InCollection.HasAttribute(FTransformCollection::LevelAttribute, FGeometryCollection::TransformGroup))
1463         Вызывает FFractureEngineFracturing::SetBoneColorByParent(InCollection, RandomStream, InLevel, RandomColorRangeMin, RandomColorRangeMax)
1465       Иначе
1465         Если (ColoringType == EDataflowVisualizeFractureColoringType::ColorByLevel && InCollection.HasAttribute(FTransformCollection::LevelAttribute, FGeometryCollection::TransformGroup))
1468           Вызывает FFractureEngineFracturing::SetBoneColorByLevel(InCollection, InLevel)
1470         Иначе
1470           Если (ColoringType == EDataflowVisualizeFractureColoringType::ColorByCluster && InCollection.HasAttribute(FTransformCollection::LevelAttribute, FGeometryCollection::TransformGroup))
1474             Вызывает FFractureEngineFracturing::SetBoneColorByCluster(InCollection, RandomStream, InLevel, RandomColorRangeMin, RandomColorRangeMax)
1476           Иначе
1476             Если (ColoringType == EDataflowVisualizeFractureColoringType::ColorByLeafLevel && InCollection.HasAttribute(FTransformCollection::LevelAttribute, FGeometryCollection::TransformGroup))
1479               Вызывает FFractureEngineFracturing::SetBoneColorByLeafLevel(InCollection, InLevel)
1481             Иначе
1481               Если (ColoringType == EDataflowVisualizeFractureColoringType::ColorByLeaf)
1483                 Вызывает FFractureEngineFracturing::SetBoneColorByLeaf(InCollection, RandomStream, InLevel, RandomColorRangeMin, RandomColorRangeMax)
1485               Иначе
1485                 Если (ColoringType == EDataflowVisualizeFractureColoringType::ColorByAttr)
1487                   Вызывает FFractureEngineFracturing::SetBoneColorByAttr(InCollection, Attribute, Min.MinAttrValue, Max.MaxAttrValue, Min.MinColor, Max.MaxColor)
1496       Вызывает FFractureEngineFracturing::TransferBoneColorToVertexColor(InCollection)
1498       Вызывает SetValue(Context, MoveTemp(InCollection), &Collection)
1501   Иначе
1503     Вызывает SafeForwardInput(Context, &Collection, &Collection)
```

<a id="sym-247914"></a>

## FSetFloatAttributeDataflowNode::FSetFloatAttributeDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionFracturingNodes.cpp, строка 1508 · function

```
FSetFloatAttributeDataflowNode::FSetFloatAttributeDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 1508–1520

```
1509 Инициализирует — : FDataflowNode(InParam, InGuid)
1511 Вызывает RegisterInputConnection(&Collection)
1512 Вызывает RegisterInputConnection(&RandomSeed) .SetCanHidePin(true) .SetPinIsHidden(true)
1515 Вызывает RegisterInputConnection(&NoiseScale) .SetCanHidePin(true) .SetPinIsHidden(true)
1518 Вызывает RegisterOutputConnection(&Collection, &Collection)
1519 Вызывает RegisterOutputConnection(&FloatArray)
```

<a id="sym-247915"></a>

## FSetFloatAttributeDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionFracturingNodes.cpp, строка 1522 · function

```
void FSetFloatAttributeDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 1522–1613

```
1524 Если (Out->IsA(&Collection) || Out->IsA(&FloatArray))
1526   Если (IsConnected(&Collection))
1528     Объявляет — FManagedArrayCollection InCollection = GetValue(Context, &Collection);
1529     Объявляет — const FName AttrName = FName(*Attribute);
1531     Если (InCollection.HasAttribute(AttrName, FGeometryCollection::TransformGroup))
1533       Объявляет — TManagedArray<float>& AttrValues = InCollection.ModifyAttribute<float>(AttrName, FGeometryCollection::TransformGroup);
1534       Объявляет — const int32 NumAttrValues = AttrValues.Num();
1536       Объявляет — TArray<float> OutFloatArray;
1536       Вызывает OutFloatArray.AddUninitialized(NumAttrValues)
1538       Если (Method == EDataflowSetFloatArrayMethod::Random)
1540         Объявляет — const int32 InRandomSeed = GetValue(Context, &RandomSeed);
1541         Объявляет — FRandomStream RandomStream(InRandomSeed);
1543         Цикл — for (int32 Idx = 0; Idx < NumAttrValues; ++Idx)
1545           Записывает в AttrValues[Idx] значение RandomStream.FRandRange(0.f, 1.f)
1546           Записывает в OutFloatArray[Idx] значение AttrValues[Idx]
1549       Иначе
1549         Если (Method == EDataflowSetFloatArrayMethod::Noise)
1551           Объявляет — const int32 InNoiseScale = GetValue(Context, &NoiseScale);
1553           Объявляет — const TManagedArray<int32>& TransformToGeometryIndices = InCollection.GetAttribute<int32>(FGeometryCollection::TransformToGeometryIndexAttribute, FGeometryCollection::TransformGroup);
1554           Объявляет — const TManagedArray<FBox>& BoundingBoxes = InCollection.GetAttribute<FBox>(FGeometryCollection::BoundingBoxAttribute, FGeometryCollection::GeometryGroup);
1556           Цикл — for (int32 Idx = 0; Idx < NumAttrValues; ++Idx)
1558             Объявляет — int32 GeometryIdx = TransformToGeometryIndices[Idx];
1559             Если (GeometryIdx != -1)
1561               Объявляет — FVector Center = BoundingBoxes[GeometryIdx].GetCenter();
1563               Записывает в AttrValues[Idx] значение 0.5f * FMath::PerlinNoise3D(InNoiseScale * Center) + 1.f
1565             Иначе
1567               Записывает в AttrValues[Idx] значение 0.f
1571         Иначе
1571           Если (Method == EDataflowSetFloatArrayMethod::ByBoundingBox)
1573             Объявляет — const TManagedArray<int32>& TransformToGeometryIndices = InCollection.GetAttribute<int32>(FGeometryCollection::TransformToGeometryIndexAttribute, FGeometryCollection::TransformGroup);
1574             Объявляет — const TManagedArray<FBox>& BoundingBoxes = InCollection.GetAttribute<FBox>(FGeometryCollection::BoundingBoxAttribute, FGeometryCollection::GeometryGroup);
1577             Объявляет — FBox BBox = FBox(ForceInit);
1579             Цикл — for (int32 Idx = 0; Idx < NumAttrValues; ++Idx)
1581               Объявляет — int32 GeometryIdx = TransformToGeometryIndices[Idx];
1582               Если (GeometryIdx != -1)
1584                 Обновляет BBox операцией += с BoundingBoxes[GeometryIdx]
1588             Цикл — for (int32 Idx = 0; Idx < NumAttrValues; ++Idx)
1590               Объявляет — int32 GeometryIdx = TransformToGeometryIndices[Idx];
1591               Если (GeometryIdx != -1)
1593                 Объявляет — FVector Center = BoundingBoxes[GeometryIdx].GetCenter();
1595                 Записывает в AttrValues[Idx] значение (Center.X - BBox.Min.X) / (BBox.Max.X - BBox.Min.X)
1597               Иначе
1599                 Записывает в AttrValues[Idx] значение 0.f
1604       Вызывает SetValue(Context, MoveTemp(InCollection), &Collection)
1605       Вызывает SetValue(Context, OutFloatArray, &FloatArray)
1606       Завершает вызов без значения
1610   Вызывает SafeForwardInput(Context, &Collection, &Collection)
1611   Вызывает SetValue(Context, TArray<float>(), &FloatArray)
```

<a id="sym-247916"></a>

## UE::Dataflow::GeometryCollectionMakeNodes

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionMakeNodes.cpp, строка 64 · function

```
void UE::Dataflow::GeometryCollectionMakeNodes()
```

AST · строки 64–94

```
66 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FMakeLiteralStringDataflowNode_v2)
67 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FMakePointsDataflowNode)
68 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FMakeBoxDataflowNode)
69 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FMakeSphereDataflowNode)
70 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FMakeLiteralFloatDataflowNode_v2)
71 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FMakeLiteralDoubleDataflowNode)
72 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FMakeLiteralIntDataflowNode_v2)
73 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FMakeLiteralBoolDataflowNode_v2)
74 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FMakeLiteralVectorDataflowNode)
75 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FMakeQuaternionDataflowNode)
76 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FMakeFloatArrayDataflowNode)
77 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FMakeCollectionDataflowNode)
78 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FMakeRotatorDataflowNode)
79 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FBreakTransformDataflowNode)
80 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FMakeLiteralStringDataflowNode)
81 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FMakeLiteralFloatDataflowNode)
82 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FMakeLiteralIntDataflowNode)
83 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FMakeLiteralBoolDataflowNode)
84 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FMakeTransformDataflowNode)
85 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FMakeIntArrayDataflowNode)
86 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FMakeIntArrayFromListDataflowNode)
87 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FMakePlaneDataflowNode_v2)
88 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FMakePointsDataflowNode_v2)
89 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FMakeNumericArrayDataflowNode)
92 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FMakeTransformDataflowNode_v2)
93 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FMakePlaneDataflowNode)
```

<a id="sym-247917"></a>

## FMakeLiteralStringDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionMakeNodes.cpp, строка 97 · function

```
void FMakeLiteralStringDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 97–103

```
99 Если (Out->IsA<FString>(&String))
101   Вызывает SetValue(Context, Value, &String)
```

<a id="sym-247918"></a>

## FMakeLiteralStringDataflowNode_v2::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionMakeNodes.cpp, строка 105 · function

```
void FMakeLiteralStringDataflowNode_v2::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 105–111

```
107 Если (Out->IsA<FString>(&String))
109   Вызывает SetValue(Context, String, &String)
```

<a id="sym-247919"></a>

## FMakePointsDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionMakeNodes.cpp, строка 115 · function

```
void FMakePointsDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 115–121

```
117 Если (Out->IsA<TArray<FVector>>(&Points))
119   Вызывает SetValue(Context, Point, &Points)
```

<a id="sym-247920"></a>

## FMakeBoxDataflowNode::FMakeBoxDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionMakeNodes.cpp, строка 125 · function

```
FMakeBoxDataflowNode::FMakeBoxDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 125–133

```
126 Инициализирует — : FDataflowNode(InParam, InGuid)
128 Вызывает RegisterInputConnection(&Min)
129 Вызывает RegisterInputConnection(&Max)
130 Вызывает RegisterInputConnection(&Center)
131 Вызывает RegisterInputConnection(&Size)
132 Вызывает RegisterOutputConnection(&Box)
```

<a id="sym-247921"></a>

## FMakeBoxDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionMakeNodes.cpp, строка 135 · function

```
void FMakeBoxDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 135–172

```
137 Если (Out->IsA<FBox>(&Box))
139   Если (DataType == EMakeBoxDataTypeEnum::Dataflow_MakeBox_DataType_MinMax)
141     Объявляет — const FVector InMin = GetValue(Context, &Min);
142     Объявляет — FVector InMax = GetValue(Context, &Max);
144     Объявляет — const FBox OutBox = FBox(InMin, InMax);
145     Объявляет — const FVector Extent = OutBox.GetExtent();
147     Если (Extent.X < 0)
149       Вызывает Context.Error(LOCTEXT("InvalidBoundingboxExtentX", "Invalid box specified. ExtentX is negative."), this, Out)
152     Если (Extent.Y < 0)
154       Вызывает Context.Error(LOCTEXT("InvalidBoundingboxExtentY", "Invalid box specified. ExtentY is negative."), this, Out)
157     Если (Extent.Z < 0)
159       Вызывает Context.Error(LOCTEXT("InvalidBoundingboxExtentZ", "Invalid box specified. ExtentZ is negative."), this, Out)
162     Вызывает SetValue(Context, OutBox, &Box)
164   Иначе
164     Если (DataType == EMakeBoxDataTypeEnum::Dataflow_MakeBox_DataType_CenterSize)
166       Объявляет — const FVector InCenter = GetValue(Context, &Center);
167       Объявляет — const FVector InSize = GetValue(Context, &Size);
169       Вызывает SetValue(Context, FBox(InCenter - 0.5 * InSize, InCenter + 0.5 * InSize), &Box)
```

<a id="sym-247922"></a>

## FMakeSphereDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionMakeNodes.cpp, строка 176 · function

```
void FMakeSphereDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 176–185

```
178 Если (Out->IsA<FSphere>(&Sphere))
180   Объявляет — FVector CenterVal = GetValue<FVector>(Context, &Center);
181   Объявляет — float RadiusVal = GetValue<float>(Context, &Radius);
183   Вызывает SetValue(Context, FSphere(CenterVal, RadiusVal), &Sphere)
```

<a id="sym-247923"></a>

## FMakeLiteralFloatDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionMakeNodes.cpp, строка 189 · function

```
void FMakeLiteralFloatDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 189–195

```
191 Если (Out->IsA<float>(&Float))
193   Вызывает SetValue(Context, Value, &Float)
```

<a id="sym-247924"></a>

## FMakeLiteralFloatDataflowNode_v2::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionMakeNodes.cpp, строка 197 · function

```
void FMakeLiteralFloatDataflowNode_v2::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 197–203

```
199 Если (Out->IsA<float>(&Float))
201   Вызывает SetValue(Context, Float, &Float)
```

<a id="sym-247925"></a>

## FMakeLiteralDoubleDataflowNode::FMakeLiteralDoubleDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionMakeNodes.cpp, строка 207 · function

```
FMakeLiteralDoubleDataflowNode::FMakeLiteralDoubleDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 207–211

```
208 Инициализирует — : FDataflowNode(InParam, InGuid)
210 Вызывает RegisterOutputConnection(&Double)
```

<a id="sym-247926"></a>

## FMakeLiteralDoubleDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionMakeNodes.cpp, строка 213 · function

```
void FMakeLiteralDoubleDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 213–219

```
215 Если (Out->IsA(&Double))
217   Вызывает SetValue(Context, Double, &Double)
```

<a id="sym-247927"></a>

## FMakeLiteralIntDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionMakeNodes.cpp, строка 223 · function

```
void FMakeLiteralIntDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 223–229

```
225 Если (Out->IsA<int32>(&Int))
227   Вызывает SetValue(Context, Value, &Int)
```

<a id="sym-247928"></a>

## FMakeLiteralIntDataflowNode_v2::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionMakeNodes.cpp, строка 231 · function

```
void FMakeLiteralIntDataflowNode_v2::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 231–237

```
233 Если (Out->IsA<int32>(&Int))
235   Вызывает SetValue(Context, Int, &Int)
```

<a id="sym-247929"></a>

## FMakeLiteralBoolDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionMakeNodes.cpp, строка 239 · function

```
void FMakeLiteralBoolDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 239–245

```
241 Если (Out->IsA<bool>(&Bool))
243   Вызывает SetValue(Context, Value, &Bool)
```

<a id="sym-247930"></a>

## FMakeLiteralBoolDataflowNode_v2::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionMakeNodes.cpp, строка 247 · function

```
void FMakeLiteralBoolDataflowNode_v2::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 247–253

```
249 Если (Out->IsA<bool>(&Bool))
251   Вызывает SetValue(Context, Bool, &Bool)
```

<a id="sym-247931"></a>

## FMakeLiteralVectorDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionMakeNodes.cpp, строка 255 · function

```
void FMakeLiteralVectorDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 255–262

```
257 Если (Out->IsA<FVector>(&Vector))
259   Объявляет — const FVector Value(GetValue<float>(Context, &X, X), GetValue<float>(Context, &Y, Y), GetValue<float>(Context, &Z, Z));
260   Вызывает SetValue(Context, Value, &Vector)
```

<a id="sym-247932"></a>

## FMakeTransformDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionMakeNodes.cpp, строка 264 · function

```
void FMakeTransformDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 264–274

```
266 Если (Out->IsA<FTransform>(&OutTransform))
268   Вызывает SetValue(Context, FTransform(FQuat::MakeFromEuler(GetValue<FVector>(Context, &InRotation)) , GetValue<FVector>(Context, &InTranslation) , GetValue<FVector>(Context, &InScale)) , &OutTransform)
```

<a id="sym-247933"></a>

## FMakeTransformDataflowNode_v2::FMakeTransformDataflowNode_v2

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionMakeNodes.cpp, строка 278 · function

```
FMakeTransformDataflowNode_v2::FMakeTransformDataflowNode_v2(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 278–287

```
279 Инициализирует — : FDataflowNode(InParam, InGuid)
281 Вызывает RegisterInputConnection(&Translation)
282 Вызывает RegisterInputConnection(&Rotation)
283 Вызывает RegisterInputConnection(&Rotator).SetCanHidePin(true).SetPinIsHidden(true)
284 Вызывает RegisterInputConnection(&Quat).SetCanHidePin(true).SetPinIsHidden(true)
285 Вызывает RegisterInputConnection(&Scale)
286 Вызывает RegisterOutputConnection(&Transform)
```

<a id="sym-247934"></a>

## FMakeTransformDataflowNode_v2::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionMakeNodes.cpp, строка 289 · function

```
void FMakeTransformDataflowNode_v2::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 289–315

```
291 Если (Out->IsA<FTransform>(&Transform))
293   Объявляет — const FVector InTranslation = GetValue(Context, &Translation);
294   Объявляет — const FVector InScale = GetValue(Context, &Scale);
295   Объявляет — FQuat OutQuat;
296   Если (IsConnected(&Rotation))
298     Объявляет — const FVector InRotation = GetValue(Context, &Rotation);
299     Записывает в OutQuat значение FQuat::MakeFromEuler(InRotation)
301   Иначе
301     Если (IsConnected(&Rotator))
303       Объявляет — const FRotator InRotator = GetValue(Context, &Rotator);
304       Записывает в OutQuat значение FQuat::MakeFromRotator(InRotator)
306     Иначе
306       Если (IsConnected(&Quat))
308         Объявляет — const FQuat InQuat = GetValue(Context, &Quat);
309         Записывает в OutQuat значение InQuat
312   Объявляет — FTransform OutTransform = FTransform(OutQuat, InTranslation, InScale);
313   Вызывает SetValue(Context, OutTransform, &Transform)
```

<a id="sym-247935"></a>

## FMakeQuaternionDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionMakeNodes.cpp, строка 319 · function

```
void FMakeQuaternionDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 319–326

```
321 Если (Out->IsA<FQuat>(&Quaternion))
323   Объявляет — const FQuat Value(GetValue<float>(Context, &X, X), GetValue<float>(Context, &Y, Y), GetValue<float>(Context, &Z, Z), GetValue<float>(Context, &W, W));
324   Вызывает SetValue(Context, Value, &Quaternion)
```

<a id="sym-247936"></a>

## FMakeFloatArrayDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionMakeNodes.cpp, строка 328 · function

```
void FMakeFloatArrayDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 328–340

```
330 Если (Out->IsA(&FloatArray))
332   Объявляет — const int32 InNumElements = GetValue(Context, &NumElements);
333   Объявляет — const float InValue = GetValue(Context, &Value);
335   Объявляет — TArray<float> OutFloatArray;
336   Вызывает OutFloatArray.Init(InValue, InNumElements)
338   Вызывает SetValue(Context, OutFloatArray, &FloatArray)
```

<a id="sym-247937"></a>

## FMakeCollectionDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionMakeNodes.cpp, строка 342 · function

```
void FMakeCollectionDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 342–359

```
344 Если (Out->IsA(&Collection))
346   Если (bAddRootTransform)
348     Объявляет — FGeometryCollection NewCollection;
349     Объявляет — const int32 RootIndex = NewCollection.AddElements(1, FGeometryCollection::TransformGroup);
350     Записывает в NewCollection.Parent[RootIndex] значение INDEX_NONE
351     Записывает в NewCollection.BoneColor[RootIndex] значение FLinearColor::White
352     Записывает в NewCollection.BoneName[RootIndex] значение TEXT("Root")
353     Вызывает SetValue(Context, static_cast<const FManagedArrayCollection&>(NewCollection), &Collection)
354     Завершает вызов без значения
357   Вызывает SetValue(Context, FManagedArrayCollection(), &Collection)
```

<a id="sym-247938"></a>

## FMakeRotatorDataflowNode::FMakeRotatorDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionMakeNodes.cpp, строка 363 · function

```
FMakeRotatorDataflowNode::FMakeRotatorDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 363–370

```
364 Инициализирует — : FDataflowNode(InParam, InGuid)
366 Вызывает RegisterInputConnection(&Pitch)
367 Вызывает RegisterInputConnection(&Yaw)
368 Вызывает RegisterInputConnection(&Roll)
369 Вызывает RegisterOutputConnection(&Rotator)
```

<a id="sym-247939"></a>

## FMakeRotatorDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionMakeNodes.cpp, строка 372 · function

```
void FMakeRotatorDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 372–381

```
374 Если (Out->IsA(&Rotator))
376   Объявляет — const float InPitch = GetValue(Context, &Pitch);
377   Объявляет — const float InYaw = GetValue(Context, &Yaw);
378   Объявляет — const float InRoll = GetValue(Context, &Roll);
379   Вызывает SetValue(Context, FRotator(InPitch, InYaw, InRoll), &Rotator)
```

<a id="sym-247940"></a>

## FBreakTransformDataflowNode::FBreakTransformDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionMakeNodes.cpp, строка 385 · function

```
FBreakTransformDataflowNode::FBreakTransformDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 385–394

```
386 Инициализирует — : FDataflowNode(InParam, InGuid)
388 Вызывает RegisterInputConnection(&Transform)
389 Вызывает RegisterOutputConnection(&Translation)
390 Вызывает RegisterOutputConnection(&Rotation)
391 Вызывает RegisterOutputConnection(&Rotator)
392 Вызывает RegisterOutputConnection(&Quat)
393 Вызывает RegisterOutputConnection(&Scale)
```

<a id="sym-247941"></a>

## FBreakTransformDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionMakeNodes.cpp, строка 396 · function

```
void FBreakTransformDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 396–418

```
398 Если (Out->IsA(&Translation) || Out->IsA(&Rotation) || Out->IsA(&Rotator) || Out->IsA(&Quat) || Out->IsA(&Scale))
404   Объявляет — const FTransform InTransform = GetValue(Context, &Transform);
406   Объявляет — const FVector OutTranslation = InTransform.GetTranslation();
407   Объявляет — const FVector OutRotationAsEuler = InTransform.GetRotation().Euler();
408   Объявляет — const FRotator OutRotator = InTransform.GetRotation().Rotator();
409   Объявляет — const FQuat OutQuat = InTransform.GetRotation();
410   Объявляет — const FVector OutScale = InTransform.GetScale3D();
412   Вызывает SetValue(Context, OutTranslation, &Translation)
413   Вызывает SetValue(Context, OutRotationAsEuler, &Rotation)
414   Вызывает SetValue(Context, OutRotator, &Rotator)
415   Вызывает SetValue(Context, OutQuat, &Quat)
416   Вызывает SetValue(Context, OutScale, &Scale)
```

<a id="sym-247942"></a>

## FMakePlaneDataflowNode::FMakePlaneDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionMakeNodes.cpp, строка 422 · function

```
FMakePlaneDataflowNode::FMakePlaneDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 422–428

```
423 Инициализирует — : FDataflowNode(InParam, InGuid)
425 Вызывает RegisterInputConnection(&BasePoint).SetCanHidePin(true).SetPinIsHidden(true)
426 Вызывает RegisterInputConnection(&Normal).SetCanHidePin(true).SetPinIsHidden(true)
427 Вызывает RegisterOutputConnection(&Plane)
```

<a id="sym-247943"></a>

## FMakePlaneDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionMakeNodes.cpp, строка 430 · function

```
void FMakePlaneDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 430–441

```
432 Если (Out->IsA(&Plane))
434   Объявляет — const FVector InBasePoint = GetValue(Context, &BasePoint);
435   Объявляет — const FVector InNormal = GetValue(Context, &Normal);
437   Объявляет — const FPlane OutPlane = FPlane(InBasePoint, InNormal);
439   Вызывает SetValue(Context, OutPlane, &Plane)
```

<a id="sym-247944"></a>

## FMakePlaneDataflowNode::CanDebugDrawViewMode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionMakeNodes.cpp, строка 444 · function

```
bool FMakePlaneDataflowNode::CanDebugDrawViewMode(const FName & ViewModeName) const
```

Результат определяет оператор == для левого операнда ViewModeName и правого операнда UE::Dataflow::FDataflowConstruction3DViewMode::Name.

AST · строки 444–447

```
446 Возвращает ViewModeName == UE::Dataflow::FDataflowConstruction3DViewMode::Name
```

<a id="sym-247945"></a>

## FMakePlaneDataflowNode::DebugDraw

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionMakeNodes.cpp, строка 449 · function

```
void FMakePlaneDataflowNode::DebugDraw(UE::Dataflow::FContext & Context,IDataflowDebugDrawInterface & DataflowRenderingInterface,const FDebugDrawParameters & DebugDrawParameters) const
```

AST · строки 449–479

```
451 Если ((DebugDrawParameters.bNodeIsSelected || DebugDrawParameters.bNodeIsPinned))
453   Вызывает DebugDrawRenderSettings.SetDebugDrawSettings(DataflowRenderingInterface)
455   Объявляет — const FVector InBasePoint = GetValue(Context, &BasePoint);
456   Объявляет — FVector InNormal = GetValue(Context, &Normal);
458   Объявляет — FSimpleDebugDrawMesh Mesh;
459   Вызывает Mesh.MakeRectangleMesh(FVector(0.0), PlaneSizeMultiplier * 10.f, PlaneSizeMultiplier * 10.f, 11, 11)
461   Объявляет — const FVector Up = FVector::UpVector;
462   Объявляет — FQuat Quat = FQuat::FindBetweenVectors(Up, Normal);
464   Объявляет — FTransform PlaneTransform = FTransform::Identity;
465   Вызывает PlaneTransform.SetRotation(Quat)
466   Вызывает PlaneTransform.SetTranslation(InBasePoint)
468   Цикл — for (int32 VertexIdx = 0; VertexIdx < Mesh.GetMaxVertexIndex(); ++VertexIdx)
470     Записывает в Mesh.Vertices[VertexIdx] значение PlaneTransform.TransformPosition(Mesh.Vertices[VertexIdx])
473   Вызывает DataflowRenderingInterface.DrawMesh(Mesh)
476   Вызывает InNormal.Normalize()
477   Вызывает DataflowRenderingInterface.DrawLine(InBasePoint, InBasePoint + InNormal * 2.f)
```

<a id="sym-247946"></a>

## FMakeIntArrayDataflowNode::FMakeIntArrayDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionMakeNodes.cpp, строка 484 · function

```
FMakeIntArrayDataflowNode::FMakeIntArrayDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 484–490

```
485 Инициализирует — : FDataflowNode(InParam, InGuid)
487 Вызывает RegisterInputConnection(&Start)
488 Вызывает RegisterInputConnection(&Count)
489 Вызывает RegisterOutputConnection(&IntArray)
```

<a id="sym-247947"></a>

## FMakeIntArrayDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionMakeNodes.cpp, строка 492 · function

```
void FMakeIntArrayDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 492–514

```
494 Если (Out->IsA(&IntArray))
496   Объявляет — const int32 InStart = GetValue(Context, &Start);
497   Объявляет — const int32 InCount = FMath::Max(0, GetValue(Context, &Count));
499   Объявляет — TArray<int32> OutIntArray;
500   Вызывает OutIntArray.SetNumUninitialized(InCount)
502   Цикл — for (int32 Idx = 0; Idx < InCount; ++Idx)
504     Записывает в OutIntArray[Idx] значение InStart + Idx
507   Если (bReverseOrder)
509     Вызывает Algo::Reverse(OutIntArray)
512   Вызывает SetValue(Context, OutIntArray, &IntArray)
```

<a id="sym-247948"></a>

## FMakeIntArrayFromListDataflowNode::FMakeIntArrayFromListDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionMakeNodes.cpp, строка 518 · function

```
FMakeIntArrayFromListDataflowNode::FMakeIntArrayFromListDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 518–522

```
519 Инициализирует — : FDataflowNode(InParam, InGuid)
521 Вызывает RegisterOutputConnection(&IntArray)
```

<a id="sym-247949"></a>

## FMakeIntArrayFromListDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionMakeNodes.cpp, строка 524 · function

```
void FMakeIntArrayFromListDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 524–550

```
526 Если (Out->IsA(&IntArray))
528   Объявляет — TArray<int32> OutIntArray;
530   Объявляет — using namespace UE::Dataflow::Utils;
532   Объявляет — EErrorCode ErrorCode = UE::Dataflow::Utils::ParseIndicesStr(List, OutIntArray);
534   Если (ErrorCode == EErrorCode::InvalidChars)
536     Вызывает SetError(Context, &IntArray, TEXT("Invalid character(s) specified in list"))
538   Иначе
538     Если (ErrorCode == EErrorCode::InvalidFormatInSegment)
540       Вызывает SetError(Context, &IntArray, TEXT("Invalid format in segment"))
543   Если (bReverseOrder)
545     Вызывает Algo::Reverse(OutIntArray)
548   Вызывает SetValue(Context, OutIntArray, &IntArray)
```

<a id="sym-247950"></a>

## FMakePlaneDataflowNode_v2::FMakePlaneDataflowNode_v2

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionMakeNodes.cpp, строка 554 · function

```
FMakePlaneDataflowNode_v2::FMakePlaneDataflowNode_v2(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 554–560

```
555 Инициализирует — : FDataflowNode(InParam, InGuid)
557 Вызывает RegisterInputConnection(&BasePoint).SetCanHidePin(true).SetPinIsHidden(true)
558 Вызывает RegisterInputConnection(&Normal).SetCanHidePin(true).SetPinIsHidden(true)
559 Вызывает RegisterOutputConnection(&Plane)
```

<a id="sym-247951"></a>

## FMakePlaneDataflowNode_v2::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionMakeNodes.cpp, строка 562 · function

```
void FMakePlaneDataflowNode_v2::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 562–573

```
564 Если (Out->IsA(&Plane))
566   Объявляет — const FVector InBasePoint = GetValue(Context, &BasePoint);
567   Объявляет — const FVector InNormal = GetValue(Context, &Normal);
569   Объявляет — FDataflowPlane OutPlane = FDataflowPlane(InBasePoint, InNormal);
571   Вызывает SetValue(Context, OutPlane, &Plane)
```

<a id="sym-247952"></a>

## FMakePointsDataflowNode_v2::FMakePointsDataflowNode_v2

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionMakeNodes.cpp, строка 577 · function

```
FMakePointsDataflowNode_v2::FMakePointsDataflowNode_v2(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 577–581

```
578 Инициализирует — : FDataflowNode(InParam, InGuid)
580 Вызывает RegisterOutputConnection(&Points)
```

<a id="sym-247953"></a>

## FMakePointsDataflowNode_v2::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionMakeNodes.cpp, строка 583 · function

```
void FMakePointsDataflowNode_v2::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 583–594

```
585 Если (Out->IsA(&Points))
587   Объявляет — FDataflowPoints OutPoints;
589   Объявляет — GeometryCollection::Facades::FPointsFacade PointFacadeInPoints = OutPoints.GetPointsFacade();
590   Вызывает PointFacadeInPoints.AddPoints(Point)
592   Вызывает SetValue(Context, MoveTemp(OutPoints), &Points)
```

<a id="sym-247954"></a>

## FMakeNumericArrayDataflowNode::FMakeNumericArrayDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionMakeNodes.cpp, строка 598 · function

```
FMakeNumericArrayDataflowNode::FMakeNumericArrayDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 598–607

```
599 Инициализирует — : FDataflowNode(InParam, InGuid)
601 Вызывает RegisterInputConnection(&NumElements)
602 Вызывает RegisterInputConnection(&DefaultValue)
603 Вызывает RegisterInputConnection(&Generator)
604 Вызывает RegisterOutputConnection(&Array)
606 Записывает в DefaultValue.Value значение 0.0
```

<a id="sym-247955"></a>

## FMakeNumericArrayDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionMakeNodes.cpp, строка 609 · function

```
void FMakeNumericArrayDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 609–624

```
611 Если (Out->IsA(&Array))
613   Объявляет — const int32 InNumElements = FMath::Max(0, GetValue(Context, &NumElements));
614   Объявляет — const double InDefaultValue = GetValue(Context, &DefaultValue);
616   Объявляет — TArray<double> OutArray;
617   Вызывает OutArray.Init(InDefaultValue, InNumElements)
619   Объявляет — const FDataflowValueGenerator& InGenerator = GetValue(Context, &Generator);
620   Вызывает InGenerator.GenerateValues(OutArray)
622   Вызывает SetValue(Context, MoveTemp(OutArray), &Array)
```

<a id="sym-247956"></a>

## UE::Dataflow::RegisterGeometryCollectionMaterialInterfaceNodes

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionMaterialInterfaceNodes.cpp, строка 22 · function

```
void UE::Dataflow::RegisterGeometryCollectionMaterialInterfaceNodes()
```

AST · строки 22–41

```
24 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FMakeMaterialInterfaceArrayDataflowNode)
25 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FGetMaterialInterfaceAssetDataflowNode)
26 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FSetIntoMaterialInterfaceArrayDataflowNode)
27 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FAddToMaterialInterfaceArrayDataflowNode)
28 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FAssignMaterialInterfaceToCollectionDataflowNode)
29 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FMaterialInterfaceTextureOverrideDataflowNode)
31 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FMaterialInterfaceSetFloatParameterDataflowNode)
32 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FMaterialInterfaceSetVectorParameterDataflowNode)
33 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FMaterialInterfaceSetTexture2DParameterDataflowNode)
34 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FMaterialInterfaceTerminalDataflowNode)
37 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FGetMaterialInterfaceArraySizeDataflowNode)
38 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FGetFromMaterialInterfaceArrayDataflowNode)
40 Вызывает DATAFLOW_NODE_REGISTER_GETTER_FOR_ASSET(UMaterialInterface, FGetMaterialInterfaceAssetDataflowNode)
```

<a id="sym-247957"></a>

## FMakeMaterialInterfaceArrayDataflowNode::FMakeMaterialInterfaceArrayDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionMaterialInterfaceNodes.cpp, строка 45 · function

```
FMakeMaterialInterfaceArrayDataflowNode::FMakeMaterialInterfaceArrayDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 45–49

```
46 Инициализирует — : FDataflowNode(InParam, InGuid)
48 Вызывает RegisterOutputConnection(&MaterialArray)
```

<a id="sym-247958"></a>

## FMakeMaterialInterfaceArrayDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionMaterialInterfaceNodes.cpp, строка 51 · function

```
void FMakeMaterialInterfaceArrayDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 51–57

```
53 Если (Out->IsA(&MaterialArray))
55   Вызывает SetValue(Context, MaterialArray, &MaterialArray)
```

<a id="sym-247959"></a>

## FGetMaterialInterfaceAssetDataflowNode::FGetMaterialInterfaceAssetDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionMaterialInterfaceNodes.cpp, строка 60 · function

```
FGetMaterialInterfaceAssetDataflowNode::FGetMaterialInterfaceAssetDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 60–64

```
61 Инициализирует — : FDataflowNode(InParam, InGuid)
63 Вызывает RegisterOutputConnection(&Material)
```

<a id="sym-247960"></a>

## FGetMaterialInterfaceAssetDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionMaterialInterfaceNodes.cpp, строка 66 · function

```
void FGetMaterialInterfaceAssetDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 66–72

```
68 Если (Out->IsA(&Material))
70   Вызывает SetValue(Context, Material, &Material)
```

<a id="sym-247961"></a>

## FGetMaterialInterfaceAssetDataflowNode::SupportsAssetProperty

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionMaterialInterfaceNodes.cpp, строка 74 · function

```
bool FGetMaterialInterfaceAssetDataflowNode::SupportsAssetProperty(UObject * Asset) const
```

AST · строки 74–77

```
76 Возвращает (Cast<UMaterialInterface>(Asset) != nullptr)
```

<a id="sym-247962"></a>

## FGetMaterialInterfaceAssetDataflowNode::SetAssetProperty

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionMaterialInterfaceNodes.cpp, строка 79 · function

```
void FGetMaterialInterfaceAssetDataflowNode::SetAssetProperty(UObject * Asset)
```

AST · строки 79–85

```
81 Если (UMaterialInterface* MaterialAsset = Cast<UMaterialInterface>(Asset))
83   Записывает в Material значение MaterialAsset
```

<a id="sym-247963"></a>

## FGetMaterialInterfaceArraySizeDataflowNode::FGetMaterialInterfaceArraySizeDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionMaterialInterfaceNodes.cpp, строка 88 · function

```
FGetMaterialInterfaceArraySizeDataflowNode::FGetMaterialInterfaceArraySizeDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 88–94

```
89 Инициализирует — : FDataflowNode(InParam, InGuid)
91 Вызывает RegisterInputConnection(&MaterialArray)
92 Вызывает RegisterOutputConnection(&MaterialArray, &MaterialArray)
93 Вызывает RegisterOutputConnection(&Size)
```

<a id="sym-247964"></a>

## FGetMaterialInterfaceArraySizeDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionMaterialInterfaceNodes.cpp, строка 96 · function

```
void FGetMaterialInterfaceArraySizeDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 96–107

```
98 Если (Out->IsA(&MaterialArray))
100   Вызывает SafeForwardInput(Context, &MaterialArray, &MaterialArray)
102 Иначе
102   Если (Out->IsA(&Size))
104     Объявляет — const TArray<TObjectPtr<UMaterialInterface>>& InMaterialArray = GetValue(Context, &MaterialArray);
105     Вызывает SetValue(Context, InMaterialArray.Num(), &Size)
```

<a id="sym-247965"></a>

## FGetFromMaterialInterfaceArrayDataflowNode::FGetFromMaterialInterfaceArrayDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionMaterialInterfaceNodes.cpp, строка 111 · function

```
FGetFromMaterialInterfaceArrayDataflowNode::FGetFromMaterialInterfaceArrayDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 111–118

```
112 Инициализирует — : FDataflowNode(InParam, InGuid)
114 Вызывает RegisterInputConnection(&MaterialArray)
115 Вызывает RegisterInputConnection(&Index)
116 Вызывает RegisterOutputConnection(&MaterialArray, &MaterialArray)
117 Вызывает RegisterOutputConnection(&Material)
```

<a id="sym-247966"></a>

## FGetFromMaterialInterfaceArrayDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionMaterialInterfaceNodes.cpp, строка 120 · function

```
void FGetFromMaterialInterfaceArrayDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 120–138

```
122 Если (Out->IsA(&MaterialArray))
124   Вызывает SafeForwardInput(Context, &MaterialArray, &MaterialArray)
126 Иначе
126   Если (Out->IsA(&Material))
128     Объявляет — const TArray<TObjectPtr<UMaterialInterface>>& InMaterialArray = GetValue(Context, &MaterialArray);
129     Объявляет — const int32 InIndex = GetValue(Context, &Index);
131     Объявляет — TObjectPtr<UMaterialInterface> OutMaterial = nullptr;
132     Если (InMaterialArray.IsValidIndex(InIndex))
134       Записывает в OutMaterial значение InMaterialArray[InIndex]
136     Вызывает SetValue(Context, OutMaterial, &Material)
```

<a id="sym-247967"></a>

## FSetIntoMaterialInterfaceArrayDataflowNode::FSetIntoMaterialInterfaceArrayDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionMaterialInterfaceNodes.cpp, строка 142 · function

```
FSetIntoMaterialInterfaceArrayDataflowNode::FSetIntoMaterialInterfaceArrayDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 142–149

```
143 Инициализирует — : FDataflowNode(InParam, InGuid)
145 Вызывает RegisterInputConnection(&MaterialArray)
146 Вызывает RegisterInputConnection(&Material)
147 Вызывает RegisterInputConnection(&Index)
148 Вызывает RegisterOutputConnection(&MaterialArray, &MaterialArray)
```

<a id="sym-247968"></a>

## FSetIntoMaterialInterfaceArrayDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionMaterialInterfaceNodes.cpp, строка 151 · function

```
void FSetIntoMaterialInterfaceArrayDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 151–165

```
153 Если (Out->IsA(&MaterialArray))
155   Объявляет — TArray<TObjectPtr<UMaterialInterface>> InMaterialArray = GetValue(Context, &MaterialArray);
156   Объявляет — TObjectPtr<UMaterialInterface> InMaterial = GetValue(Context, &Material);
157   Объявляет — const int32 InIndex = GetValue(Context, &Index);
159   Если (InMaterialArray.IsValidIndex(InIndex))
161     Записывает в InMaterialArray[InIndex] значение InMaterial
163   Вызывает SetValue(Context, MoveTemp(InMaterialArray), &MaterialArray)
```

<a id="sym-247969"></a>

## FAddToMaterialInterfaceArrayDataflowNode::FAddToMaterialInterfaceArrayDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionMaterialInterfaceNodes.cpp, строка 169 · function

```
FAddToMaterialInterfaceArrayDataflowNode::FAddToMaterialInterfaceArrayDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 169–180

```
170 Инициализирует — : FDataflowNode(InParam, InGuid)
172 Вызывает RegisterInputConnection(&MaterialArray)
173 Вызывает RegisterOutputConnection(&MaterialArray, &MaterialArray)
176 Цикл — for (int32 Index = 0; Index < NumInitialVariableInputs; ++Index)
178   Вызывает AddPins()
```

<a id="sym-247970"></a>

## FAddToMaterialInterfaceArrayDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionMaterialInterfaceNodes.cpp, строка 182 · function

```
void FAddToMaterialInterfaceArrayDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 182–194

```
184 Если (Out->IsA(&MaterialArray))
186   Объявляет — TArray<TObjectPtr<UMaterialInterface>> InMaterialArray = GetValue(Context, &MaterialArray);
187   Цикл — for (int32 Index = 0; Index < MaterialsToAdd.Num(); ++Index)
189     Объявляет — const TObjectPtr<UMaterialInterface> MaterialToAdd = GetValue(Context,GetConnectionReference(Index));
190     Вызывает InMaterialArray.Add(MaterialToAdd)
192   Вызывает SetValue(Context, MoveTemp(InMaterialArray), &MaterialArray)
```

<a id="sym-247971"></a>

## FAddToMaterialInterfaceArrayDataflowNode::CanAddPin

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionMaterialInterfaceNodes.cpp, строка 196 · function

```
bool FAddToMaterialInterfaceArrayDataflowNode::CanAddPin() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 196–199

```
198 Возвращает true
```

<a id="sym-247972"></a>

## FAddToMaterialInterfaceArrayDataflowNode::CanRemovePin

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionMaterialInterfaceNodes.cpp, строка 201 · function

```
bool FAddToMaterialInterfaceArrayDataflowNode::CanRemovePin() const
```

AST · строки 201–204

```
203 Возвращает MaterialsToAdd.Num() > 0
```

<a id="sym-247973"></a>

## FAddToMaterialInterfaceArrayDataflowNode::GetConnectionReference

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionMaterialInterfaceNodes.cpp, строка 206 · function

```
UE::Dataflow::TConnectionReference<TObjectPtr<UMaterialInterface>> FAddToMaterialInterfaceArrayDataflowNode::GetConnectionReference(int32 Index) const
```

AST · строки 206–209

```
208 Возвращает { &MaterialsToAdd[Index], Index, &MaterialsToAdd }
```

<a id="sym-247974"></a>

## FAddToMaterialInterfaceArrayDataflowNode::AddPins

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionMaterialInterfaceNodes.cpp, строка 211 · function

```
TArray<UE::Dataflow::FPin> FAddToMaterialInterfaceArrayDataflowNode::AddPins()
```

AST · строки 211–216

```
213 Объявляет — const int32 Index = MaterialsToAdd.AddDefaulted();
214 Объявляет — const FDataflowInput& Input = RegisterInputArrayConnection(GetConnectionReference(Index));
215 Возвращает { { UE::Dataflow::FPin::EDirection::INPUT, Input.GetType(), Input.GetName() } }
```

<a id="sym-247975"></a>

## FAddToMaterialInterfaceArrayDataflowNode::GetPinsToRemove

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionMaterialInterfaceNodes.cpp, строка 218 · function

```
TArray<UE::Dataflow::FPin> FAddToMaterialInterfaceArrayDataflowNode::GetPinsToRemove() const
```

AST · строки 218–227

```
220 Объявляет — const int32 Index = (MaterialsToAdd.Num() - 1);
221 Вызывает check(MaterialsToAdd.IsValidIndex(Index))
222 Если (const FDataflowInput* const Input = FindInput(GetConnectionReference(Index)))
224   Возвращает { { UE::Dataflow::FPin::EDirection::INPUT, Input->GetType(), Input->GetName() } }
226 Возвращает Super::GetPinsToRemove()
```

<a id="sym-247976"></a>

## FAddToMaterialInterfaceArrayDataflowNode::OnPinRemoved

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionMaterialInterfaceNodes.cpp, строка 229 · function

```
void FAddToMaterialInterfaceArrayDataflowNode::OnPinRemoved(const UE::Dataflow::FPin & Pin)
```

AST · строки 229–242

```
231 Объявляет — const int32 Index = MaterialsToAdd.Num() - 1;
232 Вызывает check(MaterialsToAdd.IsValidIndex(Index))
233 Ветка препроцессора — #if DO_CHECK
234   Объявляет — const FDataflowInput* const Input = FindInput(GetConnectionReference(Index));
235   Вызывает check(Input)
236   Вызывает check(Input->GetName() == Pin.Name)
237   Вызывает check(Input->GetType() == Pin.Type)
239 Вызывает MaterialsToAdd.SetNum(Index)
241 Возвращает Super::OnPinRemoved(Pin)
```

<a id="sym-247977"></a>

## FAddToMaterialInterfaceArrayDataflowNode::PostSerialize

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionMaterialInterfaceNodes.cpp, строка 244 · function

```
void FAddToMaterialInterfaceArrayDataflowNode::PostSerialize(const FArchive & Ar)
```

AST · строки 244–276

```
246 Если (Ar.IsLoading())
248   Вызывает check(MaterialsToAdd.Num() >= 0)
250   Цикл — for (int32 Index = 0; Index < MaterialsToAdd.Num(); ++Index)
252     Вызывает FindOrRegisterInputArrayConnection(GetConnectionReference(Index))
254   Если (Ar.IsTransacting())
257     Объявляет — const int32 NumVariableInputs = (GetNumInputs() - NumOtherInputs);
258     Объявляет — const int32 NumMaterials = MaterialsToAdd.Num();
259     Если (NumVariableInputs > NumMaterials)
263       Вызывает MaterialsToAdd.SetNum(NumVariableInputs)
264       Цикл — for (int32 Index = NumMaterials; Index < MaterialsToAdd.Num(); ++Index)
266         Вызывает UnregisterInputConnection(GetConnectionReference(Index))
268       Вызывает MaterialsToAdd.SetNum(NumMaterials)
271   Иначе
273     Вызывает ensureAlways(MaterialsToAdd.Num() + NumOtherInputs == GetNumInputs())
```

<a id="sym-247978"></a>

## FAssignMaterialInterfaceToCollectionDataflowNode::FAssignMaterialInterfaceToCollectionDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionMaterialInterfaceNodes.cpp, строка 280 · function

```
FAssignMaterialInterfaceToCollectionDataflowNode::FAssignMaterialInterfaceToCollectionDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 280–290

```
281 Инициализирует — : FDataflowNode(InParam, InGuid)
283 Вызывает RegisterInputConnection(&Collection)
284 Вызывает RegisterInputConnection(&FaceSelection)
285 Вызывает RegisterInputConnection(&MaterialArray)
286 Вызывает RegisterInputConnection(&Material)
287 Вызывает RegisterOutputConnection(&Collection, &Collection)
288 Вызывает RegisterOutputConnection(&MaterialArray, &MaterialArray)
289 Вызывает RegisterOutputConnection(&MaterialIndex)
```

<a id="sym-247979"></a>

## FAssignMaterialInterfaceToCollectionDataflowNode::AddOrMergeMaterialToArray

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionMaterialInterfaceNodes.cpp, строка 292 · function

```
int32 FAssignMaterialInterfaceToCollectionDataflowNode::AddOrMergeMaterialToArray(TArray<TObjectPtr<UMaterialInterface>> & InOutMaterials,TObjectPtr<UMaterialInterface> InMaterialToAdd) const
```

AST · строки 292–299

```
294 Если (bMergeDuplicateMaterials)
296   Возвращает InOutMaterials.AddUnique(InMaterialToAdd)
298 Возвращает InOutMaterials.Add(InMaterialToAdd)
```

<a id="sym-247980"></a>

## FAssignMaterialInterfaceToCollectionDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionMaterialInterfaceNodes.cpp, строка 301 · function

```
void FAssignMaterialInterfaceToCollectionDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 301–349

```
303 Если (Out->IsA(&Collection))
305   Объявляет — FManagedArrayCollection InCollection = GetValue<FManagedArrayCollection>(Context, &Collection);
306   Объявляет — FDataflowFaceSelection InFaceSelection = GetValue<FDataflowFaceSelection>(Context, &FaceSelection);
307   Объявляет — TArray<TObjectPtr<UMaterialInterface>> InMaterialArray = GetValue(Context, &MaterialArray);
308   Объявляет — TObjectPtr<UMaterialInterface> InMaterial = GetValue(Context, &Material);
311   Объявляет — const int32 InMaterialIndex = AddOrMergeMaterialToArray(InMaterialArray, InMaterial);
313   Объявляет — const int32 NumFaces = InCollection.NumElements(FGeometryCollection::FacesGroup);
314   Если (!IsConnected(&FaceSelection))
317     Вызывает InFaceSelection.InitializeFromCollection(InCollection, true)
320   Объявляет — static const FName MaterialIdAttributeName = "MaterialID";
321   Если (InFaceSelection.Num() <= NumFaces && InCollection.HasAttribute(MaterialIdAttributeName, FGeometryCollection::FacesGroup))
324     Объявляет — TManagedArray<int32>& MaterialIDs = InCollection.ModifyAttribute<int32>(MaterialIdAttributeName, FGeometryCollection::FacesGroup);
327     Цикл — for (int32 FaceIdx = 0; FaceIdx < InFaceSelection.Num(); ++FaceIdx)
329       Если (InFaceSelection.IsSelected(FaceIdx))
331         Записывает в MaterialIDs[FaceIdx] значение InMaterialIndex
336   Вызывает SetValue(Context, MoveTemp(InCollection), &Collection)
339 Иначе
339   Если (Out->IsA(&MaterialArray) || Out->IsA(&MaterialIndex))
341     Объявляет — TArray<TObjectPtr<UMaterialInterface>> InMaterialArray = GetValue(Context, &MaterialArray);
342     Объявляет — TObjectPtr<UMaterialInterface> InMaterial = GetValue(Context, &Material);
344     Объявляет — const int32 InMaterialIndex = AddOrMergeMaterialToArray(InMaterialArray, InMaterial);
346     Вызывает SetValue(Context, InMaterialArray, &MaterialArray)
347     Вызывает SetValue(Context, InMaterialIndex, &MaterialIndex)
```

<a id="sym-247981"></a>

## FMaterialInterfaceTextureOverrideDataflowNode::FMaterialInterfaceTextureOverrideDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionMaterialInterfaceNodes.cpp, строка 352 · function

```
FMaterialInterfaceTextureOverrideDataflowNode::FMaterialInterfaceTextureOverrideDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 352–359

```
353 Инициализирует — : FDataflowNode(InParam, InGuid)
355 Вызывает RegisterInputConnection(&Material)
356 Вызывает RegisterOutputConnection(&Material, &Material)
357 Вызывает RegisterInputConnection(&TargetTexture)
358 Вызывает RegisterInputConnection(&OverrideTexture)
```

<a id="sym-247982"></a>

## FMaterialInterfaceTextureOverrideDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionMaterialInterfaceNodes.cpp, строка 361 · function

```
void FMaterialInterfaceTextureOverrideDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 361–424

```
363 Ветка препроцессора — #if WITH_EDITOR
364   Если (Out->IsA(&Material) && TargetTexture)
366     Объявляет — const TObjectPtr<UTexture2D> InOverrideTexture = GetValue(Context, &OverrideTexture);
368     Если (InOverrideTexture)
370       Если (TObjectPtr<const UMaterialInterface> SourceMaterial = GetValue<TObjectPtr<UMaterialInterface>>(Context, &Material))
372         Цикл с условием — while (const UMaterialInstanceDynamic* const InMID = Cast<const UMaterialInstanceDynamic>(SourceMaterial))
374           Записывает в SourceMaterial значение InMID->Parent
377         Если (const UMaterialInstanceConstant* const SourceMIC = Cast<const UMaterialInstanceConstant>(SourceMaterial))
379           Если (UMaterialInstanceConstant* const DuplicateMaterial = DuplicateObject<UMaterialInstanceConstant>(SourceMIC, nullptr))
381             Перебор — for (FTextureParameterValue& Param : DuplicateMaterial->TextureParameterValues)
383               Если (Param.ParameterValue == TargetTexture)
385                 Вызывает DuplicateMaterial->SetTextureParameterValueEditorOnly(Param.ParameterInfo, InOverrideTexture)
389             Если (const TObjectPtr<UMaterialInterface> OutMI = CastChecked<UMaterialInterface>(DuplicateMaterial))
393               Вызывает SetValue(Context, OutMI, &Material)
394               Завершает вызов без значения
397           Иначе
399             Вызывает Context.Warning(TEXT("Error creating duplicate material"), this, Out)
402         Иначе
406           Вызывает Context.Warning(TEXT("Input material is not a UMaterialInstanceConstant"), this, Out)
409       Иначе
411         Вызывает Context.Warning(TEXT("Input material or its parent is not UMaterialInstanceConstant"), this, Out)
415   Ветка препроцессора — #else // WITH_EDITOR
419     Вызывает Context.Error(TEXT("FMaterialInterfaceTextureOverrideDataflowNode is only available in Editor"), this, Out)
423 Вызывает SafeForwardInput(Context, &Material, &Material)
```

<a id="sym-247983"></a>

## FMaterialInterfaceSetFloatParameterDataflowNode::FMaterialInterfaceSetFloatParameterDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionMaterialInterfaceNodes.cpp, строка 429 · function

```
FMaterialInterfaceSetFloatParameterDataflowNode::FMaterialInterfaceSetFloatParameterDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 429–436

```
430 Инициализирует — : FDataflowNode(InParam, InGuid)
432 Вызывает RegisterInputConnection(&MaterialParameters)
433 Вызывает RegisterInputConnection(&ParameterName)
434 Вызывает RegisterInputConnection(&ParameterValue)
435 Вызывает RegisterOutputConnection(&MaterialParameters, &MaterialParameters)
```

<a id="sym-247984"></a>

## FMaterialInterfaceSetFloatParameterDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionMaterialInterfaceNodes.cpp, строка 438 · function

```
void FMaterialInterfaceSetFloatParameterDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 438–455

```
440 Если (Out->IsA(&MaterialParameters))
442   Объявляет — FDataflowMaterialParameters OutMaterialParameters = GetValue(Context, &MaterialParameters);
444   Объявляет — FDataflowMaterialFloatParameter FloatParameter;
445   Записывает в FloatParameter.Name значение FName(GetValue(Context, &ParameterName))
446   Записывает в FloatParameter.Value значение static_cast<float>(GetValue(Context, &ParameterValue))
448   Если (!FloatParameter.Name.IsNone())
450     Вызывает OutMaterialParameters.FloatParameters.Add(FloatParameter)
453   Вызывает SetValue(Context, MoveTemp(OutMaterialParameters), &MaterialParameters)
```

<a id="sym-247985"></a>

## FMaterialInterfaceSetVectorParameterDataflowNode::FMaterialInterfaceSetVectorParameterDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionMaterialInterfaceNodes.cpp, строка 459 · function

```
FMaterialInterfaceSetVectorParameterDataflowNode::FMaterialInterfaceSetVectorParameterDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 459–466

```
460 Инициализирует — : FDataflowNode(InParam, InGuid)
462 Вызывает RegisterInputConnection(&MaterialParameters)
463 Вызывает RegisterInputConnection(&ParameterName)
464 Вызывает RegisterInputConnection(&ParameterValue)
465 Вызывает RegisterOutputConnection(&MaterialParameters, &MaterialParameters)
```

<a id="sym-247986"></a>

## FMaterialInterfaceSetVectorParameterDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionMaterialInterfaceNodes.cpp, строка 468 · function

```
void FMaterialInterfaceSetVectorParameterDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 468–485

```
470 Если (Out->IsA(&MaterialParameters))
472   Объявляет — FDataflowMaterialParameters OutMaterialParameters = GetValue(Context, &MaterialParameters);
474   Объявляет — FDataflowMaterialVectorParameter VectorParameter;
475   Записывает в VectorParameter.Name значение FName(GetValue(Context, &ParameterName))
476   Записывает в VectorParameter.Value значение GetValue(Context, &ParameterValue)
478   Если (!VectorParameter.Name.IsNone())
480     Вызывает OutMaterialParameters.VectorParameters.Add(VectorParameter)
483   Вызывает SetValue(Context, MoveTemp(OutMaterialParameters), &MaterialParameters)
```

<a id="sym-247987"></a>

## FMaterialInterfaceSetTexture2DParameterDataflowNode::FMaterialInterfaceSetTexture2DParameterDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionMaterialInterfaceNodes.cpp, строка 489 · function

```
FMaterialInterfaceSetTexture2DParameterDataflowNode::FMaterialInterfaceSetTexture2DParameterDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 489–496

```
490 Инициализирует — : FDataflowNode(InParam, InGuid)
492 Вызывает RegisterInputConnection(&MaterialParameters)
493 Вызывает RegisterInputConnection(&ParameterName)
494 Вызывает RegisterInputConnection(&ParameterValue)
495 Вызывает RegisterOutputConnection(&MaterialParameters, &MaterialParameters)
```

<a id="sym-247988"></a>

## FMaterialInterfaceSetTexture2DParameterDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionMaterialInterfaceNodes.cpp, строка 498 · function

```
void FMaterialInterfaceSetTexture2DParameterDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 498–515

```
500 Если (Out->IsA(&MaterialParameters))
502   Объявляет — FDataflowMaterialParameters OutMaterialParameters = GetValue(Context, &MaterialParameters);
504   Объявляет — FDataflowMaterialTextureParameter TextureParameter;
505   Записывает в TextureParameter.Name значение FName(GetValue(Context, &ParameterName))
506   Записывает в TextureParameter.Value значение GetValue(Context, &ParameterValue)
508   Если (!TextureParameter.Name.IsNone())
510     Вызывает OutMaterialParameters.TextureParameters.Add(TextureParameter)
513   Вызывает SetValue(Context, MoveTemp(OutMaterialParameters), &MaterialParameters)
```

<a id="sym-247989"></a>

## FMaterialInterfaceTerminalDataflowNode::FMaterialInterfaceTerminalDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionMaterialInterfaceNodes.cpp, строка 519 · function

```
FMaterialInterfaceTerminalDataflowNode::FMaterialInterfaceTerminalDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 519–526

```
520 Инициализирует — : FDataflowTerminalNode(InParam, InGuid)
522 Вызывает RegisterInputConnection(&Material)
523 Вызывает RegisterInputConnection(&AssetPath)
524 Вызывает RegisterInputConnection(&MaterialParameters)
525 Вызывает RegisterOutputConnection(&Material, &Material)
```

<a id="sym-247990"></a>

## FMaterialInterfaceTerminalDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionMaterialInterfaceNodes.cpp, строка 528 · function

```
void FMaterialInterfaceTerminalDataflowNode::Evaluate(UE::Dataflow::FContext & Context) const
```

AST · строки 528–535

```
532 Объявляет — const FString& InAssetPath = GetValue(Context, &AssetPath);
533 Объявляет — TObjectPtr<UMaterialInterface> OutMaterial = ::LoadObject<UMaterialInterface>(nullptr, InAssetPath);
534 Вызывает SetValue(Context, OutMaterial, &Material)
```

<a id="sym-247991"></a>

## FMaterialInterfaceTerminalDataflowNode::SetAssetValue

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionMaterialInterfaceNodes.cpp, строка 537 · function

```
void FMaterialInterfaceTerminalDataflowNode::SetAssetValue(TObjectPtr<UObject> Asset,UE::Dataflow::FContext & Context) const
```

AST · строки 537–615

```
539 Объявляет — TObjectPtr<UMaterialInterface> NullMaterialPtr = nullptr;
541 Ветка препроцессора — #if WITH_EDITOR
542   Объявляет — const TObjectPtr<UMaterialInterface> ParentMaterial = GetValue(Context, &Material);
543   Если (ParentMaterial == nullptr)
545     Вызывает Context.Warning(TEXT("Parent Material is null, material instance cannot be created"), this)
546     Вызывает SetValue(Context, NullMaterialPtr, &Material)
547     Завершает вызов без значения
550   Объявляет — const FDataflowMaterialParameters& InMaterialParameters = GetValue(Context, &MaterialParameters);
551   Объявляет — const FString& InAssetPath = GetValue(Context, &AssetPath);
552   Если (!FPackageName::IsValidObjectPath(InAssetPath))
554     Вызывает Context.Warning(FString::Format(TEXT("Asset Path input is not a valid path : {0}"), { InAssetPath }), this)
555     Вызывает SetValue(Context, NullMaterialPtr, &Material)
556     Завершает вызов без значения
559   Объявляет — const FString PackageName = FPackageName::ObjectPathToPackageName(InAssetPath);
561   Объявляет — UPackage* Package = Cast<UPackage>(FindPackage(nullptr, *PackageName));
562   Если (Package == nullptr)
564     Записывает в Package значение CreatePackage(*PackageName)
566   Если (Package == nullptr)
568     Вызывает Context.Warning(FString::Format(TEXT("Failed to find or create package {0}"), { PackageName }), this)
569     Вызывает SetValue(Context, NullMaterialPtr, &Material)
570     Завершает вызов без значения
573   Объявляет — const FString AssetName = FPackageName::GetLongPackageAssetName(PackageName);
574   Объявляет — UMaterialInstanceConstant* MaterialInstance = NewObject<UMaterialInstanceConstant>(Package, UMaterialInstanceConstant::StaticClass(), FName(AssetName), RF_Public | RF_Standalone | RF_Transactional);
575   Если (!MaterialInstance)
577     Вызывает Context.Warning(FString::Format(TEXT("Material instance {0} with cannot be created"), { InAssetPath }), this)
578     Вызывает SetValue(Context, NullMaterialPtr, &Material)
579     Завершает вызов без значения
583   Вызывает MaterialInstance->SetParentEditorOnly(ParentMaterial)
585   Перебор — for (const FDataflowMaterialFloatParameter& FloatParameter : InMaterialParameters.FloatParameters)
587     Вызывает MaterialInstance->SetScalarParameterValueEditorOnly(*FloatParameter.Name.ToString(), FloatParameter.Value)
590   Перебор — for (const FDataflowMaterialVectorParameter& VectorParameter : InMaterialParameters.VectorParameters)
592     Вызывает MaterialInstance->SetVectorParameterValueEditorOnly(*VectorParameter.Name.ToString(), FLinearColor(VectorParameter.Value))
595   Перебор — for (const FDataflowMaterialTextureParameter& TextureParameter : InMaterialParameters.TextureParameters)
597     Вызывает MaterialInstance->SetTextureParameterValueEditorOnly(*TextureParameter.Name.ToString(), TextureParameter.Value.Get())
601   Вызывает MaterialInstance->MarkPackageDirty()
602   Вызывает FAssetRegistryModule::AssetCreated(MaterialInstance)
605   Вызывает MaterialInstance->PreEditChange(nullptr)
606   Вызывает MaterialInstance->PostEditChange()
608   Объявляет — TObjectPtr<UMaterialInterface> OutMaterialInstance = MaterialInstance;
609   Вызывает SetValue(Context, OutMaterialInstance, &Material)
611   Ветка препроцессора — #else
612     Вызывает Context.Error(TEXT("Creation of material instance only supported in Editor"), this)
613     Вызывает SetValue(Context, NullMaterialPtr, &Material)
```

<a id="sym-247992"></a>

## UE::Dataflow::GeometryCollectionMaterialNodes

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionMaterialNodes.cpp, строка 47 · function

```
void UE::Dataflow::GeometryCollectionMaterialNodes()
```

AST · строки 47–56

```
49 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FAddMaterialToCollectionDataflowNode)
50 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FReAssignMaterialInCollectionDataflowNode)
51 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FMaterialsInfoDataflowNode)
52 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FGetMaterialFromMaterialsArrayDataflowNode)
53 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FSetMaterialInMaterialsArrayDataflowNode)
54 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FMakeMaterialDataflowNode)
55 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FMakeMaterialsArrayDataflowNode)
```

<a id="sym-247993"></a>

## FAddMaterialToCollectionDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionMaterialNodes.cpp, строка 60 · function

```
void FAddMaterialToCollectionDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 60–113

```
62 Если (Out->IsA<FManagedArrayCollection>(&Collection) || Out->IsA<TArray<TObjectPtr<UMaterial>>>(&Materials))
64   Объявляет — FManagedArrayCollection InCollection = GetValue<FManagedArrayCollection>(Context, &Collection);
65   Объявляет — TArray<TObjectPtr<UMaterial>> InMaterials = GetValue<TArray<TObjectPtr<UMaterial>>>(Context, &Materials);
66   Объявляет — const FDataflowFaceSelection& InFaceSelection = GetValue<FDataflowFaceSelection>(Context, &FaceSelection);
67   Объявляет — TObjectPtr<UMaterial> InOutsideMaterial = GetValue<TObjectPtr<UMaterial>>(Context, &OutsideMaterial);
68   Объявляет — TObjectPtr<UMaterial> InInsideMaterial = GetValue<TObjectPtr<UMaterial>>(Context, &InsideMaterial);
70   Объявляет — int32 NewIndex;
72   Если (InCollection.HasAttribute("Internal", FGeometryCollection::FacesGroup))
74     Если (bAssignOutsideMaterial || bAssignInsideMaterial)
76       Объявляет — TManagedArray<int32>& MaterialIDs = InCollection.ModifyAttribute<int32>("MaterialID", FGeometryCollection::FacesGroup);
78       Объявляет — const TManagedArray<bool>& Internals = InCollection.GetAttribute<bool>("Internal", FGeometryCollection::FacesGroup);
80       Если (bAssignOutsideMaterial)
82         Записывает в NewIndex значение InMaterials.Add(InOutsideMaterial)
85         Цикл — for (int32 FaceIdx = 0; FaceIdx < InFaceSelection.Num(); ++FaceIdx)
87           Если (!Internals[FaceIdx] && InFaceSelection.IsSelected(FaceIdx))
89             Записывает в MaterialIDs[FaceIdx] значение NewIndex
94       Если (bAssignInsideMaterial)
96         Записывает в NewIndex значение InMaterials.Add(InInsideMaterial)
99         Цикл — for (int32 FaceIdx = 0; FaceIdx < InFaceSelection.Num(); ++FaceIdx)
101           Если (Internals[FaceIdx] && InFaceSelection.IsSelected(FaceIdx))
103             Записывает в MaterialIDs[FaceIdx] значение NewIndex
110   Вызывает SetValue(Context, MoveTemp(InMaterials), &Materials)
111   Вызывает SetValue(Context, MoveTemp(InCollection), &Collection)
```

<a id="sym-247994"></a>

## FReAssignMaterialInCollectionDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionMaterialNodes.cpp, строка 116 · function

```
void FReAssignMaterialInCollectionDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 116–173

```
118 Если (Out->IsA<FManagedArrayCollection>(&Collection))
120   Объявляет — FManagedArrayCollection InCollection = GetValue<FManagedArrayCollection>(Context, &Collection);
121   Объявляет — const FDataflowFaceSelection& InFaceSelection = GetValue<FDataflowFaceSelection>(Context, &FaceSelection);
122   Объявляет — const TArray<TObjectPtr<UMaterial>>& InMaterials = GetValue<TArray<TObjectPtr<UMaterial>>>(Context, &Materials);
123   Объявляет — int32 InOutsideMaterialIdx = GetValue<int32>(Context, &OutsideMaterialIdx);
124   Объявляет — int32 InInsideMaterialIdx = GetValue<int32>(Context, &InsideMaterialIdx);
126   Если (InMaterials.Num() > 0)
128     Если (InCollection.HasAttribute("Internal", FGeometryCollection::FacesGroup))
130       Если (bAssignOutsideMaterial || bAssignInsideMaterial)
132         Объявляет — TManagedArray<int32>& MaterialIDs = InCollection.ModifyAttribute<int32>("MaterialID", FGeometryCollection::FacesGroup);
134         Объявляет — const TManagedArray<bool>& Internals = InCollection.GetAttribute<bool>("Internal", FGeometryCollection::FacesGroup);
136         Если (bAssignOutsideMaterial)
138           Если (InOutsideMaterialIdx >= 0 && InOutsideMaterialIdx < InMaterials.Num())
141             Цикл — for (int32 FaceIdx = 0; FaceIdx < InFaceSelection.Num(); ++FaceIdx)
143               Если (!Internals[FaceIdx] && InFaceSelection.IsSelected(FaceIdx))
145                 Записывает в MaterialIDs[FaceIdx] значение InOutsideMaterialIdx
151         Если (bAssignInsideMaterial)
153           Если (InInsideMaterialIdx >= 0 && InInsideMaterialIdx < InMaterials.Num())
156             Цикл — for (int32 FaceIdx = 0; FaceIdx < InFaceSelection.Num(); ++FaceIdx)
158               Если (Internals[FaceIdx] && InFaceSelection.IsSelected(FaceIdx))
160                 Записывает в MaterialIDs[FaceIdx] значение InInsideMaterialIdx
170   Вызывает SetValue(Context, MoveTemp(InCollection), &Collection)
171   Вызывает SetValue(Context, InMaterials, &Materials)
```

<a id="sym-247995"></a>

## FMaterialsInfoDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionMaterialNodes.cpp, строка 176 · function

```
void FMaterialsInfoDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 176–199

```
178 Если (Out->IsA<FString>(&String))
180   Объявляет — const TArray<TObjectPtr<UMaterial>>& InMaterials = GetValue<TArray<TObjectPtr<UMaterial>>>(Context, &Materials);
182   Объявляет — FString OutputStr;
184   Вызывает OutputStr.Appendf(TEXT("\n----------------------------------------\n"))
185   Вызывает OutputStr.Appendf(TEXT("Number of Materials: %d\n"), InMaterials.Num())
187   Объявляет — int32 Idx = 0;
188   Перебор — for (const TObjectPtr<UMaterial>& Material : InMaterials)
190     Вызывает OutputStr.Appendf(TEXT("%4d: %s\n"), Idx, *(Material->GetFullName()))
192     Операция — Idx++
195   Вызывает OutputStr.Appendf(TEXT("----------------------------------------\n"))
197   Вызывает SetValue(Context, OutputStr, &String)
```

<a id="sym-247996"></a>

## FGetMaterialFromMaterialsArrayDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionMaterialNodes.cpp, строка 202 · function

```
void FGetMaterialFromMaterialsArrayDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 202–221

```
204 Если (Out->IsA<TObjectPtr<UMaterial>>(&Material))
206   Объявляет — const TArray<TObjectPtr<UMaterial>>& InMaterials = GetValue<TArray<TObjectPtr<UMaterial>>>(Context, &Materials);
207   Объявляет — int32 InMaterialIdx = GetValue<int32>(Context, &MaterialIdx);
209   Если (InMaterials.Num() > 0)
211     Если (InMaterialIdx >= 0 && InMaterialIdx < InMaterials.Num())
213       Вызывает SetValue(Context, InMaterials[InMaterialIdx], &Material)
215       Завершает вызов без значения
219   Вызывает SetValue(Context, TObjectPtr<UMaterial>(), &Material)
```

<a id="sym-247997"></a>

## FSetMaterialInMaterialsArrayDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionMaterialNodes.cpp, строка 224 · function

```
void FSetMaterialInMaterialsArrayDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 224–246

```
226 Если (Out->IsA<TArray<TObjectPtr<UMaterial>>>(&Materials))
228   Объявляет — TArray<TObjectPtr<UMaterial>> InMaterials = GetValue<TArray<TObjectPtr<UMaterial>>>(Context, &Materials);
229   Объявляет — TObjectPtr<UMaterial> InMaterial = GetValue<TObjectPtr<UMaterial>>(Context, &Material);
230   Объявляет — int32 InMaterialIdx = GetValue<int32>(Context, &MaterialIdx);
232   Если (Operation == ESetMaterialOperationTypeEnum::Dataflow_SetMaterialOperationType_Add)
234     Вызывает InMaterials.Add(InMaterial)
236   Иначе
238     Если (InMaterialIdx >= 0 && InMaterialIdx < InMaterials.Num())
240       Вызывает InMaterials.Insert(InMaterial, InMaterialIdx)
244   Вызывает SetValue(Context, MoveTemp(InMaterials), &Materials)
```

<a id="sym-247998"></a>

## FMakeMaterialDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionMaterialNodes.cpp, строка 249 · function

```
void FMakeMaterialDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 249–255

```
251 Если (Out->IsA<TObjectPtr<UMaterial>>(&Material))
253   Вызывает SetValue(Context, InMaterial, &Material)
```

<a id="sym-247999"></a>

## FMakeMaterialsArrayDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionMaterialNodes.cpp, строка 258 · function

```
void FMakeMaterialsArrayDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 258–264

```
260 Если (Out->IsA<TArray<TObjectPtr<UMaterial>>>(&Materials))
262   Вызывает SetValue(Context, TArray<TObjectPtr<UMaterial>>(), &Materials)
```

<a id="sym-248000"></a>

## UE::Dataflow::GeometryCollectionMathNodes

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Private/Dataflow/GeometryCollectionMathNodes.cpp, строка 12 · function

```
void UE::Dataflow::GeometryCollectionMathNodes()
```

AST · строки 12–71

```
14 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FAddDataflowNode)
15 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FSubtractDataflowNode)
16 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FMultiplyDataflowNode)
17 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FSafeDivideDataflowNode)
18 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDivideDataflowNode)
19 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDivisionDataflowNode)
20 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FSafeReciprocalDataflowNode)
21 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FSquareDataflowNode)
22 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FSquareRootDataflowNode)
23 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FInverseSqrtDataflowNode)
24 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FCubeDataflowNode)
25 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FNegateDataflowNode)
26 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FAbsDataflowNode)
27 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FFloorDataflowNode)
28 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FCeilDataflowNode)
29 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FRoundDataflowNode)
30 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FTruncDataflowNode)
31 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FFracDataflowNode)
32 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FMinDataflowNode)
33 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FMaxDataflowNode)
34 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FMin3DataflowNode)
35 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FMax3DataflowNode)
36 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FSignDataflowNode)
37 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FClampDataflowNode)
38 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FFitDataflowNode)
39 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FEFitDataflowNode)
40 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FPowDataflowNode)
41 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FLogDataflowNode)
42 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FLogeDataflowNode)
43 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FLerpDataflowNode)
44 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FWrapDataflowNode)
45 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FExpDataflowNode)
46 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FSinDataflowNode)
47 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FArcSinDataflowNode)
48 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FCosDataflowNode)
49 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FArcCosDataflowNode)
50 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FTanDataflowNode)
51 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FArcTanDataflowNode)
52 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FArcTan2DataflowNode)
53 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FNormalizeToRangeDataflowNode)
54 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FScaleVectorDataflowNode)
55 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDotProductDataflowNode)
56 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FCrossProductDataflowNode)
57 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FNormalizeDataflowNode)
58 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FLengthDataflowNode)
59 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDistanceDataflowNode)
60 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FIsNearlyZeroDataflowNode)
61 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FRandomFloatDataflowNode)
62 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FRandomFloatInRangeDataflowNode)
63 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FRandomUnitVectorDataflowNode)
64 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FRandomUnitVectorInConeDataflowNode)
65 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FRadiansToDegreesDataflowNode)
66 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDegreesToRadiansDataflowNode)
67 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FMathConstantsDataflowNode)
68 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FOneMinusDataflowNode)
69 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FFloatMathExpressionDataflowNode)
70 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FMathExpressionDataflowNode)
```

