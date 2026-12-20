# Записи 1461001–1462000

[По модулям](README.md) · [Предыдущий том](symbols-1461.md) · [Следующий том](symbols-1463.md)

<a id="sym-1461001"></a>

## UE::Mass::Executor::Run

Source/Runtime/MassEntity/Public/MassExecutor.h, строка 22 · prototype

```
void UE::Mass::Executor::Run(FMassRuntimePipeline & RuntimePipeline,FProcessingContext & ProcessingContext)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459128)

Комментарий исходника

```
Executes processors in a given RuntimePipeline
```

<a id="sym-1461002"></a>

## UE::Mass::Executor::Run

Source/Runtime/MassEntity/Public/MassExecutor.h, строка 25 · prototype

```
void UE::Mass::Executor::Run(UMassProcessor & Processor,FProcessingContext & ProcessingContext)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459131)

Комментарий исходника

```
Executes given Processor. Used mainly for triggering calculations via MassCompositeProcessors, e.g processing phases
```

<a id="sym-1461003"></a>

## UE::Mass::Executor::RunSparseEntities

Source/Runtime/MassEntity/Public/MassExecutor.h, строка 32 · prototype

```
void UE::Mass::Executor::RunSparseEntities(FMassRuntimePipeline & RuntimePipeline,FProcessingContext & ProcessingContext,FMassArchetypeHandle Archetype,TConstArrayView<FMassEntityHandle> Entities)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459129)

Комментарий исходника

```
Similar to the Run function, but instead of using all the entities hosted by ProcessingContext.EntitySubsystem
 it is processing only the entities given by EntityID via the Entities input parameter.
 Note that all the entities need to be of Archetype archetype.
 Under the hood the function converts Archetype-Entities pair to FMassArchetypeEntityCollection and calls RunWithCollection.
```

<a id="sym-1461004"></a>

## UE::Mass::Executor::RunSparse

Source/Runtime/MassEntity/Public/MassExecutor.h, строка 35 · function

```
void UE::Mass::Executor::RunSparse(FMassRuntimePipeline & RuntimePipeline,FProcessingContext & ProcessingContext,FMassArchetypeHandle Archetype,TConstArrayView<FMassEntityHandle> Entities)
```

Передаёт управление RunSparseEntities с аргументами RuntimePipeline, ProcessingContext, Archetype, Entities. Сам вызов записан как отдельная инструкция.

AST · строки 35–38

```
37 Вызывает RunSparseEntities(RuntimePipeline, ProcessingContext, Archetype, Entities)
```

<a id="sym-1461005"></a>

## UE::Mass::Executor::RunWithCollection

Source/Runtime/MassEntity/Public/MassExecutor.h, строка 43 · prototype

```
void UE::Mass::Executor::RunWithCollection(FMassRuntimePipeline & RuntimePipeline,FProcessingContext & ProcessingContext,const FMassArchetypeEntityCollection & EntityCollection)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459130)

Комментарий исходника

```
Similar to the Run function, but instead of using all the entities hosted by ProcessingContext.EntitySubsystem
 it is processing only the entities given via the EntityCollection input parameter.
```

<a id="sym-1461006"></a>

## UE::Mass::Executor::RunSparse

Source/Runtime/MassEntity/Public/MassExecutor.h, строка 46 · function

```
void UE::Mass::Executor::RunSparse(FMassRuntimePipeline & RuntimePipeline,FProcessingContext & ProcessingContext,const FMassArchetypeEntityCollection & EntityCollection)
```

Передаёт управление RunWithCollection с аргументами RuntimePipeline, ProcessingContext, EntityCollection. Сам вызов записан как отдельная инструкция.

AST · строки 46–49

```
48 Вызывает RunWithCollection(RuntimePipeline, ProcessingContext, EntityCollection)
```

<a id="sym-1461007"></a>

## UE::Mass::Executor::RunProcessorsView

Source/Runtime/MassEntity/Public/MassExecutor.h, строка 52 · prototype

```
void UE::Mass::Executor::RunProcessorsView(TArrayView<UMassProcessor * const> Processors,FProcessingContext & ProcessingContext,TConstArrayView<FMassArchetypeEntityCollection> EntityCollections={})
```

[Разбор связанной реализации](symbols-1460.md#sym-1459132)

Комментарий исходника

```
Executes given Processors array view. This function gets called under the hood by the rest of Run* functions
```

<a id="sym-1461008"></a>

## UE::Mass::Executor::TriggerParallelTasks

Source/Runtime/MassEntity/Public/MassExecutor.h, строка 60 · prototype

```
FGraphEventRef UE::Mass::Executor::TriggerParallelTasks(UMassProcessor & Processor,FProcessingContext && ProcessingContext,TFunction<void ()> OnDoneNotification,ENamedThreads::Type CurrentThread=ENamedThreads::GameThread,TFunction<void ()> OnPreCommandFlushNotification=TFunction<void ()> ())
```

[Разбор связанной реализации](symbols-1460.md#sym-1459143)

Комментарий исходника

```
Triggers tasks executing Processor (and potentially it's children) and returns the task graph event representing 
 the task (the event will be "completed" once all the processors finish running). 
 @param OnDoneNotification will be called after all the processors are done, just after flushing the command buffer.
 @param OnPreCommandFlushNotification will be called after all the processors are done, just before flushing the command buffer.
```

<a id="sym-1461009"></a>

## UE::Mass::Executor::TriggerParallelTasks

Source/Runtime/MassEntity/Public/MassExecutor.h, строка 65 · prototype

```
FGraphEventRef UE::Mass::Executor::TriggerParallelTasks(UMassProcessor & Processor,FProcessingContext & ProcessingContext,TFunction<void ()> OnDoneNotification,ENamedThreads::Type CurrentThread=ENamedThreads::GameThread)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459144)

<a id="sym-1461010"></a>

## FMassObserversMap::operator *

Source/Runtime/MassEntity/Public/MassObserverManager.h, строка 48 · function

```
TMap<TObjectPtr<const UScriptStruct>,FMassRuntimePipeline> & FMassObserversMap::operator *()
```

Границы Ctags · строки 48–51

```
50 Возвращает Container
```

<a id="sym-1461011"></a>

## FMassObserversMap::DebugAddUniqueProcessors

Source/Runtime/MassEntity/Public/MassObserverManager.h, строка 53 · prototype

```
void FMassObserversMap::DebugAddUniqueProcessors(TArray<const UMassProcessor * > & OutProcessors) const
```

[Разбор связанной реализации](symbols-1460.md#sym-1459155)

<a id="sym-1461012"></a>

## FMassObserverManager::FMassObserverManager

Source/Runtime/MassEntity/Public/MassObserverManager.h, строка 76 · prototype

```
FMassObserverManager::FMassObserverManager()
```

[Разбор связанной реализации](symbols-1460.md#sym-1459156)

<a id="sym-1461013"></a>

## FMassObserverManager::GetEntityManager

Source/Runtime/MassEntity/Public/MassObserverManager.h, строка 78 · prototype

```
FMassEntityManager & FMassObserverManager::GetEntityManager()
```

[Разбор связанной реализации](symbols-1462.md#sym-1461067)

<a id="sym-1461014"></a>

## FMassObserverManager::HasObserversForBitSet

Source/Runtime/MassEntity/Public/MassObserverManager.h, строка 80 · function

```
bool FMassObserverManager::HasObserversForBitSet(const FMassElementBitSet & InQueriedBitSet,const EMassObservedOperation Operation) const
```

AST · строки 80–83

```
82 Возвращает (InQueriedBitSet.IsEmpty() == false) && ObservedElements[static_cast<uint8>(Operation)].HasAny(InQueriedBitSet)
```

<a id="sym-1461015"></a>

## FMassObserverManager::HasObserversForComposition

Source/Runtime/MassEntity/Public/MassObserverManager.h, строка 85 · function

```
bool FMassObserverManager::HasObserversForComposition(const FMassElementBitSet & InQueriedBitSet,const EMassObservedOperation Operation) const
```

Возвращает результат HasObserversForBitSet с аргументами InQueriedBitSet, Operation. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–88

```
87 Возвращает HasObserversForBitSet(InQueriedBitSet, Operation)
```

<a id="sym-1461016"></a>

## FMassObserverManager::HasObserversForComposition

Source/Runtime/MassEntity/Public/MassObserverManager.h, строка 90 · function

```
bool FMassObserverManager::HasObserversForComposition(const FMassArchetypeCompositionDescriptor & Composition,const EMassObservedOperation Operation) const
```

AST · строки 90–93

```
92 Возвращает HasObserversForBitSet(Composition.GetElementsBitSet(), Operation)
```

<a id="sym-1461017"></a>

## FMassObserverManager::OnPostEntitiesCreated

Source/Runtime/MassEntity/Public/MassObserverManager.h, строка 96 · prototype

```
bool FMassObserverManager::OnPostEntitiesCreated(const FMassArchetypeEntityCollection & EntityCollection)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459162)

Комментарий исходника

```
@return whether there are observers watching affected elements
```

<a id="sym-1461018"></a>

## FMassObserverManager::OnPostEntityCreated

Source/Runtime/MassEntity/Public/MassObserverManager.h, строка 99 · prototype

```
bool FMassObserverManager::OnPostEntityCreated(const FMassEntityHandle Entity,const FMassElementBitSet & ElementsBitSet)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459163)

Комментарий исходника

```
@return whether there are observers watching affected elements
```

<a id="sym-1461019"></a>

## FMassObserverManager::OnPostEntityCreated

Source/Runtime/MassEntity/Public/MassObserverManager.h, строка 101 · function

```
bool FMassObserverManager::OnPostEntityCreated(const FMassEntityHandle Entity,const FMassArchetypeCompositionDescriptor & Composition)
```

AST · строки 101–104

```
103 Возвращает OnPostEntityCreated(Entity, Composition.GetElementsBitSet())
```

<a id="sym-1461020"></a>

## FMassObserverManager::OnPreEntitiesDestroyed

Source/Runtime/MassEntity/Public/MassObserverManager.h, строка 107 · prototype

```
bool FMassObserverManager::OnPreEntitiesDestroyed(const FMassArchetypeEntityCollection & EntityCollection)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459164)

Комментарий исходника

```
@return whether there are observers watching affected elements
```

<a id="sym-1461021"></a>

## FMassObserverManager::OnPreEntitiesDestroyed

Source/Runtime/MassEntity/Public/MassObserverManager.h, строка 110 · prototype

```
bool FMassObserverManager::OnPreEntitiesDestroyed(UE::Mass::FProcessingContext & ProcessingContext,const FMassArchetypeEntityCollection & EntityCollection)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459165)

Комментарий исходника

```
@return whether there are observers watching affected elements
```

<a id="sym-1461022"></a>

## FMassObserverManager::OnPreEntityDestroyed

Source/Runtime/MassEntity/Public/MassObserverManager.h, строка 113 · prototype

```
bool FMassObserverManager::OnPreEntityDestroyed(const FMassEntityHandle Entity,const FMassElementBitSet & ElementsBitSet)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459166)

Комментарий исходника

```
@return whether there are observers watching affected elements
```

<a id="sym-1461023"></a>

## FMassObserverManager::OnPreEntityDestroyed

Source/Runtime/MassEntity/Public/MassObserverManager.h, строка 115 · function

```
bool FMassObserverManager::OnPreEntityDestroyed(const FMassArchetypeCompositionDescriptor & ArchetypeComposition,const FMassEntityHandle Entity)
```

AST · строки 115–118

```
117 Возвращает OnPreEntityDestroyed(Entity, ArchetypeComposition.GetElementsBitSet())
```

<a id="sym-1461024"></a>

## FMassObserverManager::OnPostCompositionAdded

Source/Runtime/MassEntity/Public/MassObserverManager.h, строка 121 · function

```
bool FMassObserverManager::OnPostCompositionAdded(const FMassEntityHandle Entity,const FMassElementBitSet & CompositionBitSet)
```

Возвращает результат OnCompositionChanged с аргументами Entity, CompositionBitSet, EMassObservedOperation::AddElement. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–124

```
123 Возвращает OnCompositionChanged(Entity, CompositionBitSet, EMassObservedOperation::AddElement)
```

<a id="sym-1461025"></a>

## FMassObserverManager::OnPreCompositionRemoved

Source/Runtime/MassEntity/Public/MassObserverManager.h, строка 127 · function

```
bool FMassObserverManager::OnPreCompositionRemoved(const FMassEntityHandle Entity,const FMassElementBitSet & CompositionBitSet)
```

Возвращает результат OnCompositionChanged с аргументами Entity, CompositionBitSet, EMassObservedOperation::RemoveElement. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 127–130

```
129 Возвращает OnCompositionChanged(Entity, CompositionBitSet, EMassObservedOperation::RemoveElement)
```

<a id="sym-1461026"></a>

## FMassObserverManager::OnPostCompositionAdded

Source/Runtime/MassEntity/Public/MassObserverManager.h, строка 133 · function

```
bool FMassObserverManager::OnPostCompositionAdded(const FMassEntityHandle Entity,const FMassArchetypeCompositionDescriptor & Composition)
```

AST · строки 133–136

```
135 Возвращает OnPostCompositionAdded(Entity, Composition.GetElementsBitSet())
```

<a id="sym-1461027"></a>

## FMassObserverManager::OnPreCompositionRemoved

Source/Runtime/MassEntity/Public/MassObserverManager.h, строка 139 · function

```
bool FMassObserverManager::OnPreCompositionRemoved(const FMassEntityHandle Entity,const FMassArchetypeCompositionDescriptor & Composition)
```

AST · строки 139–142

```
141 Возвращает OnPreCompositionRemoved(Entity, Composition.GetElementsBitSet())
```

<a id="sym-1461028"></a>

## FMassObserverManager::FCollectionRefOrHandle::UE_NONCOPYABLE

Source/Runtime/MassEntity/Public/MassObserverManager.h, строка 153 · prototype

```
FMassObserverManager::FCollectionRefOrHandle::UE_NONCOPYABLE(FCollectionRefOrHandle)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1461029"></a>

## FMassObserverManager::FCollectionRefOrHandle::FCollectionRefOrHandle

Source/Runtime/MassEntity/Public/MassObserverManager.h, строка 156 · function

```
FMassObserverManager::FCollectionRefOrHandle::FCollectionRefOrHandle(FMassEntityHandle InEntityHandle)
```

AST · строки 156–160

```
157 Инициализирует — : EntityHandle(InEntityHandle) , EntityCollection(DummyCollection)
159 Пустое тело функции.
```

<a id="sym-1461030"></a>

## FMassObserverManager::FCollectionRefOrHandle::FCollectionRefOrHandle

Source/Runtime/MassEntity/Public/MassObserverManager.h, строка 162 · function

```
FMassObserverManager::FCollectionRefOrHandle::FCollectionRefOrHandle(const FMassArchetypeEntityCollection & InEntityCollection)
```

AST · строки 162–165

```
163 Инициализирует — : EntityCollection(InEntityCollection)
164 Пустое тело функции.
```

<a id="sym-1461031"></a>

## FMassObserverManager::OnCompositionChanged

Source/Runtime/MassEntity/Public/MassObserverManager.h, строка 170 · prototype

```
bool FMassObserverManager::OnCompositionChanged(FCollectionRefOrHandle && EntityCollection,const FMassElementBitSet & Composition,const EMassObservedOperation Operation,UE::Mass::FProcessingContext * ProcessingContext=nullptr)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459167)

<a id="sym-1461032"></a>

## FMassObserverManager::OnCompositionChanged

Source/Runtime/MassEntity/Public/MassObserverManager.h, строка 174 · function

```
bool FMassObserverManager::OnCompositionChanged(const FMassArchetypeEntityCollection & EntityCollection,const FMassArchetypeCompositionDescriptor & Composition,const EMassObservedOperation Operation,UE::Mass::FProcessingContext * ProcessingContext=nullptr)
```

AST · строки 174–179

```
177 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MassObserver_OnCompositionChanged_Collection)
178 Возвращает OnCompositionChanged(FCollectionRefOrHandle(EntityCollection), Composition.GetElementsBitSet(), Operation, ProcessingContext)
```

<a id="sym-1461033"></a>

## FMassObserverManager::OnCompositionChanged

Source/Runtime/MassEntity/Public/MassObserverManager.h, строка 181 · function

```
bool FMassObserverManager::OnCompositionChanged(FMassEntityHandle EntityHandle,const FMassArchetypeCompositionDescriptor & Composition,const EMassObservedOperation Operation,UE::Mass::FProcessingContext * ProcessingContext=nullptr)
```

AST · строки 181–186

```
184 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MassObserver_OnCompositionChanged_Entity)
185 Возвращает OnCompositionChanged(FCollectionRefOrHandle(EntityHandle), Composition.GetElementsBitSet(), Operation, ProcessingContext)
```

<a id="sym-1461034"></a>

## FMassObserverManager::OnCompositionChanged

Source/Runtime/MassEntity/Public/MassObserverManager.h, строка 189 · function

```
requires (std::is_same_v<U,FMassFragmentBitSet>||std::is_same_v<U,FMassTagBitSet>)bool FMassObserverManager::OnCompositionChanged(const FMassArchetypeEntityCollection & EntityCollection,T && BitSet,const EMassObservedOperation Operation,UE::Mass::FProcessingContext * ProcessingContext=nullptr)
```

AST · строки 189–193

```
192 Возвращает OnCompositionChanged(EntityCollection, FMassElementBitSet(MoveTemp(BitSet)), Operation, ProcessingContext)
```

<a id="sym-1461035"></a>

## FMassObserverManager::OnCompositionChanged

Source/Runtime/MassEntity/Public/MassObserverManager.h, строка 196 · function

```
requires (std::is_same_v<U,FMassFragmentBitSet>||std::is_same_v<U,FMassTagBitSet>)bool FMassObserverManager::OnCompositionChanged(const FMassEntityHandle Entity,T && BitSet,const EMassObservedOperation Operation,UE::Mass::FProcessingContext * ProcessingContext=nullptr)
```

AST · строки 196–200

```
199 Возвращает OnCompositionChanged(Entity, FMassElementBitSet(MoveTemp(BitSet)), Operation, ProcessingContext)
```

<a id="sym-1461036"></a>

## FMassObserverManager::AddObserverInstance

Source/Runtime/MassEntity/Public/MassObserverManager.h, строка 202 · prototype

```
void FMassObserverManager::AddObserverInstance(TNotNull<const UScriptStruct * > ElementType,EMassObservedOperationFlags OperationFlags,TNotNull<UMassProcessor * > ObserverProcessor)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459171)

<a id="sym-1461037"></a>

## FMassObserverManager::AddObserverInstance

Source/Runtime/MassEntity/Public/MassObserverManager.h, строка 203 · prototype

```
void FMassObserverManager::AddObserverInstance(const UScriptStruct & ElementType,EMassObservedOperation Operation,UMassProcessor & ObserverProcessor)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459172)

<a id="sym-1461038"></a>

## FMassObserverManager::AddObserverInstance

Source/Runtime/MassEntity/Public/MassObserverManager.h, строка 204 · prototype

```
void FMassObserverManager::AddObserverInstance(TNotNull<UMassObserverProcessor * > ObserverProcessor)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459173)

<a id="sym-1461039"></a>

## FMassObserverManager::RemoveObserverInstance

Source/Runtime/MassEntity/Public/MassObserverManager.h, строка 205 · prototype

```
void FMassObserverManager::RemoveObserverInstance(TNotNull<UMassObserverProcessor * > ObserverProcessor)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459174)

<a id="sym-1461040"></a>

## FMassObserverManager::RemoveObserverInstance

Source/Runtime/MassEntity/Public/MassObserverManager.h, строка 206 · prototype

```
void FMassObserverManager::RemoveObserverInstance(TNotNull<const UScriptStruct * > ElementType,EMassObservedOperationFlags OperationFlags,TNotNull<UMassProcessor * > ObserverProcessor)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459175)

<a id="sym-1461041"></a>

## FMassObserverManager::RemoveObserverInstance

Source/Runtime/MassEntity/Public/MassObserverManager.h, строка 207 · prototype

```
void FMassObserverManager::RemoveObserverInstance(const UScriptStruct & ElementType,EMassObservedOperation Operation,UMassProcessor & ObserverProcessor)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459176)

<a id="sym-1461042"></a>

## FMassObserverManager::ReleaseCreationHandle

Source/Runtime/MassEntity/Public/MassObserverManager.h, строка 209 · prototype

```
void FMassObserverManager::ReleaseCreationHandle(UE::Mass::ObserverManager::FCreationNotificationHandle InCreationNotificationHandle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1461043"></a>

## FMassObserverManager::DebugGatherUniqueProcessors

Source/Runtime/MassEntity/Public/MassObserverManager.h, строка 211 · prototype

```
void FMassObserverManager::DebugGatherUniqueProcessors(TArray<const UMassProcessor * > & OutProcessors) const
```

[Разбор связанной реализации](symbols-1460.md#sym-1459158)

<a id="sym-1461044"></a>

## FMassObserverManager::FMassObserverManager

Source/Runtime/MassEntity/Public/MassObserverManager.h, строка 215 · prototype

```
FMassObserverManager::FMassObserverManager(FMassEntityManager & Owner)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459157)

<a id="sym-1461045"></a>

## FMassObserverManager::Initialize

Source/Runtime/MassEntity/Public/MassObserverManager.h, строка 217 · prototype

```
void FMassObserverManager::Initialize()
```

[Разбор связанной реализации](symbols-1460.md#sym-1459159)

<a id="sym-1461046"></a>

## FMassObserverManager::DeInitialize

Source/Runtime/MassEntity/Public/MassObserverManager.h, строка 218 · prototype

```
void FMassObserverManager::DeInitialize()
```

[Разбор связанной реализации](symbols-1460.md#sym-1459161)

<a id="sym-1461047"></a>

## FMassObserverManager::HandleElementsImpl

Source/Runtime/MassEntity/Public/MassObserverManager.h, строка 223 · prototype

```
void FMassObserverManager::HandleElementsImpl(UE::Mass::FProcessingContext & ProcessingContext,TConstArrayView<FMassArchetypeEntityCollection> EntityCollections,FMassObserverExecutionContext && ObserverContext,FMassObserversMap & HandlersContainer)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459170)

<a id="sym-1461048"></a>

## FMassObserverManager::OnCollectionsCreatedImpl

Source/Runtime/MassEntity/Public/MassObserverManager.h, строка 227 · prototype

```
bool FMassObserverManager::OnCollectionsCreatedImpl(UE::Mass::FProcessingContext & ProcessingContext,TConstArrayView<FMassArchetypeEntityCollection> EntityCollections)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459169)

Комментарий исходника

```
Coalesces all the elements observed in all the collections and executes all the observers at once
```

<a id="sym-1461049"></a>

## FMassObserverManager::OnPostFork

Source/Runtime/MassEntity/Public/MassObserverManager.h, строка 229 · prototype

```
void FMassObserverManager::OnPostFork(EForkProcessRole)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459180)

<a id="sym-1461050"></a>

## FMassObserverManager::OnModulePackagesUnloaded

Source/Runtime/MassEntity/Public/MassObserverManager.h, строка 231 · prototype

```
void FMassObserverManager::OnModulePackagesUnloaded(TConstArrayView<UPackage * > Packages)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459181)

<a id="sym-1461051"></a>

## FMassObserverManager::GetOrMakeObserverLock

Source/Runtime/MassEntity/Public/MassObserverManager.h, строка 233 · prototype

```
TSharedRef<FObserverLock> FMassObserverManager::GetOrMakeObserverLock()
```

Реализация для этой записи пока не установлена.

<a id="sym-1461052"></a>

## FMassObserverManager::GetObserverLock

Source/Runtime/MassEntity/Public/MassObserverManager.h, строка 234 · prototype

```
TSharedPtr<FObserverLock> FMassObserverManager::GetObserverLock() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1461053"></a>

## FMassObserverManager::IsLocked

Source/Runtime/MassEntity/Public/MassObserverManager.h, строка 235 · function

```
bool FMassObserverManager::IsLocked() const
```

Возвращает результат ActiveObserverLock.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 235–238

```
237 Возвращает ActiveObserverLock.IsValid()
```

<a id="sym-1461054"></a>

## FMassObserverManager::GetOrMakeCreationContext

Source/Runtime/MassEntity/Public/MassObserverManager.h, строка 239 · prototype

```
TSharedRef<FCreationContext> FMassObserverManager::GetOrMakeCreationContext()
```

Реализация для этой записи пока не установлена.

<a id="sym-1461055"></a>

## FMassObserverManager::GetOrMakeCreationContext

Source/Runtime/MassEntity/Public/MassObserverManager.h, строка 240 · prototype

```
TSharedRef<FCreationContext> FMassObserverManager::GetOrMakeCreationContext(TConstArrayView<FMassEntityHandle> ReservedEntities,FMassArchetypeEntityCollection && EntityCollection)
```

Реализация для этой записи пока не установлена.

<a id="sym-1461056"></a>

## FMassObserverManager::GetCreationContext

Source/Runtime/MassEntity/Public/MassObserverManager.h, строка 241 · prototype

```
TSharedPtr<FCreationContext> FMassObserverManager::GetCreationContext() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1461057"></a>

## FMassObserverManager::ResumeExecution

Source/Runtime/MassEntity/Public/MassObserverManager.h, строка 257 · prototype

```
void FMassObserverManager::ResumeExecution(FObserverLock & LockBeingReleased)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459183)

Комментарий исходника

```
Resumes observer triggering. All notifications collected in lock's BufferedNotifications will be processed at this point.

Note that due to all the notifications being sent our are being sent post-factum the "OnPreRemove" 
observers won't be able to access the data being removed, since the remove operation has already been performed.
All the instances of removal-observers being triggered will be logged.

Intended to be called automatically by ~FObserverLock
```

<a id="sym-1461058"></a>

## FMassObserverManager::OnPostFragmentOrTagAdded

Source/Runtime/MassEntity/Public/MassObserverManager.h, строка 288 · prototype

```
void FMassObserverManager::OnPostFragmentOrTagAdded(const UScriptStruct & FragmentOrTagType,const FMassArchetypeEntityCollection & EntityCollection)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459188)

<a id="sym-1461059"></a>

## FMassObserverManager::OnPreFragmentOrTagRemoved

Source/Runtime/MassEntity/Public/MassObserverManager.h, строка 290 · prototype

```
void FMassObserverManager::OnPreFragmentOrTagRemoved(const UScriptStruct & FragmentOrTagType,const FMassArchetypeEntityCollection & EntityCollection)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459189)

<a id="sym-1461060"></a>

## FMassObserverManager::OnFragmentOrTagOperation

Source/Runtime/MassEntity/Public/MassObserverManager.h, строка 292 · prototype

```
void FMassObserverManager::OnFragmentOrTagOperation(const UScriptStruct & FragmentOrTagType,const FMassArchetypeEntityCollection & EntityCollection,const EMassObservedOperation Operation)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459190)

<a id="sym-1461061"></a>

## FMassObserverManager::OnPostEntitiesCreated

Source/Runtime/MassEntity/Public/MassObserverManager.h, строка 294 · prototype

```
bool FMassObserverManager::OnPostEntitiesCreated(UE::Mass::FProcessingContext & InProcessingContext,TConstArrayView<FMassArchetypeEntityCollection> EntityCollections)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459185)

<a id="sym-1461062"></a>

## FMassObserverManager::OnCompositionChanged

Source/Runtime/MassEntity/Public/MassObserverManager.h, строка 296 · prototype

```
bool FMassObserverManager::OnCompositionChanged(UE::Mass::FProcessingContext & InProcessingContext,const FMassArchetypeEntityCollection & EntityCollection,const FMassArchetypeCompositionDescriptor & Composition,const EMassObservedOperation Operation)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459186)

<a id="sym-1461063"></a>

## FMassObserverManager::HandleSingleEntityImpl

Source/Runtime/MassEntity/Public/MassObserverManager.h, строка 300 · prototype

```
void FMassObserverManager::HandleSingleEntityImpl(const UScriptStruct & FragmentType,const FMassArchetypeEntityCollection & EntityCollection,FMassObserversMap & HandlersContainer)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459187)

<a id="sym-1461064"></a>

## FMassObserverManager::HandleElementsImpl

Source/Runtime/MassEntity/Public/MassObserverManager.h, строка 302 · prototype

```
void FMassObserverManager::HandleElementsImpl(UE::Mass::FProcessingContext & ProcessingContext,TConstArrayView<FMassArchetypeEntityCollection> EntityCollections,TArrayView<const UScriptStruct * > ObservedTypes,FMassObserversMap & HandlersContainer)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459196)

<a id="sym-1461065"></a>

## FMassObserverManager::HandleFragmentsImpl

Source/Runtime/MassEntity/Public/MassObserverManager.h, строка 305 · prototype

```
void FMassObserverManager::HandleFragmentsImpl(UE::Mass::FProcessingContext & ProcessingContext,const FMassArchetypeEntityCollection & EntityCollection,TArrayView<const UScriptStruct * > ObservedTypes,FMassObserversMap & HandlersContainer)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459197)

<a id="sym-1461066"></a>

## FMassObserverManager::OnCollectionsCreatedImpl

Source/Runtime/MassEntity/Public/MassObserverManager.h, строка 309 · prototype

```
bool FMassObserverManager::OnCollectionsCreatedImpl(UE::Mass::FProcessingContext & ProcessingContext,TArray<FMassArchetypeEntityCollection> && EntityCollections)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459198)

<a id="sym-1461067"></a>

## FMassObserverManager::GetEntityManager

Source/Runtime/MassEntity/Public/MassObserverManager.h, строка 326 · function

```
FMassEntityManager & FMassObserverManager::GetEntityManager()
```

Границы Ctags · строки 326–329

```
328 Возвращает EntityManager
```

<a id="sym-1461068"></a>

## FMassObserverManager::GetObserverLock

Source/Runtime/MassEntity/Public/MassObserverManager.h, строка 331 · function

```
TSharedPtr<FMassObserverManager::FObserverLock> FMassObserverManager::GetObserverLock() const
```

Возвращает результат ActiveObserverLock.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 331–334

```
333 Возвращает ActiveObserverLock.Pin()
```

<a id="sym-1461069"></a>

## FMassObserverManager::GetCreationContext

Source/Runtime/MassEntity/Public/MassObserverManager.h, строка 336 · function

```
TSharedPtr<FMassObserverManager::FCreationContext> FMassObserverManager::GetCreationContext() const
```

Возвращает результат ActiveCreationContext.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 336–339

```
338 Возвращает ActiveCreationContext.Pin()
```

<a id="sym-1461070"></a>

## UE::Mass::ObserverManager::FBufferedNotification::FBufferedNotification

Source/Runtime/MassEntity/Public/MassObserverNotificationTypes.h, строка 48 · function

```
UE::Mass::ObserverManager::FBufferedNotification::FBufferedNotification(const EMassObservedOperation InType,FMassElementBitSet && Composition,FEntitiesContainer && Entities)
```

AST · строки 48–53

```
49 Инициализирует — : Type(InType) , CompositionChange(Forward<FMassElementBitSet>(Composition)) , AffectedEntities(MoveTemp(Entities))
52 Пустое тело функции.
```

<a id="sym-1461071"></a>

## UE::Mass::ObserverManager::FBufferedNotification::FBufferedNotification

Source/Runtime/MassEntity/Public/MassObserverNotificationTypes.h, строка 56 · function

```
UE::Mass::ObserverManager::FBufferedNotification::FBufferedNotification(const EMassObservedOperation InType,FMassElementBitSet && Composition,TEntities && Entities)
```

AST · строки 56–61

```
57 Инициализирует — : Type(InType) , CompositionChange(MoveTemp(Composition)) , AffectedEntities(TInPlaceType<typename TDecay<TEntities>::Type>(), Forward<TEntities>(Entities))
60 Пустое тело функции.
```

<a id="sym-1461072"></a>

## UE::Mass::ObserverManager::FBufferedNotification::FBufferedNotification

Source/Runtime/MassEntity/Public/MassObserverNotificationTypes.h, строка 63 · function

```
UE::Mass::ObserverManager::FBufferedNotification::FBufferedNotification(const EMassObservedOperation InType,FMassElementBitSet && Composition,const FMassArchetypeEntityCollection & Entities)
```

AST · строки 63–68

```
64 Инициализирует — : Type(InType) , CompositionChange(MoveTemp(Composition)) , AffectedEntities(TInPlaceType<typename TDecay<FEntityCollection>::Type>(), Entities)
67 Пустое тело функции.
```

<a id="sym-1461073"></a>

## UE::Mass::ObserverManager::FBufferedNotification::FBufferedNotification

Source/Runtime/MassEntity/Public/MassObserverNotificationTypes.h, строка 71 · function

```
UE::Mass::ObserverManager::FBufferedNotification::FBufferedNotification(const EMassObservedOperation InType,TEntities && Entities)
```

AST · строки 71–75

```
72 Инициализирует — : Type(InType) , AffectedEntities(TInPlaceType<typename TDecay<TEntities>::Type>(), Forward<TEntities>(Entities))
74 Пустое тело функции.
```

<a id="sym-1461074"></a>

## UE::Mass::ObserverManager::FBufferedNotification::FBufferedNotification

Source/Runtime/MassEntity/Public/MassObserverNotificationTypes.h, строка 77 · function

```
UE::Mass::ObserverManager::FBufferedNotification::FBufferedNotification(const EMassObservedOperation InType,const FMassArchetypeEntityCollection & Entities)
```

AST · строки 77–81

```
78 Инициализирует — : Type(InType) , AffectedEntities(TInPlaceType<typename TDecay<FEntityCollection>::Type>(), Entities)
80 Пустое тело функции.
```

<a id="sym-1461075"></a>

## UE::Mass::ObserverManager::FBufferedNotification::IsCreationNotification

Source/Runtime/MassEntity/Public/MassObserverNotificationTypes.h, строка 83 · function

```
bool UE::Mass::ObserverManager::FBufferedNotification::IsCreationNotification() const
```

Результат определяет оператор == для левого операнда Type и правого операнда EMassObservedOperation::CreateEntity.

AST · строки 83–86

```
85 Возвращает Type == EMassObservedOperation::CreateEntity
```

<a id="sym-1461076"></a>

## UE::Mass::ObserverManager::FBufferedNotification::AddHandle

Source/Runtime/MassEntity/Public/MassObserverNotificationTypes.h, строка 88 · function

```
void UE::Mass::ObserverManager::FBufferedNotification::AddHandle(const FMassEntityHandle EntityHandle)
```

AST · строки 88–96

```
90 Объявляет — FEntityCollection* StoredCollection = AffectedEntities.TryGet<FEntityCollection>();
91 Если (StoredCollection == nullptr)
93   Записывает в StoredCollection значение &ConvertStoredHandleToCollection(TConstArrayView<FMassEntityHandle>())
95 Вызывает StoredCollection->AddHandle(EntityHandle)
```

<a id="sym-1461077"></a>

## UE::Mass::ObserverManager::FBufferedNotification::AppendEntities

Source/Runtime/MassEntity/Public/MassObserverNotificationTypes.h, строка 98 · function

```
void UE::Mass::ObserverManager::FBufferedNotification::AppendEntities(const FMassEntityHandle EntityHandle)
```

Передаёт управление AddHandle с аргументами EntityHandle. Сам вызов записан как отдельная инструкция.

AST · строки 98–101

```
100 Вызывает AddHandle(EntityHandle)
```

<a id="sym-1461078"></a>

## UE::Mass::ObserverManager::FBufferedNotification::AppendEntities

Source/Runtime/MassEntity/Public/MassObserverNotificationTypes.h, строка 103 · function

```
void UE::Mass::ObserverManager::FBufferedNotification::AppendEntities(const TConstArrayView<FMassEntityHandle> InEntityHandles)
```

AST · строки 103–113

```
105 Если (FEntityCollection* StoredCollection = AffectedEntities.TryGet<FEntityCollection>())
107   Вызывает StoredCollection->AppendHandles(InEntityHandles)
109 Иначе
111   Вызывает ConvertStoredHandleToCollection(InEntityHandles)
```

<a id="sym-1461079"></a>

## UE::Mass::ObserverManager::FBufferedNotification::AppendEntities

Source/Runtime/MassEntity/Public/MassObserverNotificationTypes.h, строка 115 · function

```
void UE::Mass::ObserverManager::FBufferedNotification::AppendEntities(const TConstArrayView<FMassEntityHandle> InEntityHandles,FMassArchetypeEntityCollection && EntityCollection)
```

AST · строки 115–127

```
117 Если (FEntityCollection* StoredCollection = AffectedEntities.TryGet<FEntityCollection>())
119   Вызывает StoredCollection->AppendHandles(InEntityHandles, Forward<FMassArchetypeEntityCollection>(EntityCollection))
121 Иначе
123   Вызывает ConvertStoredHandleToCollection(InEntityHandles)
```

<a id="sym-1461080"></a>

## UE::Mass::ObserverManager::FBufferedNotification::AppendEntities

Source/Runtime/MassEntity/Public/MassObserverNotificationTypes.h, строка 130 · function

```
requires std::is_same_v<typename TDecay<T>::Type,FMassArchetypeEntityCollection> void UE::Mass::ObserverManager::FBufferedNotification::AppendEntities(T && InEntityCollection)
```

AST · строки 130–140

```
132 Если (FEntityCollection* StoredCollection = AffectedEntities.TryGet<FEntityCollection>())
134   Вызывает StoredCollection->AppendCollection(Forward<T>(InEntityCollection))
136 Иначе
138   Вызывает ConvertStoredHandleToCollection(Forward<T>(InEntityCollection))
```

<a id="sym-1461081"></a>

## UE::Mass::ObserverManager::FBufferedNotification::DirtyAffectedEntities

Source/Runtime/MassEntity/Public/MassObserverNotificationTypes.h, строка 142 · function

```
void UE::Mass::ObserverManager::FBufferedNotification::DirtyAffectedEntities()
```

AST · строки 142–148

```
144 Если (FEntityCollection* StoredCollection = AffectedEntities.TryGet<FEntityCollection>())
146   Вызывает StoredCollection->MarkDirty()
```

<a id="sym-1461082"></a>

## UE::Mass::ObserverManager::FBufferedNotification::AreCompositionsEqual

Source/Runtime/MassEntity/Public/MassObserverNotificationTypes.h, строка 150 · function

```
bool UE::Mass::ObserverManager::FBufferedNotification::AreCompositionsEqual(const FMassElementBitSet & A,const FMassElementBitSet & B)
```

Возвращает результат A.IsEquivalent с аргументами B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 150–153

```
152 Возвращает A.IsEquivalent(B)
```

<a id="sym-1461083"></a>

## UE::Mass::ObserverManager::FBufferedNotification::ConvertStoredHandleToCollection

Source/Runtime/MassEntity/Public/MassObserverNotificationTypes.h, строка 157 · function

```
FEntityCollection & UE::Mass::ObserverManager::FBufferedNotification::ConvertStoredHandleToCollection(TEntities && InEntities)
```

Границы Ctags · строки 157–165

```
160 Объявляет — const FMassEntityHandle StoredHandle = AffectedEntities.Get<FMassEntityHandle>();
161 Вызывает AffectedEntities.Emplace<FEntityCollection>(Forward<TEntities>(InEntities))
162 Объявляет — FEntityCollection& StoredEntities = AffectedEntities.Get<FEntityCollection>();
163 Вызывает StoredEntities.AddHandle(StoredHandle)
164 Возвращает StoredEntities
```

<a id="sym-1461084"></a>

## UE::Mass::ObserverManager::FCreationNotificationHandle::IsSet

Source/Runtime/MassEntity/Public/MassObserverNotificationTypes.h, строка 171 · function

```
bool UE::Mass::ObserverManager::FCreationNotificationHandle::IsSet() const
```

Результат определяет оператор != для левого операнда OpIndex и правого операнда INDEX_NONE.

AST · строки 171–174

```
173 Возвращает OpIndex != INDEX_NONE
```

<a id="sym-1461085"></a>

## UE::Mass::ObserverManager::FCreationNotificationHandle::operator int

Source/Runtime/MassEntity/Public/MassObserverNotificationTypes.h, строка 176 · function

```
UE::Mass::ObserverManager::FCreationNotificationHandle::operator int() const
```

Границы Ctags · строки 176–179

```
178 Возвращает OpIndex
```

<a id="sym-1461086"></a>

## UE::Mass::ObserverManager::FObserverLock::FObserverLock

Source/Runtime/MassEntity/Public/MassObserverNotificationTypes.h, строка 209 · prototype

```
UE::Mass::ObserverManager::FObserverLock::FObserverLock()
```

Явное объявление · строки 209–209

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1461087"></a>

## UE::Mass::ObserverManager::FObserverLock::~FObserverLock

Source/Runtime/MassEntity/Public/MassObserverNotificationTypes.h, строка 210 · prototype

```
UE_API UE::Mass::ObserverManager::FObserverLock::~FObserverLock()
```

[Разбор связанной реализации](symbols-1460.md#sym-1459201)

<a id="sym-1461088"></a>

## UE::Mass::ObserverManager::FObserverLock::GetWeakEntityManager

Source/Runtime/MassEntity/Public/MassObserverNotificationTypes.h, строка 212 · function

```
TWeakPtr<FMassEntityManager> UE::Mass::ObserverManager::FObserverLock::GetWeakEntityManager() const
```

AST · строки 212–215

```
214 Возвращает WeakEntityManager
```

<a id="sym-1461089"></a>

## UE::Mass::ObserverManager::FObserverLock::MarkCreationNotificationDirty

Source/Runtime/MassEntity/Public/MassObserverNotificationTypes.h, строка 217 · function

```
void UE::Mass::ObserverManager::FObserverLock::MarkCreationNotificationDirty(FCreationNotificationHandle CreationHandle)
```

AST · строки 217–222

```
219 Вызывает ensureMsgf(CreationHandle == CreationNotificationIndex, TEXT("Given creation handle doesn't match this Lock's data"))
220 Вызывает checkf(BufferedNotifications.IsValidIndex(CreationHandle), TEXT("Given CreationHandle doesn't match stored notifications"))
221 Вызывает BufferedNotifications[CreationHandle].DirtyAffectedEntities()
```

<a id="sym-1461090"></a>

## UE::Mass::ObserverManager::FObserverLock::GetCreationNotification

Source/Runtime/MassEntity/Public/MassObserverNotificationTypes.h, строка 224 · function

```
const FBufferedNotification & UE::Mass::ObserverManager::FObserverLock::GetCreationNotification(FCreationNotificationHandle CreationHandle) const
```

Границы Ctags · строки 224–230

```
226 Вызывает ensureMsgf(CreationHandle == CreationNotificationIndex, TEXT("Given creation handle doesn't match this Lock's data"))
227 Вызывает checkf(BufferedNotifications.IsValidIndex(CreationHandle), TEXT("Given CreationHandle doesn't match stored notifications"))
229 Возвращает BufferedNotifications[CreationHandle]
```

<a id="sym-1461091"></a>

## UE::Mass::ObserverManager::FObserverLock::GetNotificationLock

Source/Runtime/MassEntity/Public/MassObserverNotificationTypes.h, строка 232 · function

```
FTransactionallySafeCriticalSection & UE::Mass::ObserverManager::FObserverLock::GetNotificationLock()
```

Границы Ctags · строки 232–235

```
234 Возвращает NotificationLock
```

<a id="sym-1461092"></a>

## UE::Mass::ObserverManager::FObserverLock::FObserverLock

Source/Runtime/MassEntity/Public/MassObserverNotificationTypes.h, строка 238 · prototype

```
UE_API UE::Mass::ObserverManager::FObserverLock::FObserverLock(FMassObserverManager & ObserverManager)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459200)

<a id="sym-1461093"></a>

## UE::Mass::ObserverManager::FObserverLock::GetOrCreateCreationNotification

Source/Runtime/MassEntity/Public/MassObserverNotificationTypes.h, строка 240 · function

```
int32 UE::Mass::ObserverManager::FObserverLock::GetOrCreateCreationNotification()
```

AST · строки 240–250

```
242 Объявляет — UE::TScopeLock ScopeLock(NotificationLock);
244 Если (CreationNotificationIndex == INDEX_NONE)
246   Записывает в CreationNotificationIndex значение BufferedNotifications.Num()
247   Вызывает BufferedNotifications.Emplace(EMassObservedOperation::CreateEntity, UE::Mass::FEntityCollection())
249 Возвращает CreationNotificationIndex
```

<a id="sym-1461094"></a>

## UE::Mass::ObserverManager::FObserverLock::ReleaseCreationNotification

Source/Runtime/MassEntity/Public/MassObserverNotificationTypes.h, строка 252 · function

```
bool UE::Mass::ObserverManager::FObserverLock::ReleaseCreationNotification(FCreationNotificationHandle CreationHandle)
```

AST · строки 252–267

```
254 Объявляет — UE::TScopeLock ScopeLock(NotificationLock);
256 Вызывает checkf(BufferedNotifications.IsValidIndex(CreationHandle), TEXT("Given CreationHandle doesn't match stored notifications"))
258 Объявляет — int32 CreationHandleOpIndex = CreationHandle;
259 Если (CreationNotificationIndex == CreationHandleOpIndex)
261   Записывает в CreationNotificationIndex значение INDEX_NONE
262   Возвращает true
265 Вызывает ensureMsgf(CreationHandle == CreationNotificationIndex, TEXT("Given creation handle doesn't match this Lock's data"))
266 Возвращает false
```

<a id="sym-1461095"></a>

## UE::Mass::ObserverManager::FObserverLock::AddCreatedEntity

Source/Runtime/MassEntity/Public/MassObserverNotificationTypes.h, строка 269 · function

```
int32 UE::Mass::ObserverManager::FObserverLock::AddCreatedEntity(FMassEntityHandle CreatedEntity)
```

AST · строки 269–284

```
271 Объявляет — UE::TScopeLock ScopeLock(NotificationLock);
273 Если (CreationNotificationIndex == INDEX_NONE)
275   Записывает в CreationNotificationIndex значение BufferedNotifications.Num()
276   Вызывает BufferedNotifications.Emplace(EMassObservedOperation::CreateEntity, CreatedEntity)
278 Иначе
280   Вызывает BufferedNotifications[CreationNotificationIndex].AddHandle(CreatedEntity)
283 Возвращает CreationNotificationIndex
```

<a id="sym-1461096"></a>

## UE::Mass::ObserverManager::FObserverLock::AddCreatedEntities

Source/Runtime/MassEntity/Public/MassObserverNotificationTypes.h, строка 286 · function

```
int32 UE::Mass::ObserverManager::FObserverLock::AddCreatedEntities(const TConstArrayView<FMassEntityHandle> InCreatedEntities)
```

AST · строки 286–301

```
288 Объявляет — UE::TScopeLock ScopeLock(NotificationLock);
290 Если (CreationNotificationIndex == INDEX_NONE)
292   Записывает в CreationNotificationIndex значение BufferedNotifications.Num()
293   Вызывает BufferedNotifications.Emplace(EMassObservedOperation::CreateEntity, UE::Mass::FEntityCollection(InCreatedEntities))
295 Иначе
297   Вызывает BufferedNotifications[CreationNotificationIndex].AppendEntities(InCreatedEntities)
300 Возвращает CreationNotificationIndex
```

<a id="sym-1461097"></a>

## UE::Mass::ObserverManager::FObserverLock::AddCreatedEntities

Source/Runtime/MassEntity/Public/MassObserverNotificationTypes.h, строка 303 · function

```
int32 UE::Mass::ObserverManager::FObserverLock::AddCreatedEntities(const TConstArrayView<FMassEntityHandle> InCreatedEntities,FMassArchetypeEntityCollection && InEntityCollection)
```

AST · строки 303–319

```
305 Объявляет — UE::TScopeLock ScopeLock(NotificationLock);
307 Если (CreationNotificationIndex == INDEX_NONE)
309   Записывает в CreationNotificationIndex значение BufferedNotifications.Num()
310   Вызывает BufferedNotifications.Emplace(EMassObservedOperation::CreateEntity , UE::Mass::FEntityCollection(InCreatedEntities, Forward<FMassArchetypeEntityCollection>(InEntityCollection)))
313 Иначе
315   Вызывает BufferedNotifications[CreationNotificationIndex].AppendEntities(InCreatedEntities, Forward<FMassArchetypeEntityCollection>(InEntityCollection))
318 Возвращает CreationNotificationIndex
```

<a id="sym-1461098"></a>

## UE::Mass::ObserverManager::FObserverLock::AddCreatedEntitiesCollection

Source/Runtime/MassEntity/Public/MassObserverNotificationTypes.h, строка 322 · function

```
requires std::is_same_v<typename TDecay<T>::Type,FMassArchetypeEntityCollection> int32 UE::Mass::ObserverManager::FObserverLock::AddCreatedEntitiesCollection(T && InEntityCollection)
```

AST · строки 322–337

```
324 Объявляет — UE::TScopeLock ScopeLock(NotificationLock);
326 Если (CreationNotificationIndex == INDEX_NONE)
328   Записывает в CreationNotificationIndex значение BufferedNotifications.Num()
329   Вызывает BufferedNotifications.Emplace(EMassObservedOperation::CreateEntity, UE::Mass::FEntityCollection(Forward<T>(InEntityCollection)))
331 Иначе
333   Вызывает BufferedNotifications[CreationNotificationIndex].AppendEntities<T>(InEntityCollection)
336 Возвращает CreationNotificationIndex
```

<a id="sym-1461099"></a>

## UE::Mass::ObserverManager::FObserverLock::AddNotification

Source/Runtime/MassEntity/Public/MassObserverNotificationTypes.h, строка 340 · function

```
void UE::Mass::ObserverManager::FObserverLock::AddNotification(const EMassObservedOperation OperationType,TEntities && Entities,FMassElementBitSet && OverlapBitSet)
```

AST · строки 340–354

```
342 Объявляет — UE::TScopeLock ScopeLock(NotificationLock);
344 Если (BufferedNotifications.Num() && BufferedNotifications.Last().Type == OperationType && FBufferedNotification::AreCompositionsEqual(BufferedNotifications.Last().CompositionChange, OverlapBitSet))
348   Вызывает BufferedNotifications.Last().AppendEntities(Forward<TEntities>(Entities))
350 Иначе
352   Вызывает BufferedNotifications.Emplace(OperationType, MoveTemp(OverlapBitSet), Forward<TEntities>(Entities))
```

<a id="sym-1461100"></a>

## UE::Mass::ObserverManager::FObserverLock::ForceUpdateCurrentThreadID

Source/Runtime/MassEntity/Public/MassObserverNotificationTypes.h, строка 358 · prototype

```
UE_API void UE::Mass::ObserverManager::FObserverLock::ForceUpdateCurrentThreadID()
```

[Разбор связанной реализации](symbols-1460.md#sym-1459202)

Комментарий исходника

```
To be called in case of processor forking.
```

<a id="sym-1461101"></a>

## UE::Mass::ObserverManager::FCreationContext::GetEntityCollections

Source/Runtime/MassEntity/Public/MassObserverNotificationTypes.h, строка 387 · prototype

```
UE_API TArray<FMassArchetypeEntityCollection> UE::Mass::ObserverManager::FCreationContext::GetEntityCollections(const FMassEntityManager & EntityManager) const
```

[Разбор связанной реализации](symbols-1460.md#sym-1459206)

<a id="sym-1461102"></a>

## UE::Mass::ObserverManager::FCreationContext::DebugAreEntityCollectionsUpToDate

Source/Runtime/MassEntity/Public/MassObserverNotificationTypes.h, строка 390 · prototype

```
UE_API bool UE::Mass::ObserverManager::FCreationContext::DebugAreEntityCollectionsUpToDate() const
```

[Разбор связанной реализации](symbols-1460.md#sym-1459207)

Комментарий исходника

```
Function for debugging/testing purposes. We don't expect users to ever call it, always get collections via GetEntityCollections
```

<a id="sym-1461103"></a>

## UE::Mass::ObserverManager::FCreationContext::~FCreationContext

Source/Runtime/MassEntity/Public/MassObserverNotificationTypes.h, строка 392 · prototype

```
UE_API UE::Mass::ObserverManager::FCreationContext::~FCreationContext()
```

[Разбор связанной реализации](symbols-1460.md#sym-1459204)

<a id="sym-1461104"></a>

## UE::Mass::ObserverManager::FCreationContext::DebugCreateDummyCreationContext

Source/Runtime/MassEntity/Public/MassObserverNotificationTypes.h, строка 394 · prototype

```
UE_API TSharedRef<FCreationContext> UE::Mass::ObserverManager::FCreationContext::DebugCreateDummyCreationContext()
```

[Разбор связанной реализации](symbols-1460.md#sym-1459205)

<a id="sym-1461105"></a>

## UE::Mass::ObserverManager::FCreationContext::GetEntityCollections

Source/Runtime/MassEntity/Public/MassObserverNotificationTypes.h, строка 397 · prototype

```
UE_API TConstArrayView<FMassArchetypeEntityCollection> UE::Mass::ObserverManager::FCreationContext::GetEntityCollections() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1461106"></a>

## UE::Mass::ObserverManager::FCreationContext::GetSpawnedNum

Source/Runtime/MassEntity/Public/MassObserverNotificationTypes.h, строка 399 · prototype

```
UE_API int32 UE::Mass::ObserverManager::FCreationContext::GetSpawnedNum() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1461107"></a>

## UE::Mass::ObserverManager::FCreationContext::IsDirty

Source/Runtime/MassEntity/Public/MassObserverNotificationTypes.h, строка 401 · prototype

```
UE_API bool UE::Mass::ObserverManager::FCreationContext::IsDirty() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1461108"></a>

## UE::Mass::ObserverManager::FCreationContext::AppendEntities

Source/Runtime/MassEntity/Public/MassObserverNotificationTypes.h, строка 403 · prototype

```
UE_API void UE::Mass::ObserverManager::FCreationContext::AppendEntities(const TConstArrayView<FMassEntityHandle>)
```

Реализация для этой записи пока не установлена.

<a id="sym-1461109"></a>

## UE::Mass::ObserverManager::FCreationContext::AppendEntities

Source/Runtime/MassEntity/Public/MassObserverNotificationTypes.h, строка 405 · prototype

```
UE_API void UE::Mass::ObserverManager::FCreationContext::AppendEntities(const TConstArrayView<FMassEntityHandle>,FMassArchetypeEntityCollection &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-1461110"></a>

## UE::Mass::ObserverManager::FCreationContext::MarkDirty

Source/Runtime/MassEntity/Public/MassObserverNotificationTypes.h, строка 411 · function

```
UE_DEPRECATED_FORGAME (5.6,"Do not use, internal use only")void UE::Mass::ObserverManager::FCreationContext::MarkDirty()
```

Передаёт управление Lock->MarkCreationNotificationDirty с аргументами CreationHandle. Сам вызов записан как отдельная инструкция.

AST · строки 411–414

```
413 Вызывает Lock->MarkCreationNotificationDirty(CreationHandle)
```

<a id="sym-1461111"></a>

## UE::Mass::ObserverManager::FCreationContext::FCreationContext

Source/Runtime/MassEntity/Public/MassObserverNotificationTypes.h, строка 417 · prototype

```
UE_API UE::Mass::ObserverManager::FCreationContext::FCreationContext()
```

[Разбор связанной реализации](symbols-1460.md#sym-1459203)

<a id="sym-1461112"></a>

## UE::Mass::ObserverManager::FCreationContext::FCreationContext

Source/Runtime/MassEntity/Public/MassObserverNotificationTypes.h, строка 419 · function

```
UE::Mass::ObserverManager::FCreationContext::FCreationContext(TSharedRef<FObserverLock> && InLock)
```

AST · строки 419–422

```
420 Инициализирует — : Lock(Forward<TSharedRef<FObserverLock>>(InLock))
421 Пустое тело функции.
```

<a id="sym-1461113"></a>

## UE::Mass::ObserverManager::FCreationContext::FCreationContext

Source/Runtime/MassEntity/Public/MassObserverNotificationTypes.h, строка 423 · function

```
UE::Mass::ObserverManager::FCreationContext::FCreationContext(const TSharedRef<FObserverLock> & InLock)
```

AST · строки 423–426

```
424 Инициализирует — : Lock(InLock)
425 Пустое тело функции.
```

<a id="sym-1461114"></a>

## UE::Mass::ObserverManager::FCreationContext::GetObserverLock

Source/Runtime/MassEntity/Public/MassObserverNotificationTypes.h, строка 428 · function

```
TSharedRef<FObserverLock> UE::Mass::ObserverManager::FCreationContext::GetObserverLock() const
```

AST · строки 428–431

```
430 Возвращает Lock
```

<a id="sym-1461115"></a>

## UE::Mass::ObserverManager::FCreationContext::IsValid

Source/Runtime/MassEntity/Public/MassObserverNotificationTypes.h, строка 433 · function

```
bool UE::Mass::ObserverManager::FCreationContext::IsValid() const
```

Возвращает результат CreationHandle.IsSet без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 433–436

```
435 Возвращает CreationHandle.IsSet()
```

<a id="sym-1461116"></a>

## FMassObserverExecutionContext::FMassObserverExecutionContext

Source/Runtime/MassEntity/Public/MassObserverProcessor.h, строка 25 · prototype

```
FMassObserverExecutionContext::FMassObserverExecutionContext()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1461117"></a>

## FMassObserverExecutionContext::FMassObserverExecutionContext

Source/Runtime/MassEntity/Public/MassObserverProcessor.h, строка 26 · function

```
FMassObserverExecutionContext::FMassObserverExecutionContext(const EMassObservedOperation InOperation,const TArrayView<const UScriptStruct * > InTypesInOperation)
```

AST · строки 26–29

```
27 Инициализирует — : Operation(InOperation), TypesInOperation(InTypesInOperation)
28 Пустое тело функции.
```

<a id="sym-1461118"></a>

## FMassObserverExecutionContext::GetOperationType

Source/Runtime/MassEntity/Public/MassObserverProcessor.h, строка 31 · function

```
EMassObservedOperation FMassObserverExecutionContext::GetOperationType() const
```

AST · строки 31–34

```
33 Возвращает Operation
```

<a id="sym-1461119"></a>

## FMassObserverExecutionContext::GetTypesInOperation

Source/Runtime/MassEntity/Public/MassObserverProcessor.h, строка 36 · function

```
TConstArrayView<const UScriptStruct * > FMassObserverExecutionContext::GetTypesInOperation() const
```

AST · строки 36–39

```
38 Возвращает TypesInOperation
```

<a id="sym-1461120"></a>

## FMassObserverExecutionContext::GetCurrentType

Source/Runtime/MassEntity/Public/MassObserverProcessor.h, строка 41 · function

```
const UScriptStruct * FMassObserverExecutionContext::GetCurrentType() const
```

AST · строки 41–44

```
43 Возвращает CurrentTypeIndex != INDEX_NONE ? TypesInOperation[CurrentTypeIndex] : nullptr
```

<a id="sym-1461121"></a>

## FMassObserverExecutionContext::IsValid

Source/Runtime/MassEntity/Public/MassObserverProcessor.h, строка 46 · function

```
bool FMassObserverExecutionContext::IsValid() const
```

AST · строки 46–50

```
48 Возвращает Operation < EMassObservedOperation::MAX && TypesInOperation.IsValidIndex(CurrentTypeIndex)
```

<a id="sym-1461122"></a>

## UMassObserverProcessor::UMassObserverProcessor

Source/Runtime/MassEntity/Public/MassObserverProcessor.h, строка 87 · prototype

```
UE_API UMassObserverProcessor::UMassObserverProcessor()
```

[Разбор связанной реализации](symbols-1460.md#sym-1459208)

<a id="sym-1461123"></a>

## UMassObserverProcessor::UMassObserverProcessor

Source/Runtime/MassEntity/Public/MassObserverProcessor.h, строка 88 · prototype

```
UE_API UMassObserverProcessor::UMassObserverProcessor(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459209)

<a id="sym-1461124"></a>

## UMassObserverProcessor::GetObservedOperations

Source/Runtime/MassEntity/Public/MassObserverProcessor.h, строка 90 · prototype

```
EMassObservedOperationFlags UMassObserverProcessor::GetObservedOperations() const
```

[Разбор связанной реализации](symbols-1462.md#sym-1461132)

<a id="sym-1461125"></a>

## UMassObserverProcessor::GetSingleObservedTypeChecked

Source/Runtime/MassEntity/Public/MassObserverProcessor.h, строка 95 · prototype

```
TNotNull<const UScriptStruct * > UMassObserverProcessor::GetSingleObservedTypeChecked() const
```

[Разбор связанной реализации](symbols-1462.md#sym-1461133)

Комментарий исходника

```
Observers support observing multiple fragments now, but if you know there's only one you
can fetch it with this function. The function will assert if the processor is configured to observe more types.
```

<a id="sym-1461126"></a>

## UMassObserverProcessor::GetSingleObservedType

Source/Runtime/MassEntity/Public/MassObserverProcessor.h, строка 96 · prototype

```
const UScriptStruct * UMassObserverProcessor::GetSingleObservedType() const
```

[Разбор связанной реализации](symbols-1462.md#sym-1461134)

<a id="sym-1461127"></a>

## UMassObserverProcessor::GetObservedTypeChecked

Source/Runtime/MassEntity/Public/MassObserverProcessor.h, строка 98 · prototype

```
TNotNull<const UScriptStruct * > UMassObserverProcessor::GetObservedTypeChecked() const
```

[Разбор связанной реализации](symbols-1462.md#sym-1461135)

<a id="sym-1461128"></a>

## UMassObserverProcessor::GetObservedTypes

Source/Runtime/MassEntity/Public/MassObserverProcessor.h, строка 99 · prototype

```
TConstArrayView<const UScriptStruct * > UMassObserverProcessor::GetObservedTypes() const
```

[Разбор связанной реализации](symbols-1462.md#sym-1461136)

<a id="sym-1461129"></a>

## UMassObserverProcessor::PostInitProperties

Source/Runtime/MassEntity/Public/MassObserverProcessor.h, строка 102 · prototype

```
UE_API void UMassObserverProcessor::PostInitProperties()
```

[Разбор связанной реализации](symbols-1460.md#sym-1459211)

<a id="sym-1461130"></a>

## UMassObserverProcessor::Register

Source/Runtime/MassEntity/Public/MassObserverProcessor.h, строка 108 · prototype

```
UE_API void UMassObserverProcessor::Register()
```

[Разбор связанной реализации](symbols-1460.md#sym-1459212)

Комментарий исходника

```
Called from PostInitProperties on the CDO when ObservedOperations is set.
By default, registers this class for all entries in ObservedTypes. Override to customize registration.
```

<a id="sym-1461131"></a>

## UMassObserverProcessor::InitObserverDefaults

Source/Runtime/MassEntity/Public/MassObserverProcessor.h, строка 111 · prototype

```
void UMassObserverProcessor::InitObserverDefaults()
```

[Разбор связанной реализации](symbols-1460.md#sym-1459210)

<a id="sym-1461132"></a>

## UMassObserverProcessor::GetObservedOperations

Source/Runtime/MassEntity/Public/MassObserverProcessor.h, строка 136 · function

```
EMassObservedOperationFlags UMassObserverProcessor::GetObservedOperations() const
```

AST · строки 136–139

```
138 Возвращает ObservedOperations
```

<a id="sym-1461133"></a>

## UMassObserverProcessor::GetSingleObservedTypeChecked

Source/Runtime/MassEntity/Public/MassObserverProcessor.h, строка 141 · function

```
TNotNull<const UScriptStruct * > UMassObserverProcessor::GetSingleObservedTypeChecked() const
```

AST · строки 141–146

```
143 Вызывает checkf(!ObservedTypes.IsEmpty(), TEXT("%hs called but ObservedTypes is empty"), __FUNCTION__)
144 Вызывает ensureMsgf(ObservedTypes.Num() == 1, TEXT("%hs called there are multiple types being observed. Fetching just one doesn't give you the full picture."), __FUNCTION__)
145 Возвращает ObservedTypes[0]
```

<a id="sym-1461134"></a>

## UMassObserverProcessor::GetSingleObservedType

Source/Runtime/MassEntity/Public/MassObserverProcessor.h, строка 148 · function

```
const UScriptStruct * UMassObserverProcessor::GetSingleObservedType() const
```

AST · строки 148–152

```
150 Вызывает ensureMsgf(ObservedTypes.Num() <= 1, TEXT("%hs called there are multiple types being observed. Fetching just one doesn't give you the full picture."), __FUNCTION__)
151 Возвращает ObservedTypes.Num() ? ObservedTypes[0].Get() : static_cast<const UScriptStruct*>(nullptr)
```

<a id="sym-1461135"></a>

## UMassObserverProcessor::GetObservedTypeChecked

Source/Runtime/MassEntity/Public/MassObserverProcessor.h, строка 154 · function

```
TNotNull<const UScriptStruct * > UMassObserverProcessor::GetObservedTypeChecked() const
```

Возвращает результат GetSingleObservedTypeChecked без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 154–157

```
156 Возвращает GetSingleObservedTypeChecked()
```

<a id="sym-1461136"></a>

## UMassObserverProcessor::GetObservedTypes

Source/Runtime/MassEntity/Public/MassObserverProcessor.h, строка 159 · function

```
TConstArrayView<const UScriptStruct * > UMassObserverProcessor::GetObservedTypes() const
```

AST · строки 159–162

```
161 Возвращает ObservedTypes
```

<a id="sym-1461137"></a>

## FMassEntityObserverClassesMap::operator *

Source/Runtime/MassEntity/Public/MassObserverRegistry.h, строка 36 · function

```
const TMap<TObjectPtr<const UScriptStruct>,FMassProcessorClassCollection> & FMassEntityObserverClassesMap::operator *() const
```

Границы Ctags · строки 36–39

```
38 Возвращает Container
```

<a id="sym-1461138"></a>

## FMassEntityObserverClassesMap::operator *

Source/Runtime/MassEntity/Public/MassObserverRegistry.h, строка 41 · function

```
TMap<TObjectPtr<const UScriptStruct>,FMassProcessorClassCollection> & FMassEntityObserverClassesMap::operator *()
```

Границы Ctags · строки 41–44

```
43 Возвращает Container
```

<a id="sym-1461139"></a>

## UMassObserverRegistry::UMassObserverRegistry

Source/Runtime/MassEntity/Public/MassObserverRegistry.h, строка 57 · prototype

```
UE_API UMassObserverRegistry::UMassObserverRegistry()
```

[Разбор связанной реализации](symbols-1460.md#sym-1459214)

<a id="sym-1461140"></a>

## UMassObserverRegistry::GetMutable

Source/Runtime/MassEntity/Public/MassObserverRegistry.h, строка 59 · function

```
UMassObserverRegistry & UMassObserverRegistry::GetMutable()
```

Границы Ctags · строки 59–62

```
61 Возвращает *GetMutableDefault<UMassObserverRegistry>()
```

<a id="sym-1461141"></a>

## UMassObserverRegistry::Get

Source/Runtime/MassEntity/Public/MassObserverRegistry.h, строка 63 · function

```
const UMassObserverRegistry & UMassObserverRegistry::Get()
```

Границы Ctags · строки 63–66

```
65 Возвращает *GetDefault<UMassObserverRegistry>()
```

<a id="sym-1461142"></a>

## UMassObserverRegistry::RegisterObserver

Source/Runtime/MassEntity/Public/MassObserverRegistry.h, строка 68 · prototype

```
UE_API void UMassObserverRegistry::RegisterObserver(TNotNull<const UScriptStruct * > ObservedType,uint8 OperationFlags,const TSubclassOf<UMassProcessor> & ObserverClass)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459215)

<a id="sym-1461143"></a>

## UMassObserverRegistry::RegisterObserver

Source/Runtime/MassEntity/Public/MassObserverRegistry.h, строка 70 · function

```
void UMassObserverRegistry::RegisterObserver(TNotNull<const UScriptStruct * > ObservedType,EMassObservedOperationFlags OperationFlags,const TSubclassOf<UMassProcessor> & ObserverClass)
```

AST · строки 70–73

```
72 Вызывает RegisterObserver(ObservedType, static_cast<uint8>(OperationFlags), ObserverClass)
```

<a id="sym-1461144"></a>

## UMassObserverRegistry::RegisterObserver

Source/Runtime/MassEntity/Public/MassObserverRegistry.h, строка 75 · prototype

```
UE_API void UMassObserverRegistry::RegisterObserver(const UScriptStruct & ObservedType,EMassObservedOperation Operation,const TSubclassOf<UMassProcessor> & ObserverClass)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459216)

<a id="sym-1461145"></a>

## UMassObserverRegistry::OnModulePackagesUnloaded

Source/Runtime/MassEntity/Public/MassObserverRegistry.h, строка 80 · prototype

```
void UMassObserverRegistry::OnModulePackagesUnloaded(TConstArrayView<UPackage * > Packages)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459217)

<a id="sym-1461146"></a>

## UE::Mass::FProcessingContext::FProcessingContext

Source/Runtime/MassEntity/Public/MassProcessingContext.h, строка 16 · prototype

```
UE::Mass::FProcessingContext::FProcessingContext()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1461147"></a>

## UE::Mass::FProcessingContext::FProcessingContext

Source/Runtime/MassEntity/Public/MassProcessingContext.h, строка 18 · prototype

```
UE::Mass::FProcessingContext::FProcessingContext(const FProcessingContext &)
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1461148"></a>

## UE::Mass::FProcessingContext::FProcessingContext

Source/Runtime/MassEntity/Public/MassProcessingContext.h, строка 20 · prototype

```
UE::Mass::FProcessingContext::FProcessingContext(FProcessingContext &&)
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1461149"></a>

## UE::Mass::FProcessingContext::FProcessingContext

Source/Runtime/MassEntity/Public/MassProcessingContext.h, строка 22 · prototype

```
UE::Mass::FProcessingContext::FProcessingContext(FMassEntityManager & InEntityManager,const float InDeltaSeconds=0.f,const bool bInFlushCommandBuffer=true)
```

[Разбор связанной реализации](symbols-1462.md#sym-1461161)

<a id="sym-1461150"></a>

## UE::Mass::FProcessingContext::FProcessingContext

Source/Runtime/MassEntity/Public/MassProcessingContext.h, строка 23 · prototype

```
UE::Mass::FProcessingContext::FProcessingContext(const TSharedRef<FMassEntityManager> & InEntityManager,const float InDeltaSeconds=0.f,const bool bInFlushCommandBuffer=true)
```

[Разбор связанной реализации](symbols-1462.md#sym-1461162)

<a id="sym-1461151"></a>

## UE::Mass::FProcessingContext::FProcessingContext

Source/Runtime/MassEntity/Public/MassProcessingContext.h, строка 24 · prototype

```
UE::Mass::FProcessingContext::FProcessingContext(TSharedRef<FMassEntityManager> && InEntityManager,const float InDeltaSeconds=0.f,const bool bInFlushCommandBuffer=true)
```

[Разбор связанной реализации](symbols-1462.md#sym-1461163)

<a id="sym-1461152"></a>

## UE::Mass::FProcessingContext::FProcessingContext

Source/Runtime/MassEntity/Public/MassProcessingContext.h, строка 25 · prototype

```
UE::Mass::FProcessingContext::FProcessingContext(const TSharedPtr<FMassEntityManager> & InEntityManager,const float InDeltaSeconds=0.f,const bool bInFlushCommandBuffer=true)
```

[Разбор связанной реализации](symbols-1462.md#sym-1461164)

<a id="sym-1461153"></a>

## UE::Mass::FProcessingContext::~FProcessingContext

Source/Runtime/MassEntity/Public/MassProcessingContext.h, строка 26 · prototype

```
UE::Mass::FProcessingContext::~FProcessingContext()
```

[Разбор связанной реализации](symbols-1460.md#sym-1459220)

<a id="sym-1461154"></a>

## UE::Mass::FProcessingContext::GetExecutionContext

Source/Runtime/MassEntity/Public/MassProcessingContext.h, строка 28 · prototype

```
FMassExecutionContext & UE::Mass::FProcessingContext::GetExecutionContext()
```

[Разбор связанной реализации](symbols-1462.md#sym-1461165)

<a id="sym-1461155"></a>

## UE::Mass::FProcessingContext::GetExecutionContext

Source/Runtime/MassEntity/Public/MassProcessingContext.h, строка 29 · prototype

```
FMassExecutionContext && UE::Mass::FProcessingContext::GetExecutionContext()
```

[Разбор связанной реализации](symbols-1462.md#sym-1461166)

<a id="sym-1461156"></a>

## UE::Mass::FProcessingContext::GetWillFlushCommands

Source/Runtime/MassEntity/Public/MassProcessingContext.h, строка 30 · prototype

```
bool UE::Mass::FProcessingContext::GetWillFlushCommands() const
```

[Разбор связанной реализации](symbols-1462.md#sym-1461170)

<a id="sym-1461157"></a>

## UE::Mass::FProcessingContext::GetDeltaSeconds

Source/Runtime/MassEntity/Public/MassProcessingContext.h, строка 31 · prototype

```
float UE::Mass::FProcessingContext::GetDeltaSeconds() const
```

[Разбор связанной реализации](symbols-1462.md#sym-1461171)

<a id="sym-1461158"></a>

## UE::Mass::FProcessingContext::SetCommandBuffer

Source/Runtime/MassEntity/Public/MassProcessingContext.h, строка 33 · prototype

```
void UE::Mass::FProcessingContext::SetCommandBuffer(TSharedPtr<FMassCommandBuffer> && InCommandBuffer)
```

[Разбор связанной реализации](symbols-1462.md#sym-1461167)

<a id="sym-1461159"></a>

## UE::Mass::FProcessingContext::SetCommandBuffer

Source/Runtime/MassEntity/Public/MassProcessingContext.h, строка 34 · prototype

```
void UE::Mass::FProcessingContext::SetCommandBuffer(const TSharedPtr<FMassCommandBuffer> & InCommandBuffer)
```

[Разбор связанной реализации](symbols-1462.md#sym-1461168)

<a id="sym-1461160"></a>

## UE::Mass::FProcessingContext::GetEntityManager

Source/Runtime/MassEntity/Public/MassProcessingContext.h, строка 36 · prototype

```
const TSharedRef<FMassEntityManager> & UE::Mass::FProcessingContext::GetEntityManager() const
```

[Разбор связанной реализации](symbols-1462.md#sym-1461169)

<a id="sym-1461161"></a>

## UE::Mass::FProcessingContext::FProcessingContext

Source/Runtime/MassEntity/Public/MassProcessingContext.h, строка 66 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UE::Mass::FProcessingContext::FProcessingContext(FMassEntityManager & InEntityManager,const float InDeltaSeconds,const bool bInFlushCommandBuffer)
```

AST · строки 66–70

```
67 Инициализирует — : FProcessingContext(/*MoveTemp*/(InEntityManager.AsShared()), InDeltaSeconds, bInFlushCommandBuffer)
68 Пустое тело функции.
```

<a id="sym-1461162"></a>

## UE::Mass::FProcessingContext::FProcessingContext

Source/Runtime/MassEntity/Public/MassProcessingContext.h, строка 72 · function

```
UE::Mass::FProcessingContext::FProcessingContext(const TSharedRef<FMassEntityManager> & InEntityManager,const float InDeltaSeconds,const bool bInFlushCommandBuffer)
```

AST · строки 72–78

```
73 Инициализирует — : EntityManager(InEntityManager) , DeltaSeconds(InDeltaSeconds) , bFlushCommandBuffer(bInFlushCommandBuffer)
76 Пустое тело функции.
```

<a id="sym-1461163"></a>

## UE::Mass::FProcessingContext::FProcessingContext

Source/Runtime/MassEntity/Public/MassProcessingContext.h, строка 80 · function

```
UE::Mass::FProcessingContext::FProcessingContext(TSharedRef<FMassEntityManager> && InEntityManager,const float InDeltaSeconds,const bool bInFlushCommandBuffer)
```

AST · строки 80–86

```
81 Инициализирует — : EntityManager(MoveTemp(InEntityManager)) , DeltaSeconds(InDeltaSeconds) , bFlushCommandBuffer(bInFlushCommandBuffer)
84 Пустое тело функции.
```

<a id="sym-1461164"></a>

## UE::Mass::FProcessingContext::FProcessingContext

Source/Runtime/MassEntity/Public/MassProcessingContext.h, строка 88 · function

```
UE::Mass::FProcessingContext::FProcessingContext(const TSharedPtr<FMassEntityManager> & InEntityManager,const float InDeltaSeconds,const bool bInFlushCommandBuffer)
```

AST · строки 88–92

```
89 Инициализирует — : FProcessingContext(InEntityManager.ToSharedRef(), InDeltaSeconds, bInFlushCommandBuffer)
90 Пустое тело функции.
```

<a id="sym-1461165"></a>

## UE::Mass::FProcessingContext::GetExecutionContext

Source/Runtime/MassEntity/Public/MassProcessingContext.h, строка 94 · function

```
FMassExecutionContext & UE::Mass::FProcessingContext::GetExecutionContext()
```

Границы Ctags · строки 94–112

```
96 Если (ExecutionContextPtr == nullptr)
98   Записывает в ExecutionContextPtr значение new(&ExecutionContextBuffer) FMassExecutionContext(*EntityManager, DeltaSeconds)
100   Если (CommandBuffer.IsValid() == false)
102     Записывает в CommandBuffer значение MakeShareable(new FMassCommandBuffer())
105   Вызывает ExecutionContextPtr->SetDeferredCommandBuffer(CommandBuffer)
107   Вызывает ExecutionContextPtr->SetFlushDeferredCommands(false)
108   Вызывает ExecutionContextPtr->SetAuxData(AuxData)
109   Вызывает ExecutionContextPtr->SetExecutionType(EMassExecutionContextType::Processor)
111 Возвращает *ExecutionContextPtr
```

<a id="sym-1461166"></a>

## UE::Mass::FProcessingContext::GetExecutionContext

Source/Runtime/MassEntity/Public/MassProcessingContext.h, строка 114 · function

```
FMassExecutionContext && UE::Mass::FProcessingContext::GetExecutionContext()
```

Границы Ctags · строки 114–126

```
121 Объявляет — FMassExecutionContext& LocalExecutionContext = GetExecutionContext();
122 Записывает в ExecutionContextPtr значение nullptr
123 Вызывает CommandBuffer.Reset()
125 Возвращает MoveTemp(LocalExecutionContext)
```

<a id="sym-1461167"></a>

## UE::Mass::FProcessingContext::SetCommandBuffer

Source/Runtime/MassEntity/Public/MassProcessingContext.h, строка 128 · function

```
void UE::Mass::FProcessingContext::SetCommandBuffer(TSharedPtr<FMassCommandBuffer> && InCommandBuffer)
```

AST · строки 128–135

```
130 Вызывает checkf(ExecutionContextPtr == nullptr, TEXT("Setting command buffer after ExecutionContext creation is not supported"))
131 Если (ExecutionContextPtr == nullptr)
133   Записывает в CommandBuffer значение MoveTemp(InCommandBuffer)
```

<a id="sym-1461168"></a>

## UE::Mass::FProcessingContext::SetCommandBuffer

Source/Runtime/MassEntity/Public/MassProcessingContext.h, строка 137 · function

```
void UE::Mass::FProcessingContext::SetCommandBuffer(const TSharedPtr<FMassCommandBuffer> & InCommandBuffer)
```

AST · строки 137–144

```
139 Вызывает checkf(ExecutionContextPtr == nullptr, TEXT("Setting command buffer after ExecutionContext creation is not supported"))
140 Если (ExecutionContextPtr == nullptr)
142   Записывает в CommandBuffer значение InCommandBuffer
```

<a id="sym-1461169"></a>

## UE::Mass::FProcessingContext::GetEntityManager

Source/Runtime/MassEntity/Public/MassProcessingContext.h, строка 146 · function

```
const TSharedRef<FMassEntityManager> & UE::Mass::FProcessingContext::GetEntityManager() const
```

Границы Ctags · строки 146–149

```
148 Возвращает EntityManager
```

<a id="sym-1461170"></a>

## UE::Mass::FProcessingContext::GetWillFlushCommands

Source/Runtime/MassEntity/Public/MassProcessingContext.h, строка 151 · function

```
bool UE::Mass::FProcessingContext::GetWillFlushCommands() const
```

AST · строки 151–154

```
153 Возвращает bFlushCommandBuffer
```

<a id="sym-1461171"></a>

## UE::Mass::FProcessingContext::GetDeltaSeconds

Source/Runtime/MassEntity/Public/MassProcessingContext.h, строка 156 · function

```
float UE::Mass::FProcessingContext::GetDeltaSeconds() const
```

AST · строки 156–159

```
158 Возвращает DeltaSeconds
```

<a id="sym-1461172"></a>

## FMassProcessingPhase::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/MassEntity/Public/MassProcessingPhaseManager.h, строка 56 · prototype

```
FMassProcessingPhase::DECLARE_MULTICAST_DELEGATE_OneParam(FOnPhaseEvent,const float)
```

Явное объявление · строки 56–56

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPhaseEvent,const float). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1461173"></a>

## FMassProcessingPhase::FMassProcessingPhase

Source/Runtime/MassEntity/Public/MassProcessingPhaseManager.h, строка 58 · prototype

```
FMassProcessingPhase::FMassProcessingPhase()
```

[Разбор связанной реализации](symbols-1460.md#sym-1459221)

<a id="sym-1461174"></a>

## FMassProcessingPhase::FMassProcessingPhase

Source/Runtime/MassEntity/Public/MassProcessingPhaseManager.h, строка 59 · prototype

```
FMassProcessingPhase::FMassProcessingPhase(const FMassProcessingPhase & Other)
```

Явное объявление · строки 59–59

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1461175"></a>

## FMassProcessingPhase::operator =

Source/Runtime/MassEntity/Public/MassProcessingPhaseManager.h, строка 60 · prototype

```
FMassProcessingPhase & FMassProcessingPhase::operator =(const FMassProcessingPhase & Other)
```

Явное объявление · строки 60–60

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1461176"></a>

## FMassProcessingPhase::ExecuteTick

Source/Runtime/MassEntity/Public/MassProcessingPhaseManager.h, строка 64 · prototype

```
void FMassProcessingPhase::ExecuteTick(float DeltaTime,ELevelTick TickType,ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459222)

Комментарий исходника

```
FTickFunction interface
```

<a id="sym-1461177"></a>

## FMassProcessingPhase::DiagnosticMessage

Source/Runtime/MassEntity/Public/MassProcessingPhaseManager.h, строка 65 · prototype

```
FString FMassProcessingPhase::DiagnosticMessage()
```

[Разбор связанной реализации](symbols-1460.md#sym-1459228)

<a id="sym-1461178"></a>

## FMassProcessingPhase::DiagnosticContext

Source/Runtime/MassEntity/Public/MassProcessingPhaseManager.h, строка 66 · prototype

```
FName FMassProcessingPhase::DiagnosticContext(bool bDetailed)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459229)

<a id="sym-1461179"></a>

## FMassProcessingPhase::OnParallelExecutionDone

Source/Runtime/MassEntity/Public/MassProcessingPhaseManager.h, строка 69 · prototype

```
void FMassProcessingPhase::OnParallelExecutionDone(const float DeltaTime)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459227)

<a id="sym-1461180"></a>

## FMassProcessingPhase::IsConfiguredForParallelMode

Source/Runtime/MassEntity/Public/MassProcessingPhaseManager.h, строка 71 · function

```
bool FMassProcessingPhase::IsConfiguredForParallelMode() const
```

AST · строки 71–74

```
73 Возвращает bRunInParallelMode
```

<a id="sym-1461181"></a>

## FMassProcessingPhase::ConfigureForParallelMode

Source/Runtime/MassEntity/Public/MassProcessingPhaseManager.h, строка 75 · function

```
void FMassProcessingPhase::ConfigureForParallelMode()
```

Выполняет присваивание bRunInParallelMode из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 75–78

```
77 Записывает в bRunInParallelMode значение true
```

<a id="sym-1461182"></a>

## FMassProcessingPhase::ConfigureForSingleThreadMode

Source/Runtime/MassEntity/Public/MassProcessingPhaseManager.h, строка 79 · function

```
void FMassProcessingPhase::ConfigureForSingleThreadMode()
```

Выполняет присваивание bRunInParallelMode из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 79–82

```
81 Записывает в bRunInParallelMode значение false
```

<a id="sym-1461183"></a>

## FMassProcessingPhase::ShouldTick

Source/Runtime/MassEntity/Public/MassProcessingPhaseManager.h, строка 84 · function

```
bool FMassProcessingPhase::ShouldTick(const ELevelTick TickType) const
```

AST · строки 84–87

```
86 Возвращает SupportedTickTypes & (1 << TickType)
```

<a id="sym-1461184"></a>

## FMassProcessingPhase::Initialize

Source/Runtime/MassEntity/Public/MassProcessingPhaseManager.h, строка 90 · prototype

```
void FMassProcessingPhase::Initialize(FMassProcessingPhaseManager & InPhaseManager,const EMassProcessingPhase InPhase,const ETickingGroup InTickGroup,UMassCompositeProcessor & InPhaseProcessor)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459230)

<a id="sym-1461185"></a>

## FMassProcessingPhase::AddSupportedTickType

Source/Runtime/MassEntity/Public/MassProcessingPhaseManager.h, строка 91 · function

```
void FMassProcessingPhase::AddSupportedTickType(const ELevelTick TickType)
```

AST · строки 91–94

```
93 Обновляет SupportedTickTypes операцией |= с (1 << TickType)
```

<a id="sym-1461186"></a>

## FMassProcessingPhase::RemoveSupportedTickType

Source/Runtime/MassEntity/Public/MassProcessingPhaseManager.h, строка 95 · function

```
void FMassProcessingPhase::RemoveSupportedTickType(const ELevelTick TickType)
```

AST · строки 95–98

```
97 Обновляет SupportedTickTypes операцией &= с ~(1 << TickType)
```

<a id="sym-1461187"></a>

## FMassProcessingPhase::DebugGetPhaseProcessor

Source/Runtime/MassEntity/Public/MassProcessingPhaseManager.h, строка 101 · prototype

```
const UMassCompositeProcessor * FMassProcessingPhase::DebugGetPhaseProcessor() const
```

[Разбор связанной реализации](symbols-1462.md#sym-1461229)

<a id="sym-1461188"></a>

## FMassPhaseProcessorConfigurationHelper::FMassPhaseProcessorConfigurationHelper

Source/Runtime/MassEntity/Public/MassProcessingPhaseManager.h, строка 128 · function

```
FMassPhaseProcessorConfigurationHelper::FMassPhaseProcessorConfigurationHelper(UMassCompositeProcessor & InOutPhaseProcessor,const FMassProcessingPhaseConfig & InPhaseConfig,UObject & InProcessorOuter,EMassProcessingPhase InPhase)
```

AST · строки 128–131

```
129 Инициализирует — : PhaseProcessor(InOutPhaseProcessor), PhaseConfig(InPhaseConfig), ProcessorOuter(InProcessorOuter), Phase(InPhase)
130 Пустое тело функции.
```

<a id="sym-1461189"></a>

## FMassPhaseProcessorConfigurationHelper::Configure

Source/Runtime/MassEntity/Public/MassProcessingPhaseManager.h, строка 136 · prototype

```
void FMassPhaseProcessorConfigurationHelper::Configure(TArrayView<UMassProcessor * const> DynamicProcessors,TArray<TWeakObjectPtr<UMassProcessor>> & InOutRemovedDynamicProcessors,EProcessorExecutionFlags InWorldExecutionFlags,const TSharedRef<FMassEntityManager> & EntityManager,FMassProcessorDependencySolver::FResult & InOutOptionalResult)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459231)

Комментарий исходника

```
@param InWorldExecutionFlags - provide EProcessorExecutionFlags::None to let underlying code decide
```

<a id="sym-1461190"></a>

## FMassPhaseProcessorConfigurationHelper::Configure

Source/Runtime/MassEntity/Public/MassProcessingPhaseManager.h, строка 151 · prototype

```
void FMassPhaseProcessorConfigurationHelper::Configure(TArrayView<UMassProcessor * const> DynamicProcessors,EProcessorExecutionFlags InWorldExecutionFlags,const TSharedPtr<FMassEntityManager> & EntityManager=TSharedPtr<FMassEntityManager> (),FMassProcessorDependencySolver::FResult * OutOptionalResult=nullptr)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459258)

Комментарий исходника

```
-----------------------------------------------------------------------------
DEPRECATED
-----------------------------------------------------------------------------
```

<a id="sym-1461191"></a>

## FMassProcessingPhaseManager::FMassProcessingPhaseManager

Source/Runtime/MassEntity/Public/MassProcessingPhaseManager.h, строка 167 · prototype

```
FMassProcessingPhaseManager::FMassProcessingPhaseManager(EProcessorExecutionFlags InProcessorExecutionFlags=EProcessorExecutionFlags::None)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459233)

<a id="sym-1461192"></a>

## FMassProcessingPhaseManager::FMassProcessingPhaseManager

Source/Runtime/MassEntity/Public/MassProcessingPhaseManager.h, строка 168 · prototype

```
FMassProcessingPhaseManager::FMassProcessingPhaseManager(const FMassProcessingPhaseManager & Other)
```

Явное объявление · строки 168–168

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1461193"></a>

## FMassProcessingPhaseManager::operator =

Source/Runtime/MassEntity/Public/MassProcessingPhaseManager.h, строка 169 · prototype

```
FMassProcessingPhaseManager & FMassProcessingPhaseManager::operator =(const FMassProcessingPhaseManager & Other)
```

Явное объявление · строки 169–169

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1461194"></a>

## FMassProcessingPhaseManager::GetEntityManager

Source/Runtime/MassEntity/Public/MassProcessingPhaseManager.h, строка 171 · function

```
const TSharedPtr<FMassEntityManager> & FMassProcessingPhaseManager::GetEntityManager() const
```

Границы Ctags · строки 171–174

```
173 Возвращает EntityManager
```

<a id="sym-1461195"></a>

## FMassProcessingPhaseManager::GetEntityManagerRef

Source/Runtime/MassEntity/Public/MassProcessingPhaseManager.h, строка 175 · function

```
FMassEntityManager & FMassProcessingPhaseManager::GetEntityManagerRef()
```

Границы Ctags · строки 175–179

```
177 Вызывает check(EntityManager)
178 Возвращает *EntityManager.Get()
```

<a id="sym-1461196"></a>

## FMassProcessingPhaseManager::GetOnPhaseStart

Source/Runtime/MassEntity/Public/MassProcessingPhaseManager.h, строка 182 · function

```
FMassProcessingPhase::FOnPhaseEvent & FMassProcessingPhaseManager::GetOnPhaseStart(const EMassProcessingPhase Phase)
```

Границы Ctags · строки 182–185

```
184 Возвращает ProcessingPhases[static_cast<uint8>(Phase)].OnPhaseStart
```

<a id="sym-1461197"></a>

## FMassProcessingPhaseManager::GetOnPhaseEnd

Source/Runtime/MassEntity/Public/MassProcessingPhaseManager.h, строка 187 · function

```
FMassProcessingPhase::FOnPhaseEvent & FMassProcessingPhaseManager::GetOnPhaseEnd(const EMassProcessingPhase Phase)
```

Границы Ctags · строки 187–190

```
189 Возвращает ProcessingPhases[static_cast<uint8>(Phase)].OnPhaseEnd
```

<a id="sym-1461198"></a>

## FMassProcessingPhaseManager::Initialize

Source/Runtime/MassEntity/Public/MassProcessingPhaseManager.h, строка 196 · prototype

```
void FMassProcessingPhaseManager::Initialize(UObject & InOwner,TConstArrayView<FMassProcessingPhaseConfig> ProcessingPhasesConfig,const FString & DependencyGraphFileName=TEXT (""))
```

[Разбор связанной реализации](symbols-1460.md#sym-1459234)

Комментарий исходника

```
Populates hosted FMassProcessingPhase instances with Processors read from MassEntitySettings configuration.
 Calling this function overrides previous configuration of Phases.
```

<a id="sym-1461199"></a>

## FMassProcessingPhaseManager::Deinitialize

Source/Runtime/MassEntity/Public/MassProcessingPhaseManager.h, строка 199 · prototype

```
void FMassProcessingPhaseManager::Deinitialize()
```

[Разбор связанной реализации](symbols-1460.md#sym-1459235)

Комментарий исходника

```
Needs to be called before destruction, ideally before owner's BeginDestroy (a FGCObject's limitation)
```

<a id="sym-1461200"></a>

## FMassProcessingPhaseManager::TriggerPhase

Source/Runtime/MassEntity/Public/MassProcessingPhaseManager.h, строка 201 · prototype

```
const FGraphEventRef & FMassProcessingPhaseManager::TriggerPhase(const EMassProcessingPhase Phase,const float DeltaTime,const FGraphEventRef & MyCompletionGraphEvent,ENamedThreads::Type CurrentThread=ENamedThreads::GameThread)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459236)

<a id="sym-1461201"></a>

## FMassProcessingPhaseManager::Start

Source/Runtime/MassEntity/Public/MassProcessingPhaseManager.h, строка 207 · prototype

```
void FMassProcessingPhaseManager::Start(UWorld & World)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459237)

Комментарий исходника

```
Stores EntityManager associated with given world's MassEntitySubsystem and kicks off phase ticking.
```

<a id="sym-1461202"></a>

## FMassProcessingPhaseManager::Start

Source/Runtime/MassEntity/Public/MassProcessingPhaseManager.h, строка 212 · prototype

```
void FMassProcessingPhaseManager::Start(const TSharedRef<FMassEntityManager> & InEntityManager)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459238)

Комментарий исходника

```
Stores InEntityManager as the entity manager. It also kicks off phase ticking if the given InEntityManager is tied to a UWorld.
```

<a id="sym-1461203"></a>

## FMassProcessingPhaseManager::Stop

Source/Runtime/MassEntity/Public/MassProcessingPhaseManager.h, строка 213 · prototype

```
void FMassProcessingPhaseManager::Stop()
```

[Разбор связанной реализации](symbols-1460.md#sym-1459244)

<a id="sym-1461204"></a>

## FMassProcessingPhaseManager::IsRunning

Source/Runtime/MassEntity/Public/MassProcessingPhaseManager.h, строка 214 · function

```
bool FMassProcessingPhaseManager::IsRunning() const
```

Возвращает результат EntityManager.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 214–217

```
216 Возвращает EntityManager.IsValid()
```

<a id="sym-1461205"></a>

## FMassProcessingPhaseManager::IsPaused

Source/Runtime/MassEntity/Public/MassProcessingPhaseManager.h, строка 227 · prototype

```
bool FMassProcessingPhaseManager::IsPaused() const
```

[Разбор связанной реализации](symbols-1462.md#sym-1461232)

Комментарий исходника

```
Determine if this Phase Manager is currently paused.

While paused, phases will transition as usual, but processors
will not be executed.

@return True if this PhaseManager is currently paused; else False
```

<a id="sym-1461206"></a>

## FMassProcessingPhaseManager::Pause

Source/Runtime/MassEntity/Public/MassProcessingPhaseManager.h, строка 233 · prototype

```
void FMassProcessingPhaseManager::Pause()
```

[Разбор связанной реализации](symbols-1460.md#sym-1459245)

Комментарий исходника

```
Pause this phase manager at the earliest opportunity (on next FrameEnd phase end).
This allows the current phase cycle to complete before the pause takes effect.
```

<a id="sym-1461207"></a>

## FMassProcessingPhaseManager::Resume

Source/Runtime/MassEntity/Public/MassProcessingPhaseManager.h, строка 238 · prototype

```
void FMassProcessingPhaseManager::Resume()
```

[Разбор связанной реализации](symbols-1460.md#sym-1459246)

Комментарий исходника

```
Unpause this phase manager at the earliest opportunity (on next PrePhysics phase start).
```

<a id="sym-1461208"></a>

## FMassProcessingPhaseManager::GetName

Source/Runtime/MassEntity/Public/MassProcessingPhaseManager.h, строка 240 · prototype

```
FString FMassProcessingPhaseManager::GetName() const
```

[Разбор связанной реализации](symbols-1460.md#sym-1459249)

<a id="sym-1461209"></a>

## FMassProcessingPhaseManager::RegisterDynamicProcessor

Source/Runtime/MassEntity/Public/MassProcessingPhaseManager.h, строка 243 · prototype

```
void FMassProcessingPhaseManager::RegisterDynamicProcessor(UMassProcessor & Processor)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459250)

Комментарий исходника

```
Registers a dynamic processor. This needs to be a fully formed processor and will be slotted in during the next tick.
```

<a id="sym-1461210"></a>

## FMassProcessingPhaseManager::UnregisterDynamicProcessor

Source/Runtime/MassEntity/Public/MassProcessingPhaseManager.h, строка 245 · prototype

```
void FMassProcessingPhaseManager::UnregisterDynamicProcessor(UMassProcessor & Processor)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459252)

Комментарий исходника

```
Removes a previously registered dynamic processor of throws an assert if not found.
```

<a id="sym-1461211"></a>

## FMassProcessingPhaseManager::FPhaseGraphBuildState::Reset

Source/Runtime/MassEntity/Public/MassProcessingPhaseManager.h, строка 254 · prototype

```
void FMassProcessingPhaseManager::FPhaseGraphBuildState::Reset()
```

[Разбор связанной реализации](symbols-1460.md#sym-1459232)

<a id="sym-1461212"></a>

## FMassProcessingPhaseManager::GetProcessingPhaseTickFunction

Source/Runtime/MassEntity/Public/MassProcessingPhaseManager.h, строка 257 · function

```
FTickFunction & FMassProcessingPhaseManager::GetProcessingPhaseTickFunction(EMassProcessingPhase Phase)
```

Границы Ctags · строки 257–262

```
259 Вызывает check(Phase < EMassProcessingPhase::MAX)
260 Вызывает check(static_cast<int32>(Phase) >= 0)
261 Возвращает ProcessingPhases[static_cast<int32>(Phase)]
```

<a id="sym-1461213"></a>

## FMassProcessingPhaseManager::GetProcessingPhaseTickFunction

Source/Runtime/MassEntity/Public/MassProcessingPhaseManager.h, строка 264 · function

```
const FTickFunction & FMassProcessingPhaseManager::GetProcessingPhaseTickFunction(EMassProcessingPhase Phase) const
```

Границы Ctags · строки 264–269

```
266 Вызывает check(Phase < EMassProcessingPhase::MAX)
267 Вызывает check(static_cast<int32>(Phase) >= 0)
268 Возвращает ProcessingPhases[static_cast<int32>(Phase)]
```

<a id="sym-1461214"></a>

## FMassProcessingPhaseManager::DebugGetProcessingPhases

Source/Runtime/MassEntity/Public/MassProcessingPhaseManager.h, строка 272 · prototype

```
TConstArrayView<FMassProcessingPhase> FMassProcessingPhaseManager::DebugGetProcessingPhases() const
```

[Разбор связанной реализации](symbols-1462.md#sym-1461230)

<a id="sym-1461215"></a>

## FMassProcessingPhaseManager::DebugGetProcessingGraphBuildStates

Source/Runtime/MassEntity/Public/MassProcessingPhaseManager.h, строка 273 · prototype

```
TConstArrayView<FPhaseGraphBuildState> FMassProcessingPhaseManager::DebugGetProcessingGraphBuildStates() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1461216"></a>

## FMassProcessingPhaseManager::AddReferencedObjects

Source/Runtime/MassEntity/Public/MassProcessingPhaseManager.h, строка 278 · prototype

```
void FMassProcessingPhaseManager::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459241)

Комментарий исходника

```
FGCObject interface
```

<a id="sym-1461217"></a>

## FMassProcessingPhaseManager::GetReferencerName

Source/Runtime/MassEntity/Public/MassProcessingPhaseManager.h, строка 279 · function

```
FString FMassProcessingPhaseManager::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FMassProcessingPhaseManager". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 279–282

```
281 Возвращает TEXT("FMassProcessingPhaseManager")
```

<a id="sym-1461218"></a>

## FMassProcessingPhaseManager::RegisterDynamicProcessorInternal

Source/Runtime/MassEntity/Public/MassProcessingPhaseManager.h, строка 285 · prototype

```
void FMassProcessingPhaseManager::RegisterDynamicProcessorInternal(TNotNull<UMassProcessor * > Processor)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459251)

<a id="sym-1461219"></a>

## FMassProcessingPhaseManager::UnregisterDynamicProcessorInternal

Source/Runtime/MassEntity/Public/MassProcessingPhaseManager.h, строка 286 · prototype

```
void FMassProcessingPhaseManager::UnregisterDynamicProcessorInternal(TNotNull<UMassProcessor * > Processor)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459253)

<a id="sym-1461220"></a>

## FMassProcessingPhaseManager::HandlePendingDynamicProcessorOperations

Source/Runtime/MassEntity/Public/MassProcessingPhaseManager.h, строка 287 · prototype

```
void FMassProcessingPhaseManager::HandlePendingDynamicProcessorOperations(const int32 PhaseIndex)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459254)

<a id="sym-1461221"></a>

## FMassProcessingPhaseManager::EnableTickFunctions

Source/Runtime/MassEntity/Public/MassProcessingPhaseManager.h, строка 290 · prototype

```
void FMassProcessingPhaseManager::EnableTickFunctions(const UWorld & World)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459243)

Комментарий исходника

```
Override this function if you want to modify how the phase tick functions get executed.
```

<a id="sym-1461222"></a>

## FMassProcessingPhaseManager::CreatePhases

Source/Runtime/MassEntity/Public/MassProcessingPhaseManager.h, строка 293 · prototype

```
void FMassProcessingPhaseManager::CreatePhases()
```

Комментарий исходника

```
Creates phase processors instances for each declared phase name, based on MassEntitySettings
```

<a id="sym-1461223"></a>

## FMassProcessingPhaseManager::OnPhaseStart

Source/Runtime/MassEntity/Public/MassProcessingPhaseManager.h, строка 301 · prototype

```
void FMassProcessingPhaseManager::OnPhaseStart(FMassProcessingPhase & Phase)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459247)

Комментарий исходника

```
Called by the given Phase at the very start of its execution function (the FMassProcessingPhase::ExecuteTick),
 even before the FMassProcessingPhase.OnPhaseStart broadcast delegate
```

<a id="sym-1461224"></a>

## FMassProcessingPhaseManager::OnPhaseEnd

Source/Runtime/MassEntity/Public/MassProcessingPhaseManager.h, строка 307 · prototype

```
void FMassProcessingPhaseManager::OnPhaseEnd(FMassProcessingPhase & Phase)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459248)

Комментарий исходника

```
Called by the given Phase at the very end of its execution function (the FMassProcessingPhase::ExecuteTick),
 after the FMassProcessingPhase.OnPhaseEnd broadcast delegate
```

<a id="sym-1461225"></a>

## FMassProcessingPhaseManager::OnNewArchetype

Source/Runtime/MassEntity/Public/MassProcessingPhaseManager.h, строка 309 · prototype

```
void FMassProcessingPhaseManager::OnNewArchetype(const FMassArchetypeHandle & NewArchetype)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459255)

<a id="sym-1461226"></a>

## FMassProcessingPhaseManager::OnDebugEntityManagerInitialized

Source/Runtime/MassEntity/Public/MassProcessingPhaseManager.h, строка 344 · prototype

```
void FMassProcessingPhaseManager::OnDebugEntityManagerInitialized(const FMassEntityManager &)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459256)

<a id="sym-1461227"></a>

## FMassProcessingPhaseManager::OnDebugEntityManagerDeinitialized

Source/Runtime/MassEntity/Public/MassProcessingPhaseManager.h, строка 345 · prototype

```
void FMassProcessingPhaseManager::OnDebugEntityManagerDeinitialized(const FMassEntityManager &)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459257)

<a id="sym-1461228"></a>

## FMassProcessingPhaseManager::Start

Source/Runtime/MassEntity/Public/MassProcessingPhaseManager.h, строка 350 · prototype

```
void FMassProcessingPhaseManager::Start(const TSharedPtr<FMassEntityManager> & InEntityManager)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459259)

<a id="sym-1461229"></a>

## FMassProcessingPhase::DebugGetPhaseProcessor

Source/Runtime/MassEntity/Public/MassProcessingPhaseManager.h, строка 357 · function

```
const UMassCompositeProcessor * FMassProcessingPhase::DebugGetPhaseProcessor() const
```

AST · строки 357–360

```
359 Возвращает PhaseProcessor
```

<a id="sym-1461230"></a>

## FMassProcessingPhaseManager::DebugGetProcessingPhases

Source/Runtime/MassEntity/Public/MassProcessingPhaseManager.h, строка 362 · function

```
TConstArrayView<FMassProcessingPhase> FMassProcessingPhaseManager::DebugGetProcessingPhases() const
```

AST · строки 362–365

```
364 Возвращает MakeArrayView(ProcessingPhases, static_cast<uint8>(EMassProcessingPhase::MAX))
```

<a id="sym-1461231"></a>

## FMassProcessingPhaseManager::DebugGetProcessingGraphBuildStates

Source/Runtime/MassEntity/Public/MassProcessingPhaseManager.h, строка 367 · function

```
TConstArrayView<FMassProcessingPhaseManager::FPhaseGraphBuildState> FMassProcessingPhaseManager::DebugGetProcessingGraphBuildStates() const
```

AST · строки 367–370

```
369 Возвращает MakeArrayView(ProcessingGraphBuildStates, static_cast<uint8>(EMassProcessingPhase::MAX))
```

<a id="sym-1461232"></a>

## FMassProcessingPhaseManager::IsPaused

Source/Runtime/MassEntity/Public/MassProcessingPhaseManager.h, строка 373 · function

```
bool FMassProcessingPhaseManager::IsPaused() const
```

AST · строки 373–376

```
375 Возвращает bIsPaused
```

<a id="sym-1461233"></a>

## UE::Mass::FProcessingQueue::AddProcessor

Source/Runtime/MassEntity/Public/MassProcessingQueue.h, строка 23 · prototype

```
UE_API void UE::Mass::FProcessingQueue::AddProcessor(TNotNull<UMassProcessor * > InProcessor)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459261)

Комментарий исходника

```
Add a processor to the queue and resolve dependencies
```

<a id="sym-1461234"></a>

## UE::Mass::FProcessingQueue::AddProcessors

Source/Runtime/MassEntity/Public/MassProcessingQueue.h, строка 26 · prototype

```
UE_API void UE::Mass::FProcessingQueue::AddProcessors(FMassRuntimePipeline & InPipeline)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459262)

Комментарий исходника

```
Add processors from a pipeline to the queue and resolve dependencies
```

<a id="sym-1461235"></a>

## UE::Mass::FProcessingQueue::AddProcessors

Source/Runtime/MassEntity/Public/MassProcessingQueue.h, строка 29 · prototype

```
UE_API void UE::Mass::FProcessingQueue::AddProcessors(TConstArrayView<UMassProcessor * > InProcessors)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459263)

Комментарий исходника

```
Add processors to the queue and resolve dependencies
```

<a id="sym-1461236"></a>

## UE::Mass::FProcessingQueue::SetProcessors

Source/Runtime/MassEntity/Public/MassProcessingQueue.h, строка 32 · prototype

```
UE_API void UE::Mass::FProcessingQueue::SetProcessors(TConstArrayView<UMassProcessor * > InProcessors)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459264)

Комментарий исходника

```
Clear the processing queue and re-initialize with the provided array
```

<a id="sym-1461237"></a>

## UE::Mass::FProcessingQueue::Execute

Source/Runtime/MassEntity/Public/MassProcessingQueue.h, строка 38 · prototype

```
UE_API void UE::Mass::FProcessingQueue::Execute(FProcessingContext && ProcessingContext,TFunction<void ()> OnDoneNotification,ENamedThreads::Type CurrentThread,TFunction<void ()> OnPreCommandFlushNotification)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459265)

Комментарий исходника

```
Immediately execute the processors in the queue.
Blocks the calling thread until completion.
```

<a id="sym-1461238"></a>

## UE::Mass::FProcessingQueue::Execute_GetEventRef

Source/Runtime/MassEntity/Public/MassProcessingQueue.h, строка 46 · prototype

```
FGraphEventRef UE::Mass::FProcessingQueue::Execute_GetEventRef(FProcessingContext && ProcessingContext,TFunction<void ()> OnDoneNotification,ENamedThreads::Type CurrentThread,TFunction<void ()> OnPreCommandFlushNotification)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459266)

Комментарий исходника

```
Immediately execute the processors in the queue.
Will block the calling threa when bBlockMainThread is true.

Returns a graph event the caller can chain on.
```

<a id="sym-1461239"></a>

## UE::Mass::FProcessingQueue::InitQueue

Source/Runtime/MassEntity/Public/MassProcessingQueue.h, строка 49 · prototype

```
UE_API void UE::Mass::FProcessingQueue::InitQueue()
```

[Разбор связанной реализации](symbols-1460.md#sym-1459299)

Комментарий исходника

```
Resolve dependencies and build the contention matrices for the current processor list
```

<a id="sym-1461240"></a>

## UE::Mass::FProcessingQueue::RunMainThread

Source/Runtime/MassEntity/Public/MassProcessingQueue.h, строка 58 · prototype

```
void UE::Mass::FProcessingQueue::RunMainThread(FMassExecutionContext & ExecutionContext)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459291)

<a id="sym-1461241"></a>

## UE::Mass::FProcessingQueue::Run

Source/Runtime/MassEntity/Public/MassProcessingQueue.h, строка 59 · prototype

```
void UE::Mass::FProcessingQueue::Run(FMassExecutionContext & ExecutionContext)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459292)

<a id="sym-1461242"></a>

## UE::Mass::FProcessingQueue::FinalizeAsyncCleanup

Source/Runtime/MassEntity/Public/MassProcessingQueue.h, строка 67 · prototype

```
void UE::Mass::FProcessingQueue::FinalizeAsyncCleanup(FMassExecutionContext & ExecutionContext,const TFunction<void ()> & OnDoneNotification,const TFunction<void ()> & OnPreCommandFlushNotification)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459274)

Комментарий исходника

```
Post-runner cleanup shared by blocking and non-blocking paths: spin on the entity manager's
processing flag, merge worker command buffers into the execution context, fire callbacks,
and flush deferred commands. Callers must ensure any FScopedProcessing they own is destroyed
before invoking this (the IsProcessing spin assumes the only outstanding scope was their own).
```

<a id="sym-1461243"></a>

## UE::Mass::FProcessingQueue::GetNextReadyProcessor

Source/Runtime/MassEntity/Public/MassProcessingQueue.h, строка 80 · prototype

```
FQueuedProcessor * UE::Mass::FProcessingQueue::GetNextReadyProcessor(TArray<int32> & InOutRemainingIndices)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459280)

Комментарий исходника

```
Gets the next processor that is ready to execute, sets its state to running and updates contention tracking and other bookkeeping
```

<a id="sym-1461244"></a>

## UE::Mass::FProcessingQueue::IsComplete

Source/Runtime/MassEntity/Public/MassProcessingQueue.h, строка 82 · prototype

```
bool UE::Mass::FProcessingQueue::IsComplete() const
```

[Разбор связанной реализации](symbols-1460.md#sym-1459293)

<a id="sym-1461245"></a>

## UE::Mass::FProcessingQueue::Release

Source/Runtime/MassEntity/Public/MassProcessingQueue.h, строка 94 · prototype

```
void UE::Mass::FProcessingQueue::Release(int32 RequestorIndex)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459279)

Комментарий исходника

```
Removes RequestorIndex from ActiveItems
```

<a id="sym-1461246"></a>

## UE::Mass::FProcessingQueue::TryReserve

Source/Runtime/MassEntity/Public/MassProcessingQueue.h, строка 97 · prototype

```
bool UE::Mass::FProcessingQueue::TryReserve(int32 RequestorIndex)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459276)

Комментарий исходника

```
Checks if bits in Contention collide with bits in ActiveItems, if not, adds RequestorIndex to ActiveItems
```

<a id="sym-1461247"></a>

## UE::Mass::FProcessingQueue::Reserve

Source/Runtime/MassEntity/Public/MassProcessingQueue.h, строка 99 · prototype

```
void UE::Mass::FProcessingQueue::Reserve(int32 RequestorIndex)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459275)

Комментарий исходника

```
TryReserve then if that fails, wait until contending items are released and try again
```

<a id="sym-1461248"></a>

## UE::Mass::FProcessingQueue::ReleaseAndTryReserve

Source/Runtime/MassEntity/Public/MassProcessingQueue.h, строка 102 · prototype

```
bool UE::Mass::FProcessingQueue::ReleaseAndTryReserve(int32 IndexToRelease,int32 IndexToReserve)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459277)

Комментарий исходника

```
Release a reservation and immediately attempt TryReserve on a different index
```

<a id="sym-1461249"></a>

## UE::Mass::FProcessingQueue::ReleaseAndReserve

Source/Runtime/MassEntity/Public/MassProcessingQueue.h, строка 104 · prototype

```
void UE::Mass::FProcessingQueue::ReleaseAndReserve(int32 IndexToRelease,int32 IndexToReserve)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459278)

Комментарий исходника

```
ReleaseAndReserve, then if that fails immediately Reserve (which will wait)
```

<a id="sym-1461250"></a>

## UE::Mass::FProcessingQueue::TryActivateChunk

Source/Runtime/MassEntity/Public/MassProcessingQueue.h, строка 106 · prototype

```
bool UE::Mass::FProcessingQueue::TryActivateChunk(FQueuedChunk & InChunk,int32 DirectChunkContentionIndex)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459282)

<a id="sym-1461251"></a>

## UE::Mass::FProcessingQueue::DeactivateChunk

Source/Runtime/MassEntity/Public/MassProcessingQueue.h, строка 107 · prototype

```
void UE::Mass::FProcessingQueue::DeactivateChunk(FQueuedChunk & InChunk)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459283)

<a id="sym-1461252"></a>

## UE::Mass::FProcessingQueue::ProcessorFinished

Source/Runtime/MassEntity/Public/MassProcessingQueue.h, строка 110 · prototype

```
void UE::Mass::FProcessingQueue::ProcessorFinished(FQueuedProcessor & CompletedProcessor)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459284)

Комментарий исходника

```
Report that a processor is finished, set its internal state and update queue bookkeeping
```

<a id="sym-1461253"></a>

## UE::Mass::FProcessingQueue::MakeProcessorWorker

Source/Runtime/MassEntity/Public/MassProcessingQueue.h, строка 117 · prototype

```
void UE::Mass::FProcessingQueue::MakeProcessorWorker(FMassExecutionContext & ExecutionContext,FQueuedProcessor * AssignedProcessor=nullptr,bool bInLine=false)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459285)

Комментарий исходника

```
Make a processor worker and immediately execute the assigned processor
If bInline is true then the processor is executed immediately on this thread and this method won't return until it's complete
Otherwise, a task is created to run the processor worker and execute the processor asynchronously.
```

<a id="sym-1461254"></a>

## UE::Mass::FProcessingQueue::MakeChunkWorker

Source/Runtime/MassEntity/Public/MassProcessingQueue.h, строка 118 · prototype

```
void UE::Mass::FProcessingQueue::MakeChunkWorker(FQueuedChunk * AssignedChunk=nullptr,bool bInline=false)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459287)

<a id="sym-1461255"></a>

## UE::Mass::FProcessingQueue::GetOrCreateCommandBuffer

Source/Runtime/MassEntity/Public/MassProcessingQueue.h, строка 119 · prototype

```
TSharedPtr<FMassCommandBuffer> UE::Mass::FProcessingQueue::GetOrCreateCommandBuffer()
```

[Разбор связанной реализации](symbols-1460.md#sym-1459289)

<a id="sym-1461256"></a>

## UE::Mass::FProcessingQueue::ReturnCommandBufferToPool

Source/Runtime/MassEntity/Public/MassProcessingQueue.h, строка 120 · prototype

```
void UE::Mass::FProcessingQueue::ReturnCommandBufferToPool(TSharedPtr<FMassCommandBuffer> & InCommandBuffer)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459290)

<a id="sym-1461257"></a>

## UE::Mass::FProcessingQueue::InitializeExplicitDependencies

Source/Runtime/MassEntity/Public/MassProcessingQueue.h, строка 121 · prototype

```
void UE::Mass::FProcessingQueue::InitializeExplicitDependencies()
```

[Разбор связанной реализации](symbols-1460.md#sym-1459295)

<a id="sym-1461258"></a>

## UE::Mass::FProcessingQueue::CheckForValidDependencies

Source/Runtime/MassEntity/Public/MassProcessingQueue.h, строка 122 · prototype

```
bool UE::Mass::FProcessingQueue::CheckForValidDependencies()
```

[Разбор связанной реализации](symbols-1460.md#sym-1459298)

<a id="sym-1461259"></a>

## UE::Mass::FProcessingQueue::ComputeGraphDepthRecursive

Source/Runtime/MassEntity/Public/MassProcessingQueue.h, строка 125 · prototype

```
int32 UE::Mass::FProcessingQueue::ComputeGraphDepthRecursive(int32 ProcessorIndex,TArray<int32> & Memo)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459294)

Комментарий исходника

```
Recursively computes dependency depth
```

<a id="sym-1461260"></a>

## UE::Mass::FContentionMatrix::FContentionMatrix

Source/Runtime/MassEntity/Public/MassProcessingQueueTypes.h, строка 40 · prototype

```
UE::Mass::FContentionMatrix::FContentionMatrix()
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1461261"></a>

## UE::Mass::FContentionMatrix::FContentionMatrix

Source/Runtime/MassEntity/Public/MassProcessingQueueTypes.h, строка 42 · function

```
UE::Mass::FContentionMatrix::FContentionMatrix(int32 InNumElements)
```

Передаёт управление Init с аргументами InNumElements. Сам вызов записан как отдельная инструкция.

AST · строки 42–45

```
44 Вызывает Init(InNumElements)
```

<a id="sym-1461262"></a>

## UE::Mass::FContentionMatrix::Init

Source/Runtime/MassEntity/Public/MassProcessingQueueTypes.h, строка 51 · function

```
void UE::Mass::FContentionMatrix::Init(int32 InNumElements)
```

AST · строки 51–64

```
53 Вызывает check(InNumElements >= 0)
54 Записывает в NumElements значение InNumElements
57 Записывает в WordsPerRow значение (NumElements + (BitsPerWord - 1)) / BitsPerWord
60 Объявляет — const int32 TotalWords = NumElements * WordsPerRow;
62 Вызывает MatrixBits.Reset()
63 Вызывает MatrixBits.SetNumZeroed(TotalWords)
```

<a id="sym-1461263"></a>

## UE::Mass::FContentionMatrix::GetSize

Source/Runtime/MassEntity/Public/MassProcessingQueueTypes.h, строка 66 · function

```
int32 UE::Mass::FContentionMatrix::GetSize() const
```

AST · строки 66–69

```
68 Возвращает NumElements
```

<a id="sym-1461264"></a>

## UE::Mass::FContentionMatrix::GetWordsPerRow

Source/Runtime/MassEntity/Public/MassProcessingQueueTypes.h, строка 71 · function

```
int32 UE::Mass::FContentionMatrix::GetWordsPerRow() const
```

AST · строки 71–74

```
73 Возвращает WordsPerRow
```

<a id="sym-1461265"></a>

## UE::Mass::FContentionMatrix::Clear

Source/Runtime/MassEntity/Public/MassProcessingQueueTypes.h, строка 77 · function

```
void UE::Mass::FContentionMatrix::Clear()
```

AST · строки 77–80

```
79 Вызывает FMemory::Memzero(MatrixBits.GetData(), MatrixBits.Num() * sizeof(WordType))
```

<a id="sym-1461266"></a>

## UE::Mass::FContentionMatrix::Set

Source/Runtime/MassEntity/Public/MassProcessingQueueTypes.h, строка 83 · function

```
void UE::Mass::FContentionMatrix::Set(int32 RowIndex,int32 ColumnIndex)
```

AST · строки 83–94

```
85 Вызывает check(IsValidIndex(RowIndex) && IsValidIndex(ColumnIndex))
86 Вызывает check(RowIndex != ColumnIndex)
87 Объявляет — const int32 WordIndex = (ColumnIndex >> BitsPerWordLog2);
88 Объявляет — const int32 BitOffset = (ColumnIndex & (BitsPerWord - 1));
91 Объявляет — const int32 FlatIndex = (RowIndex * WordsPerRow) + WordIndex;
93 Обновляет MatrixBits[FlatIndex] операцией |= с (WordType(1) << BitOffset)
```

<a id="sym-1461267"></a>

## UE::Mass::FContentionMatrix::SetMutual

Source/Runtime/MassEntity/Public/MassProcessingQueueTypes.h, строка 97 · function

```
void UE::Mass::FContentionMatrix::SetMutual(int32 RowIndex,int32 ColumnIndex)
```

AST · строки 97–101

```
99 Вызывает Set(RowIndex, ColumnIndex)
100 Вызывает Set(ColumnIndex, RowIndex)
```

<a id="sym-1461268"></a>

## UE::Mass::FContentionMatrix::Test

Source/Runtime/MassEntity/Public/MassProcessingQueueTypes.h, строка 104 · function

```
bool UE::Mass::FContentionMatrix::Test(int32 RowIndex,int32 ColumnIndex) const
```

AST · строки 104–113

```
106 Вызывает check(IsValidIndex(RowIndex) && IsValidIndex(ColumnIndex))
108 Объявляет — const int32 WordIndex = (ColumnIndex >> BitsPerWordLog2);
109 Объявляет — const int32 BitOffset = (ColumnIndex & (BitsPerWord-1));
110 Объявляет — const int32 FlatIndex = (RowIndex * WordsPerRow) + WordIndex;
112 Возвращает ((MatrixBits[FlatIndex] >> BitOffset) & 1u) != 0
```

<a id="sym-1461269"></a>

## UE::Mass::FContentionMatrix::GetRowWordPointer

Source/Runtime/MassEntity/Public/MassProcessingQueueTypes.h, строка 116 · function

```
const WordType * UE::Mass::FContentionMatrix::GetRowWordPointer(int32 RowIndex) const
```

AST · строки 116–120

```
118 Вызывает check(IsValidIndex(RowIndex))
119 Возвращает &MatrixBits[RowIndex * WordsPerRow]
```

<a id="sym-1461270"></a>

## UE::Mass::FContentionMatrix::IsValidIndex

Source/Runtime/MassEntity/Public/MassProcessingQueueTypes.h, строка 128 · function

```
bool UE::Mass::FContentionMatrix::IsValidIndex(int32 Index) const
```

AST · строки 128–131

```
130 Возвращает Index >= 0 && Index < NumElements
```

<a id="sym-1461271"></a>

## UE::Mass::FQueuedChunk::FQueuedChunk

Source/Runtime/MassEntity/Public/MassProcessingQueueTypes.h, строка 147 · prototype

```
UE::Mass::FQueuedChunk::FQueuedChunk()
```

Явное объявление · строки 147–147

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1461272"></a>

## UE::Mass::FQueuedChunk::FQueuedChunk

Source/Runtime/MassEntity/Public/MassProcessingQueueTypes.h, строка 148 · prototype

```
UE::Mass::FQueuedChunk::FQueuedChunk(FProcessorWorker * InOwningProcessorWorker,FMassChunkProcessingQueueParams && InParams)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459340)

<a id="sym-1461273"></a>

## UE::Mass::FQueuedChunk::FQueuedChunk

Source/Runtime/MassEntity/Public/MassProcessingQueueTypes.h, строка 149 · prototype

```
UE::Mass::FQueuedChunk::FQueuedChunk(FQueuedChunk && Other)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459341)

<a id="sym-1461274"></a>

## UE::Mass::FQueuedChunk::FQueuedChunk

Source/Runtime/MassEntity/Public/MassProcessingQueueTypes.h, строка 151 · prototype

```
UE::Mass::FQueuedChunk::FQueuedChunk(const FQueuedChunk &)
```

Явное объявление · строки 151–151

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1461275"></a>

## UE::Mass::FQueuedChunk::operator =

Source/Runtime/MassEntity/Public/MassProcessingQueueTypes.h, строка 152 · prototype

```
FQueuedChunk & UE::Mass::FQueuedChunk::operator =(const FQueuedChunk &)
```

Явное объявление · строки 152–152

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1461276"></a>

## UE::Mass::FQueuedChunk::operator =

Source/Runtime/MassEntity/Public/MassProcessingQueueTypes.h, строка 153 · prototype

```
FQueuedChunk & UE::Mass::FQueuedChunk::operator =(FQueuedChunk && Other)
```

Явное объявление · строки 153–153

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1461277"></a>

## UE::Mass::FQueuedChunk::GetChunkID

Source/Runtime/MassEntity/Public/MassProcessingQueueTypes.h, строка 155 · function

```
uint64 UE::Mass::FQueuedChunk::GetChunkID() const
```

AST · строки 155–158

```
157 Возвращает (reinterpret_cast<uint64>(Params.Archetype) << 16) ^ static_cast<uint64>(Params.EntityRange.ChunkIndex)
```

<a id="sym-1461278"></a>

## UE::Mass::FQueuedChunk::IsSameArchetypeChunk

Source/Runtime/MassEntity/Public/MassProcessingQueueTypes.h, строка 160 · function

```
bool UE::Mass::FQueuedChunk::IsSameArchetypeChunk(const FQueuedChunk & Other) const
```

AST · строки 160–163

```
162 Возвращает GetChunkID() == Other.GetChunkID()
```

<a id="sym-1461279"></a>

## UE::Mass::FActiveChunkTracker::FActiveChunkTracker

Source/Runtime/MassEntity/Public/MassProcessingQueueTypes.h, строка 182 · prototype

```
UE::Mass::FActiveChunkTracker::FActiveChunkTracker()
```

Явное объявление · строки 182–182

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1461280"></a>

## UE::Mass::FActiveChunkTracker::Init

Source/Runtime/MassEntity/Public/MassProcessingQueueTypes.h, строка 184 · function

```
void UE::Mass::FActiveChunkTracker::Init(const FContentionMatrix & InMatrix)
```

AST · строки 184–202

```
186 Записывает в MatrixRef значение &InMatrix
187 Записывает в WordsPerRow значение InMatrix.GetWordsPerRow()
190 Цикл — for (int32 i = 0; i < MaxActiveChunks; ++i)
192   Вызывает ChunkIDs[i].store(InvalidChunkID, std::memory_order_relaxed)
193   Записывает в SlotRefCounts[i] значение 0
194   Вызывает SlotLocks[i].clear()
197 Вызывает SlotAssignmentLock.clear()
200 Вызывает BitmaskBuffer.Reset()
201 Вызывает BitmaskBuffer.SetNumZeroed(MaxActiveChunks * WordsPerRow)
```

<a id="sym-1461281"></a>

## UE::Mass::FActiveChunkTracker::TryAcquireAccess

Source/Runtime/MassEntity/Public/MassProcessingQueueTypes.h, строка 207 · function

```
bool UE::Mass::FActiveChunkTracker::TryAcquireAccess(FQueuedChunk & Chunk,int32 DirectChunkContentionIndex)
```

AST · строки 207–326

```
209 Объявляет — const uint64 ChunkID = Chunk.GetChunkID();
210 Вызывает checkSlow(ChunkID != InvalidChunkID)
211 Вызывает checkSlow(DirectChunkContentionIndex >= 0)
212 Вызывает checkSlow(Chunk.ActiveChunkSlotIndex == -1)
215 Объявляет — int32 FoundIndex = -1;
216 Цикл — for (int32 i = 0; i < MaxActiveChunks; ++i)
218   Если (ChunkIDs[i].load(std::memory_order_relaxed) == ChunkID)
220     Записывает в FoundIndex значение i
221     Выходит из ближайшего цикла или switch — break;
225 Если (FoundIndex != -1)
228   Вызывает LockSlot(FoundIndex)
231   Если (ChunkIDs[FoundIndex].load(std::memory_order_acquire) != ChunkID)
233     Вызывает UnlockSlot(FoundIndex)
235     Возвращает TryAcquireAccess(Chunk, DirectChunkContentionIndex)
238   Объявляет — WordType* SlotBits = GetSlotBits(FoundIndex);
239   Объявляет — const WordType* JobRow = MatrixRef->GetRowWordPointer(DirectChunkContentionIndex);
242   Цикл — for (int32 w = 0; w < WordsPerRow; ++w)
244     Если ((SlotBits[w] & JobRow[w]) != 0)
246       Вызывает UnlockSlot(FoundIndex)
247       Возвращает false
252   Вызывает AddJobToBitmask(SlotBits, DirectChunkContentionIndex)
253   Операция — ++SlotRefCounts[FoundIndex]
255   Вызывает UnlockSlot(FoundIndex)
257   Записывает в Chunk.ActiveChunkSlotIndex значение FoundIndex
258   Возвращает true
262 Цикл с условием — while (SlotAssignmentLock.test_and_set(std::memory_order_acquire))
264   Вызывает FPlatformProcess::YieldCycles(10)
268 Цикл — for (int32 i = 0; i < MaxActiveChunks; ++i)
270   Если (ChunkIDs[i].load(std::memory_order_relaxed) == ChunkID)
272     Вызывает SlotAssignmentLock.clear(std::memory_order_release)
274     Возвращает TryAcquireAccess(Chunk, DirectChunkContentionIndex)
278 Объявляет — int32 AssignedSlotIndex = -1;
280 Цикл — for (int32 i = 0; i < MaxActiveChunks; ++i)
282   Если (ChunkIDs[i].load(std::memory_order_acquire) == InvalidChunkID)
284     Записывает в AssignedSlotIndex значение i
285     Выходит из ближайшего цикла или switch — break;
289 Если (AssignedSlotIndex == -1)
291   Вызывает SlotAssignmentLock.clear(std::memory_order_release)
296   Вызывает OnSlotExhausted()
297   Возвращает false
301 Вызывает LockSlot(AssignedSlotIndex)
303 Ветка препроцессора — #if DO_CHECK
304   Вызывает check(ChunkIDs[AssignedSlotIndex].load(std::memory_order_relaxed) == InvalidChunkID)
307 Объявляет — WordType* SlotBits = GetSlotBits(AssignedSlotIndex);
308 Вызывает FMemory::Memzero(SlotBits, WordsPerRow * sizeof(WordType))
310 Ветка препроцессора — #if DO_CHECK
311   Объявляет — const int32 WordIdx = (DirectChunkContentionIndex >> FContentionMatrix::BitsPerWordLog2);
312   Вызывает check(WordIdx >= 0 && WordIdx < WordsPerRow)
315 Вызывает AddJobToBitmask(SlotBits, DirectChunkContentionIndex)
316 Записывает в SlotRefCounts[AssignedSlotIndex] значение 1
319 Вызывает ChunkIDs[AssignedSlotIndex].store(ChunkID, std::memory_order_release)
321 Вызывает UnlockSlot(AssignedSlotIndex)
322 Вызывает SlotAssignmentLock.clear(std::memory_order_release)
324 Записывает в Chunk.ActiveChunkSlotIndex значение AssignedSlotIndex
325 Возвращает true
```

<a id="sym-1461282"></a>

## UE::Mass::FActiveChunkTracker::ReleaseAccess

Source/Runtime/MassEntity/Public/MassProcessingQueueTypes.h, строка 328 · function

```
void UE::Mass::FActiveChunkTracker::ReleaseAccess(FQueuedChunk & Chunk,int32 DirectChunkContentionIndex)
```

AST · строки 328–366

```
330 Объявляет — const int32 SlotIndex = static_cast<int32>(Chunk.ActiveChunkSlotIndex);
331 Вызывает checkSlow(SlotIndex >= 0 && SlotIndex < MaxActiveChunks)
333 Объявляет — const uint64 ChunkID = Chunk.GetChunkID();
334 Вызывает checkSlow(ChunkID != InvalidChunkID)
335 Вызывает checkSlow(DirectChunkContentionIndex >= 0)
337 Вызывает LockSlot(SlotIndex)
340 Вызывает check(ChunkIDs[SlotIndex].load(std::memory_order_acquire) == ChunkID)
342 Объявляет — WordType* SlotBits = GetSlotBits(SlotIndex);
344 Объявляет — const int32 WordIdx = (DirectChunkContentionIndex >> FContentionMatrix::BitsPerWordLog2);
346 Ветка препроцессора — #if DO_CHECK
347   Вызывает check(WordIdx >= 0 && WordIdx < WordsPerRow)
349 Объявляет — const int32 BitOffset = (DirectChunkContentionIndex & (FContentionMatrix::BitsPerWord - 1));
350 Обновляет SlotBits[WordIdx] операцией &= с ~(WordType(1) << BitOffset)
352 Операция — --SlotRefCounts[SlotIndex]
353 Ветка препроцессора — #if DO_CHECK
354   Вызывает check(SlotRefCounts[SlotIndex] >= 0)
357 Если (SlotRefCounts[SlotIndex] == 0)
360   Вызывает ChunkIDs[SlotIndex].store(InvalidChunkID, std::memory_order_release)
363 Вызывает UnlockSlot(SlotIndex)
365 Записывает в Chunk.ActiveChunkSlotIndex значение INDEX_NONE
```

<a id="sym-1461283"></a>

## UE::Mass::FActiveChunkTracker::OnSlotExhausted

Source/Runtime/MassEntity/Public/MassProcessingQueueTypes.h, строка 371 · prototype

```
UE_API void UE::Mass::FActiveChunkTracker::OnSlotExhausted()
```

[Разбор связанной реализации](symbols-1460.md#sym-1459281)

Комментарий исходника

```
Logs a once-per-process warning when the tracker runs out of slots. Defined out-of-line to keep logging deps out of this header.
```

<a id="sym-1461284"></a>

## UE::Mass::FActiveChunkTracker::GetSlotBits

Source/Runtime/MassEntity/Public/MassProcessingQueueTypes.h, строка 383 · function

```
WordType * UE::Mass::FActiveChunkTracker::GetSlotBits(int32 SlotIndex)
```

AST · строки 383–386

```
385 Возвращает &BitmaskBuffer[SlotIndex * WordsPerRow]
```

<a id="sym-1461285"></a>

## UE::Mass::FActiveChunkTracker::LockSlot

Source/Runtime/MassEntity/Public/MassProcessingQueueTypes.h, строка 388 · function

```
void UE::Mass::FActiveChunkTracker::LockSlot(int32 SlotIndex)
```

AST · строки 388–394

```
390 Цикл с условием — while (SlotLocks[SlotIndex].test_and_set(std::memory_order_acquire))
392   Вызывает FPlatformProcess::YieldCycles(10)
```

<a id="sym-1461286"></a>

## UE::Mass::FActiveChunkTracker::UnlockSlot

Source/Runtime/MassEntity/Public/MassProcessingQueueTypes.h, строка 396 · function

```
void UE::Mass::FActiveChunkTracker::UnlockSlot(int32 SlotIndex)
```

AST · строки 396–399

```
398 Вызывает SlotLocks[SlotIndex].clear(std::memory_order_release)
```

<a id="sym-1461287"></a>

## UE::Mass::FActiveChunkTracker::AddJobToBitmask

Source/Runtime/MassEntity/Public/MassProcessingQueueTypes.h, строка 401 · function

```
void UE::Mass::FActiveChunkTracker::AddJobToBitmask(WordType * SlotBits,int32 JobIndex)
```

AST · строки 401–406

```
403 Объявляет — const int32 WordIdx = (JobIndex >> FContentionMatrix::BitsPerWordLog2);
404 Объявляет — const int32 BitOffset = (JobIndex & (FContentionMatrix::BitsPerWord - 1));
405 Обновляет SlotBits[WordIdx] операцией |= с (WordType(1) << BitOffset)
```

<a id="sym-1461288"></a>

## UE::Mass::FActiveContentionTracker::FActiveContentionTracker

Source/Runtime/MassEntity/Public/MassProcessingQueueTypes.h, строка 419 · function

```
UE::Mass::FActiveContentionTracker::FActiveContentionTracker(const FContentionMatrix & InMatrix)
```

AST · строки 419–423

```
420 Инициализирует — : Matrix(InMatrix)
422 Вызывает Init()
```

<a id="sym-1461289"></a>

## UE::Mass::FActiveContentionTracker::Init

Source/Runtime/MassEntity/Public/MassProcessingQueueTypes.h, строка 425 · function

```
void UE::Mass::FActiveContentionTracker::Init()
```

AST · строки 425–429

```
427 Объявляет — const int32 Size = Matrix.GetSize();
428 Вызывает ActiveContenderCount.SetNumZeroed(Size)
```

<a id="sym-1461290"></a>

## UE::Mass::FActiveContentionTracker::TryActivate

Source/Runtime/MassEntity/Public/MassProcessingQueueTypes.h, строка 431 · function

```
bool UE::Mass::FActiveContentionTracker::TryActivate(int32 ItemIndex)
```

AST · строки 431–457

```
433 Вызывает check(IsValidIndex(ItemIndex))
435 Если (HasAnyActiveContention(ItemIndex))
437   Возвращает false
441 Вызывает UpdateContentionCounts(ItemIndex, 1)
444 Если (HasAnyActiveContention(ItemIndex))
446   Объявляет — FScopeLock Lock(&ActiveContenderCriticalSection);
448   Если (HasAnyActiveContention(ItemIndex))
451     Вызывает UpdateContentionCounts(ItemIndex, -1)
452     Возвращает false
456 Возвращает true
```

<a id="sym-1461291"></a>

## UE::Mass::FActiveContentionTracker::Deactivate

Source/Runtime/MassEntity/Public/MassProcessingQueueTypes.h, строка 459 · function

```
bool UE::Mass::FActiveContentionTracker::Deactivate(int32 ItemIndex)
```

AST · строки 459–464

```
461 Вызывает check(IsValidIndex(ItemIndex))
462 Вызывает UpdateContentionCounts(ItemIndex, -1)
463 Возвращает true
```

<a id="sym-1461292"></a>

## UE::Mass::FActiveContentionTracker::HasAnyActiveContention

Source/Runtime/MassEntity/Public/MassProcessingQueueTypes.h, строка 466 · function

```
bool UE::Mass::FActiveContentionTracker::HasAnyActiveContention(int32 ItemIndex)
```

AST · строки 466–477

```
468 Вызывает check(IsValidIndex(ItemIndex))
471 Ветка препроцессора — #if defined(__cpp_lib_atomic_ref)
472   Объявляет — std::atomic_ref<int32> AtomicCount(ActiveContenderCount[ItemIndex]);
473   Возвращает AtomicCount.load(std::memory_order_acquire) > 0
474   Ветка препроцессора — #else
475     Возвращает FPlatformAtomics::AtomicRead(reinterpret_cast<volatile int32*>(&ActiveContenderCount[ItemIndex])) > 0
```

<a id="sym-1461293"></a>

## UE::Mass::FActiveContentionTracker::GetActiveContentionCount

Source/Runtime/MassEntity/Public/MassProcessingQueueTypes.h, строка 479 · function

```
int32 UE::Mass::FActiveContentionTracker::GetActiveContentionCount(int32 ItemIndex)
```

AST · строки 479–489

```
481 Вызывает check(IsValidIndex(ItemIndex))
483 Ветка препроцессора — #if defined(__cpp_lib_atomic_ref)
484   Объявляет — std::atomic_ref<int32> AtomicCount(ActiveContenderCount[ItemIndex]);
485   Возвращает AtomicCount.load(std::memory_order_acquire)
486   Ветка препроцессора — #else
487     Возвращает FPlatformAtomics::AtomicRead(reinterpret_cast<volatile int32*>(&ActiveContenderCount[ItemIndex]))
```

<a id="sym-1461294"></a>

## UE::Mass::FActiveContentionTracker::IsValidIndex

Source/Runtime/MassEntity/Public/MassProcessingQueueTypes.h, строка 497 · function

```
bool UE::Mass::FActiveContentionTracker::IsValidIndex(int32 Index) const
```

AST · строки 497–500

```
499 Возвращает Index >= 0 && Index < Matrix.GetSize()
```

<a id="sym-1461295"></a>

## UE::Mass::FActiveContentionTracker::UpdateContentionCounts

Source/Runtime/MassEntity/Public/MassProcessingQueueTypes.h, строка 502 · function

```
void UE::Mass::FActiveContentionTracker::UpdateContentionCounts(int32 ItemIndex,int32 Delta)
```

AST с фрагментами · строки 502–537

```
504 Объявляет — const WordType* RESTRICT RowWords = Matrix.GetRowWordPointer(ItemIndex);
505 Объявляет — const int32 MatrixSize = Matrix.GetSize();
506 Объявляет — const int32 WordsPerRow = Matrix.GetWordsPerRow();
507 Объявляет — const int32 DiagWordIndex = (ItemIndex >> BitsPerWordLog2);
508 Объявляет — const int32 DiagBitOffset = (ItemIndex & (BitsPerWord-1));
510 Объявляет — int32* RawCounts = ActiveContenderCount.GetData();
512 Цикл — for (int32 RowWordIndex = 0, BaseBitIndex = 0; RowWordIndex < WordsPerRow; ++RowWordIndex, BaseBitIndex += BitsPerWord)
514   Объявляет — WordType ContenderWord = (RowWordIndex != DiagWordIndex) ? RowWords[RowWordIndex] : (RowWords[RowWordIndex] & ~(WordType(1) << DiagBitOffset));
518   Цикл с условием — while (ContenderWord != 0)
520     Объявляет — const int32 TrailingZeroCount = static_cast<int32>(FMath::CountTrailingZeros64(ContenderWord));
521     Объявляет — const int32 NeighborIndex = BaseBitIndex + TrailingZeroCount;
523     Если (NeighborIndex < MatrixSize)
526       Ветка препроцессора — #if defined(__cpp_lib_atomic_ref)
527         Объявляет — std::atomic_ref<int32> NeighborCount(RawCounts[NeighborIndex]);
528         Вызывает NeighborCount.fetch_add(Delta, std::memory_order_release)
529         Ветка препроцессора — #else
530           Вызывает FPlatformAtomics::InterlockedAdd(reinterpret_cast<volatile int32*>(&RawCounts[NeighborIndex]), Delta)
534     Обновляет ContenderWord операцией &= с (ContenderWord - 1)
```

<a id="sym-1461296"></a>

## UE::Mass::FActiveChunkSet::FActiveChunkSet

Source/Runtime/MassEntity/Public/MassProcessingQueueTypes.h, строка 554 · function

```
UE::Mass::FActiveChunkSet::FActiveChunkSet(int32 InMaxSlots)
```

AST · строки 554–567

```
555 Инициализирует — : MaxSlots(InMaxSlots)
557 Вызывает checkf(MaxSlots <= Capacity, TEXT("FActiveChunkSet::MaxSlots (%d) exceeded Capacity (%d)."), MaxSlots, Capacity)
559 Перебор — for (std::atomic<uint64>& Slot : Slots)
561   Вызывает Slot.store(EmptyValue, std::memory_order_relaxed)
563 Перебор — for (std::atomic<int32>& RefCount : RefCounts)
565   Вызывает RefCount.store(0, std::memory_order_relaxed)
```

<a id="sym-1461297"></a>

## UE::Mass::FActiveChunkSet::TryAddExclusive

Source/Runtime/MassEntity/Public/MassProcessingQueueTypes.h, строка 573 · function

```
bool UE::Mass::FActiveChunkSet::TryAddExclusive(uint64 ID)
```

AST · строки 573–615

```
575 Вызывает check(ID != EmptyValue)
577 Объявляет — int32 CandidateIndex = INDEX_NONE;
579 Цикл — for (;;)
581   Цикл — for (int32 Index = 0; Index < MaxSlots; ++Index)
583     Объявляет — const uint64 Val = Slots[Index].load(std::memory_order_seq_cst);
585     Если (Val == ID)
587       Возвращает false
590     Если (CandidateIndex == INDEX_NONE && Val == EmptyValue)
592       Записывает в CandidateIndex значение Index
593       Выходит из ближайшего цикла или switch — break;
597   Если (CandidateIndex != INDEX_NONE)
599     Объявляет — uint64 Expected = EmptyValue;
600     Если (Slots[CandidateIndex].compare_exchange_strong(Expected, ID, std::memory_order_seq_cst))
603       Вызывает RefCounts[CandidateIndex].store(1, std::memory_order_seq_cst)
604       Возвращает true
609   Иначе
611     Вызывает checkf(false, TEXT("FActiveChunkSet overflow! Active chunks exceeded Capacity (%d)."), Capacity)
612     Возвращает false
```

<a id="sym-1461298"></a>

## UE::Mass::FActiveChunkSet::AddGetRefCount

Source/Runtime/MassEntity/Public/MassProcessingQueueTypes.h, строка 622 · function

```
int32 UE::Mass::FActiveChunkSet::AddGetRefCount(uint64 ID)
```

AST · строки 622–665

```
624 Вызывает check(ID != EmptyValue)
626 Объявляет — int32 CandidateIndex = INDEX_NONE;
628 Цикл — for (;;)
630   Цикл — for (int32 Index = 0; Index < MaxSlots; ++Index)
632     Объявляет — const uint64 Val = Slots[Index].load(std::memory_order_seq_cst);
634     Если (Val == ID)
636       Объявляет — int32 NewCount = RefCounts[Index].fetch_add(1, std::memory_order_seq_cst) + 1;
637       Возвращает NewCount
640     Если (CandidateIndex == INDEX_NONE && Val == EmptyValue)
642       Записывает в CandidateIndex значение Index
643       Выходит из ближайшего цикла или switch — break;
647   Если (CandidateIndex != INDEX_NONE)
649     Объявляет — uint64 Expected = EmptyValue;
650     Если (Slots[CandidateIndex].compare_exchange_strong(Expected, ID, std::memory_order_seq_cst))
653       Вызывает RefCounts[CandidateIndex].store(1, std::memory_order_seq_cst)
654       Возвращает 1
659   Иначе
661     Вызывает checkf(false, TEXT("FActiveChunkSet overflow! Active chunks exceeded MaxSlots (%d)."), MaxSlots)
662     Возвращает 0
```

<a id="sym-1461299"></a>

## UE::Mass::FActiveChunkSet::Remove

Source/Runtime/MassEntity/Public/MassProcessingQueueTypes.h, строка 670 · function

```
void UE::Mass::FActiveChunkSet::Remove(uint64 ID)
```

AST · строки 670–697

```
672 Вызывает checkSlow(ID != EmptyValue)
674 Цикл — for (int32 Index = 0; Index < MaxSlots; ++Index)
676   Объявляет — std::atomic<uint64>& Slot = Slots[Index];
678   Если (Slot.load(std::memory_order_seq_cst) == ID)
680     Объявляет — int32 NewCount = RefCounts[Index].fetch_add(-1, std::memory_order_seq_cst) - 1;
682     Если (NewCount == 0)
684       Вызывает Slot.store(EmptyValue, std::memory_order_seq_cst)
686       Записывает в NewCount значение RefCounts[Index].load(std::memory_order_seq_cst)
687       Если (NewCount > 0)
691         Вызывает Slot.store(ID, std::memory_order_seq_cst)
693       Завершает вызов без значения
```

<a id="sym-1461300"></a>

## UE::Mass::FActiveChunkSet::Contains

Source/Runtime/MassEntity/Public/MassProcessingQueueTypes.h, строка 702 · function

```
bool UE::Mass::FActiveChunkSet::Contains(uint64 ID) const
```

AST · строки 702–713

```
704 Вызывает checkSlow(ID != EmptyValue)
705 Цикл — for (int32 i = 0; i < MaxSlots; ++i)
707   Если (Slots[i].load(std::memory_order_acquire) == ID)
709     Возвращает true
712 Возвращает false
```

<a id="sym-1461301"></a>

## UE::Mass::FChangeScope::FChangeScope

Source/Runtime/MassEntity/Public/MassProcessingQueueTypes.h, строка 728 · function

```
UE::Mass::FChangeScope::FChangeScope(std::atomic<T> & InTrackingValue)
```

AST · строки 728–731

```
729 Инициализирует — : Tracker(InTrackingValue)
730 Пустое тело функции.
```

<a id="sym-1461302"></a>

## UE::Mass::FChangeScope::FChangeScope

Source/Runtime/MassEntity/Public/MassProcessingQueueTypes.h, строка 732 · prototype

```
UE::Mass::FChangeScope::FChangeScope(const FChangeScope &)
```

Явное объявление · строки 732–732

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1461303"></a>

## UE::Mass::FChangeScope::operator =

Source/Runtime/MassEntity/Public/MassProcessingQueueTypes.h, строка 733 · prototype

```
FChangeScope & UE::Mass::FChangeScope::operator =(const FChangeScope &)
```

Явное объявление · строки 733–733

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1461304"></a>

## UE::Mass::FChangeScope::FChangeScope

Source/Runtime/MassEntity/Public/MassProcessingQueueTypes.h, строка 734 · prototype

```
UE::Mass::FChangeScope::FChangeScope(FChangeScope && Other)
```

Явное объявление · строки 734–734

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1461305"></a>

## UE::Mass::FChangeScope::~FChangeScope

Source/Runtime/MassEntity/Public/MassProcessingQueueTypes.h, строка 736 · function

```
UE::Mass::FChangeScope::~FChangeScope()
```

AST · строки 736–739

```
738 Операция — ++Tracker
```

<a id="sym-1461306"></a>

## UE::Mass::FChangeListener::FChangeListener

Source/Runtime/MassEntity/Public/MassProcessingQueueTypes.h, строка 753 · function

```
UE::Mass::FChangeListener::FChangeListener(std::atomic<T> & InValueToTrack)
```

AST · строки 753–758

```
754 Инициализирует — : ValueToTrack(InValueToTrack) // Set the initial value at construction time to capture changes that happen between declaration and subsequent Wait calls. , InitialValue(ValueToTrack.load(std::memory_order_acquire))
757 Пустое тело функции.
```

<a id="sym-1461307"></a>

## UE::Mass::FChangeListener::WaitForChange

Source/Runtime/MassEntity/Public/MassProcessingQueueTypes.h, строка 760 · function

```
void UE::Mass::FChangeListener::WaitForChange()
```

AST · строки 760–778

```
766 Объявляет — LowLevelTasks::FOversubscriptionScope OversubscriptionScope;
767 Цикл — for (;;)
769   Объявляет — const T CurrentValue = ValueToTrack.load(std::memory_order_acquire);
770   Если (CurrentValue != InitialValue)
773     Записывает в InitialValue значение CurrentValue
774     Завершает вызов без значения
776   Вызывает FPlatformProcess::YieldThread()
```

<a id="sym-1461308"></a>

## UE::Mass::FDataAccess::Add

Source/Runtime/MassEntity/Public/MassProcessingQueueTypes.h, строка 794 · prototype

```
void UE::Mass::FDataAccess::Add(const FDataAccess & Other)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459312)

<a id="sym-1461309"></a>

## UE::Mass::FDataAccess::SubsystemsCollide

Source/Runtime/MassEntity/Public/MassProcessingQueueTypes.h, строка 795 · prototype

```
bool UE::Mass::FDataAccess::SubsystemsCollide(const FDataAccess & Other) const
```

[Разбор связанной реализации](symbols-1460.md#sym-1459313)

<a id="sym-1461310"></a>

## UE::Mass::FDataAccess::CollidesWithIndirect

Source/Runtime/MassEntity/Public/MassProcessingQueueTypes.h, строка 796 · prototype

```
bool UE::Mass::FDataAccess::CollidesWithIndirect(const FDataAccess & Other) const
```

[Разбор связанной реализации](symbols-1460.md#sym-1459314)

<a id="sym-1461311"></a>

## UE::Mass::FDataAccess::CollidesWithDirect

Source/Runtime/MassEntity/Public/MassProcessingQueueTypes.h, строка 797 · prototype

```
bool UE::Mass::FDataAccess::CollidesWithDirect(const FDataAccess & Other) const
```

[Разбор связанной реализации](symbols-1460.md#sym-1459315)

<a id="sym-1461312"></a>

## UE::Mass::FDataAccess::SetFragmentWriteRequirements

Source/Runtime/MassEntity/Public/MassProcessingQueueTypes.h, строка 798 · prototype

```
void UE::Mass::FDataAccess::SetFragmentWriteRequirements(const FMassFragmentRequirements & FragmentRequirements)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459316)

<a id="sym-1461313"></a>

## UE::Mass::FQueuedProcessor::InitThreadRequirement

Source/Runtime/MassEntity/Public/MassProcessingQueueTypes.h, строка 883 · prototype

```
void UE::Mass::FQueuedProcessor::InitThreadRequirement()
```

[Разбор связанной реализации](symbols-1460.md#sym-1459307)

<a id="sym-1461314"></a>

## UE::Mass::FQueuedProcessor::InitWriteContention

Source/Runtime/MassEntity/Public/MassProcessingQueueTypes.h, строка 884 · prototype

```
void UE::Mass::FQueuedProcessor::InitWriteContention(FContentionMatrix & ContentionMatrix,FQueuedProcessor & Other)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459308)

<a id="sym-1461315"></a>

## UE::Mass::FQueuedProcessor::InitWriteContention

Source/Runtime/MassEntity/Public/MassProcessingQueueTypes.h, строка 885 · prototype

```
void UE::Mass::FQueuedProcessor::InitWriteContention(FContentionMatrix & ContentionMatrix,int32 MyQueryIndex,FQueuedProcessor & Other)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459309)

<a id="sym-1461316"></a>

## UE::Mass::FQueuedProcessor::InitCrossChunkWriteContention

Source/Runtime/MassEntity/Public/MassProcessingQueueTypes.h, строка 886 · prototype

```
void UE::Mass::FQueuedProcessor::InitCrossChunkWriteContention(FContentionMatrix & ContentionMatrix,int32 MyQueryIndex,FQueuedProcessor & Other,int32 OtherQueryIndex)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459310)

<a id="sym-1461317"></a>

## UE::Mass::FQueuedProcessor::InitChunkWriteContention

Source/Runtime/MassEntity/Public/MassProcessingQueueTypes.h, строка 887 · prototype

```
void UE::Mass::FQueuedProcessor::InitChunkWriteContention(FContentionMatrix & ContentionMatrix,int32 MyQueryIndex,FQueuedProcessor & Other,int32 OtherQueryIndex)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459311)

<a id="sym-1461318"></a>

## UE::Mass::FQueuedProcessor::FQueuedProcessor

Source/Runtime/MassEntity/Public/MassProcessingQueueTypes.h, строка 889 · prototype

```
UE::Mass::FQueuedProcessor::FQueuedProcessor(TNotNull<UMassProcessor * > InProcessor)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459304)

<a id="sym-1461319"></a>

## UE::Mass::FQueuedProcessor::PrepareForExecute

Source/Runtime/MassEntity/Public/MassProcessingQueueTypes.h, строка 891 · prototype

```
void UE::Mass::FQueuedProcessor::PrepareForExecute()
```

[Разбор связанной реализации](symbols-1460.md#sym-1459305)

<a id="sym-1461320"></a>

## UE::Mass::FQueuedProcessor::GetCurrentQueryInfo

Source/Runtime/MassEntity/Public/MassProcessingQueueTypes.h, строка 893 · prototype

```
const FQueryInfo & UE::Mass::FQueuedProcessor::GetCurrentQueryInfo() const
```

[Разбор связанной реализации](symbols-1460.md#sym-1459306)

<a id="sym-1461321"></a>

## UE::Mass::FQueuedProcessor::SetCurrentQuery

Source/Runtime/MassEntity/Public/MassProcessingQueueTypes.h, строка 894 · prototype

```
void UE::Mass::FQueuedProcessor::SetCurrentQuery(const FMassEntityQuery * SourceQuery)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459326)

<a id="sym-1461322"></a>

## UE::Mass::FQueuedProcessor::UE_MT_DECLARE_RW_ACCESS_DETECTOR

Source/Runtime/MassEntity/Public/MassProcessingQueueTypes.h, строка 897 · prototype

```
UE::Mass::FQueuedProcessor::UE_MT_DECLARE_RW_ACCESS_DETECTOR(ChunkQueueAccessDetector)
```

[Одноимённые определения макроса](macros.md#macro-1949)

Комментарий исходника

```
Multithreading access detector to ensure ChunkQueue is not altered concurrently
```

<a id="sym-1461323"></a>

## UE::Mass::FProcessorWorker::FProcessorWorker

Source/Runtime/MassEntity/Public/MassProcessingQueueTypes.h, строка 917 · prototype

```
UE::Mass::FProcessorWorker::FProcessorWorker(FProcessingQueue & InQueue,const FMassExecutionContext & InExecutionContext,bool bInInlineExecution=false)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459318)

<a id="sym-1461324"></a>

## UE::Mass::FProcessorWorker::~FProcessorWorker

Source/Runtime/MassEntity/Public/MassProcessingQueueTypes.h, строка 918 · prototype

```
UE::Mass::FProcessorWorker::~FProcessorWorker()
```

[Разбор связанной реализации](symbols-1460.md#sym-1459319)

<a id="sym-1461325"></a>

## UE::Mass::FProcessorWorker::AssignProcessor

Source/Runtime/MassEntity/Public/MassProcessingQueueTypes.h, строка 920 · prototype

```
void UE::Mass::FProcessorWorker::AssignProcessor(FQueuedProcessor * QueuedProcessor)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459342)

<a id="sym-1461326"></a>

## UE::Mass::FProcessorWorker::QueueChunk

Source/Runtime/MassEntity/Public/MassProcessingQueueTypes.h, строка 922 · prototype

```
void UE::Mass::FProcessorWorker::QueueChunk(FMassChunkProcessingQueueParams && Params)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459337)

<a id="sym-1461327"></a>

## UE::Mass::FProcessorWorker::GetCurrentQueryInfo

Source/Runtime/MassEntity/Public/MassProcessingQueueTypes.h, строка 923 · function

```
const FQueryInfo & UE::Mass::FProcessorWorker::GetCurrentQueryInfo() const
```

Возвращает результат RunningProcessor->GetCurrentQueryInfo без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 923–926

```
925 Возвращает RunningProcessor->GetCurrentQueryInfo()
```

<a id="sym-1461328"></a>

## UE::Mass::FProcessorWorker::ExecuteProcessor

Source/Runtime/MassEntity/Public/MassProcessingQueueTypes.h, строка 928 · prototype

```
void UE::Mass::FProcessorWorker::ExecuteProcessor()
```

[Разбор связанной реализации](symbols-1460.md#sym-1459327)

<a id="sym-1461329"></a>

## UE::Mass::FProcessorWorker::WaitForQueryResources

Source/Runtime/MassEntity/Public/MassProcessingQueueTypes.h, строка 929 · prototype

```
void UE::Mass::FProcessorWorker::WaitForQueryResources()
```

[Разбор связанной реализации](symbols-1460.md#sym-1459335)

<a id="sym-1461330"></a>

## UE::Mass::FProcessorWorker::ProcessChunks

Source/Runtime/MassEntity/Public/MassProcessingQueueTypes.h, строка 930 · prototype

```
void UE::Mass::FProcessorWorker::ProcessChunks()
```

[Разбор связанной реализации](symbols-1460.md#sym-1459336)

<a id="sym-1461331"></a>

## UE::Mass::FProcessorWorker::Cleanup

Source/Runtime/MassEntity/Public/MassProcessingQueueTypes.h, строка 931 · prototype

```
void UE::Mass::FProcessorWorker::Cleanup()
```

[Разбор связанной реализации](symbols-1460.md#sym-1459320)

<a id="sym-1461332"></a>

## UE::Mass::FProcessorWorker::ChunkDone

Source/Runtime/MassEntity/Public/MassProcessingQueueTypes.h, строка 932 · prototype

```
void UE::Mass::FProcessorWorker::ChunkDone(FQueuedChunk * InChunk)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459339)

<a id="sym-1461333"></a>

## UE::Mass::FProcessorWorker::ExecuteChunkInline

Source/Runtime/MassEntity/Public/MassProcessingQueueTypes.h, строка 939 · prototype

```
void UE::Mass::FProcessorWorker::ExecuteChunkInline(FMassChunkProcessingQueueParams && Params)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459338)

Комментарий исходника

```
Force-inline mode: execute a single chunk immediately on the calling thread without
touching the chunk queue, contention tracker, or ChunksRemaining counter. Replaces
the QueueChunk callback path entirely when mass.ForceInlineProcessorExecution is set.
```

<a id="sym-1461334"></a>

## UE::Mass::FChunkWorker::FChunkWorker

Source/Runtime/MassEntity/Public/MassProcessingQueueTypes.h, строка 959 · prototype

```
UE::Mass::FChunkWorker::FChunkWorker(FProcessingQueue & InQueue,FQueuedChunk * InChunk,bool UseChunkCommandBuffer=false)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459321)

<a id="sym-1461335"></a>

## UE::Mass::FChunkWorker::~FChunkWorker

Source/Runtime/MassEntity/Public/MassProcessingQueueTypes.h, строка 960 · prototype

```
UE::Mass::FChunkWorker::~FChunkWorker()
```

[Разбор связанной реализации](symbols-1460.md#sym-1459322)

<a id="sym-1461336"></a>

## UE::Mass::FChunkWorker::ExecuteChunk

Source/Runtime/MassEntity/Public/MassProcessingQueueTypes.h, строка 961 · prototype

```
void UE::Mass::FChunkWorker::ExecuteChunk(bool bInlineExecution)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459325)

<a id="sym-1461337"></a>

## UE::Mass::FChunkWorker::Cleanup

Source/Runtime/MassEntity/Public/MassProcessingQueueTypes.h, строка 962 · prototype

```
void UE::Mass::FChunkWorker::Cleanup()
```

[Разбор связанной реализации](symbols-1460.md#sym-1459323)

<a id="sym-1461338"></a>

## UE::Mass::FChunkWorker::AssignChunk

Source/Runtime/MassEntity/Public/MassProcessingQueueTypes.h, строка 963 · function

```
void UE::Mass::FChunkWorker::AssignChunk(FQueuedChunk * InChunk)
```

Выполняет присваивание Chunk из InChunk. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 963–966

```
965 Записывает в Chunk значение InChunk
```

<a id="sym-1461339"></a>

## UE::Mass::FChunkWorker::GetOrCreateCommandBuffer

Source/Runtime/MassEntity/Public/MassProcessingQueueTypes.h, строка 967 · prototype

```
TSharedPtr<FMassCommandBuffer> & UE::Mass::FChunkWorker::GetOrCreateCommandBuffer()
```

[Разбор связанной реализации](symbols-1460.md#sym-1459324)

<a id="sym-1461340"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/MassEntity/Public/MassProcessingTypes.h, строка 35 · prototype

```
ENUM_CLASS_FLAGS(EProcessorExecutionFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1461341"></a>

## FMassRuntimePipeline::FMassRuntimePipeline

Source/Runtime/MassEntity/Public/MassProcessingTypes.h, строка 79 · prototype

```
FMassRuntimePipeline::FMassRuntimePipeline(EProcessorExecutionFlags WorldExecutionFlags=EProcessorExecutionFlags::None)
```

[Разбор связанной реализации](symbols-1462.md#sym-1461373)

<a id="sym-1461342"></a>

## FMassRuntimePipeline::FMassRuntimePipeline

Source/Runtime/MassEntity/Public/MassProcessingTypes.h, строка 80 · prototype

```
UE_API FMassRuntimePipeline::FMassRuntimePipeline(TConstArrayView<TObjectPtr<UMassProcessor>> SeedProcessors,EProcessorExecutionFlags WorldExecutionFlags)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459344)

<a id="sym-1461343"></a>

## FMassRuntimePipeline::FMassRuntimePipeline

Source/Runtime/MassEntity/Public/MassProcessingTypes.h, строка 81 · prototype

```
UE_API FMassRuntimePipeline::FMassRuntimePipeline(TConstArrayView<UMassProcessor * > SeedProcessors,EProcessorExecutionFlags WorldExecutionFlags)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459345)

<a id="sym-1461344"></a>

## FMassRuntimePipeline::Reset

Source/Runtime/MassEntity/Public/MassProcessingTypes.h, строка 83 · prototype

```
UE_API void FMassRuntimePipeline::Reset()
```

[Разбор связанной реализации](symbols-1460.md#sym-1459346)

<a id="sym-1461345"></a>

## FMassRuntimePipeline::Initialize

Source/Runtime/MassEntity/Public/MassProcessingTypes.h, строка 84 · prototype

```
UE_API void FMassRuntimePipeline::Initialize(UObject & Owner,const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459347)

<a id="sym-1461346"></a>

## FMassRuntimePipeline::SetProcessors

Source/Runtime/MassEntity/Public/MassProcessingTypes.h, строка 87 · prototype

```
UE_API void FMassRuntimePipeline::SetProcessors(TArrayView<UMassProcessor * > InProcessors)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459349)

Комментарий исходника

```
Copies the given array over to this FMassRuntimePipeline instance.
```

<a id="sym-1461347"></a>

## FMassRuntimePipeline::SetProcessors

Source/Runtime/MassEntity/Public/MassProcessingTypes.h, строка 90 · prototype

```
UE_API void FMassRuntimePipeline::SetProcessors(TArray<TObjectPtr<UMassProcessor>> && InProcessors)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459350)

Комментарий исходника

```
Directly moves the contents of given array to the Processors member array.
```

<a id="sym-1461348"></a>

## FMassRuntimePipeline::CreateFromArray

Source/Runtime/MassEntity/Public/MassProcessingTypes.h, строка 93 · prototype

```
UE_API void FMassRuntimePipeline::CreateFromArray(TConstArrayView<const UMassProcessor * > InProcessors,UObject & InOwner)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459351)

Комментарий исходника

```
Creates runtime copies of UMassProcessors given in InProcessors input parameter, using InOwner as new UMassProcessors' outer.
```

<a id="sym-1461349"></a>

## FMassRuntimePipeline::InitializeFromArray

Source/Runtime/MassEntity/Public/MassProcessingTypes.h, строка 96 · prototype

```
UE_API void FMassRuntimePipeline::InitializeFromArray(TConstArrayView<const UMassProcessor * > InProcessors,UObject & InOwner,const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459352)

Комментарий исходника

```
Calls CreateFromArray and calls Initialize on all processors afterwards.
```

<a id="sym-1461350"></a>

## FMassRuntimePipeline::InitializeFromClassArray

Source/Runtime/MassEntity/Public/MassProcessingTypes.h, строка 100 · prototype

```
UE_API void FMassRuntimePipeline::InitializeFromClassArray(TConstArrayView<TSubclassOf<UMassProcessor>> InProcessorClasses,UObject & InOwner,const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459353)

Комментарий исходника

```
Creates runtime instances of UMassProcessors for each processor class given via InProcessorClasses. 
 The instances will be created with InOwner as outer.
```

<a id="sym-1461351"></a>

## FMassRuntimePipeline::AppendOrOverrideRuntimeProcessorCopies

Source/Runtime/MassEntity/Public/MassProcessingTypes.h, строка 104 · prototype

```
UE_API void FMassRuntimePipeline::AppendOrOverrideRuntimeProcessorCopies(TConstArrayView<const UMassProcessor * > InProcessors,UObject & InOwner)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459357)

Комментарий исходника

```
Creates a runtime instance of every processors in the given InProcessors array. If a processor of that class
 already exists in Processors array it gets overridden. Otherwise it gets added to the end of the collection.
```

<a id="sym-1461352"></a>

## FMassRuntimePipeline::AppendUniqueRuntimeProcessorCopies

Source/Runtime/MassEntity/Public/MassProcessingTypes.h, строка 112 · prototype

```
UE_API void FMassRuntimePipeline::AppendUniqueRuntimeProcessorCopies(TConstArrayView<const UMassProcessor * > InProcessors,UObject & InOwner,const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459356)

Комментарий исходника

```
Creates a runtime instance of every processors in the given array if there's no processor of that class in Processors already.
 Call this function when adding processors to an already configured FMassRuntimePipeline instance. If you're creating 
 one from scratch calling any of the InitializeFrom* methods will be more efficient (and will produce same results)
 or call AppendOrOverrideRuntimeProcessorCopies.
NOTE: there's a change in functionality since 5.6 - the function will no longer create duplicates for processors returning true from ShouldAllowMultipleInstances
```

<a id="sym-1461353"></a>

## FMassRuntimePipeline::AppendProcessor

Source/Runtime/MassEntity/Public/MassProcessingTypes.h, строка 115 · prototype

```
UE_API void FMassRuntimePipeline::AppendProcessor(UMassProcessor & InProcessor)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459359)

Комментарий исходника

```
Adds InProcessor(s) to Processors without any additional checks
```

<a id="sym-1461354"></a>

## FMassRuntimePipeline::AppendProcessors

Source/Runtime/MassEntity/Public/MassProcessingTypes.h, строка 116 · prototype

```
UE_API void FMassRuntimePipeline::AppendProcessors(TArrayView<TObjectPtr<UMassProcessor>> InProcessors)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459360)

<a id="sym-1461355"></a>

## FMassRuntimePipeline::AppendProcessors

Source/Runtime/MassEntity/Public/MassProcessingTypes.h, строка 117 · prototype

```
UE_API void FMassRuntimePipeline::AppendProcessors(TArray<TObjectPtr<UMassProcessor>> && InProcessors)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459361)

<a id="sym-1461356"></a>

## FMassRuntimePipeline::AppendUniqueProcessor

Source/Runtime/MassEntity/Public/MassProcessingTypes.h, строка 120 · prototype

```
UE_API bool FMassRuntimePipeline::AppendUniqueProcessor(UMassProcessor & Processor)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459362)

Комментарий исходника

```
@return true if the given processor has indeed been added, i.e. will return false if Processor was already part of the pipeline.
```

<a id="sym-1461357"></a>

## FMassRuntimePipeline::AppendProcessor

Source/Runtime/MassEntity/Public/MassProcessingTypes.h, строка 123 · prototype

```
UE_API void FMassRuntimePipeline::AppendProcessor(TSubclassOf<UMassProcessor> ProcessorClass,UObject & InOwner)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459363)

Комментарий исходника

```
Creates an instance of ProcessorClass and adds it to Processors without any additional checks
```

<a id="sym-1461358"></a>

## FMassRuntimePipeline::RemoveProcessor

Source/Runtime/MassEntity/Public/MassProcessingTypes.h, строка 126 · prototype

```
UE_API bool FMassRuntimePipeline::RemoveProcessor(const UMassProcessor & InProcessor)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459364)

Комментарий исходника

```
@return whether the given processor has been removed from hosted processors collection
```

<a id="sym-1461359"></a>

## FMassRuntimePipeline::FindTopLevelGroupByName

Source/Runtime/MassEntity/Public/MassProcessingTypes.h, строка 129 · prototype

```
UE_API UMassCompositeProcessor * FMassRuntimePipeline::FindTopLevelGroupByName(const FName GroupName)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459366)

Комментарий исходника

```
goes through Processor looking for a UMassCompositeProcessor instance which GroupName matches the one given as the parameter
```

<a id="sym-1461360"></a>

## FMassRuntimePipeline::HasProcessorOfExactClass

Source/Runtime/MassEntity/Public/MassProcessingTypes.h, строка 131 · prototype

```
UE_API bool FMassRuntimePipeline::HasProcessorOfExactClass(TSubclassOf<UMassProcessor> InClass) const
```

[Разбор связанной реализации](symbols-1460.md#sym-1459354)

<a id="sym-1461361"></a>

## FMassRuntimePipeline::IsEmpty

Source/Runtime/MassEntity/Public/MassProcessingTypes.h, строка 132 · prototype

```
bool FMassRuntimePipeline::IsEmpty() const
```

[Разбор связанной реализации](symbols-1462.md#sym-1461374)

<a id="sym-1461362"></a>

## FMassRuntimePipeline::Num

Source/Runtime/MassEntity/Public/MassProcessingTypes.h, строка 134 · prototype

```
int32 FMassRuntimePipeline::Num() const
```

[Разбор связанной реализации](symbols-1462.md#sym-1461375)

<a id="sym-1461363"></a>

## FMassRuntimePipeline::GetProcessors

Source/Runtime/MassEntity/Public/MassProcessingTypes.h, строка 135 · prototype

```
TConstArrayView<TObjectPtr<UMassProcessor>> FMassRuntimePipeline::GetProcessors() const
```

[Разбор связанной реализации](symbols-1462.md#sym-1461376)

<a id="sym-1461364"></a>

## FMassRuntimePipeline::GetProcessorsView

Source/Runtime/MassEntity/Public/MassProcessingTypes.h, строка 136 · function

```
TConstArrayView<UMassProcessor * > FMassRuntimePipeline::GetProcessorsView() const
```

Возвращает результат ObjectPtrDecay с аргументами Processors. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 136–139

```
138 Возвращает ObjectPtrDecay(Processors)
```

<a id="sym-1461365"></a>

## FMassRuntimePipeline::GetMutableProcessors

Source/Runtime/MassEntity/Public/MassProcessingTypes.h, строка 140 · prototype

```
TArrayView<TObjectPtr<UMassProcessor>> FMassRuntimePipeline::GetMutableProcessors()
```

[Разбор связанной реализации](symbols-1462.md#sym-1461377)

<a id="sym-1461366"></a>

## FMassRuntimePipeline::MoveProcessorsArray

Source/Runtime/MassEntity/Public/MassProcessingTypes.h, строка 143 · prototype

```
TArray<TObjectPtr<UMassProcessor>> && FMassRuntimePipeline::MoveProcessorsArray()
```

[Разбор связанной реализации](symbols-1462.md#sym-1461378)

Комментарий исходника

```
Returns Processors array using move semantics. This operation clears out this FMassRuntimePipeline instance.
```

<a id="sym-1461367"></a>

## FMassRuntimePipeline::SortByExecutionPriority

Source/Runtime/MassEntity/Public/MassProcessingTypes.h, строка 151 · prototype

```
UE_API void FMassRuntimePipeline::SortByExecutionPriority()
```

[Разбор связанной реализации](symbols-1460.md#sym-1459367)

Комментарий исходника

```
Sorts processors aggregates in Processors array so that the ones with higher ExecutionPriority are executed first
The function will also remove nullptrs, if any, before sorting.
```

<a id="sym-1461368"></a>

## FMassRuntimePipeline::Initialize

Source/Runtime/MassEntity/Public/MassProcessingTypes.h, строка 157 · prototype

```
UE_API void FMassRuntimePipeline::Initialize(UObject & Owner)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459371)

Комментарий исходника

```
-----------------------------------------------------------------------------
DEPRECATED
-----------------------------------------------------------------------------
```

<a id="sym-1461369"></a>

## FMassRuntimePipeline::InitializeFromArray

Source/Runtime/MassEntity/Public/MassProcessingTypes.h, строка 160 · prototype

```
UE_API void FMassRuntimePipeline::InitializeFromArray(TConstArrayView<const UMassProcessor * > InProcessors,UObject & InOwner)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459372)

<a id="sym-1461370"></a>

## FMassRuntimePipeline::InitializeFromClassArray

Source/Runtime/MassEntity/Public/MassProcessingTypes.h, строка 163 · prototype

```
UE_API void FMassRuntimePipeline::InitializeFromClassArray(TConstArrayView<TSubclassOf<UMassProcessor>> InProcessorClasses,UObject & InOwner)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459373)

<a id="sym-1461371"></a>

## FMassRuntimePipeline::AppendUniqueRuntimeProcessorCopies

Source/Runtime/MassEntity/Public/MassProcessingTypes.h, строка 166 · prototype

```
UE_API void FMassRuntimePipeline::AppendUniqueRuntimeProcessorCopies(TConstArrayView<const UMassProcessor * > InProcessors,UObject & InOwner)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459374)

<a id="sym-1461372"></a>

## FMassRuntimePipeline::SetProcessors

Source/Runtime/MassEntity/Public/MassProcessingTypes.h, строка 169 · prototype

```
UE_API void FMassRuntimePipeline::SetProcessors(TArray<UMassProcessor * > && InProcessors)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459375)

<a id="sym-1461373"></a>

## FMassRuntimePipeline::FMassRuntimePipeline

Source/Runtime/MassEntity/Public/MassProcessingTypes.h, строка 204 · function

```
FMassRuntimePipeline::FMassRuntimePipeline(EProcessorExecutionFlags WorldExecutionFlags)
```

AST · строки 204–208

```
205 Инициализирует — : ExecutionFlags(WorldExecutionFlags)
206 Пустое тело функции.
```

<a id="sym-1461374"></a>

## FMassRuntimePipeline::IsEmpty

Source/Runtime/MassEntity/Public/MassProcessingTypes.h, строка 210 · function

```
bool FMassRuntimePipeline::IsEmpty() const
```

Возвращает результат Processors.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 210–213

```
212 Возвращает Processors.IsEmpty()
```

<a id="sym-1461375"></a>

## FMassRuntimePipeline::Num

Source/Runtime/MassEntity/Public/MassProcessingTypes.h, строка 215 · function

```
int32 FMassRuntimePipeline::Num() const
```

Возвращает результат Processors.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 215–218

```
217 Возвращает Processors.Num()
```

<a id="sym-1461376"></a>

## FMassRuntimePipeline::GetProcessors

Source/Runtime/MassEntity/Public/MassProcessingTypes.h, строка 220 · function

```
TConstArrayView<TObjectPtr<UMassProcessor>> FMassRuntimePipeline::GetProcessors() const
```

AST · строки 220–223

```
222 Возвращает Processors
```

<a id="sym-1461377"></a>

## FMassRuntimePipeline::GetMutableProcessors

Source/Runtime/MassEntity/Public/MassProcessingTypes.h, строка 225 · function

```
TArrayView<TObjectPtr<UMassProcessor>> FMassRuntimePipeline::GetMutableProcessors()
```

AST · строки 225–228

```
227 Возвращает Processors
```

<a id="sym-1461378"></a>

## FMassRuntimePipeline::MoveProcessorsArray

Source/Runtime/MassEntity/Public/MassProcessingTypes.h, строка 230 · function

```
TArray<TObjectPtr<UMassProcessor>> && FMassRuntimePipeline::MoveProcessorsArray()
```

Возвращает результат MoveTemp с аргументами Processors. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 230–233

```
232 Возвращает MoveTemp(Processors)
```

<a id="sym-1461379"></a>

## UMassProcessor::UMassProcessor

Source/Runtime/MassEntity/Public/MassProcessor.h, строка 85 · prototype

```
UE_API UMassProcessor::UMassProcessor()
```

[Разбор связанной реализации](symbols-1460.md#sym-1459384)

<a id="sym-1461380"></a>

## UMassProcessor::UMassProcessor

Source/Runtime/MassEntity/Public/MassProcessor.h, строка 86 · prototype

```
UE_API UMassProcessor::UMassProcessor(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459383)

<a id="sym-1461381"></a>

## UMassProcessor::IsInitialized

Source/Runtime/MassEntity/Public/MassProcessor.h, строка 88 · prototype

```
bool UMassProcessor::IsInitialized() const
```

[Разбор связанной реализации](symbols-1462.md#sym-1461446)

<a id="sym-1461382"></a>

## UMassProcessor::CallInitialize

Source/Runtime/MassEntity/Public/MassProcessor.h, строка 91 · prototype

```
UE_API void UMassProcessor::CallInitialize(const TNotNull<UObject * > Owner,const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459385)

Комментарий исходника

```
Calls InitializeInternal and handles initialization bookkeeping.
```

<a id="sym-1461383"></a>

## UMassProcessor::DispatchProcessorTasks

Source/Runtime/MassEntity/Public/MassProcessor.h, строка 93 · prototype

```
UE_API FGraphEventRef UMassProcessor::DispatchProcessorTasks(const TSharedPtr<FMassEntityManager> & EntityManager,FMassExecutionContext & ExecutionContext,const FGraphEventArray & Prerequisites=FGraphEventArray ())
```

[Разбор связанной реализации](symbols-1460.md#sym-1459403)

<a id="sym-1461384"></a>

## UMassProcessor::GetExecutionFlags

Source/Runtime/MassEntity/Public/MassProcessor.h, строка 95 · prototype

```
EProcessorExecutionFlags UMassProcessor::GetExecutionFlags() const
```

[Разбор связанной реализации](symbols-1462.md#sym-1461447)

<a id="sym-1461385"></a>

## UMassProcessor::ShouldExecute

Source/Runtime/MassEntity/Public/MassProcessor.h, строка 98 · prototype

```
bool UMassProcessor::ShouldExecute(const EProcessorExecutionFlags CurrentExecutionFlags) const
```

[Разбор связанной реализации](symbols-1462.md#sym-1461448)

Комментарий исходника

```
Whether this processor should execute according the CurrentExecutionFlags parameters
```

<a id="sym-1461386"></a>

## UMassProcessor::CallExecute

Source/Runtime/MassEntity/Public/MassProcessor.h, строка 99 · prototype

```
UE_API void UMassProcessor::CallExecute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459394)

<a id="sym-1461387"></a>

## UMassProcessor::ShouldAllowMultipleInstances

Source/Runtime/MassEntity/Public/MassProcessor.h, строка 105 · prototype

```
bool UMassProcessor::ShouldAllowMultipleInstances() const
```

[Разбор связанной реализации](symbols-1462.md#sym-1461449)

Комментарий исходника

```
Controls whether there can be multiple instances of a given class in a single FMassRuntimePipeline and during 
dependency solving.
```

<a id="sym-1461388"></a>

## UMassProcessor::DebugOutputDescription

Source/Runtime/MassEntity/Public/MassProcessor.h, строка 107 · prototype

```
void UMassProcessor::DebugOutputDescription(FOutputDevice & Ar) const
```

[Разбор связанной реализации](symbols-1462.md#sym-1461451)

<a id="sym-1461389"></a>

## UMassProcessor::DebugOutputDescription

Source/Runtime/MassEntity/Public/MassProcessor.h, строка 108 · prototype

```
UE_API void UMassProcessor::DebugOutputDescription(FOutputDevice & Ar,int32 Indent) const
```

[Разбор связанной реализации](symbols-1460.md#sym-1459405)

<a id="sym-1461390"></a>

## UMassProcessor::GetProcessorName

Source/Runtime/MassEntity/Public/MassProcessor.h, строка 109 · prototype

```
UE_API FString UMassProcessor::GetProcessorName() const
```

[Разбор связанной реализации](symbols-1460.md#sym-1459404)

<a id="sym-1461391"></a>

## UMassProcessor::ShouldAllowQueryBasedPruning

Source/Runtime/MassEntity/Public/MassProcessor.h, строка 122 · prototype

```
UE_API bool UMassProcessor::ShouldAllowQueryBasedPruning(const bool bRuntimeMode=true) const
```

[Разбор связанной реализации](symbols-1460.md#sym-1459396)

Комментарий исходника

```
Indicates whether this processor can ever be pruned while considered for a phase processing graph. A processor
can get pruned if none of its registered queries interact with archetypes instantiated at the moment of graph
building. This can also happen for special processors that don't register any queries - if that's the case override 
this function to return an appropriate value or use QueryBasedPruning to configure the expected behavior.
By default, the processor will be the subject of pruning when bRuntimeMode == true.
@param bRuntimeMode indicates whether the pruning is being done for game runtime (true) or editor-time presentation (false)
```

<a id="sym-1461392"></a>

## UMassProcessor::GetProcessingPhase

Source/Runtime/MassEntity/Public/MassProcessor.h, строка 124 · prototype

```
UE_API EMassProcessingPhase UMassProcessor::GetProcessingPhase() const
```

[Разбор связанной реализации](symbols-1460.md#sym-1459397)

<a id="sym-1461393"></a>

## UMassProcessor::SetProcessingPhase

Source/Runtime/MassEntity/Public/MassProcessor.h, строка 125 · prototype

```
UE_API void UMassProcessor::SetProcessingPhase(EMassProcessingPhase Phase)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459398)

<a id="sym-1461394"></a>

## UMassProcessor::DoesRequireGameThreadExecution

Source/Runtime/MassEntity/Public/MassProcessor.h, строка 126 · prototype

```
bool UMassProcessor::DoesRequireGameThreadExecution() const
```

[Разбор связанной реализации](symbols-1462.md#sym-1461452)

<a id="sym-1461395"></a>

## UMassProcessor::GetExecutionOrder

Source/Runtime/MassEntity/Public/MassProcessor.h, строка 128 · prototype

```
const FMassProcessorExecutionOrder & UMassProcessor::GetExecutionOrder() const
```

[Разбор связанной реализации](symbols-1462.md#sym-1461453)

<a id="sym-1461396"></a>

## UMassProcessor::ExportRequirements

Source/Runtime/MassEntity/Public/MassProcessor.h, строка 132 · prototype

```
UE_API void UMassProcessor::ExportRequirements(FMassExecutionRequirements & OutRequirements) const
```

[Разбор связанной реализации](symbols-1460.md#sym-1459399)

Комментарий исходника

```
By default,  fetches requirements declared entity queries registered via RegisterQuery. Processors can override 
this function to supply additional requirements
```

<a id="sym-1461397"></a>

## UMassProcessor::GetProcessorRequirements

Source/Runtime/MassEntity/Public/MassProcessor.h, строка 134 · prototype

```
const FMassSubsystemRequirements & UMassProcessor::GetProcessorRequirements() const
```

[Разбор связанной реализации](symbols-1462.md#sym-1461454)

<a id="sym-1461398"></a>

## UMassProcessor::GetProcessorEntityCreationRequirements

Source/Runtime/MassEntity/Public/MassProcessor.h, строка 135 · prototype

```
const FMassEntityCreationRequirements & UMassProcessor::GetProcessorEntityCreationRequirements() const
```

[Разбор связанной реализации](symbols-1462.md#sym-1461455)

<a id="sym-1461399"></a>

## UMassProcessor::GetExecutionPriority

Source/Runtime/MassEntity/Public/MassProcessor.h, строка 142 · prototype

```
int16 UMassProcessor::GetExecutionPriority() const
```

[Разбор связанной реализации](symbols-1462.md#sym-1461456)

Комментарий исходника

```
@return the current value of ExecutionPriority
@see SetExecutionPriority
@see ExecutionPriority
```

<a id="sym-1461400"></a>

## UMassProcessor::SetExecutionPriority

Source/Runtime/MassEntity/Public/MassProcessor.h, строка 150 · prototype

```
void UMassProcessor::SetExecutionPriority(const int16 NewExecutionPriority)
```

[Разбор связанной реализации](symbols-1462.md#sym-1461457)

Комментарий исходника

```
Sets new ExecutionPriority for this processor. The change will take effect the next time the processing graph is built
Note that at this point this operation does not cause processing graph rebuilding, so this function should be used
before processor's initialization or as part of code that will cause processing graph rebuilding anyway.
@see ExecutionPriority
```

<a id="sym-1461401"></a>

## UMassProcessor::RegisterQuery

Source/Runtime/MassEntity/Public/MassProcessor.h, строка 154 · prototype

```
UE_API void UMassProcessor::RegisterQuery(FMassEntityQuery & Query)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459402)

Комментарий исходника

```
Adds Query to RegisteredQueries list. Query is required to be a member variable of this processor. Not meeting
 this requirement will cause check failure and the query won't be registered.
```

<a id="sym-1461402"></a>

## UMassProcessor::MarkAsDynamic

Source/Runtime/MassEntity/Public/MassProcessor.h, строка 156 · prototype

```
void UMassProcessor::MarkAsDynamic()
```

[Разбор связанной реализации](symbols-1462.md#sym-1461458)

<a id="sym-1461403"></a>

## UMassProcessor::IsDynamic

Source/Runtime/MassEntity/Public/MassProcessor.h, строка 157 · prototype

```
bool UMassProcessor::IsDynamic() const
```

[Разбор связанной реализации](symbols-1462.md#sym-1461459)

<a id="sym-1461404"></a>

## UMassProcessor::MakeActive

Source/Runtime/MassEntity/Public/MassProcessor.h, строка 163 · prototype

```
void UMassProcessor::MakeActive()
```

[Разбор связанной реализации](symbols-1462.md#sym-1461460)

Комментарий исходника

```
Marks processor as "Active" (@see ActivationState for details). If called during Mass processing the
call will take effect next phase.
```

<a id="sym-1461405"></a>

## UMassProcessor::MakeOneShot

Source/Runtime/MassEntity/Public/MassProcessor.h, строка 168 · prototype

```
void UMassProcessor::MakeOneShot()
```

[Разбор связанной реализации](symbols-1462.md#sym-1461461)

Комментарий исходника

```
Marks processor as "One Shot" (@see ActivationState for details). If called during Mass processing
the call will take effect next phase. The processor will auto-disable after execution.
```

<a id="sym-1461406"></a>

## UMassProcessor::MakeInactive

Source/Runtime/MassEntity/Public/MassProcessor.h, строка 172 · prototype

```
void UMassProcessor::MakeInactive()
```

[Разбор связанной реализации](symbols-1462.md#sym-1461462)

Комментарий исходника

```
Deactivate the processor, it will no longer execute its `Execute` function.
```

<a id="sym-1461407"></a>

## UMassProcessor::IsActive

Source/Runtime/MassEntity/Public/MassProcessor.h, строка 174 · prototype

```
bool UMassProcessor::IsActive() const
```

[Разбор связанной реализации](symbols-1462.md#sym-1461463)

<a id="sym-1461408"></a>

## UMassProcessor::ShouldAutoAddToGlobalList

Source/Runtime/MassEntity/Public/MassProcessor.h, строка 176 · prototype

```
bool UMassProcessor::ShouldAutoAddToGlobalList() const
```

[Разбор связанной реализации](symbols-1462.md#sym-1461464)

<a id="sym-1461409"></a>

## UMassProcessor::ShouldShowUpInSettings

Source/Runtime/MassEntity/Public/MassProcessor.h, строка 178 · prototype

```
bool UMassProcessor::ShouldShowUpInSettings() const
```

[Разбор связанной реализации](symbols-1462.md#sym-1461465)

<a id="sym-1461410"></a>

## UMassProcessor::SetShouldAutoRegisterWithGlobalList

Source/Runtime/MassEntity/Public/MassProcessor.h, строка 185 · prototype

```
UE_API void UMassProcessor::SetShouldAutoRegisterWithGlobalList(const bool bAutoRegister)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459390)

Комментарий исходника

```
Sets bAutoRegisterWithProcessingPhases. Setting it to true will result in this processor class being always 
instantiated to be automatically evaluated every frame. @see FMassProcessingPhaseManager
Note that calling this function is only valid on CDOs. Calling it on a regular instance will fail an ensure and 
have no other effect, i.e. CDO's value won't change
```

<a id="sym-1461411"></a>

## UMassProcessor::GetArchetypesMatchingOwnedQueries

Source/Runtime/MassEntity/Public/MassProcessor.h, строка 187 · prototype

```
UE_API void UMassProcessor::GetArchetypesMatchingOwnedQueries(const FMassEntityManager & EntityManager,TArray<FMassArchetypeHandle> & OutArchetype)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459391)

<a id="sym-1461412"></a>

## UMassProcessor::DoesAnyArchetypeMatchOwnedQueries

Source/Runtime/MassEntity/Public/MassProcessor.h, строка 188 · prototype

```
UE_API bool UMassProcessor::DoesAnyArchetypeMatchOwnedQueries(const FMassEntityManager & EntityManager)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459392)

<a id="sym-1461413"></a>

## UMassProcessor::GetOwnedQueriesNum

Source/Runtime/MassEntity/Public/MassProcessor.h, строка 189 · prototype

```
int32 UMassProcessor::GetOwnedQueriesNum() const
```

[Разбор связанной реализации](symbols-1462.md#sym-1461450)

<a id="sym-1461414"></a>

## UMassProcessor::HasEntityCreationRequirements

Source/Runtime/MassEntity/Public/MassProcessor.h, строка 194 · prototype

```
UE_API bool UMassProcessor::HasEntityCreationRequirements()
```

[Разбор связанной реализации](symbols-1460.md#sym-1459400)

Комментарий исходника

```
Indicates whether or not this processor has declared in its requirements that it creates entities.
```

<a id="sym-1461415"></a>

## UMassProcessor::ExportArchetypesCreated

Source/Runtime/MassEntity/Public/MassProcessor.h, строка 199 · prototype

```
UE_API void UMassProcessor::ExportArchetypesCreated(TArray<FMassArchetypeHandle> & OutArchetypes)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459401)

Комментарий исходника

```
Export the cached archetypes (by handle) that this processor can create
```

<a id="sym-1461416"></a>

## UMassProcessor::ResolveRequestedArchetypes

Source/Runtime/MassEntity/Public/MassProcessor.h, строка 204 · prototype

```
UE_API void UMassProcessor::ResolveRequestedArchetypes(const FMassEntityManager & EntityManager)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459386)

Комментарий исходника

```
Resolves all the created archetype handles and creates the archetypes if they don't exist
```

<a id="sym-1461417"></a>

## UMassProcessor::ClearArchetypesCreatedHandles

Source/Runtime/MassEntity/Public/MassProcessor.h, строка 209 · prototype

```
UE_API void UMassProcessor::ClearArchetypesCreatedHandles()
```

[Разбор связанной реализации](symbols-1460.md#sym-1459387)

Комментарий исходника

```
Clears the archetypes created cache to force it to rebuild before next use
```

<a id="sym-1461418"></a>

## UMassProcessor::InitializeInternal

Source/Runtime/MassEntity/Public/MassProcessor.h, строка 218 · prototype

```
UE_API void UMassProcessor::InitializeInternal(UObject & Owner,const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459388)

Комментарий исходника

```
Called to initialize the processor's internal state. Override to perform custom steps.
```

<a id="sym-1461419"></a>

## UMassProcessor::ConfigureQueries

Source/Runtime/MassEntity/Public/MassProcessor.h, строка 225 · prototype

```
UE_API void UMassProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459389)

Комментарий исходника

```
Called internally during processor's initialization so that child classes configure their owned queries
with requirements. This function is called before the processor gets considered by Mass dependency
solver, and the requirement information stored in queries is crucial for that process.
```

<a id="sym-1461420"></a>

## UMassProcessor::PostInitProperties

Source/Runtime/MassEntity/Public/MassProcessor.h, строка 227 · prototype

```
UE_API void UMassProcessor::PostInitProperties()
```

[Разбор связанной реализации](symbols-1460.md#sym-1459393)

<a id="sym-1461421"></a>

## UMassProcessor::Execute

Source/Runtime/MassEntity/Public/MassProcessor.h, строка 233 · prototype

```
UE_API void UMassProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459395)

Комментарий исходника

```
Called during the processing phase to which this processor is registered.
Default implementation requires that AutoExecuteQuery is populated with a QueryExecutor.
```

<a id="sym-1461422"></a>

## UMassProcessor::Initialize

Source/Runtime/MassEntity/Public/MassProcessor.h, строка 352 · prototype

```
UE_API void UMassProcessor::Initialize(UObject & Owner)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459424)

<a id="sym-1461423"></a>

## UMassProcessor::ConfigureQueries

Source/Runtime/MassEntity/Public/MassProcessor.h, строка 354 · function

```
void UMassProcessor::ConfigureQueries()
```

Границы Ctags · строки 354–356

```
355 Пустое тело функции.
```

<a id="sym-1461424"></a>

## UMassCompositeProcessor::UMassCompositeProcessor

Source/Runtime/MassEntity/Public/MassProcessor.h, строка 378 · prototype

```
UE_API UMassCompositeProcessor::UMassCompositeProcessor()
```

[Разбор связанной реализации](symbols-1460.md#sym-1459406)

<a id="sym-1461425"></a>

## UMassCompositeProcessor::SetChildProcessors

Source/Runtime/MassEntity/Public/MassProcessor.h, строка 380 · prototype

```
UE_API void UMassCompositeProcessor::SetChildProcessors(TArrayView<UMassProcessor * > InProcessors)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459407)

<a id="sym-1461426"></a>

## UMassCompositeProcessor::SetChildProcessors

Source/Runtime/MassEntity/Public/MassProcessor.h, строка 381 · prototype

```
UE_API void UMassCompositeProcessor::SetChildProcessors(TArray<TObjectPtr<UMassProcessor>> && InProcessors)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459408)

<a id="sym-1461427"></a>

## UMassCompositeProcessor::InitializeInternal

Source/Runtime/MassEntity/Public/MassProcessor.h, строка 383 · prototype

```
UE_API void UMassCompositeProcessor::InitializeInternal(UObject & Owner,const TSharedRef<FMassEntityManager> & InEntityManager)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459413)

<a id="sym-1461428"></a>

## UMassCompositeProcessor::DebugOutputDescription

Source/Runtime/MassEntity/Public/MassProcessor.h, строка 384 · prototype

```
UE_API void UMassCompositeProcessor::DebugOutputDescription(FOutputDevice & Ar,int32 Indent=0) const
```

[Разбор связанной реализации](symbols-1460.md#sym-1459419)

<a id="sym-1461429"></a>

## UMassCompositeProcessor::SetProcessingPhase

Source/Runtime/MassEntity/Public/MassProcessor.h, строка 385 · prototype

```
UE_API void UMassCompositeProcessor::SetProcessingPhase(EMassProcessingPhase Phase)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459420)

<a id="sym-1461430"></a>

## UMassCompositeProcessor::SetGroupName

Source/Runtime/MassEntity/Public/MassProcessor.h, строка 387 · prototype

```
UE_API void UMassCompositeProcessor::SetGroupName(FName NewName)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459421)

<a id="sym-1461431"></a>

## UMassCompositeProcessor::GetGroupName

Source/Runtime/MassEntity/Public/MassProcessor.h, строка 388 · prototype

```
FName UMassCompositeProcessor::GetGroupName() const
```

[Разбор связанной реализации](symbols-1462.md#sym-1461466)

<a id="sym-1461432"></a>

## UMassCompositeProcessor::SetProcessors

Source/Runtime/MassEntity/Public/MassProcessor.h, строка 390 · prototype

```
UE_API void UMassCompositeProcessor::SetProcessors(TArrayView<UMassProcessor * > InProcessorInstances,const TSharedPtr<FMassEntityManager> & EntityManager=nullptr)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459414)

<a id="sym-1461433"></a>

## UMassCompositeProcessor::BuildFlatProcessingGraph

Source/Runtime/MassEntity/Public/MassProcessor.h, строка 395 · prototype

```
UE_API void UMassCompositeProcessor::BuildFlatProcessingGraph(TConstArrayView<FMassProcessorOrderInfo> SortedProcessors)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459415)

Комментарий исходника

```
Builds flat processing graph that's being used for multithreading execution of hosted processors.
```

<a id="sym-1461434"></a>

## UMassCompositeProcessor::UpdateProcessorsCollection

Source/Runtime/MassEntity/Public/MassProcessor.h, строка 404 · prototype

```
UE_API void UMassCompositeProcessor::UpdateProcessorsCollection(TArrayView<FMassProcessorOrderInfo> InOutOrderedProcessors,EProcessorExecutionFlags InWorldExecutionFlags=EProcessorExecutionFlags::None)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459416)

Комментарий исходника

```
Adds processors in InOutOrderedProcessors to ChildPipeline. 
Note that this operation is non-destructive for the existing processors - the ones of classes found in InOutOrderedProcessors 
will be retained and used instead of the instances provided via InOutOrderedProcessors. Respective entries in InOutOrderedProcessors
will be updated to reflect the reuse.
The described behavior however is available only for processors with bAllowMultipleInstances == false.
```

<a id="sym-1461435"></a>

## UMassCompositeProcessor::AddGroupedProcessor

Source/Runtime/MassEntity/Public/MassProcessor.h, строка 409 · prototype

```
UE_API void UMassCompositeProcessor::AddGroupedProcessor(FName RequestedGroupName,UMassProcessor & SubProcessor)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459422)

Комментарий исходника

```
adds SubProcessor to an appropriately named group. If RequestedGroupName == None then SubProcessor
 will be added directly to ChildPipeline. If not then the indicated group will be searched for in ChildPipeline 
 and if it's missing it will be created and AddGroupedProcessor will be called recursively
```

<a id="sym-1461436"></a>

## UMassCompositeProcessor::DispatchProcessorTasks

Source/Runtime/MassEntity/Public/MassProcessor.h, строка 411 · prototype

```
UE_API FGraphEventRef UMassCompositeProcessor::DispatchProcessorTasks(const TSharedPtr<FMassEntityManager> & EntityManager,FMassExecutionContext & ExecutionContext,const FGraphEventArray & Prerequisites=FGraphEventArray ())
```

[Разбор связанной реализации](symbols-1460.md#sym-1459410)

<a id="sym-1461437"></a>

## UMassCompositeProcessor::IsEmpty

Source/Runtime/MassEntity/Public/MassProcessor.h, строка 413 · prototype

```
bool UMassCompositeProcessor::IsEmpty() const
```

[Разбор связанной реализации](symbols-1462.md#sym-1461467)

<a id="sym-1461438"></a>

## UMassCompositeProcessor::GetProcessorName

Source/Runtime/MassEntity/Public/MassProcessor.h, строка 415 · prototype

```
UE_API FString UMassCompositeProcessor::GetProcessorName() const
```

[Разбор связанной реализации](symbols-1460.md#sym-1459418)

<a id="sym-1461439"></a>

## UMassCompositeProcessor::GetChildProcessorsView

Source/Runtime/MassEntity/Public/MassProcessor.h, строка 417 · prototype

```
TConstArrayView<UMassProcessor * > UMassCompositeProcessor::GetChildProcessorsView() const
```

[Разбор связанной реализации](symbols-1462.md#sym-1461468)

<a id="sym-1461440"></a>

## UMassCompositeProcessor::ConfigureQueries

Source/Runtime/MassEntity/Public/MassProcessor.h, строка 420 · prototype

```
UE_API void UMassCompositeProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459409)

<a id="sym-1461441"></a>

## UMassCompositeProcessor::Execute

Source/Runtime/MassEntity/Public/MassProcessor.h, строка 421 · prototype

```
UE_API void UMassCompositeProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459412)

<a id="sym-1461442"></a>

## UMassCompositeProcessor::FindOrAddGroupProcessor

Source/Runtime/MassEntity/Public/MassProcessor.h, строка 429 · prototype

```
UE_API UMassCompositeProcessor * UMassCompositeProcessor::FindOrAddGroupProcessor(FName RequestedGroupName,FString * OutRemainingGroupName=nullptr)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459423)

Комментарий исходника

```
RequestedGroupName can indicate a multi-level group name, like so: A.B.C
 We need to extract the highest-level group name ('A' in the example), and see if it already exists. 
 If not, create it. 
 @param RequestedGroupName name of the group for which we want to find or create the processor.
 @param OutRemainingGroupName contains the group name after cutting the high-level group. In the used example it
   will contain "B.C". This value is then used to recursively create subgroups
```

<a id="sym-1461443"></a>

## UMassCompositeProcessor::FProcessorCompletion::IsDone

Source/Runtime/MassEntity/Public/MassProcessor.h, строка 450 · function

```
bool UMassCompositeProcessor::FProcessorCompletion::IsDone() const
```

AST · строки 450–453

```
452 Возвращает Status == EProcessorCompletionStatus::Done || (CompletionEvent.IsValid() && CompletionEvent->IsComplete())
```

<a id="sym-1461444"></a>

## UMassCompositeProcessor::FProcessorCompletion::Wait

Source/Runtime/MassEntity/Public/MassProcessor.h, строка 455 · function

```
void UMassCompositeProcessor::FProcessorCompletion::Wait()
```

AST · строки 455–461

```
457 Если (CompletionEvent.IsValid())
459   Вызывает CompletionEvent->Wait()
```

<a id="sym-1461445"></a>

## UMassCompositeProcessor::SetChildProcessors

Source/Runtime/MassEntity/Public/MassProcessor.h, строка 470 · prototype

```
UE_API void UMassCompositeProcessor::SetChildProcessors(TArray<UMassProcessor * > && InProcessors)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459425)

<a id="sym-1461446"></a>

## UMassProcessor::IsInitialized

Source/Runtime/MassEntity/Public/MassProcessor.h, строка 477 · function

```
bool UMassProcessor::IsInitialized() const
```

AST · строки 477–480

```
479 Возвращает bInitialized
```

<a id="sym-1461447"></a>

## UMassProcessor::GetExecutionFlags

Source/Runtime/MassEntity/Public/MassProcessor.h, строка 482 · function

```
EProcessorExecutionFlags UMassProcessor::GetExecutionFlags() const
```

AST · строки 482–485

```
484 Возвращает static_cast<EProcessorExecutionFlags>(ExecutionFlags)
```

<a id="sym-1461448"></a>

## UMassProcessor::ShouldExecute

Source/Runtime/MassEntity/Public/MassProcessor.h, строка 487 · function

```
bool UMassProcessor::ShouldExecute(const EProcessorExecutionFlags CurrentExecutionFlags) const
```

AST · строки 487–490

```
489 Возвращает (GetExecutionFlags() & CurrentExecutionFlags) != EProcessorExecutionFlags::None
```

<a id="sym-1461449"></a>

## UMassProcessor::ShouldAllowMultipleInstances

Source/Runtime/MassEntity/Public/MassProcessor.h, строка 492 · function

```
bool UMassProcessor::ShouldAllowMultipleInstances() const
```

AST · строки 492–495

```
494 Возвращает bAllowMultipleInstances
```

<a id="sym-1461450"></a>

## UMassProcessor::GetOwnedQueriesNum

Source/Runtime/MassEntity/Public/MassProcessor.h, строка 497 · function

```
int32 UMassProcessor::GetOwnedQueriesNum() const
```

Возвращает результат OwnedQueries.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 497–500

```
499 Возвращает OwnedQueries.Num()
```

<a id="sym-1461451"></a>

## UMassProcessor::DebugOutputDescription

Source/Runtime/MassEntity/Public/MassProcessor.h, строка 502 · function

```
void UMassProcessor::DebugOutputDescription(FOutputDevice & Ar) const
```

Передаёт управление DebugOutputDescription с аргументами Ar, 0. Сам вызов записан как отдельная инструкция.

AST · строки 502–505

```
504 Вызывает DebugOutputDescription(Ar, 0)
```

<a id="sym-1461452"></a>

## UMassProcessor::DoesRequireGameThreadExecution

Source/Runtime/MassEntity/Public/MassProcessor.h, строка 507 · function

```
bool UMassProcessor::DoesRequireGameThreadExecution() const
```

AST · строки 507–510

```
509 Возвращает bRequiresGameThreadExecution
```

<a id="sym-1461453"></a>

## UMassProcessor::GetExecutionOrder

Source/Runtime/MassEntity/Public/MassProcessor.h, строка 512 · function

```
const FMassProcessorExecutionOrder & UMassProcessor::GetExecutionOrder() const
```

Границы Ctags · строки 512–515

```
514 Возвращает ExecutionOrder
```

<a id="sym-1461454"></a>

## UMassProcessor::GetProcessorRequirements

Source/Runtime/MassEntity/Public/MassProcessor.h, строка 517 · function

```
const FMassSubsystemRequirements & UMassProcessor::GetProcessorRequirements() const
```

Границы Ctags · строки 517–520

```
519 Возвращает ProcessorRequirements
```

<a id="sym-1461455"></a>

## UMassProcessor::GetProcessorEntityCreationRequirements

Source/Runtime/MassEntity/Public/MassProcessor.h, строка 522 · function

```
const FMassEntityCreationRequirements & UMassProcessor::GetProcessorEntityCreationRequirements() const
```

Границы Ctags · строки 522–525

```
524 Возвращает ProcessorEntityCreationRequirements
```

<a id="sym-1461456"></a>

## UMassProcessor::GetExecutionPriority

Source/Runtime/MassEntity/Public/MassProcessor.h, строка 527 · function

```
int16 UMassProcessor::GetExecutionPriority() const
```

AST · строки 527–530

```
529 Возвращает ExecutionPriority
```

<a id="sym-1461457"></a>

## UMassProcessor::SetExecutionPriority

Source/Runtime/MassEntity/Public/MassProcessor.h, строка 532 · function

```
void UMassProcessor::SetExecutionPriority(const int16 NewExecutionPriority)
```

Выполняет присваивание ExecutionPriority из NewExecutionPriority. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 532–535

```
534 Записывает в ExecutionPriority значение NewExecutionPriority
```

<a id="sym-1461458"></a>

## UMassProcessor::MarkAsDynamic

Source/Runtime/MassEntity/Public/MassProcessor.h, строка 537 · function

```
void UMassProcessor::MarkAsDynamic()
```

Выполняет присваивание bIsDynamic из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 537–540

```
539 Записывает в bIsDynamic значение true
```

<a id="sym-1461459"></a>

## UMassProcessor::IsDynamic

Source/Runtime/MassEntity/Public/MassProcessor.h, строка 542 · function

```
bool UMassProcessor::IsDynamic() const
```

Результат определяет оператор != для левого операнда bIsDynamic и правого операнда 0.

AST · строки 542–545

```
544 Возвращает bIsDynamic != 0
```

<a id="sym-1461460"></a>

## UMassProcessor::MakeActive

Source/Runtime/MassEntity/Public/MassProcessor.h, строка 547 · function

```
void UMassProcessor::MakeActive()
```

Выполняет присваивание ActivationState из EActivationState::Active. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 547–550

```
549 Записывает в ActivationState значение EActivationState::Active
```

<a id="sym-1461461"></a>

## UMassProcessor::MakeOneShot

Source/Runtime/MassEntity/Public/MassProcessor.h, строка 552 · function

```
void UMassProcessor::MakeOneShot()
```

Выполняет присваивание ActivationState из EActivationState::OneShot. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 552–555

```
554 Записывает в ActivationState значение EActivationState::OneShot
```

<a id="sym-1461462"></a>

## UMassProcessor::MakeInactive

Source/Runtime/MassEntity/Public/MassProcessor.h, строка 557 · function

```
void UMassProcessor::MakeInactive()
```

Выполняет присваивание ActivationState из EActivationState::Inactive. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 557–560

```
559 Записывает в ActivationState значение EActivationState::Inactive
```

<a id="sym-1461463"></a>

## UMassProcessor::IsActive

Source/Runtime/MassEntity/Public/MassProcessor.h, строка 562 · function

```
bool UMassProcessor::IsActive() const
```

Результат определяет оператор != для левого операнда ActivationState и правого операнда EActivationState::Inactive.

AST · строки 562–565

```
564 Возвращает ActivationState != EActivationState::Inactive
```

<a id="sym-1461464"></a>

## UMassProcessor::ShouldAutoAddToGlobalList

Source/Runtime/MassEntity/Public/MassProcessor.h, строка 567 · function

```
bool UMassProcessor::ShouldAutoAddToGlobalList() const
```

AST · строки 567–570

```
569 Возвращает bAutoRegisterWithProcessingPhases
```

<a id="sym-1461465"></a>

## UMassProcessor::ShouldShowUpInSettings

Source/Runtime/MassEntity/Public/MassProcessor.h, строка 573 · function

```
bool UMassProcessor::ShouldShowUpInSettings() const
```

AST · строки 573–576

```
575 Возвращает ShouldAutoAddToGlobalList() || bCanShowUpInSettings
```

<a id="sym-1461466"></a>

## UMassCompositeProcessor::GetGroupName

Source/Runtime/MassEntity/Public/MassProcessor.h, строка 582 · function

```
FName UMassCompositeProcessor::GetGroupName() const
```

AST · строки 582–585

```
584 Возвращает GroupName
```

<a id="sym-1461467"></a>

## UMassCompositeProcessor::IsEmpty

Source/Runtime/MassEntity/Public/MassProcessor.h, строка 587 · function

```
bool UMassCompositeProcessor::IsEmpty() const
```

Возвращает результат ChildPipeline.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 587–590

```
589 Возвращает ChildPipeline.IsEmpty()
```

<a id="sym-1461468"></a>

## UMassCompositeProcessor::GetChildProcessorsView

Source/Runtime/MassEntity/Public/MassProcessor.h, строка 592 · function

```
TConstArrayView<UMassProcessor * > UMassCompositeProcessor::GetChildProcessorsView() const
```

Возвращает результат ChildPipeline.GetProcessors без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 592–595

```
594 Возвращает ChildPipeline.GetProcessors()
```

<a id="sym-1461469"></a>

## TMassExecutionAccess::operator []

Source/Runtime/MassEntity/Public/MassProcessorDependencySolver.h, строка 32 · function

```
T & TMassExecutionAccess::operator [](const uint32 OpIndex)
```

Границы Ctags · строки 32–36

```
34 Вызывает check(OpIndex < EMassAccessOperation::MAX)
35 Возвращает OpIndex == EMassAccessOperation::Read ? Read : Write
```

<a id="sym-1461470"></a>

## TMassExecutionAccess::operator []

Source/Runtime/MassEntity/Public/MassProcessorDependencySolver.h, строка 38 · function

```
const T & TMassExecutionAccess::operator [](const uint32 OpIndex) const
```

Границы Ctags · строки 38–42

```
40 Вызывает check(OpIndex < EMassAccessOperation::MAX)
41 Возвращает OpIndex == EMassAccessOperation::Read ? Read : Write
```

<a id="sym-1461471"></a>

## TMassExecutionAccess::AsArrayView

Source/Runtime/MassEntity/Public/MassProcessorDependencySolver.h, строка 44 · function

```
TConstArrayView<T> TMassExecutionAccess::AsArrayView() const
```

Возвращает результат MakeArrayView с аргументами &Read, 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–47

```
46 Возвращает MakeArrayView(&Read, 2)
```

<a id="sym-1461472"></a>

## TMassExecutionAccess::IsEmpty

Source/Runtime/MassEntity/Public/MassProcessorDependencySolver.h, строка 49 · function

```
bool TMassExecutionAccess::IsEmpty() const
```

AST · строки 49–52

```
51 Возвращает Read.IsEmpty() && Write.IsEmpty()
```

<a id="sym-1461473"></a>

## TMassExecutionAccess::AsArrayView

Source/Runtime/MassEntity/Public/MassProcessorDependencySolver.h, строка 63 · function

```
TConstArrayView<FMassConstSharedFragmentBitSet> TMassExecutionAccess::AsArrayView() const
```

Возвращает результат MakeArrayView с аргументами &Read, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–66

```
65 Возвращает MakeArrayView(&Read, 1)
```

<a id="sym-1461474"></a>

## TMassExecutionAccess::IsEmpty

Source/Runtime/MassEntity/Public/MassProcessorDependencySolver.h, строка 67 · function

```
bool TMassExecutionAccess::IsEmpty() const
```

Возвращает результат Read.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–70

```
69 Возвращает Read.IsEmpty()
```

<a id="sym-1461475"></a>

## FMassExecutionRequirements::Append

Source/Runtime/MassEntity/Public/MassProcessorDependencySolver.h, строка 75 · prototype

```
UE_API void FMassExecutionRequirements::Append(const FMassExecutionRequirements & Other)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459430)

<a id="sym-1461476"></a>

## FMassExecutionRequirements::CountResourcesUsed

Source/Runtime/MassEntity/Public/MassProcessorDependencySolver.h, строка 76 · prototype

```
UE_API void FMassExecutionRequirements::CountResourcesUsed()
```

[Разбор связанной реализации](symbols-1460.md#sym-1459431)

<a id="sym-1461477"></a>

## FMassExecutionRequirements::GetTotalBitsUsedCount

Source/Runtime/MassEntity/Public/MassProcessorDependencySolver.h, строка 77 · prototype

```
UE_API int32 FMassExecutionRequirements::GetTotalBitsUsedCount()
```

[Разбор связанной реализации](symbols-1460.md#sym-1459432)

<a id="sym-1461478"></a>

## FMassExecutionRequirements::IsEmpty

Source/Runtime/MassEntity/Public/MassProcessorDependencySolver.h, строка 78 · prototype

```
UE_API bool FMassExecutionRequirements::IsEmpty() const
```

[Разбор связанной реализации](symbols-1460.md#sym-1459433)

<a id="sym-1461479"></a>

## FMassExecutionRequirements::AsCompositionDescriptor

Source/Runtime/MassEntity/Public/MassProcessorDependencySolver.h, строка 79 · prototype

```
UE_API FMassArchetypeCompositionDescriptor FMassExecutionRequirements::AsCompositionDescriptor() const
```

[Разбор связанной реализации](symbols-1460.md#sym-1459434)

<a id="sym-1461480"></a>

## FMassProcessorDependencySolver::FNode::FNode

Source/Runtime/MassEntity/Public/MassProcessorDependencySolver.h, строка 99 · function

```
FMassProcessorDependencySolver::FNode::FNode(const FName InName,UMassProcessor * InProcessor,const int32 InNodeIndex=INDEX_NONE)
```

AST · строки 99–102

```
100 Инициализирует — : Name(InName), Processor(InProcessor), NodeIndex(InNodeIndex)
101 Пустое тело функции.
```

<a id="sym-1461481"></a>

## FMassProcessorDependencySolver::FNode::IsGroup

Source/Runtime/MassEntity/Public/MassProcessorDependencySolver.h, строка 104 · function

```
bool FMassProcessorDependencySolver::FNode::IsGroup() const
```

Результат определяет оператор == для левого операнда Processor и правого операнда nullptr.

AST · строки 104–107

```
106 Возвращает Processor == nullptr
```

<a id="sym-1461482"></a>

## FMassProcessorDependencySolver::FNode::IncreaseWaitingNodesCount

Source/Runtime/MassEntity/Public/MassProcessorDependencySolver.h, строка 112 · prototype

```
bool FMassProcessorDependencySolver::FNode::IncreaseWaitingNodesCount(TArrayView<FNode> InAllNodes,const int32 IterationsLimit,TArray<int32> & OutCycleIndices)
```

Комментарий исходника

```
@return `true` when everything's fine, `false` when cycles have been encountered. If that
happens `OutCycleIndices` gets filled with the relevant node indices.
```

<a id="sym-1461483"></a>

## FMassProcessorDependencySolver::FNode::IncreaseWaitingNodesCountAndPriority

Source/Runtime/MassEntity/Public/MassProcessorDependencySolver.h, строка 113 · prototype

```
bool FMassProcessorDependencySolver::FNode::IncreaseWaitingNodesCountAndPriority(TArrayView<FNode> InAllNodes,const int32 IterationsLimit,TArray<int32> & OutCycleIndices,const int32 InChildPriority=TNumericLimits<int32>::Min ())
```

[Разбор связанной реализации](symbols-1460.md#sym-1459442)

<a id="sym-1461484"></a>

## FMassProcessorDependencySolver::FNode::UpdateExecutionPriority

Source/Runtime/MassEntity/Public/MassProcessorDependencySolver.h, строка 115 · function

```
void FMassProcessorDependencySolver::FNode::UpdateExecutionPriority(const int32 ChildExecutionPriority)
```

AST · строки 115–121

```
120 Записывает в MaxExecutionPriority значение FMath::Max(int32(ChildExecutionPriority) + 1, MaxExecutionPriority)
```

<a id="sym-1461485"></a>

## FMassProcessorDependencySolver::FResourceUsage::FResourceUsage

Source/Runtime/MassEntity/Public/MassProcessorDependencySolver.h, строка 154 · prototype

```
FMassProcessorDependencySolver::FResourceUsage::FResourceUsage(const TArray<FNode> & InAllNodes)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459435)

<a id="sym-1461486"></a>

## FMassProcessorDependencySolver::FResourceUsage::CanAccessRequirements

Source/Runtime/MassEntity/Public/MassProcessorDependencySolver.h, строка 156 · prototype

```
bool FMassProcessorDependencySolver::FResourceUsage::CanAccessRequirements(const FMassExecutionRequirements & TestedRequirements,const TArray<FMassArchetypeHandle> & InArchetypes) const
```

[Разбор связанной реализации](symbols-1460.md#sym-1459439)

<a id="sym-1461487"></a>

## FMassProcessorDependencySolver::FResourceUsage::SubmitNode

Source/Runtime/MassEntity/Public/MassProcessorDependencySolver.h, строка 157 · prototype

```
void FMassProcessorDependencySolver::FResourceUsage::SubmitNode(const int32 NodeIndex,FNode & InOutNode)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459440)

<a id="sym-1461488"></a>

## FMassProcessorDependencySolver::FResourceUsage::HandleElementType

Source/Runtime/MassEntity/Public/MassProcessorDependencySolver.h, строка 180 · prototype

```
void FMassProcessorDependencySolver::FResourceUsage::HandleElementType(TMassExecutionAccess<FResourceAccess> & ElementAccess,const TMassExecutionAccess<TBitSet> & TestedRequirements,FMassProcessorDependencySolver::FNode & InOutNode,const int32 NodeIndex,bool bSkipArchetypeOverlapTest=false)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459436)

<a id="sym-1461489"></a>

## FMassProcessorDependencySolver::FResourceUsage::CanAccess

Source/Runtime/MassEntity/Public/MassProcessorDependencySolver.h, строка 184 · prototype

```
bool FMassProcessorDependencySolver::FResourceUsage::CanAccess(const TMassExecutionAccess<TBitSet> & StoredElements,const TMassExecutionAccess<TBitSet> & TestedElements)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459437)

<a id="sym-1461490"></a>

## FMassProcessorDependencySolver::FResourceUsage::HasArchetypeConflict

Source/Runtime/MassEntity/Public/MassProcessorDependencySolver.h, строка 187 · prototype

```
bool FMassProcessorDependencySolver::FResourceUsage::HasArchetypeConflict(TMassExecutionAccess<FResourceAccess> ElementAccess,const TArray<FMassArchetypeHandle> & InArchetypes) const
```

[Разбор связанной реализации](symbols-1460.md#sym-1459438)

Комментарий исходника

```
Determines whether any of the Elements' (i.e. Fragment, Tag,...) users operate on any of the archetypes given via InArchetypes
```

<a id="sym-1461491"></a>

## FMassProcessorDependencySolver::FResult::Reset

Source/Runtime/MassEntity/Public/MassProcessorDependencySolver.h, строка 202 · function

```
void FMassProcessorDependencySolver::FResult::Reset()
```

AST · строки 202–207

```
204 Вызывает PrunedProcessors.Reset()
205 Записывает в MaxSequenceLength значение 0
206 Записывает в ArchetypeDataVersion значение 0
```

<a id="sym-1461492"></a>

## FMassProcessorDependencySolver::FMassProcessorDependencySolver

Source/Runtime/MassEntity/Public/MassProcessorDependencySolver.h, строка 210 · prototype

```
FMassProcessorDependencySolver::FMassProcessorDependencySolver(TArrayView<UMassProcessor * const> InProcessors,const bool bIsGameRuntime=true)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459443)

<a id="sym-1461493"></a>

## FMassProcessorDependencySolver::ResolveDependencies

Source/Runtime/MassEntity/Public/MassProcessorDependencySolver.h, строка 211 · prototype

```
void FMassProcessorDependencySolver::ResolveDependencies(TArray<FMassProcessorOrderInfo> & OutResult,TSharedPtr<FMassEntityManager> EntityManager=nullptr,FResult * InOutOptionalResult=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1461494"></a>

## FMassProcessorDependencySolver::CreateSubGroupNames

Source/Runtime/MassEntity/Public/MassProcessorDependencySolver.h, строка 213 · prototype

```
void FMassProcessorDependencySolver::CreateSubGroupNames(FName InGroupName,TArray<FString> & SubGroupNames)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459445)

<a id="sym-1461495"></a>

## FMassProcessorDependencySolver::IsResultUpToDate

Source/Runtime/MassEntity/Public/MassProcessorDependencySolver.h, строка 216 · prototype

```
bool FMassProcessorDependencySolver::IsResultUpToDate(const FResult & InResult,TSharedPtr<FMassEntityManager> EntityManager)
```

Комментарий исходника

```
Determines whether the dependency solving that produced InResult will produce different results if run with a given EntityManager
```

<a id="sym-1461496"></a>

## FMassProcessorDependencySolver::IsSolvingForSingleThread

Source/Runtime/MassEntity/Public/MassProcessorDependencySolver.h, строка 218 · function

```
bool FMassProcessorDependencySolver::IsSolvingForSingleThread() const
```

AST · строки 218–221

```
220 Возвращает bSingleThreadTarget
```

<a id="sym-1461497"></a>

## FMassProcessorDependencySolver::PerformSolverStep

Source/Runtime/MassEntity/Public/MassProcessorDependencySolver.h, строка 232 · prototype

```
bool FMassProcessorDependencySolver::PerformSolverStep(FResourceUsage & ResourceUsage,TArray<int32> & InOutIndicesRemaining,TArray<int32> & OutNodeIndices)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459444)

Комментарий исходника

```
Traverses InOutIndicesRemaining in search of the first RootNode's node that has no dependencies left. Once found 
the node's index gets added to OutNodeIndices, removed from dependency lists from all other nodes and the function 
quits.
@return 'true' if a dependency-less node has been found and added to OutNodeIndices; 'false' otherwise.
```

<a id="sym-1461498"></a>

## FMassProcessorDependencySolver::CreateNodes

Source/Runtime/MassEntity/Public/MassProcessorDependencySolver.h, строка 234 · prototype

```
int32 FMassProcessorDependencySolver::CreateNodes(UMassProcessor & Processor)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459446)

<a id="sym-1461499"></a>

## FMassProcessorDependencySolver::BuildDependencies

Source/Runtime/MassEntity/Public/MassProcessorDependencySolver.h, строка 235 · prototype

```
void FMassProcessorDependencySolver::BuildDependencies()
```

[Разбор связанной реализации](symbols-1460.md#sym-1459447)

<a id="sym-1461500"></a>

## FMassProcessorDependencySolver::Solve

Source/Runtime/MassEntity/Public/MassProcessorDependencySolver.h, строка 236 · prototype

```
void FMassProcessorDependencySolver::Solve(TArray<FMassProcessorOrderInfo> & OutResult)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459449)

<a id="sym-1461501"></a>

## FMassProcessorDependencySolver::LogNode

Source/Runtime/MassEntity/Public/MassProcessorDependencySolver.h, строка 237 · prototype

```
void FMassProcessorDependencySolver::LogNode(const FNode & Node,int Indent=0)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459448)

<a id="sym-1461502"></a>

## FMassProcessorDependencySolver::GatherSubsystemInformation

Source/Runtime/MassEntity/Public/MassProcessorDependencySolver.h, строка 240 · prototype

```
void FMassProcessorDependencySolver::GatherSubsystemInformation(const UE::Mass::FTypeManager & TypeManager)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459454)

Комментарий исходника

```
Finds out which subsystems handle multithreaded RW operations, and caches the result in MultiThreadedSystemsBitSet
```

<a id="sym-1461503"></a>

## UE::Mass::FQueryDefinitionBase::ConfigureQuery

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 19 · prototype

```
void UE::Mass::FQueryDefinitionBase::ConfigureQuery(FMassEntityQuery & EntityQuery,FMassSubsystemRequirements & ProcessorRequirements)
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1461504"></a>

## UE::Mass::FQueryDefinitionBase::SetupForExecute

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 20 · prototype

```
void UE::Mass::FQueryDefinitionBase::SetupForExecute(FMassExecutionContext & Context)
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1461505"></a>

## UE::Mass::FQueryExecutor::CreateQuery

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 29 · function

```
TSharedPtr<T> UE::Mass::FQueryExecutor::CreateQuery(FMassEntityQuery & InQuery,UObject * InLogOwner=nullptr)
```

AST · строки 29–41

```
31 Объявляет — TSharedPtr<T> Query = MakeShared<T>();
32 Записывает в Query->BoundQuery значение &InQuery
33 Записывает в Query->LogOwner значение InLogOwner
35 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
36   Записывает в Query->DebugSize значение sizeof(T)
37   Вызывает Query->ValidateAccessors()
40 Возвращает Query
```

<a id="sym-1461506"></a>

## UE::Mass::FQueryExecutor::FQueryExecutor

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 48 · prototype

```
UE_API UE::Mass::FQueryExecutor::FQueryExecutor(FMassEntityQuery & InQuery,UObject * InLogOwner=nullptr)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459455)

<a id="sym-1461507"></a>

## UE::Mass::FQueryExecutor::~FQueryExecutor

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 49 · prototype

```
UE::Mass::FQueryExecutor::~FQueryExecutor()
```

Явное объявление · строки 49–49

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1461508"></a>

## UE::Mass::FQueryExecutor::Execute

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 52 · prototype

```
void UE::Mass::FQueryExecutor::Execute(FMassExecutionContext & Context)
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1461509"></a>

## UE::Mass::FQueryExecutor::GetLogOwner

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 56 · function

```
UObject * UE::Mass::FQueryExecutor::GetLogOwner()
```

Возвращает результат LogOwner.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–59

```
58 Возвращает LogOwner.Get()
```

<a id="sym-1461510"></a>

## UE::Mass::FQueryExecutor::ForEachEntityChunk

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 62 · function

```
void UE::Mass::FQueryExecutor::ForEachEntityChunk(FMassExecutionContext & ExecutionContext,TAccessors & Accessors,const TFunc && ExecuteFunction)
```

AST · строки 62–72

```
64 Вызывает BoundQuery->ForEachEntityChunk(ExecutionContext, [&Accessors, &ExecuteFunction](FMassExecutionContext& Context) { Accessors.AccessorTuple.ApplyBefore([&Context](auto&... Accessor) { (Accessor.SetupForChunk(Context), ...); }); ExecuteFunction(Context, Accessors); })
```

<a id="sym-1461511"></a>

## UE::Mass::FQueryExecutor::ForEachEntityChunk::__anonf40a76550102

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 65 · function

```
UE::Mass::FQueryExecutor::ForEachEntityChunk::__anonf40a76550102(FMassExecutionContext& Context)
```

Лямбда AST · строки 65–71

```
64 Захват лямбды — [&Accessors, &ExecuteFunction]
66 Вызывает Accessors.AccessorTuple.ApplyBefore([&Context](auto&... Accessor) { (Accessor.SetupForChunk(Context), ...); })
70 Вызывает ExecuteFunction(Context, Accessors)
```

<a id="sym-1461512"></a>

## UE::Mass::FQueryExecutor::ForEachEntityChunk::__anonf40a76550102::__anonf40a76550202

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 67 · function

```
UE::Mass::FQueryExecutor::ForEachEntityChunk::__anonf40a76550102::__anonf40a76550202(auto&... Accessor)
```

Лямбда AST · строки 67–69

```
66 Захват лямбды — [&Context]
68 Операция — (Accessor.SetupForChunk(Context), ...)
```

<a id="sym-1461513"></a>

## UE::Mass::FQueryExecutor::ParallelForEachEntityChunk

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 75 · function

```
void UE::Mass::FQueryExecutor::ParallelForEachEntityChunk(FMassExecutionContext & ExecutionContext,const TAccessors & Accessors,const TFunc && ExecuteFunction)
```

AST · строки 75–88

```
77 Вызывает BoundQuery->ParallelForEachEntityChunk(ExecutionContext, [&Accessors, &ExecuteFunction](FMassExecutionContext& Context) { TAccessors LocalAccessors = TAccessors(Accessors); LocalAccessors.AccessorTuple.ApplyBefore([&Context](auto&... Accessor) { (Accessor.SetupForChunk(Context), ...); }); ExecuteFunction(Context, LocalAccessors); })
```

<a id="sym-1461514"></a>

## UE::Mass::FQueryExecutor::ParallelForEachEntityChunk::__anonf40a76550302

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 78 · function

```
UE::Mass::FQueryExecutor::ParallelForEachEntityChunk::__anonf40a76550302(FMassExecutionContext& Context)
```

Лямбда AST · строки 78–87

```
77 Захват лямбды — [&Accessors, &ExecuteFunction]
79 Объявляет — TAccessors LocalAccessors = TAccessors(Accessors);
81 Вызывает LocalAccessors.AccessorTuple.ApplyBefore([&Context](auto&... Accessor) { (Accessor.SetupForChunk(Context), ...); })
86 Вызывает ExecuteFunction(Context, LocalAccessors)
```

<a id="sym-1461515"></a>

## UE::Mass::FQueryExecutor::ParallelForEachEntityChunk::__anonf40a76550302::__anonf40a76550402

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 82 · function

```
UE::Mass::FQueryExecutor::ParallelForEachEntityChunk::__anonf40a76550302::__anonf40a76550402(auto&... Accessor)
```

Лямбда AST · строки 82–84

```
81 Захват лямбды — [&Context]
83 Операция — (Accessor.SetupForChunk(Context), ...)
```

<a id="sym-1461516"></a>

## UE::Mass::FQueryExecutor::ForEachEntity

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 91 · function

```
void UE::Mass::FQueryExecutor::ForEachEntity(FMassExecutionContext & ExecutionContext,TAccessors & Accessors,const TFunc && ExecuteFunction)
```

AST · строки 91–105

```
93 Вызывает BoundQuery->ForEachEntityChunk(ExecutionContext, [&Accessors, &ExecuteFunction](FMassExecutionContext& Context) { Accessors.AccessorTuple.ApplyBefore([&Context](auto&... Accessor) { (Accessor.SetupForChunk(Context), ...); }); for (uint32 EntityIndex : Context.CreateEntityIterator()) { ExecuteFunction(Context, Accessors, EntityIndex); } })
```

<a id="sym-1461517"></a>

## UE::Mass::FQueryExecutor::ForEachEntity::__anonf40a76550502

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 94 · function

```
UE::Mass::FQueryExecutor::ForEachEntity::__anonf40a76550502(FMassExecutionContext& Context)
```

Лямбда AST · строки 94–104

```
93 Захват лямбды — [&Accessors, &ExecuteFunction]
95 Вызывает Accessors.AccessorTuple.ApplyBefore([&Context](auto&... Accessor) { (Accessor.SetupForChunk(Context), ...); })
100 Перебор — for (uint32 EntityIndex : Context.CreateEntityIterator())
102   Вызывает ExecuteFunction(Context, Accessors, EntityIndex)
```

<a id="sym-1461518"></a>

## UE::Mass::FQueryExecutor::ForEachEntity::__anonf40a76550502::__anonf40a76550602

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 96 · function

```
UE::Mass::FQueryExecutor::ForEachEntity::__anonf40a76550502::__anonf40a76550602(auto&... Accessor)
```

Лямбда AST · строки 96–98

```
95 Захват лямбды — [&Context]
97 Операция — (Accessor.SetupForChunk(Context), ...)
```

<a id="sym-1461519"></a>

## UE::Mass::FQueryExecutor::ParallelForEachEntity

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 108 · function

```
void UE::Mass::FQueryExecutor::ParallelForEachEntity(FMassExecutionContext & ExecutionContext,TAccessors & Accessors,const TFunc && ExecuteFunction)
```

AST · строки 108–123

```
110 Вызывает BoundQuery->ParallelForEachEntityChunk(ExecutionContext, [&Accessors, &ExecuteFunction](FMassExecutionContext& Context) { TAccessors LocalAccessors = TAccessors(Accessors); LocalAccessors.AccessorTuple.ApplyBefore([&Context](auto&... Accessor) { (Accessor.SetupForChunk(Context), ...); }); for (uint32 EntityIndex : Context.CreateEntityIterator()) { ExecuteFunction(Context, LocalAccessors, EntityIndex); } })
```

<a id="sym-1461520"></a>

## UE::Mass::FQueryExecutor::ParallelForEachEntity::__anonf40a76550702

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 111 · function

```
UE::Mass::FQueryExecutor::ParallelForEachEntity::__anonf40a76550702(FMassExecutionContext& Context)
```

Лямбда AST · строки 111–122

```
110 Захват лямбды — [&Accessors, &ExecuteFunction]
112 Объявляет — TAccessors LocalAccessors = TAccessors(Accessors);
113 Вызывает LocalAccessors.AccessorTuple.ApplyBefore([&Context](auto&... Accessor) { (Accessor.SetupForChunk(Context), ...); })
118 Перебор — for (uint32 EntityIndex : Context.CreateEntityIterator())
120   Вызывает ExecuteFunction(Context, LocalAccessors, EntityIndex)
```

<a id="sym-1461521"></a>

## UE::Mass::FQueryExecutor::ParallelForEachEntity::__anonf40a76550702::__anonf40a76550802

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 114 · function

```
UE::Mass::FQueryExecutor::ParallelForEachEntity::__anonf40a76550702::__anonf40a76550802(auto&... Accessor)
```

Лямбда AST · строки 114–116

```
113 Захват лямбды — [&Context]
115 Операция — (Accessor.SetupForChunk(Context), ...)
```

<a id="sym-1461522"></a>

## UE::Mass::FQueryExecutor::FQueryExecutor

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 125 · prototype

```
UE_API UE::Mass::FQueryExecutor::FQueryExecutor()
```

[Разбор связанной реализации](symbols-1460.md#sym-1459456)

<a id="sym-1461523"></a>

## UE::Mass::FQueryExecutor::ConfigureQuery

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 129 · prototype

```
UE_API void UE::Mass::FQueryExecutor::ConfigureQuery(FMassSubsystemRequirements & ProcessorRequirements)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459458)

<a id="sym-1461524"></a>

## UE::Mass::FQueryExecutor::CallExecute

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 130 · prototype

```
UE_API void UE::Mass::FQueryExecutor::CallExecute(FMassExecutionContext & Context)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459457)

<a id="sym-1461525"></a>

## UE::Mass::FQueryExecutor::ValidateAccessors

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 139 · prototype

```
UE_API void UE::Mass::FQueryExecutor::ValidateAccessors()
```

[Разбор связанной реализации](symbols-1460.md#sym-1459459)

<a id="sym-1461526"></a>

## UE::Mass::GetIndexRecursive

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 152 · function

```
auto UE::Mass::GetIndexRecursive()
```

AST · строки 152–163

```
154 Если (std::is_same<T, typename U::FragmentType>::value)
156   Возвращает 0
158 Иначе
160   Операция — static_assert(sizeof...(Us) > 0, "Type not found in accessor collection.");
161   Возвращает 1 + GetIndexRecursive<T, Us...>()
```

<a id="sym-1461527"></a>

## UE::Mass::GetAccessorIndex

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 166 · function

```
auto UE::Mass::GetAccessorIndex()
```

AST · строки 166–170

```
168 Операция — static_assert(IsUnique<U, Us...>, "An accessor collection must only contain a single instance of each fragment/subsystem/tag type.");
169 Возвращает GetIndexRecursive<T, U, Us...>()
```

<a id="sym-1461528"></a>

## UE::Mass::FQueryDefinition::FQueryDefinition

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 179 · function

```
UE::Mass::FQueryDefinition::FQueryDefinition(FQueryExecutor & Owner)
```

Выполняет присваивание Owner.AccessorsPtr из this. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 179–182

```
181 Записывает в Owner.AccessorsPtr значение this
```

<a id="sym-1461529"></a>

## UE::Mass::FQueryDefinition::ConfigureQuery

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 186 · function

```
void UE::Mass::FQueryDefinition::ConfigureQuery(FMassEntityQuery & EntityQuery,FMassSubsystemRequirements & ProcessorRequirements)
```

AST · строки 186–193

```
188 Вызывает AccessorTuple.ApplyBefore([&EntityQuery, &ProcessorRequirements](auto&... Accessor) { (Accessor.ConfigureQuery(EntityQuery, ProcessorRequirements), ...); })
```

<a id="sym-1461530"></a>

## UE::Mass::FQueryDefinition::ConfigureQuery::__anonf40a76550902

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 189 · function

```
UE::Mass::FQueryDefinition::ConfigureQuery::__anonf40a76550902(auto&... Accessor)
```

Лямбда AST · строки 189–191

```
188 Захват лямбды — [&EntityQuery, &ProcessorRequirements]
190 Операция — (Accessor.ConfigureQuery(EntityQuery, ProcessorRequirements), ...)
```

<a id="sym-1461531"></a>

## UE::Mass::FQueryDefinition::SetupForExecute

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 195 · function

```
void UE::Mass::FQueryDefinition::SetupForExecute(FMassExecutionContext & Context)
```

AST · строки 195–201

```
197 Вызывает AccessorTuple.ApplyBefore([&Context](auto&... Accessor) { (Accessor.SetupForExecute(Context), ...); })
```

<a id="sym-1461532"></a>

## UE::Mass::FQueryDefinition::SetupForExecute::__anonf40a76550a02

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 198 · function

```
UE::Mass::FQueryDefinition::SetupForExecute::__anonf40a76550a02(auto&... Accessor)
```

Лямбда AST · строки 198–200

```
197 Захват лямбды — [&Context]
199 Операция — (Accessor.SetupForExecute(Context), ...)
```

<a id="sym-1461533"></a>

## UE::Mass::FQueryDefinition::SetupForChunk

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 203 · function

```
void UE::Mass::FQueryDefinition::SetupForChunk(FMassExecutionContext & Context)
```

AST · строки 203–209

```
205 Вызывает AccessorTuple.ApplyBefore([&Context](auto&... Accessor) { (Accessor.SetupForChunk(Context), ...); })
```

<a id="sym-1461534"></a>

## UE::Mass::FQueryDefinition::SetupForChunk::__anonf40a76550b02

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 206 · function

```
UE::Mass::FQueryDefinition::SetupForChunk::__anonf40a76550b02(auto&... Accessor)
```

Лямбда AST · строки 206–208

```
205 Захват лямбды — [&Context]
207 Операция — (Accessor.SetupForChunk(Context), ...)
```

<a id="sym-1461535"></a>

## UE::Mass::FQueryDefinition::Get

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 212 · function

```
auto & UE::Mass::FQueryDefinition::Get()
```

Границы Ctags · строки 212–216

```
214 Объявляет — constexpr std::size_t Index = GetAccessorIndex<TFragment, Accessors...>();
215 Возвращает AccessorTuple.template Get<Index>().Get()
```

<a id="sym-1461536"></a>

## UE::Mass::FMutableFragmentAccess::FMutableFragmentAccess

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 227 · prototype

```
UE::Mass::FMutableFragmentAccess::FMutableFragmentAccess()
```

Явное объявление · строки 227–227

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1461537"></a>

## UE::Mass::FMutableFragmentAccess::Get

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 229 · function

```
TArrayView<TFragment> & UE::Mass::FMutableFragmentAccess::Get()
```

Границы Ctags · строки 229–232

```
231 Возвращает View
```

<a id="sym-1461538"></a>

## UE::Mass::FMutableFragmentAccess::operator []

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 234 · function

```
TFragment & UE::Mass::FMutableFragmentAccess::operator [](int32 Index)
```

Возвращает результат индексирования View значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа View.

Границы Ctags · строки 234–237

```
236 Возвращает View[Index]
```

<a id="sym-1461539"></a>

## UE::Mass::FMutableFragmentAccess::ConfigureQuery

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 239 · function

```
void UE::Mass::FMutableFragmentAccess::ConfigureQuery(FMassEntityQuery & EntityQuery,FMassSubsystemRequirements & ProcessorRequirements)
```

AST · строки 239–242

```
241 Вызывает EntityQuery.AddRequirement<TFragment>(EMassFragmentAccess::ReadWrite)
```

<a id="sym-1461540"></a>

## UE::Mass::FMutableFragmentAccess::SetupForExecute

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 244 · function

```
void UE::Mass::FMutableFragmentAccess::SetupForExecute(FMassExecutionContext & Context)
```

AST · строки 244–246

```
245 Пустое тело функции.
```

<a id="sym-1461541"></a>

## UE::Mass::FMutableFragmentAccess::SetupForChunk

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 248 · function

```
void UE::Mass::FMutableFragmentAccess::SetupForChunk(FMassExecutionContext & Context)
```

AST · строки 248–251

```
250 Записывает в View значение Context.GetMutableFragmentView<TFragment>()
```

<a id="sym-1461542"></a>

## UE::Mass::FConstFragmentAccess::FConstFragmentAccess

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 264 · prototype

```
UE::Mass::FConstFragmentAccess::FConstFragmentAccess()
```

Явное объявление · строки 264–264

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1461543"></a>

## UE::Mass::FConstFragmentAccess::Get

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 266 · function

```
const TConstArrayView<TFragment> & UE::Mass::FConstFragmentAccess::Get() const
```

Границы Ctags · строки 266–269

```
268 Возвращает View
```

<a id="sym-1461544"></a>

## UE::Mass::FConstFragmentAccess::operator []

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 271 · function

```
const TFragment & UE::Mass::FConstFragmentAccess::operator [](int32 Index) const
```

Возвращает результат индексирования View значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа View.

Границы Ctags · строки 271–274

```
273 Возвращает View[Index]
```

<a id="sym-1461545"></a>

## UE::Mass::FConstFragmentAccess::ConfigureQuery

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 276 · function

```
void UE::Mass::FConstFragmentAccess::ConfigureQuery(FMassEntityQuery & EntityQuery,FMassSubsystemRequirements & ProcessorRequirements) const
```

AST · строки 276–279

```
278 Вызывает EntityQuery.AddRequirement<TFragment>(EMassFragmentAccess::ReadOnly)
```

<a id="sym-1461546"></a>

## UE::Mass::FConstFragmentAccess::SetupForExecute

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 281 · function

```
void UE::Mass::FConstFragmentAccess::SetupForExecute(FMassExecutionContext & Context)
```

AST · строки 281–283

```
282 Пустое тело функции.
```

<a id="sym-1461547"></a>

## UE::Mass::FConstFragmentAccess::SetupForChunk

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 285 · function

```
void UE::Mass::FConstFragmentAccess::SetupForChunk(FMassExecutionContext & Context)
```

AST · строки 285–288

```
287 Записывает в View значение Context.GetFragmentView<TFragment>()
```

<a id="sym-1461548"></a>

## UE::Mass::FMutableOptionalFragmentAccess::FMutableOptionalFragmentAccess

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 301 · prototype

```
UE::Mass::FMutableOptionalFragmentAccess::FMutableOptionalFragmentAccess()
```

Явное объявление · строки 301–301

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1461549"></a>

## UE::Mass::FMutableOptionalFragmentAccess::Get

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 303 · function

```
TArrayView<TFragment> & UE::Mass::FMutableOptionalFragmentAccess::Get()
```

Границы Ctags · строки 303–306

```
305 Возвращает View
```

<a id="sym-1461550"></a>

## UE::Mass::FMutableOptionalFragmentAccess::operator []

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 308 · function

```
TFragment & UE::Mass::FMutableOptionalFragmentAccess::operator [](int32 Index)
```

Возвращает результат индексирования View значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа View.

Границы Ctags · строки 308–311

```
310 Возвращает View[Index]
```

<a id="sym-1461551"></a>

## UE::Mass::FMutableOptionalFragmentAccess::Num

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 313 · function

```
int32 UE::Mass::FMutableOptionalFragmentAccess::Num() const
```

Возвращает результат View.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 313–316

```
315 Возвращает View.Num()
```

<a id="sym-1461552"></a>

## UE::Mass::FMutableOptionalFragmentAccess::operator bool

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 318 · function

```
UE::Mass::FMutableOptionalFragmentAccess::operator bool() const
```

Границы Ctags · строки 318–321

```
320 Возвращает View.Num() > 0
```

<a id="sym-1461553"></a>

## UE::Mass::FMutableOptionalFragmentAccess::ConfigureQuery

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 323 · function

```
void UE::Mass::FMutableOptionalFragmentAccess::ConfigureQuery(FMassEntityQuery & EntityQuery,FMassSubsystemRequirements & ProcessorRequirements) const
```

AST · строки 323–326

```
325 Вызывает EntityQuery.AddRequirement<TFragment>(EMassFragmentAccess::ReadWrite, EMassFragmentPresence::Optional)
```

<a id="sym-1461554"></a>

## UE::Mass::FMutableOptionalFragmentAccess::SetupForExecute

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 328 · function

```
void UE::Mass::FMutableOptionalFragmentAccess::SetupForExecute(FMassExecutionContext & Context)
```

AST · строки 328–330

```
329 Пустое тело функции.
```

<a id="sym-1461555"></a>

## UE::Mass::FMutableOptionalFragmentAccess::SetupForChunk

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 332 · function

```
void UE::Mass::FMutableOptionalFragmentAccess::SetupForChunk(FMassExecutionContext & Context)
```

AST · строки 332–335

```
334 Записывает в View значение Context.GetMutableFragmentView<TFragment>()
```

<a id="sym-1461556"></a>

## UE::Mass::FConstOptionalFragmentAccess::FConstOptionalFragmentAccess

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 348 · prototype

```
UE::Mass::FConstOptionalFragmentAccess::FConstOptionalFragmentAccess()
```

Явное объявление · строки 348–348

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1461557"></a>

## UE::Mass::FConstOptionalFragmentAccess::Get

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 350 · function

```
const TConstArrayView<TFragment> & UE::Mass::FConstOptionalFragmentAccess::Get() const
```

Границы Ctags · строки 350–353

```
352 Возвращает View
```

<a id="sym-1461558"></a>

## UE::Mass::FConstOptionalFragmentAccess::operator []

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 355 · function

```
const TFragment & UE::Mass::FConstOptionalFragmentAccess::operator [](int32 Index) const
```

Возвращает результат индексирования View значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа View.

Границы Ctags · строки 355–358

```
357 Возвращает View[Index]
```

<a id="sym-1461559"></a>

## UE::Mass::FConstOptionalFragmentAccess::Num

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 360 · function

```
int32 UE::Mass::FConstOptionalFragmentAccess::Num() const
```

Возвращает результат View.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 360–363

```
362 Возвращает View.Num()
```

<a id="sym-1461560"></a>

## UE::Mass::FConstOptionalFragmentAccess::operator bool

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 365 · function

```
UE::Mass::FConstOptionalFragmentAccess::operator bool() const
```

Границы Ctags · строки 365–368

```
367 Возвращает View.Num() > 0
```

<a id="sym-1461561"></a>

## UE::Mass::FConstOptionalFragmentAccess::ConfigureQuery

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 370 · function

```
void UE::Mass::FConstOptionalFragmentAccess::ConfigureQuery(FMassEntityQuery & EntityQuery,FMassSubsystemRequirements & ProcessorRequirements) const
```

AST · строки 370–373

```
372 Вызывает EntityQuery.AddRequirement<TFragment>(EMassFragmentAccess::ReadOnly, EMassFragmentPresence::Optional)
```

<a id="sym-1461562"></a>

## UE::Mass::FConstOptionalFragmentAccess::SetupForExecute

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 375 · function

```
void UE::Mass::FConstOptionalFragmentAccess::SetupForExecute(FMassExecutionContext & Context)
```

AST · строки 375–377

```
376 Пустое тело функции.
```

<a id="sym-1461563"></a>

## UE::Mass::FConstOptionalFragmentAccess::SetupForChunk

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 379 · function

```
void UE::Mass::FConstOptionalFragmentAccess::SetupForChunk(FMassExecutionContext & Context)
```

AST · строки 379–382

```
381 Записывает в View значение Context.GetFragmentView<TFragment>()
```

<a id="sym-1461564"></a>

## UE::Mass::FMassTagRequired::FMassTagRequired

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 395 · prototype

```
UE::Mass::FMassTagRequired::FMassTagRequired()
```

Явное объявление · строки 395–395

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1461565"></a>

## UE::Mass::FMassTagRequired::ConfigureQuery

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 397 · function

```
void UE::Mass::FMassTagRequired::ConfigureQuery(FMassEntityQuery & EntityQuery,FMassSubsystemRequirements & ProcessorRequirements) const
```

AST · строки 397–400

```
399 Вызывает EntityQuery.AddTagRequirement<TTag>(EMassFragmentPresence::All)
```

<a id="sym-1461566"></a>

## UE::Mass::FMassTagRequired::SetupForExecute

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 402 · function

```
void UE::Mass::FMassTagRequired::SetupForExecute(FMassExecutionContext & Context)
```

AST · строки 402–404

```
403 Пустое тело функции.
```

<a id="sym-1461567"></a>

## UE::Mass::FMassTagRequired::SetupForChunk

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 406 · function

```
void UE::Mass::FMassTagRequired::SetupForChunk(FMassExecutionContext & Context)
```

AST · строки 406–408

```
407 Пустое тело функции.
```

<a id="sym-1461568"></a>

## UE::Mass::FMassTagBlocked::ConfigureQuery

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 416 · function

```
void UE::Mass::FMassTagBlocked::ConfigureQuery(FMassEntityQuery & EntityQuery,FMassSubsystemRequirements & ProcessorRequirements) const
```

AST · строки 416–419

```
418 Вызывает EntityQuery.AddTagRequirement<TFragment>(EMassFragmentPresence::None)
```

<a id="sym-1461569"></a>

## UE::Mass::FMassTagBlocked::SetupForExecute

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 421 · function

```
void UE::Mass::FMassTagBlocked::SetupForExecute(FMassExecutionContext & Context)
```

AST · строки 421–423

```
422 Пустое тело функции.
```

<a id="sym-1461570"></a>

## UE::Mass::FMassTagBlocked::SetupForChunk

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 425 · function

```
void UE::Mass::FMassTagBlocked::SetupForChunk(FMassExecutionContext & Context)
```

AST · строки 425–427

```
426 Пустое тело функции.
```

<a id="sym-1461571"></a>

## UE::Mass::FMutableSharedFragmentAccess::FMutableSharedFragmentAccess

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 438 · prototype

```
UE::Mass::FMutableSharedFragmentAccess::FMutableSharedFragmentAccess()
```

Явное объявление · строки 438–438

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1461572"></a>

## UE::Mass::FMutableSharedFragmentAccess::Get

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 440 · function

```
TFragment & UE::Mass::FMutableSharedFragmentAccess::Get() const
```

Границы Ctags · строки 440–444

```
442 Вызывает check(Fragment)
443 Возвращает *Fragment
```

<a id="sym-1461573"></a>

## UE::Mass::FMutableSharedFragmentAccess::operator *

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 446 · function

```
TFragment & UE::Mass::FMutableSharedFragmentAccess::operator *() const
```

Границы Ctags · строки 446–450

```
448 Вызывает check(Fragment)
449 Возвращает *Fragment
```

<a id="sym-1461574"></a>

## UE::Mass::FMutableSharedFragmentAccess::operator ->

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 452 · function

```
TFragment * UE::Mass::FMutableSharedFragmentAccess::operator ->() const
```

AST · строки 452–455

```
454 Возвращает Fragment
```

<a id="sym-1461575"></a>

## UE::Mass::FMutableSharedFragmentAccess::ConfigureQuery

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 457 · function

```
void UE::Mass::FMutableSharedFragmentAccess::ConfigureQuery(FMassEntityQuery & EntityQuery,FMassSubsystemRequirements & ProcessorRequirements) const
```

AST · строки 457–460

```
459 Вызывает EntityQuery.AddSharedRequirement<TFragment>(EMassFragmentAccess::ReadWrite)
```

<a id="sym-1461576"></a>

## UE::Mass::FMutableSharedFragmentAccess::SetupForExecute

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 462 · function

```
void UE::Mass::FMutableSharedFragmentAccess::SetupForExecute(FMassExecutionContext & Context)
```

AST · строки 462–464

```
463 Пустое тело функции.
```

<a id="sym-1461577"></a>

## UE::Mass::FMutableSharedFragmentAccess::SetupForChunk

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 466 · function

```
void UE::Mass::FMutableSharedFragmentAccess::SetupForChunk(FMassExecutionContext & Context)
```

AST · строки 466–469

```
468 Записывает в Fragment значение &(Context.GetMutableSharedFragment<TFragment>())
```

<a id="sym-1461578"></a>

## UE::Mass::FConstSharedFragmentAccess::FConstSharedFragmentAccess

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 482 · prototype

```
UE::Mass::FConstSharedFragmentAccess::FConstSharedFragmentAccess()
```

Явное объявление · строки 482–482

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1461579"></a>

## UE::Mass::FConstSharedFragmentAccess::Get

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 484 · function

```
const TFragment & UE::Mass::FConstSharedFragmentAccess::Get() const
```

Границы Ctags · строки 484–488

```
486 Вызывает check(Fragment)
487 Возвращает *Fragment
```

<a id="sym-1461580"></a>

## UE::Mass::FConstSharedFragmentAccess::operator *

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 490 · function

```
const TFragment & UE::Mass::FConstSharedFragmentAccess::operator *() const
```

Границы Ctags · строки 490–494

```
492 Вызывает check(Fragment)
493 Возвращает *Fragment
```

<a id="sym-1461581"></a>

## UE::Mass::FConstSharedFragmentAccess::operator ->

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 496 · function

```
const TFragment * UE::Mass::FConstSharedFragmentAccess::operator ->() const
```

AST · строки 496–499

```
498 Возвращает Fragment
```

<a id="sym-1461582"></a>

## UE::Mass::FConstSharedFragmentAccess::ConfigureQuery

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 501 · function

```
void UE::Mass::FConstSharedFragmentAccess::ConfigureQuery(FMassEntityQuery & EntityQuery,FMassSubsystemRequirements & ProcessorRequirements) const
```

AST · строки 501–504

```
503 Вызывает EntityQuery.AddConstSharedRequirement<TFragment>()
```

<a id="sym-1461583"></a>

## UE::Mass::FConstSharedFragmentAccess::SetupForExecute

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 506 · function

```
void UE::Mass::FConstSharedFragmentAccess::SetupForExecute(FMassExecutionContext & Context)
```

AST · строки 506–508

```
507 Пустое тело функции.
```

<a id="sym-1461584"></a>

## UE::Mass::FConstSharedFragmentAccess::SetupForChunk

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 510 · function

```
void UE::Mass::FConstSharedFragmentAccess::SetupForChunk(FMassExecutionContext & Context)
```

AST · строки 510–513

```
512 Записывает в Fragment значение &Context.GetConstSharedFragment<TFragment>()
```

<a id="sym-1461585"></a>

## UE::Mass::FMutableChunkFragmentAccess::FMutableChunkFragmentAccess

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 526 · prototype

```
UE::Mass::FMutableChunkFragmentAccess::FMutableChunkFragmentAccess()
```

Явное объявление · строки 526–526

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1461586"></a>

## UE::Mass::FMutableChunkFragmentAccess::Get

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 528 · function

```
TFragment & UE::Mass::FMutableChunkFragmentAccess::Get() const
```

Границы Ctags · строки 528–532

```
530 Вызывает check(Fragment)
531 Возвращает *Fragment
```

<a id="sym-1461587"></a>

## UE::Mass::FMutableChunkFragmentAccess::operator *

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 534 · function

```
TFragment & UE::Mass::FMutableChunkFragmentAccess::operator *() const
```

Границы Ctags · строки 534–538

```
536 Вызывает check(Fragment)
537 Возвращает *Fragment
```

<a id="sym-1461588"></a>

## UE::Mass::FMutableChunkFragmentAccess::operator ->

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 540 · function

```
TFragment * UE::Mass::FMutableChunkFragmentAccess::operator ->() const
```

AST · строки 540–543

```
542 Возвращает Fragment
```

<a id="sym-1461589"></a>

## UE::Mass::FMutableChunkFragmentAccess::ConfigureQuery

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 545 · function

```
void UE::Mass::FMutableChunkFragmentAccess::ConfigureQuery(FMassEntityQuery & EntityQuery,FMassSubsystemRequirements & ProcessorRequirements) const
```

AST · строки 545–548

```
547 Вызывает EntityQuery.AddChunkRequirement<TFragment>(EMassFragmentAccess::ReadWrite, EMassFragmentPresence::All)
```

<a id="sym-1461590"></a>

## UE::Mass::FMutableChunkFragmentAccess::SetupForExecute

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 550 · function

```
void UE::Mass::FMutableChunkFragmentAccess::SetupForExecute(FMassExecutionContext & Context)
```

AST · строки 550–552

```
551 Пустое тело функции.
```

<a id="sym-1461591"></a>

## UE::Mass::FMutableChunkFragmentAccess::SetupForChunk

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 554 · function

```
void UE::Mass::FMutableChunkFragmentAccess::SetupForChunk(FMassExecutionContext & Context)
```

AST · строки 554–557

```
556 Записывает в Fragment значение Context.GetMutableChunkFragmentPtr<TFragment>()
```

<a id="sym-1461592"></a>

## UE::Mass::FConstChunkFragmentAccess::FConstChunkFragmentAccess

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 570 · prototype

```
UE::Mass::FConstChunkFragmentAccess::FConstChunkFragmentAccess()
```

Явное объявление · строки 570–570

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1461593"></a>

## UE::Mass::FConstChunkFragmentAccess::Get

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 572 · function

```
const TFragment & UE::Mass::FConstChunkFragmentAccess::Get() const
```

Границы Ctags · строки 572–576

```
574 Вызывает check(Fragment)
575 Возвращает *Fragment
```

<a id="sym-1461594"></a>

## UE::Mass::FConstChunkFragmentAccess::operator *

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 578 · function

```
const TFragment & UE::Mass::FConstChunkFragmentAccess::operator *() const
```

Границы Ctags · строки 578–582

```
580 Вызывает check(Fragment)
581 Возвращает *Fragment
```

<a id="sym-1461595"></a>

## UE::Mass::FConstChunkFragmentAccess::operator ->

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 584 · function

```
const TFragment * UE::Mass::FConstChunkFragmentAccess::operator ->() const
```

AST · строки 584–587

```
586 Возвращает Fragment
```

<a id="sym-1461596"></a>

## UE::Mass::FConstChunkFragmentAccess::ConfigureQuery

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 589 · function

```
void UE::Mass::FConstChunkFragmentAccess::ConfigureQuery(FMassEntityQuery & EntityQuery,FMassSubsystemRequirements & ProcessorRequirements) const
```

AST · строки 589–592

```
591 Вызывает EntityQuery.AddChunkRequirement<TFragment>(EMassFragmentAccess::ReadOnly, EMassFragmentPresence::All)
```

<a id="sym-1461597"></a>

## UE::Mass::FConstChunkFragmentAccess::SetupForExecute

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 594 · function

```
void UE::Mass::FConstChunkFragmentAccess::SetupForExecute(FMassExecutionContext & Context)
```

AST · строки 594–596

```
595 Пустое тело функции.
```

<a id="sym-1461598"></a>

## UE::Mass::FConstChunkFragmentAccess::SetupForChunk

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 598 · function

```
void UE::Mass::FConstChunkFragmentAccess::SetupForChunk(FMassExecutionContext & Context)
```

AST · строки 598–601

```
600 Записывает в Fragment значение Context.GetChunkFragmentPtr<TFragment>()
```

<a id="sym-1461599"></a>

## UE::Mass::FMutableOptionalChunkFragmentAccess::FMutableOptionalChunkFragmentAccess

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 614 · prototype

```
UE::Mass::FMutableOptionalChunkFragmentAccess::FMutableOptionalChunkFragmentAccess()
```

Явное объявление · строки 614–614

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1461600"></a>

## UE::Mass::FMutableOptionalChunkFragmentAccess::Get

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 616 · function

```
TFragment * UE::Mass::FMutableOptionalChunkFragmentAccess::Get() const
```

AST · строки 616–620

```
618 Вызывает check(Fragment)
619 Возвращает Fragment
```

<a id="sym-1461601"></a>

## UE::Mass::FMutableOptionalChunkFragmentAccess::operator *

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 622 · function

```
TFragment & UE::Mass::FMutableOptionalChunkFragmentAccess::operator *() const
```

Границы Ctags · строки 622–626

```
624 Вызывает check(Fragment)
625 Возвращает *Fragment
```

<a id="sym-1461602"></a>

## UE::Mass::FMutableOptionalChunkFragmentAccess::operator ->

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 628 · function

```
TFragment * UE::Mass::FMutableOptionalChunkFragmentAccess::operator ->() const
```

AST · строки 628–631

```
630 Возвращает Fragment
```

<a id="sym-1461603"></a>

## UE::Mass::FMutableOptionalChunkFragmentAccess::operator bool

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 633 · function

```
UE::Mass::FMutableOptionalChunkFragmentAccess::operator bool()
```

Результат определяет оператор != для левого операнда Fragment и правого операнда nullptr.

Границы Ctags · строки 633–636

```
635 Возвращает Fragment != nullptr
```

<a id="sym-1461604"></a>

## UE::Mass::FMutableOptionalChunkFragmentAccess::ConfigureQuery

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 638 · function

```
void UE::Mass::FMutableOptionalChunkFragmentAccess::ConfigureQuery(FMassEntityQuery & EntityQuery,FMassSubsystemRequirements & ProcessorRequirements) const
```

AST · строки 638–641

```
640 Вызывает EntityQuery.AddChunkRequirement<TFragment>(EMassFragmentAccess::ReadWrite, EMassFragmentPresence::Optional)
```

<a id="sym-1461605"></a>

## UE::Mass::FMutableOptionalChunkFragmentAccess::SetupForExecute

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 643 · function

```
void UE::Mass::FMutableOptionalChunkFragmentAccess::SetupForExecute(FMassExecutionContext & Context)
```

AST · строки 643–645

```
644 Пустое тело функции.
```

<a id="sym-1461606"></a>

## UE::Mass::FMutableOptionalChunkFragmentAccess::SetupForChunk

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 647 · function

```
void UE::Mass::FMutableOptionalChunkFragmentAccess::SetupForChunk(FMassExecutionContext & Context)
```

AST · строки 647–650

```
649 Записывает в Fragment значение Context.GetMutableChunkFragmentPtr<TFragment>()
```

<a id="sym-1461607"></a>

## UE::Mass::FConstOptionalChunkFragmentAccess::FConstOptionalChunkFragmentAccess

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 663 · prototype

```
UE::Mass::FConstOptionalChunkFragmentAccess::FConstOptionalChunkFragmentAccess()
```

Явное объявление · строки 663–663

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1461608"></a>

## UE::Mass::FConstOptionalChunkFragmentAccess::Get

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 665 · function

```
const TFragment * UE::Mass::FConstOptionalChunkFragmentAccess::Get()
```

AST · строки 665–669

```
667 Вызывает check(Fragment)
668 Возвращает Fragment
```

<a id="sym-1461609"></a>

## UE::Mass::FConstOptionalChunkFragmentAccess::operator *

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 671 · function

```
const TFragment & UE::Mass::FConstOptionalChunkFragmentAccess::operator *() const
```

Границы Ctags · строки 671–675

```
673 Вызывает check(Fragment)
674 Возвращает *Fragment
```

<a id="sym-1461610"></a>

## UE::Mass::FConstOptionalChunkFragmentAccess::operator ->

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 677 · function

```
const TFragment * UE::Mass::FConstOptionalChunkFragmentAccess::operator ->() const
```

AST · строки 677–680

```
679 Возвращает Fragment
```

<a id="sym-1461611"></a>

## UE::Mass::FConstOptionalChunkFragmentAccess::operator bool

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 682 · function

```
UE::Mass::FConstOptionalChunkFragmentAccess::operator bool() const
```

Результат определяет оператор != для левого операнда Fragment и правого операнда nullptr.

Границы Ctags · строки 682–685

```
684 Возвращает Fragment != nullptr
```

<a id="sym-1461612"></a>

## UE::Mass::FConstOptionalChunkFragmentAccess::ConfigureQuery

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 687 · function

```
void UE::Mass::FConstOptionalChunkFragmentAccess::ConfigureQuery(FMassEntityQuery & EntityQuery,FMassSubsystemRequirements & ProcessorRequirements) const
```

AST · строки 687–690

```
689 Вызывает EntityQuery.AddChunkRequirement<TFragment>(EMassFragmentAccess::ReadOnly, EMassFragmentPresence::Optional)
```

<a id="sym-1461613"></a>

## UE::Mass::FConstOptionalChunkFragmentAccess::SetupForExecute

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 692 · function

```
void UE::Mass::FConstOptionalChunkFragmentAccess::SetupForExecute(FMassExecutionContext & Context)
```

AST · строки 692–694

```
693 Пустое тело функции.
```

<a id="sym-1461614"></a>

## UE::Mass::FConstOptionalChunkFragmentAccess::SetupForChunk

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 696 · function

```
void UE::Mass::FConstOptionalChunkFragmentAccess::SetupForChunk(FMassExecutionContext & Context)
```

AST · строки 696–699

```
698 Записывает в Fragment значение Context.GetChunkFragmentPtr<TFragment>()
```

<a id="sym-1461615"></a>

## UE::Mass::FMutableSubsystemAccess::FMutableSubsystemAccess

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 712 · prototype

```
UE::Mass::FMutableSubsystemAccess::FMutableSubsystemAccess()
```

Явное объявление · строки 712–712

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1461616"></a>

## UE::Mass::FMutableSubsystemAccess::Get

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 714 · function

```
TSubsystem & UE::Mass::FMutableSubsystemAccess::Get() const
```

Границы Ctags · строки 714–718

```
716 Вызывает check(Subsystem)
717 Возвращает *Subsystem
```

<a id="sym-1461617"></a>

## UE::Mass::FMutableSubsystemAccess::operator *

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 720 · function

```
TSubsystem & UE::Mass::FMutableSubsystemAccess::operator *() const
```

Границы Ctags · строки 720–724

```
722 Вызывает check(Subsystem)
723 Возвращает *Subsystem
```

<a id="sym-1461618"></a>

## UE::Mass::FMutableSubsystemAccess::operator ->

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 726 · function

```
TSubsystem * UE::Mass::FMutableSubsystemAccess::operator ->() const
```

AST · строки 726–729

```
728 Возвращает Subsystem
```

<a id="sym-1461619"></a>

## UE::Mass::FMutableSubsystemAccess::operator bool

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 731 · function

```
UE::Mass::FMutableSubsystemAccess::operator bool() const
```

Результат определяет оператор != для левого операнда Subsystem и правого операнда nullptr.

Границы Ctags · строки 731–734

```
733 Возвращает Subsystem != nullptr
```

<a id="sym-1461620"></a>

## UE::Mass::FMutableSubsystemAccess::ConfigureQuery

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 736 · function

```
void UE::Mass::FMutableSubsystemAccess::ConfigureQuery(FMassEntityQuery & EntityQuery,FMassSubsystemRequirements & ProcessorRequirements) const
```

AST · строки 736–739

```
738 Вызывает ProcessorRequirements.AddSubsystemRequirement<TSubsystem>(EMassFragmentAccess::ReadWrite)
```

<a id="sym-1461621"></a>

## UE::Mass::FMutableSubsystemAccess::SetupForExecute

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 741 · function

```
void UE::Mass::FMutableSubsystemAccess::SetupForExecute(FMassExecutionContext & Context)
```

AST · строки 741–744

```
743 Записывает в Subsystem значение Context.GetMutableSubsystem<TSubsystem>()
```

<a id="sym-1461622"></a>

## UE::Mass::FMutableSubsystemAccess::SetupForChunk

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 746 · function

```
void UE::Mass::FMutableSubsystemAccess::SetupForChunk(FMassExecutionContext & Context)
```

AST · строки 746–748

```
747 Пустое тело функции.
```

<a id="sym-1461623"></a>

## UE::Mass::FConstSubsystemAccess::FConstSubsystemAccess

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 761 · prototype

```
UE::Mass::FConstSubsystemAccess::FConstSubsystemAccess()
```

Явное объявление · строки 761–761

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1461624"></a>

## UE::Mass::FConstSubsystemAccess::Get

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 763 · function

```
const TSubsystem & UE::Mass::FConstSubsystemAccess::Get() const
```

Границы Ctags · строки 763–767

```
765 Вызывает check(Subsystem)
766 Возвращает *Subsystem
```

<a id="sym-1461625"></a>

## UE::Mass::FConstSubsystemAccess::operator *

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 769 · function

```
const TSubsystem & UE::Mass::FConstSubsystemAccess::operator *() const
```

Границы Ctags · строки 769–773

```
771 Вызывает check(Subsystem)
772 Возвращает *Subsystem
```

<a id="sym-1461626"></a>

## UE::Mass::FConstSubsystemAccess::operator ->

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 775 · function

```
const TSubsystem * UE::Mass::FConstSubsystemAccess::operator ->() const
```

AST · строки 775–778

```
777 Возвращает Subsystem
```

<a id="sym-1461627"></a>

## UE::Mass::FConstSubsystemAccess::operator bool

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 780 · function

```
UE::Mass::FConstSubsystemAccess::operator bool() const
```

Результат определяет оператор != для левого операнда Subsystem и правого операнда nullptr.

Границы Ctags · строки 780–783

```
782 Возвращает Subsystem != nullptr
```

<a id="sym-1461628"></a>

## UE::Mass::FConstSubsystemAccess::ConfigureQuery

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 785 · function

```
void UE::Mass::FConstSubsystemAccess::ConfigureQuery(FMassEntityQuery & EntityQuery,FMassSubsystemRequirements & ProcessorRequirements) const
```

AST · строки 785–788

```
787 Вызывает ProcessorRequirements.AddSubsystemRequirement<TSubsystem>(EMassFragmentAccess::ReadOnly)
```

<a id="sym-1461629"></a>

## UE::Mass::FConstSubsystemAccess::SetupForExecute

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 790 · function

```
void UE::Mass::FConstSubsystemAccess::SetupForExecute(FMassExecutionContext & Context)
```

AST · строки 790–793

```
792 Записывает в Subsystem значение Context.GetSubsystem<TSubsystem>()
```

<a id="sym-1461630"></a>

## UE::Mass::FConstSubsystemAccess::SetupForChunk

Source/Runtime/MassEntity/Public/MassQueryExecutor.h, строка 795 · function

```
void UE::Mass::FConstSubsystemAccess::SetupForChunk(FMassExecutionContext & Context)
```

AST · строки 795–797

```
796 Пустое тело функции.
```

<a id="sym-1461631"></a>

## FMassCommandMakeRelation::FMassCommandMakeRelation

Source/Runtime/MassEntity/Public/MassRelationCommands.h, строка 23 · function

```
FMassCommandMakeRelation::FMassCommandMakeRelation(EMassCommandOperationType OperationType=EMassCommandOperationType::Add DEBUG_NAME_PARAM ("MakeRelation"))
```

AST · строки 23–25

```
24 Инициализирует — : Super(OperationType FORWARD_DEBUG_NAME_PARAM)
25 Пустое тело функции.
```

<a id="sym-1461632"></a>

## FMassCommandMakeRelation::Add

Source/Runtime/MassEntity/Public/MassRelationCommands.h, строка 27 · function

```
void FMassCommandMakeRelation::Add(const FMassEntityHandle ChildEntity,const FMassEntityHandle ParentEntity)
```

AST · строки 27–31

```
29 Вызывает Super::Add(ChildEntity)
30 Вызывает Parents.Add(ParentEntity)
```

<a id="sym-1461633"></a>

## FMassCommandMakeRelation::Add

Source/Runtime/MassEntity/Public/MassRelationCommands.h, строка 33 · function

```
void FMassCommandMakeRelation::Add(TConstArrayView<FMassEntityHandle> ChildEntities,TConstArrayView<FMassEntityHandle> ParentEntities)
```

AST · строки 33–52

```
35 Вызывает ensure(ChildEntities.Num() != 0 && ParentEntities.Num() != 0)
37 Вызывает Super::Add(ChildEntities)
39 Если (ChildEntities.Num() > ParentEntities.Num())
42   Тело цикла — do
44     Вызывает Parents.Append(ParentEntities.GetData(), ParentEntities.Num())
42   Условие продолжения — (Parents.Num() < TargetEntities.Num())
46   Вызывает Parents.SetNum(TargetEntities.Num(), EAllowShrinking::No)
48 Иначе
50   Вызывает Parents.Append(ParentEntities.GetData(), FMath::Min(ParentEntities.Num(), ChildEntities.Num()))
```

<a id="sym-1461634"></a>

## FMassCommandMakeRelation::Reset

Source/Runtime/MassEntity/Public/MassRelationCommands.h, строка 55 · function

```
void FMassCommandMakeRelation::Reset()
```

AST · строки 55–59

```
57 Вызывает Parents.Reset()
58 Вызывает Super::Reset()
```

<a id="sym-1461635"></a>

## FMassCommandMakeRelation::GetAllocatedSize

Source/Runtime/MassEntity/Public/MassRelationCommands.h, строка 61 · function

```
SIZE_T FMassCommandMakeRelation::GetAllocatedSize() const
```

AST · строки 61–64

```
63 Возвращает Super::GetAllocatedSize() + Parents.GetAllocatedSize()
```

<a id="sym-1461636"></a>

## FMassCommandMakeRelation::Run

Source/Runtime/MassEntity/Public/MassRelationCommands.h, строка 66 · function

```
void FMassCommandMakeRelation::Run(FMassEntityManager & EntityManager)
```

AST · строки 66–70

```
68 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FMassCommandMakeRelation_Execute)
69 Вызывает EntityManager.BatchCreateRelations<TRelation>(TargetEntities, Parents)
```

<a id="sym-1461637"></a>

## UE::Mass::FRelationData::FRelationData

Source/Runtime/MassEntity/Public/MassRelationManager.h, строка 23 · prototype

```
UE::Mass::FRelationData::FRelationData(const FRelationTypeTraits & InTraits)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459464)

<a id="sym-1461638"></a>

## UE::Mass::FRelationData::FRelationInstanceData::IsEmpty

Source/Runtime/MassEntity/Public/MassRelationManager.h, строка 31 · function

```
bool UE::Mass::FRelationData::FRelationInstanceData::IsEmpty() const
```

AST · строки 31–39

```
33 Объявляет — bool bIsEmpty = true;
34 Перебор — for (const TArray<FMassRelationRoleInstanceHandle>& Container : RelationEntityContainers)
36   Записывает в bIsEmpty значение bIsEmpty && Container.IsEmpty()
38 Возвращает bIsEmpty
```

<a id="sym-1461639"></a>

## UE::Mass::FRelationData::FRelationInstanceData::operator []

Source/Runtime/MassEntity/Public/MassRelationManager.h, строка 41 · function

```
TArray<FMassRelationRoleInstanceHandle> & UE::Mass::FRelationData::FRelationInstanceData::operator [](const int32 Index)
```

Возвращает результат индексирования RelationEntityContainers значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа RelationEntityContainers.

Границы Ctags · строки 41–44

```
43 Возвращает RelationEntityContainers[Index]
```

<a id="sym-1461640"></a>

## UE::Mass::FRelationData::FRelationInstanceData::operator []

Source/Runtime/MassEntity/Public/MassRelationManager.h, строка 46 · function

```
const TArray<FMassRelationRoleInstanceHandle> & UE::Mass::FRelationData::FRelationInstanceData::operator [](const int32 Index) const
```

Возвращает результат индексирования RelationEntityContainers значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа RelationEntityContainers.

Границы Ctags · строки 46–49

```
48 Возвращает RelationEntityContainers[Index]
```

<a id="sym-1461641"></a>

## UE::Mass::FRelationData::FRelationInstanceData::operator []

Source/Runtime/MassEntity/Public/MassRelationManager.h, строка 51 · function

```
TArray<FMassRelationRoleInstanceHandle> & UE::Mass::FRelationData::FRelationInstanceData::operator [](const ERelationRole Index)
```

Границы Ctags · строки 51–54

```
53 Возвращает (*this)[static_cast<int32>(Index)]
```

<a id="sym-1461642"></a>

## UE::Mass::FRelationData::FRelationInstanceData::operator []

Source/Runtime/MassEntity/Public/MassRelationManager.h, строка 56 · function

```
const TArray<FMassRelationRoleInstanceHandle> & UE::Mass::FRelationData::FRelationInstanceData::operator [](const ERelationRole Index) const
```

Границы Ctags · строки 56–59

```
58 Возвращает (*this)[static_cast<int32>(Index)]
```

<a id="sym-1461643"></a>

## UE::Mass::FRelationData::GetParticipants

Source/Runtime/MassEntity/Public/MassRelationManager.h, строка 63 · prototype

```
TArray<FMassEntityHandle> UE::Mass::FRelationData::GetParticipants(const FMassEntityManager & EntityManager,const FMassEntityHandle RoleEntity,ERelationRole QueriedRole) const
```

[Разбор связанной реализации](symbols-1460.md#sym-1459465)

<a id="sym-1461644"></a>

## UE::Mass::FRelationData::HasParticipants

Source/Runtime/MassEntity/Public/MassRelationManager.h, строка 66 · prototype

```
bool UE::Mass::FRelationData::HasParticipants(const FMassEntityManager & EntityManager,FMassEntityHandle RoleEntity,ERelationRole QueriedRole) const
```

[Разбор связанной реализации](symbols-1460.md#sym-1459468)

Комментарий исходника

```
Returns true if RoleEntity has at least one valid participant in the queried role. No allocation.
```

<a id="sym-1461645"></a>

## UE::Mass::FRelationData::ForEachParticipant

Source/Runtime/MassEntity/Public/MassRelationManager.h, строка 69 · prototype

```
void UE::Mass::FRelationData::ForEachParticipant(const FMassEntityManager & EntityManager,FMassEntityHandle RoleEntity,ERelationRole QueriedRole,TFunctionRef<void (FMassEntityHandle)> Callback) const
```

[Разбор связанной реализации](symbols-1460.md#sym-1459467)

Комментарий исходника

```
Callback-based enumeration of participants. Same iteration as GetParticipants but invokes a callback per valid entity instead of building a TArray.
```

<a id="sym-1461646"></a>

## UE::Mass::FRelationManager::FRelationManager

Source/Runtime/MassEntity/Public/MassRelationManager.h, строка 76 · prototype

```
UE_API UE::Mass::FRelationManager::FRelationManager(FMassEntityManager & EntityManager)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459471)

<a id="sym-1461647"></a>

## UE::Mass::FRelationManager::CreateRelationInstance

Source/Runtime/MassEntity/Public/MassRelationManager.h, строка 79 · prototype

```
FMassEntityHandle UE::Mass::FRelationManager::CreateRelationInstance(FMassEntityHandle Subject,FMassEntityHandle Object)
```

[Разбор связанной реализации](symbols-1462.md#sym-1461683)

<a id="sym-1461648"></a>

## UE::Mass::FRelationManager::CreateRelationInstance

Source/Runtime/MassEntity/Public/MassRelationManager.h, строка 80 · prototype

```
FMassEntityHandle UE::Mass::FRelationManager::CreateRelationInstance(const FTypeHandle RelationTypeHandle,FMassEntityHandle Subject,FMassEntityHandle Object)
```

[Разбор связанной реализации](symbols-1462.md#sym-1461684)

<a id="sym-1461649"></a>

## UE::Mass::FRelationManager::CreateRelationInstances

Source/Runtime/MassEntity/Public/MassRelationManager.h, строка 83 · prototype

```
TArray<FMassEntityHandle> UE::Mass::FRelationManager::CreateRelationInstances(TNotNull<const UScriptStruct * > RelationType,TArrayView<FMassEntityHandle> Subjects,TArrayView<FMassEntityHandle> Objects)
```

[Разбор связанной реализации](symbols-1462.md#sym-1461685)

Комментарий исходника

```
Creates a relation type handle with RelationType, and calls the other CreateRelationInstances implementation
```

<a id="sym-1461650"></a>

## UE::Mass::FRelationManager::CreateRelationInstances

Source/Runtime/MassEntity/Public/MassRelationManager.h, строка 90 · prototype

```
UE_API TArray<FMassEntityHandle> UE::Mass::FRelationManager::CreateRelationInstances(const FTypeHandle RelationTypeHandle,TArrayView<FMassEntityHandle> Subjects,TArrayView<FMassEntityHandle> Objects)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459472)

Комментарий исходника

```
Creates valid relation instances of type RelationTypeHandle, binding Subjects and Objects
Note that the input arrays can have their order modified by the function, all the relation pairs that are not valid, are moved to the back of the arrays
The number of elements in Subjects and Objects must match.
```

<a id="sym-1461651"></a>

## UE::Mass::FRelationManager::DestroyRelationInstance

Source/Runtime/MassEntity/Public/MassRelationManager.h, строка 92 · prototype

```
UE_API bool UE::Mass::FRelationManager::DestroyRelationInstance(const FTypeHandle RelationTypeHandle,const FMassEntityHandle Subject,const FMassEntityHandle Object)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459473)

<a id="sym-1461652"></a>

## UE::Mass::FRelationManager::DestroyRelationInstance

Source/Runtime/MassEntity/Public/MassRelationManager.h, строка 93 · prototype

```
UE_API bool UE::Mass::FRelationManager::DestroyRelationInstance(FMassRelationRoleInstanceHandle RelationHandle) const
```

[Разбор связанной реализации](symbols-1460.md#sym-1459474)

<a id="sym-1461653"></a>

## UE::Mass::FRelationManager::GetRelationSubjects

Source/Runtime/MassEntity/Public/MassRelationManager.h, строка 96 · prototype

```
TArray<FMassEntityHandle> UE::Mass::FRelationManager::GetRelationSubjects(TNotNull<const UScriptStruct * > RelationType,const FMassEntityHandle ObjectEntity) const
```

[Разбор связанной реализации](symbols-1462.md#sym-1461690)

Комментарий исходника

```
Fetch all the entities that are "subjects" in instances of the given relation type, where ObjectEntity is the "object" of the relation
```

<a id="sym-1461654"></a>

## UE::Mass::FRelationManager::GetRelationSubjects

Source/Runtime/MassEntity/Public/MassRelationManager.h, строка 97 · prototype

```
TArray<FMassEntityHandle> UE::Mass::FRelationManager::GetRelationSubjects(const FTypeHandle RelationTypeHandle,const FMassEntityHandle ObjectEntity) const
```

[Разбор связанной реализации](symbols-1462.md#sym-1461691)

Комментарий исходника

```
Fetch all the entities that are "subjects" in instances of the given relation type, where ObjectEntity is the "object" of the relation
```

<a id="sym-1461655"></a>

## UE::Mass::FRelationManager::GetRelationObjects

Source/Runtime/MassEntity/Public/MassRelationManager.h, строка 100 · prototype

```
TArray<FMassEntityHandle> UE::Mass::FRelationManager::GetRelationObjects(TNotNull<const UScriptStruct * > RelationType,const FMassEntityHandle SubjectEntity) const
```

[Разбор связанной реализации](symbols-1462.md#sym-1461692)

Комментарий исходника

```
Fetch all the entities that are "objects" in instances of the given relation type, where SubjectEntity is the "subject" of the relation
```

<a id="sym-1461656"></a>

## UE::Mass::FRelationManager::GetRelationObjects

Source/Runtime/MassEntity/Public/MassRelationManager.h, строка 101 · prototype

```
TArray<FMassEntityHandle> UE::Mass::FRelationManager::GetRelationObjects(const FTypeHandle RelationTypeHandle,const FMassEntityHandle SubjectEntity) const
```

[Разбор связанной реализации](symbols-1462.md#sym-1461693)

Комментарий исходника

```
Fetch all the entities that are "objects" in instances of the given relation type, where SubjectEntity is the "subject" of the relation
```

<a id="sym-1461657"></a>

## UE::Mass::FRelationManager::GetRelationEntities

Source/Runtime/MassEntity/Public/MassRelationManager.h, строка 103 · prototype

```
TArray<FMassEntityHandle> UE::Mass::FRelationManager::GetRelationEntities(TConstArrayView<FMassRelationRoleInstanceHandle> RelationEntitiesContainer) const
```

[Разбор связанной реализации](symbols-1460.md#sym-1459483)

<a id="sym-1461658"></a>

## UE::Mass::FRelationManager::GetRelationEntities

Source/Runtime/MassEntity/Public/MassRelationManager.h, строка 104 · prototype

```
void UE::Mass::FRelationManager::GetRelationEntities(TConstArrayView<FMassRelationRoleInstanceHandle> RelationEntitiesContainer,TArray<FMassEntityHandle> & InOutEntityHandles) const
```

[Разбор связанной реализации](symbols-1460.md#sym-1459482)

<a id="sym-1461659"></a>

## UE::Mass::FRelationManager::GetRoleEntities

Source/Runtime/MassEntity/Public/MassRelationManager.h, строка 105 · prototype

```
TArray<FMassEntityHandle> UE::Mass::FRelationManager::GetRoleEntities(TConstArrayView<FMassRelationRoleInstanceHandle> RelationEntitiesContainer) const
```

[Разбор связанной реализации](symbols-1460.md#sym-1459485)

<a id="sym-1461660"></a>

## UE::Mass::FRelationManager::GetRoleEntities

Source/Runtime/MassEntity/Public/MassRelationManager.h, строка 106 · prototype

```
void UE::Mass::FRelationManager::GetRoleEntities(TConstArrayView<FMassRelationRoleInstanceHandle> RelationEntitiesContainer,TArray<FMassEntityHandle> & InOutEntityHandles) const
```

[Разбор связанной реализации](symbols-1460.md#sym-1459484)

<a id="sym-1461661"></a>

## UE::Mass::FRelationManager::GetRelationTypeHandle

Source/Runtime/MassEntity/Public/MassRelationManager.h, строка 108 · prototype

```
FTypeHandle UE::Mass::FRelationManager::GetRelationTypeHandle(TNotNull<const UScriptStruct * > RelationType) const
```

[Разбор связанной реализации](symbols-1462.md#sym-1461686)

<a id="sym-1461662"></a>

## UE::Mass::FRelationManager::ForEachRelationSubject

Source/Runtime/MassEntity/Public/MassRelationManager.h, строка 111 · prototype

```
UE_API void UE::Mass::FRelationManager::ForEachRelationSubject(const FTypeHandle RelationTypeHandle,FMassEntityHandle ObjectEntity,TFunctionRef<void (FMassEntityHandle)> Callback) const
```

[Разбор связанной реализации](symbols-1460.md#sym-1459477)

Комментарий исходника

```
Callback-based enumeration of subjects for a given object in a relation. Zero allocation.
```

<a id="sym-1461663"></a>

## UE::Mass::FRelationManager::ForEachRelationObject

Source/Runtime/MassEntity/Public/MassRelationManager.h, строка 115 · prototype

```
UE_API void UE::Mass::FRelationManager::ForEachRelationObject(const FTypeHandle RelationTypeHandle,FMassEntityHandle SubjectEntity,TFunctionRef<void (FMassEntityHandle)> Callback) const
```

[Разбор связанной реализации](symbols-1460.md#sym-1459478)

Комментарий исходника

```
Callback-based enumeration of objects for a given subject in a relation. Zero allocation.
```

<a id="sym-1461664"></a>

## UE::Mass::FRelationManager::HasRelationSubjects

Source/Runtime/MassEntity/Public/MassRelationManager.h, строка 119 · prototype

```
UE_API bool UE::Mass::FRelationManager::HasRelationSubjects(const FTypeHandle RelationTypeHandle,FMassEntityHandle ObjectEntity) const
```

[Разбор связанной реализации](symbols-1460.md#sym-1459479)

Комментарий исходника

```
Returns true if ObjectEntity has at least one subject in this relation type. No allocation.
```

<a id="sym-1461665"></a>

## UE::Mass::FRelationManager::HasRelationObjects

Source/Runtime/MassEntity/Public/MassRelationManager.h, строка 122 · prototype

```
UE_API bool UE::Mass::FRelationManager::HasRelationObjects(const FTypeHandle RelationTypeHandle,FMassEntityHandle SubjectEntity) const
```

[Разбор связанной реализации](symbols-1460.md#sym-1459480)

Комментарий исходника

```
Returns true if SubjectEntity has at least one object in this relation type. No allocation.
```

<a id="sym-1461666"></a>

## UE::Mass::FRelationManager::IsSubjectOfRelation

Source/Runtime/MassEntity/Public/MassRelationManager.h, строка 124 · prototype

```
UE_API bool UE::Mass::FRelationManager::IsSubjectOfRelation(const FTypeHandle RelationTypeHandle,const FMassEntityHandle Subject,const FMassEntityHandle Object) const
```

[Разбор связанной реализации](symbols-1460.md#sym-1459487)

<a id="sym-1461667"></a>

## UE::Mass::FRelationManager::IsSubjectOfRelation

Source/Runtime/MassEntity/Public/MassRelationManager.h, строка 125 · prototype

```
UE_API bool UE::Mass::FRelationManager::IsSubjectOfRelation(const FRelationData & RelationDataInstance,const FMassEntityHandle Subject,const FMassEntityHandle Object) const
```

[Разбор связанной реализации](symbols-1460.md#sym-1459488)

<a id="sym-1461668"></a>

## UE::Mass::FRelationManager::IsSubjectOfRelationRecursive

Source/Runtime/MassEntity/Public/MassRelationManager.h, строка 126 · prototype

```
UE_API bool UE::Mass::FRelationManager::IsSubjectOfRelationRecursive(const FTypeHandle RelationTypeHandle,const FMassEntityHandle Subject,const FMassEntityHandle Object) const
```

[Разбор связанной реализации](symbols-1460.md#sym-1459489)

<a id="sym-1461669"></a>

## UE::Mass::FRelationManager::IsSubjectOfRelationRecursive

Source/Runtime/MassEntity/Public/MassRelationManager.h, строка 127 · prototype

```
UE_API bool UE::Mass::FRelationManager::IsSubjectOfRelationRecursive(const FRelationData & RelationDataInstance,const FMassEntityHandle Subject,const FMassEntityHandle Object) const
```

[Разбор связанной реализации](symbols-1460.md#sym-1459490)

<a id="sym-1461670"></a>

## UE::Mass::FRelationManager::OnRelationTypeRegistered

Source/Runtime/MassEntity/Public/MassRelationManager.h, строка 130 · prototype

```
void UE::Mass::FRelationManager::OnRelationTypeRegistered(const FTypeHandle RegisteredTypeHandle,const FRelationTypeTraits & RelationTypeTraits)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459491)

<a id="sym-1461671"></a>

## UE::Mass::FRelationManager::GetRelationDataChecked

Source/Runtime/MassEntity/Public/MassRelationManager.h, строка 132 · prototype

```
const FRelationData & UE::Mass::FRelationManager::GetRelationDataChecked(const FTypeHandle RelationTypeHandle) const
```

[Разбор связанной реализации](symbols-1462.md#sym-1461688)

<a id="sym-1461672"></a>

## UE::Mass::FRelationManager::GetRelationDataChecked

Source/Runtime/MassEntity/Public/MassRelationManager.h, строка 133 · prototype

```
FRelationData & UE::Mass::FRelationManager::GetRelationDataChecked(const FTypeHandle RelationTypeHandle)
```

[Разбор связанной реализации](symbols-1462.md#sym-1461689)

<a id="sym-1461673"></a>

## UE::Mass::FRelationManager::CreateRelationData

Source/Runtime/MassEntity/Public/MassRelationManager.h, строка 137 · prototype

```
FRelationData & UE::Mass::FRelationManager::CreateRelationData(const FTypeHandle RelationTypeHandle)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459486)

<a id="sym-1461674"></a>

## UE::Mass::FRelationManager::GetRelationObjects

Source/Runtime/MassEntity/Public/MassRelationManager.h, строка 139 · prototype

```
UE_API TArray<FMassEntityHandle> UE::Mass::FRelationManager::GetRelationObjects(const FRelationData & RelationData,const FMassEntityHandle SubjectEntity) const
```

[Разбор связанной реализации](symbols-1460.md#sym-1459476)

<a id="sym-1461675"></a>

## UE::Mass::FRelationManager::GetRelationSubjects

Source/Runtime/MassEntity/Public/MassRelationManager.h, строка 140 · prototype

```
UE_API TArray<FMassEntityHandle> UE::Mass::FRelationManager::GetRelationSubjects(const FRelationData & RelationData,const FMassEntityHandle ObjectEntity) const
```

[Разбор связанной реализации](symbols-1460.md#sym-1459475)

<a id="sym-1461676"></a>

## UE::Mass::FRelationManager::GetRelationData

Source/Runtime/MassEntity/Public/MassRelationManager.h, строка 142 · prototype

```
const FRelationData * UE::Mass::FRelationManager::GetRelationData(const FTypeHandle RelationTypeHandle) const
```

[Разбор связанной реализации](symbols-1462.md#sym-1461687)

<a id="sym-1461677"></a>

## UE::Mass::FRelationManager::FHierarchyEntitiesContainer::StoreUnique

Source/Runtime/MassEntity/Public/MassRelationManager.h, строка 146 · prototype

```
void UE::Mass::FRelationManager::FHierarchyEntitiesContainer::StoreUnique(const uint32 Depth,TArray<FMassEntityHandle> & InOutArray)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459469)

<a id="sym-1461678"></a>

## UE::Mass::FRelationManager::FHierarchyEntitiesContainer::StoreUnique

Source/Runtime/MassEntity/Public/MassRelationManager.h, строка 147 · prototype

```
void UE::Mass::FRelationManager::FHierarchyEntitiesContainer::StoreUnique(const uint32 Depth,FMassEntityHandle Handle)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459470)

<a id="sym-1461679"></a>

## UE::Mass::FRelationManager::FHierarchyEntitiesContainer::operator []

Source/Runtime/MassEntity/Public/MassRelationManager.h, строка 149 · function

```
TArray<FMassEntityHandle> & UE::Mass::FRelationManager::FHierarchyEntitiesContainer::operator [](const uint32 Depth)
```

Возвращает результат индексирования ContainerPerLevel значением Depth. Проверка допустимости индекса внутри оператора [] зависит от типа ContainerPerLevel.

Границы Ctags · строки 149–152

```
151 Возвращает ContainerPerLevel[Depth]
```

<a id="sym-1461680"></a>

## UE::Mass::FRelationManager::FHierarchyEntitiesContainer::operator []

Source/Runtime/MassEntity/Public/MassRelationManager.h, строка 153 · function

```
const TArray<FMassEntityHandle> & UE::Mass::FRelationManager::FHierarchyEntitiesContainer::operator [](const uint32 Depth) const
```

Возвращает результат индексирования ContainerPerLevel значением Depth. Проверка допустимости индекса внутри оператора [] зависит от типа ContainerPerLevel.

Границы Ctags · строки 153–156

```
155 Возвращает ContainerPerLevel[Depth]
```

<a id="sym-1461681"></a>

## UE::Mass::FRelationManager::FHierarchyEntitiesContainer::Num

Source/Runtime/MassEntity/Public/MassRelationManager.h, строка 158 · function

```
uint32 UE::Mass::FRelationManager::FHierarchyEntitiesContainer::Num() const
```

AST · строки 158–161

```
160 Возвращает static_cast<uint32>(ContainerPerLevel.Num())
```

<a id="sym-1461682"></a>

## UE::Mass::FRelationManager::GatherHierarchy

Source/Runtime/MassEntity/Public/MassRelationManager.h, строка 167 · prototype

```
void UE::Mass::FRelationManager::GatherHierarchy(const FRelationData & RelationData,const FMassEntityHandle SubjectHandle,FHierarchyEntitiesContainer & SubSubjects,uint32 Depth=0) const
```

[Разбор связанной реализации](symbols-1460.md#sym-1459481)

<a id="sym-1461683"></a>

## UE::Mass::FRelationManager::CreateRelationInstance

Source/Runtime/MassEntity/Public/MassRelationManager.h, строка 179 · function

```
FMassEntityHandle UE::Mass::FRelationManager::CreateRelationInstance(FMassEntityHandle Subject,FMassEntityHandle Object)
```

AST · строки 179–183

```
181 Объявляет — TArray<FMassEntityHandle> CreatedRelationshipEntities = CreateRelationInstances(T::StaticStruct(), TArrayView<FMassEntityHandle>(&Subject, 1), TArrayView<FMassEntityHandle>(&Object, 1));
182 Возвращает CreatedRelationshipEntities.IsEmpty() ? FMassEntityHandle() : CreatedRelationshipEntities[0]
```

<a id="sym-1461684"></a>

## UE::Mass::FRelationManager::CreateRelationInstance

Source/Runtime/MassEntity/Public/MassRelationManager.h, строка 185 · function

```
FMassEntityHandle UE::Mass::FRelationManager::CreateRelationInstance(const FTypeHandle RelationTypeHandle,FMassEntityHandle Subject,FMassEntityHandle Object)
```

AST · строки 185–189

```
187 Объявляет — TArray<FMassEntityHandle> CreatedRelationshipEntities = CreateRelationInstances(RelationTypeHandle, TArrayView<FMassEntityHandle>(&Subject, 1), TArrayView<FMassEntityHandle>(&Object, 1));
188 Возвращает CreatedRelationshipEntities.IsEmpty() ? FMassEntityHandle() : CreatedRelationshipEntities[0]
```

<a id="sym-1461685"></a>

## UE::Mass::FRelationManager::CreateRelationInstances

Source/Runtime/MassEntity/Public/MassRelationManager.h, строка 191 · function

```
TArray<FMassEntityHandle> UE::Mass::FRelationManager::CreateRelationInstances(TNotNull<const UScriptStruct * > RelationType,TArrayView<FMassEntityHandle> Subjects,TArrayView<FMassEntityHandle> Objects)
```

AST · строки 191–200

```
193 Объявляет — const FTypeHandle RelationTypeHandle = TypeManager.GetRelationTypeHandle(RelationType);
194 Если (!ensureMsgf(RelationTypeHandle.IsValid(), TEXT("%hs: Unknown relation type %s, make sure to register it first"), __FUNCTION__, *RelationType->GetName()))
196   Возвращает {}
199 Возвращает CreateRelationInstances(RelationTypeHandle, Subjects, Objects)
```

<a id="sym-1461686"></a>

## UE::Mass::FRelationManager::GetRelationTypeHandle

Source/Runtime/MassEntity/Public/MassRelationManager.h, строка 202 · function

```
FTypeHandle UE::Mass::FRelationManager::GetRelationTypeHandle(TNotNull<const UScriptStruct * > RelationType) const
```

AST · строки 202–209

```
204 Вызывает checkf(UE::Mass::IsA<FMassRelation>(RelationType) , TEXT("Provided RelationType, %s, is not a relation type") , *RelationType->GetName())
208 Возвращает TypeManager.GetRelationTypeHandle(RelationType)
```

<a id="sym-1461687"></a>

## UE::Mass::FRelationManager::GetRelationData

Source/Runtime/MassEntity/Public/MassRelationManager.h, строка 211 · function

```
const FRelationData * UE::Mass::FRelationManager::GetRelationData(const FTypeHandle RelationTypeHandle) const
```

Возвращает результат RelationsDataMap.Find с аргументами RelationTypeHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 211–214

```
213 Возвращает RelationsDataMap.Find(RelationTypeHandle)
```

<a id="sym-1461688"></a>

## UE::Mass::FRelationManager::GetRelationDataChecked

Source/Runtime/MassEntity/Public/MassRelationManager.h, строка 216 · function

```
const FRelationData & UE::Mass::FRelationManager::GetRelationDataChecked(const FTypeHandle RelationTypeHandle) const
```

Возвращает результат RelationsDataMap.FindChecked с аргументами RelationTypeHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 216–219

```
218 Возвращает RelationsDataMap.FindChecked(RelationTypeHandle)
```

<a id="sym-1461689"></a>

## UE::Mass::FRelationManager::GetRelationDataChecked

Source/Runtime/MassEntity/Public/MassRelationManager.h, строка 221 · function

```
FRelationData & UE::Mass::FRelationManager::GetRelationDataChecked(const FTypeHandle RelationTypeHandle)
```

Возвращает результат RelationsDataMap.FindChecked с аргументами RelationTypeHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 221–224

```
223 Возвращает RelationsDataMap.FindChecked(RelationTypeHandle)
```

<a id="sym-1461690"></a>

## UE::Mass::FRelationManager::GetRelationSubjects

Source/Runtime/MassEntity/Public/MassRelationManager.h, строка 226 · function

```
TArray<FMassEntityHandle> UE::Mass::FRelationManager::GetRelationSubjects(TNotNull<const UScriptStruct * > RelationType,const FMassEntityHandle ObjectEntity) const
```

AST · строки 226–230

```
228 Объявляет — const FTypeHandle RelationTypeHandle = TypeManager.GetRelationTypeHandle(RelationType);
229 Возвращает GetRelationSubjects(RelationTypeHandle, ObjectEntity)
```

<a id="sym-1461691"></a>

## UE::Mass::FRelationManager::GetRelationSubjects

Source/Runtime/MassEntity/Public/MassRelationManager.h, строка 232 · function

```
TArray<FMassEntityHandle> UE::Mass::FRelationManager::GetRelationSubjects(const FTypeHandle RelationTypeHandle,const FMassEntityHandle ObjectEntity) const
```

AST · строки 232–236

```
234 Объявляет — const FRelationData& RelationData = GetRelationDataChecked(RelationTypeHandle);
235 Возвращает GetRelationSubjects(RelationData, ObjectEntity)
```

<a id="sym-1461692"></a>

## UE::Mass::FRelationManager::GetRelationObjects

Source/Runtime/MassEntity/Public/MassRelationManager.h, строка 238 · function

```
TArray<FMassEntityHandle> UE::Mass::FRelationManager::GetRelationObjects(TNotNull<const UScriptStruct * > RelationType,const FMassEntityHandle SubjectEntity) const
```

AST · строки 238–242

```
240 Объявляет — const FTypeHandle RelationTypeHandle = TypeManager.GetRelationTypeHandle(RelationType);
241 Возвращает GetRelationObjects(RelationTypeHandle, SubjectEntity)
```

<a id="sym-1461693"></a>

## UE::Mass::FRelationManager::GetRelationObjects

Source/Runtime/MassEntity/Public/MassRelationManager.h, строка 244 · function

```
TArray<FMassEntityHandle> UE::Mass::FRelationManager::GetRelationObjects(const FTypeHandle RelationTypeHandle,const FMassEntityHandle SubjectEntity) const
```

AST · строки 244–248

```
246 Объявляет — const FRelationData& RelationData = GetRelationDataChecked(RelationTypeHandle);
247 Возвращает GetRelationObjects(RelationData, SubjectEntity)
```

<a id="sym-1461694"></a>

## UMassRelationObserver::UMassRelationObserver

Source/Runtime/MassEntity/Public/MassRelationObservers.h, строка 23 · prototype

```
UE_API UMassRelationObserver::UMassRelationObserver()
```

[Разбор связанной реализации](symbols-1460.md#sym-1459492)

<a id="sym-1461695"></a>

## UMassRelationObserver::ConfigureRelationObserver

Source/Runtime/MassEntity/Public/MassRelationObservers.h, строка 28 · prototype

```
UE_API bool UMassRelationObserver::ConfigureRelationObserver(UE::Mass::FTypeHandle InRegisteredTypeHandle,const UE::Mass::FRelationTypeTraits & Traits)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459495)

Комментарий исходника

```
@return whether the configuration was successful. Failed observers won't get added to the observer manager and will get destroyed promptly.
```

<a id="sym-1461696"></a>

## UMassRelationObserver::InitializeInternal

Source/Runtime/MassEntity/Public/MassRelationObservers.h, строка 31 · prototype

```
UE_API void UMassRelationObserver::InitializeInternal(UObject & Owner,const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459493)

<a id="sym-1461697"></a>

## UMassRelationObserver::ConfigureQueries

Source/Runtime/MassEntity/Public/MassRelationObservers.h, строка 32 · prototype

```
UE_API void UMassRelationObserver::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459494)

<a id="sym-1461698"></a>

## UMassRelationEntityCreation::UMassRelationEntityCreation

Source/Runtime/MassEntity/Public/MassRelationObservers.h, строка 52 · prototype

```
UE_API UMassRelationEntityCreation::UMassRelationEntityCreation()
```

[Разбор связанной реализации](symbols-1460.md#sym-1459496)

<a id="sym-1461699"></a>

## UMassRelationEntityCreation::Execute

Source/Runtime/MassEntity/Public/MassRelationObservers.h, строка 55 · prototype

```
UE_API void UMassRelationEntityCreation::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459497)

<a id="sym-1461700"></a>

## UMassRelationEntityGuardDog::UMassRelationEntityGuardDog

Source/Runtime/MassEntity/Public/MassRelationObservers.h, строка 64 · prototype

```
UE_API UMassRelationEntityGuardDog::UMassRelationEntityGuardDog()
```

[Разбор связанной реализации](symbols-1460.md#sym-1459498)

<a id="sym-1461701"></a>

## UMassRelationEntityGuardDog::Execute

Source/Runtime/MassEntity/Public/MassRelationObservers.h, строка 67 · prototype

```
UE_API void UMassRelationEntityGuardDog::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459499)

<a id="sym-1461702"></a>

## UMassRelationEntityDestruction::UMassRelationEntityDestruction

Source/Runtime/MassEntity/Public/MassRelationObservers.h, строка 76 · prototype

```
UE_API UMassRelationEntityDestruction::UMassRelationEntityDestruction()
```

[Разбор связанной реализации](symbols-1460.md#sym-1459500)

<a id="sym-1461703"></a>

## UMassRelationEntityDestruction::Execute

Source/Runtime/MassEntity/Public/MassRelationObservers.h, строка 79 · prototype

```
UE_API void UMassRelationEntityDestruction::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459501)

<a id="sym-1461704"></a>

## UMassRelationRoleDestruction::UMassRelationRoleDestruction

Source/Runtime/MassEntity/Public/MassRelationObservers.h, строка 88 · prototype

```
UE_API UMassRelationRoleDestruction::UMassRelationRoleDestruction()
```

[Разбор связанной реализации](symbols-1460.md#sym-1459503)

<a id="sym-1461705"></a>

## UMassRelationRoleDestruction::ConfigureRelationObserver

Source/Runtime/MassEntity/Public/MassRelationObservers.h, строка 90 · prototype

```
UE_API bool UMassRelationRoleDestruction::ConfigureRelationObserver(UE::Mass::FTypeHandle InRegisteredTypeHandle,const UE::Mass::FRelationTypeTraits & Traits)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459506)

<a id="sym-1461706"></a>

## UMassRelationRoleDestruction::AddObserverInstances

Source/Runtime/MassEntity/Public/MassRelationObservers.h, строка 91 · prototype

```
UE_API void UMassRelationRoleDestruction::AddObserverInstances(FMassObserverManager & GetObserverManager,UE::Mass::FTypeHandle InRegisteredTypeHandle,const UE::Mass::FRelationTypeTraits & Traits)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459513)

<a id="sym-1461707"></a>

## UMassRelationRoleDestruction::Execute

Source/Runtime/MassEntity/Public/MassRelationObservers.h, строка 94 · prototype

```
UE_API void UMassRelationRoleDestruction::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459504)

<a id="sym-1461708"></a>

## UMassRelationRoleDestruction::ConfigureQueries

Source/Runtime/MassEntity/Public/MassRelationObservers.h, строка 95 · prototype

```
UE_API void UMassRelationRoleDestruction::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459505)

<a id="sym-1461709"></a>

## FMassRequirementAccessDetector::Initialize

Source/Runtime/MassEntity/Public/MassRequirementAccessDetector.h, строка 16 · prototype

```
void FMassRequirementAccessDetector::Initialize()
```

[Разбор связанной реализации](symbols-1460.md#sym-1459514)

<a id="sym-1461710"></a>

## FMassRequirementAccessDetector::RequireAccess

Source/Runtime/MassEntity/Public/MassRequirementAccessDetector.h, строка 17 · prototype

```
void FMassRequirementAccessDetector::RequireAccess(const FMassEntityQuery & Query)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459516)

<a id="sym-1461711"></a>

## FMassRequirementAccessDetector::ReleaseAccess

Source/Runtime/MassEntity/Public/MassRequirementAccessDetector.h, строка 18 · prototype

```
void FMassRequirementAccessDetector::ReleaseAccess(const FMassEntityQuery & Query)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459517)

<a id="sym-1461712"></a>

## FMassRequirementAccessDetector::Operation

Source/Runtime/MassEntity/Public/MassRequirementAccessDetector.h, строка 23 · function

```
void FMassRequirementAccessDetector::Operation(const TBitSet & BitSet,FDetectorMethod Op)
```

AST · строки 23–35

```
25 Объявляет — TArray<const UStruct*> Types;
26 Вызывает BitSet.ExportTypes(Types)
27 Перебор — for (const UStruct* Type : Types)
29   Если (TSharedRef<FRWAccessDetector>* Detector = Detectors.Find(Type))
31     Объявляет — FRWAccessDetector& DetectorRef = Detector->Get();
32     Вызывает (DetectorRef.*Op)()
```

<a id="sym-1461713"></a>

## FMassRequirementAccessDetector::Acquire

Source/Runtime/MassEntity/Public/MassRequirementAccessDetector.h, строка 37 · function

```
void FMassRequirementAccessDetector::Acquire(TConstArrayView<FMassFragmentRequirementDescription> Requirements)
```

AST · строки 37–53

```
39 Перебор — for (const FMassFragmentRequirementDescription& Req : Requirements)
41   Если (Req.Presence != EMassFragmentPresence::None)
43     Если (Req.AccessMode == EMassFragmentAccess::ReadWrite)
45       Вызывает Detectors.Find(Req.StructType)->Get().AcquireWriteAccess()
47     Иначе
47       Если (Req.AccessMode == EMassFragmentAccess::ReadOnly)
49         Вызывает Detectors.Find(Req.StructType)->Get().AcquireReadAccess()
```

<a id="sym-1461714"></a>

## FMassRequirementAccessDetector::Release

Source/Runtime/MassEntity/Public/MassRequirementAccessDetector.h, строка 55 · function

```
void FMassRequirementAccessDetector::Release(TConstArrayView<FMassFragmentRequirementDescription> Requirements)
```

AST · строки 55–71

```
57 Перебор — for (const FMassFragmentRequirementDescription& Req : Requirements)
59   Если (Req.Presence != EMassFragmentPresence::None)
61     Если (Req.AccessMode == EMassFragmentAccess::ReadWrite)
63       Вызывает Detectors.Find(Req.StructType)->Get().ReleaseWriteAccess()
65     Иначе
65       Если (Req.AccessMode == EMassFragmentAccess::ReadOnly)
67         Вызывает Detectors.Find(Req.StructType)->Get().ReleaseReadAccess()
```

<a id="sym-1461715"></a>

## FMassRequirementAccessDetector::AddDetectors

Source/Runtime/MassEntity/Public/MassRequirementAccessDetector.h, строка 74 · prototype

```
void FMassRequirementAccessDetector::AddDetectors(const FStructTracker & StructTracker)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459515)

Комментарий исходника

```
@Note the function is not thread-safe and meant to be only called internally on game thread (see FMassRequirementAccessDetector::Initialize)
```

<a id="sym-1461716"></a>

## UE::Mass::Debug::FScopedRequirementAccessDetector::FScopedRequirementAccessDetector

Source/Runtime/MassEntity/Public/MassRequirementAccessDetector.h, строка 88 · prototype

```
UE::Mass::Debug::FScopedRequirementAccessDetector::FScopedRequirementAccessDetector(const FMassEntityQuery & InQuery)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459518)

<a id="sym-1461717"></a>

## UE::Mass::Debug::FScopedRequirementAccessDetector::~FScopedRequirementAccessDetector

Source/Runtime/MassEntity/Public/MassRequirementAccessDetector.h, строка 89 · prototype

```
UE::Mass::Debug::FScopedRequirementAccessDetector::~FScopedRequirementAccessDetector()
```

[Разбор связанной реализации](symbols-1460.md#sym-1459519)

<a id="sym-1461718"></a>

## UE::Mass::ErrorReporting::GetOutputDevice

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 20 · prototype

```
FOutputDevice & UE::Mass::ErrorReporting::GetOutputDevice()
```

[Разбор связанной реализации](symbols-1460.md#sym-1459520)

<a id="sym-1461719"></a>

## UE::Mass::ErrorReporting::FScopedOutputDevice::FScopedOutputDevice

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 29 · prototype

```
UE::Mass::ErrorReporting::FScopedOutputDevice::FScopedOutputDevice(FOutputDevice & OutputDevice)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459521)

<a id="sym-1461720"></a>

## UE::Mass::ErrorReporting::FScopedOutputDevice::~FScopedOutputDevice

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 30 · prototype

```
UE::Mass::ErrorReporting::FScopedOutputDevice::~FScopedOutputDevice()
```

[Разбор связанной реализации](symbols-1460.md#sym-1459522)

<a id="sym-1461721"></a>

## FMassFragmentRequirementDescription::FMassFragmentRequirementDescription

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 74 · prototype

```
FMassFragmentRequirementDescription::FMassFragmentRequirementDescription()
```

Явное объявление · строки 74–74

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1461722"></a>

## FMassFragmentRequirementDescription::FMassFragmentRequirementDescription

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 75 · prototype

```
FMassFragmentRequirementDescription::FMassFragmentRequirementDescription(const UScriptStruct * InStruct,const EMassFragmentAccess InAccessMode,const EMassFragmentPresence InPresence)
```

[Разбор связанной реализации](symbols-1462.md#sym-1461838)

<a id="sym-1461723"></a>

## FMassFragmentRequirementDescription::RequiresBinding

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 77 · prototype

```
bool FMassFragmentRequirementDescription::RequiresBinding() const
```

[Разбор связанной реализации](symbols-1462.md#sym-1461839)

<a id="sym-1461724"></a>

## FMassFragmentRequirementDescription::IsOptional

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 78 · prototype

```
bool FMassFragmentRequirementDescription::IsOptional() const
```

[Разбор связанной реализации](symbols-1462.md#sym-1461840)

<a id="sym-1461725"></a>

## FMassFragmentRequirementDescription::GetStructureSize

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 81 · prototype

```
int32 FMassFragmentRequirementDescription::GetStructureSize() const
```

[Разбор связанной реализации](symbols-1462.md#sym-1461841)

Комментарий исходника

```
these functions are used for sorting. See FScriptStructSortOperator
```

<a id="sym-1461726"></a>

## FMassFragmentRequirementDescription::GetFName

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 83 · prototype

```
FName FMassFragmentRequirementDescription::GetFName() const
```

[Разбор связанной реализации](symbols-1462.md#sym-1461842)

<a id="sym-1461727"></a>

## FMassSubsystemRequirements::AddSubsystemRequirement

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 100 · function

```
FMassSubsystemRequirements & FMassSubsystemRequirements::AddSubsystemRequirement(const EMassFragmentAccess AccessMode)
```

Границы Ctags · строки 100–123

```
102 Вызывает check(AccessMode != EMassFragmentAccess::None && AccessMode != EMassFragmentAccess::MAX)
108 Выбор ветви — switch (AccessMode)
110   Ветка EMassFragmentAccess::ReadOnly
111     Вызывает RequiredConstSubsystems.Add<T>()
112     Обновляет bRequiresGameThreadExecution операцией |= с TMassExternalSubsystemTraits<T>::GameThreadOnly
113     Выходит из ближайшего цикла или switch — break;
114   Ветка EMassFragmentAccess::ReadWrite
115     Вызывает RequiredMutableSubsystems.Add<T>()
116     Обновляет bRequiresGameThreadExecution операцией |= с TMassExternalSubsystemTraits<T>::GameThreadOnly
117     Выходит из ближайшего цикла или switch — break;
118   Ветка default
119     Вызывает check(false)
122 Возвращает *this
```

<a id="sym-1461728"></a>

## FMassSubsystemRequirements::AddSubsystemRequirement

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 125 · function

```
FMassSubsystemRequirements & FMassSubsystemRequirements::AddSubsystemRequirement(const TSubclassOf<USubsystem> SubsystemClass,const EMassFragmentAccess AccessMode,const bool bGameThreadOnly)
```

Границы Ctags · строки 125–144

```
127 Вызывает check(AccessMode != EMassFragmentAccess::None && AccessMode != EMassFragmentAccess::MAX)
129 Выбор ветви — switch (AccessMode)
131   Ветка EMassFragmentAccess::ReadOnly
132     Вызывает RequiredConstSubsystems.Add(*SubsystemClass)
133     Обновляет bRequiresGameThreadExecution операцией |= с bGameThreadOnly
134     Выходит из ближайшего цикла или switch — break;
135   Ветка EMassFragmentAccess::ReadWrite
136     Вызывает RequiredMutableSubsystems.Add(*SubsystemClass)
137     Обновляет bRequiresGameThreadExecution операцией |= с bGameThreadOnly
138     Выходит из ближайшего цикла или switch — break;
139   Ветка default
140     Вызывает check(false)
143 Возвращает *this
```

<a id="sym-1461729"></a>

## FMassSubsystemRequirements::AddSubsystemRequirement

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 146 · function

```
FMassSubsystemRequirements & FMassSubsystemRequirements::AddSubsystemRequirement(const TSubclassOf<USubsystem> SubsystemClass,const EMassFragmentAccess AccessMode,const TSharedRef<FMassEntityManager> & EntityManager)
```

Границы Ctags · строки 146–149

```
148 Возвращает AddSubsystemRequirement(SubsystemClass, AccessMode, IsGameThreadOnlySubsystem(SubsystemClass, EntityManager))
```

<a id="sym-1461730"></a>

## FMassSubsystemRequirements::AddSubsystemRequirement

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 152 · function

```
FMassSubsystemRequirements & FMassSubsystemRequirements::AddSubsystemRequirement(const TSubclassOf<USubsystem> SubsystemClass,const EMassFragmentAccess AccessMode)
```

Возвращает результат AddSubsystemRequirement с аргументами SubsystemClass, AccessMode, /*bGameThreadOnly=*/true. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 152–155

```
154 Возвращает AddSubsystemRequirement(SubsystemClass, AccessMode, /*bGameThreadOnly=*/true)
```

<a id="sym-1461731"></a>

## FMassSubsystemRequirements::Reset

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 157 · prototype

```
void FMassSubsystemRequirements::Reset()
```

[Разбор связанной реализации](symbols-1460.md#sym-1459526)

<a id="sym-1461732"></a>

## FMassSubsystemRequirements::GetRequiredConstSubsystems

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 159 · prototype

```
const FMassExternalSubsystemBitSet & FMassSubsystemRequirements::GetRequiredConstSubsystems() const
```

[Разбор связанной реализации](symbols-1462.md#sym-1461843)

<a id="sym-1461733"></a>

## FMassSubsystemRequirements::GetRequiredMutableSubsystems

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 160 · prototype

```
const FMassExternalSubsystemBitSet & FMassSubsystemRequirements::GetRequiredMutableSubsystems() const
```

[Разбор связанной реализации](symbols-1462.md#sym-1461844)

<a id="sym-1461734"></a>

## FMassSubsystemRequirements::IsEmpty

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 161 · prototype

```
bool FMassSubsystemRequirements::IsEmpty() const
```

[Разбор связанной реализации](symbols-1462.md#sym-1461845)

<a id="sym-1461735"></a>

## FMassSubsystemRequirements::DoesRequireGameThreadExecution

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 163 · prototype

```
bool FMassSubsystemRequirements::DoesRequireGameThreadExecution() const
```

[Разбор связанной реализации](symbols-1462.md#sym-1461846)

<a id="sym-1461736"></a>

## FMassSubsystemRequirements::ExportRequirements

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 164 · prototype

```
void FMassSubsystemRequirements::ExportRequirements(FMassExecutionRequirements & OutRequirements) const
```

[Разбор связанной реализации](symbols-1460.md#sym-1459525)

<a id="sym-1461737"></a>

## FMassSubsystemRequirements::IsGameThreadOnlySubsystem

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 169 · prototype

```
bool FMassSubsystemRequirements::IsGameThreadOnlySubsystem(const TSubclassOf<USubsystem> SubsystemClass,const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459527)

<a id="sym-1461738"></a>

## FMassFragmentRequirements::FMassFragmentRequirements

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 186 · prototype

```
FMassFragmentRequirements::FMassFragmentRequirements()
```

Явное объявление · строки 186–186

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1461739"></a>

## FMassFragmentRequirements::FMassFragmentRequirements

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 187 · prototype

```
FMassFragmentRequirements::FMassFragmentRequirements(const TSharedPtr<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459528)

<a id="sym-1461740"></a>

## FMassFragmentRequirements::FMassFragmentRequirements

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 188 · prototype

```
FMassFragmentRequirements::FMassFragmentRequirements(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459529)

<a id="sym-1461741"></a>

## FMassFragmentRequirements::Initialize

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 190 · prototype

```
void FMassFragmentRequirements::Initialize(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459530)

<a id="sym-1461742"></a>

## FMassFragmentRequirements::AddElementRequirement

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 192 · function

```
FMassFragmentRequirements & FMassFragmentRequirements::AddElementRequirement(TNotNull<const UScriptStruct * > ElementType,const EMassFragmentAccess AccessMode,const EMassFragmentPresence Presence=EMassFragmentPresence::All)
```

Границы Ctags · строки 192–199

```
194 Если (UE::Mass::IsA<FMassFragment>(ElementType))
196   Возвращает AddRequirement(ElementType, AccessMode, Presence)
198 Возвращает AddTagRequirement(ElementType, Presence)
```

<a id="sym-1461743"></a>

## FMassFragmentRequirements::AddRequirement

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 201 · function

```
FMassFragmentRequirements & FMassFragmentRequirements::AddRequirement(const UScriptStruct * FragmentType,const EMassFragmentAccess AccessMode,const EMassFragmentPresence Presence=EMassFragmentPresence::All)
```

Границы Ctags · строки 201–239

```
203 Вызывает checkf(bInitialized, TEXT("Modifying requirements before initialization is not supported."))
204 Вызывает check(FragmentType)
206 Если (UE::Mass::IsSparse(FragmentType))
208   Вызывает AddSparseRequirement(FragmentType, Presence)
210 Иначе
212   Вызывает checkf(FragmentRequirements.FindByPredicate([FragmentType](const FMassFragmentRequirementDescription& Item) { return Item.StructType == FragmentType; }) == nullptr , TEXT("Duplicated requirements are not supported. %s already present"), *GetNameSafe(FragmentType))
215   Если (Presence != EMassFragmentPresence::None)
217     Вызывает FragmentRequirements.Emplace(FragmentType, AccessMode, Presence)
220   Выбор ветви — switch (Presence)
222     Ветка EMassFragmentPresence::All
223       Вызывает RequiredAllFragments.Add(FragmentType)
224       Выходит из ближайшего цикла или switch — break;
225     Ветка EMassFragmentPresence::Any
226       Вызывает RequiredAnyFragments.Add(FragmentType)
227       Выходит из ближайшего цикла или switch — break;
228     Ветка EMassFragmentPresence::Optional
229       Вызывает RequiredOptionalFragments.Add(FragmentType)
230       Выходит из ближайшего цикла или switch — break;
231     Ветка EMassFragmentPresence::None
232       Вызывает RequiredNoneFragments.Add(FragmentType)
233       Выходит из ближайшего цикла или switch — break;
236   Вызывает IncrementChangeCounter()
238 Возвращает *this
```

<a id="sym-1461744"></a>

## FMassFragmentRequirements::AddRequirement::__anon638ca0d40102

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 212 · function

```
FMassFragmentRequirements::AddRequirement::__anon638ca0d40102(const FMassFragmentRequirementDescription& Item)
```

Лямбда AST · строки 212–212

```
212 Захват лямбды — [FragmentType]
212 Возвращает Item.StructType == FragmentType
```

<a id="sym-1461745"></a>

## FMassFragmentRequirements::AddRequirement

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 243 · function

```
FMassFragmentRequirements & FMassFragmentRequirements::AddRequirement(const EMassFragmentAccess AccessMode,const EMassFragmentPresence Presence=EMassFragmentPresence::All)
```

Границы Ctags · строки 243–281

```
245 Вызывает checkf(bInitialized, TEXT("Modifying requirements before initialization is not supported."))
246 Вызывает checkf(FragmentRequirements.FindByPredicate([](const FMassFragmentRequirementDescription& Item) { return Item.StructType == T::StaticStruct(); }) == nullptr , TEXT("Duplicated requirements are not supported. %s already present"), *T::StaticStruct()->GetName())
249 Вызывает MASS_STATIC_CHECK_FRAGMENT(T)
251 Если (UE::Mass::CSparse<T>)
253   Вызывает AddSparseRequirement(T::StaticStruct(), Presence)
255 Иначе
257   Если (Presence != EMassFragmentPresence::None)
259     Вызывает FragmentRequirements.Emplace(T::StaticStruct(), AccessMode, Presence)
262   Выбор ветви — switch (Presence)
264     Ветка EMassFragmentPresence::All
265       Вызывает RequiredAllFragments.Add<T>()
266       Выходит из ближайшего цикла или switch — break;
267     Ветка EMassFragmentPresence::Any
268       Вызывает RequiredAnyFragments.Add<T>()
269       Выходит из ближайшего цикла или switch — break;
270     Ветка EMassFragmentPresence::Optional
271       Вызывает RequiredOptionalFragments.Add<T>()
272       Выходит из ближайшего цикла или switch — break;
273     Ветка EMassFragmentPresence::None
274       Вызывает RequiredNoneFragments.Add<T>()
275       Выходит из ближайшего цикла или switch — break;
278   Вызывает IncrementChangeCounter()
280 Возвращает *this
```

<a id="sym-1461746"></a>

## FMassFragmentRequirements::AddRequirement::__anon638ca0d40202

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 246 · function

```
FMassFragmentRequirements::AddRequirement::__anon638ca0d40202(const FMassFragmentRequirementDescription& Item)
```

Лямбда AST · строки 246–246

```
246 Захват лямбды — []
246 Возвращает Item.StructType == T::StaticStruct()
```

<a id="sym-1461747"></a>

## FMassFragmentRequirements::AddTagRequirement

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 283 · function

```
FMassFragmentRequirements & FMassFragmentRequirements::AddTagRequirement(TNotNull<const UScriptStruct * > TagType,const EMassFragmentPresence Presence)
```

Границы Ctags · строки 283–312

```
285 Вызывает checkf(bInitialized, TEXT("Modifying requirements before initialization is not supported."))
286 Вызывает checkf(static_cast<int32>(Presence) != static_cast<int32>(EMassFragmentPresence::MAX), TEXT("MAX presence is not a valid value for AddTagRequirement"))
288 Если (UE::Mass::IsSparse(TagType))
290   Вызывает AddSparseRequirement(TagType, Presence)
292 Иначе
294   Выбор ветви — switch (Presence)
296     Ветка EMassFragmentPresence::All
297       Вызывает RequiredAllTags.Add(TagType)
298       Выходит из ближайшего цикла или switch — break;
299     Ветка EMassFragmentPresence::Any
300       Вызывает RequiredAnyTags.Add(TagType)
301       Выходит из ближайшего цикла или switch — break;
302     Ветка EMassFragmentPresence::None
303       Вызывает RequiredNoneTags.Add(TagType)
304       Выходит из ближайшего цикла или switch — break;
305     Ветка EMassFragmentPresence::Optional
306       Вызывает RequiredOptionalTags.Add(TagType)
307       Выходит из ближайшего цикла или switch — break;
309   Вызывает IncrementChangeCounter()
311 Возвращает *this
```

<a id="sym-1461748"></a>

## FMassFragmentRequirements::AddTagRequirement

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 314 · function

```
void FMassFragmentRequirements::AddTagRequirement(const UScriptStruct & TagType,const EMassFragmentPresence Presence)
```

Передаёт управление AddTagRequirement с аргументами &TagType, Presence. Сам вызов записан как отдельная инструкция.

AST · строки 314–317

```
316 Вызывает AddTagRequirement(&TagType, Presence)
```

<a id="sym-1461749"></a>

## FMassFragmentRequirements::AddTagRequirement

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 320 · function

```
FMassFragmentRequirements & FMassFragmentRequirements::AddTagRequirement(const EMassFragmentPresence Presence)
```

Границы Ctags · строки 320–351

```
322 Вызывает checkf(bInitialized, TEXT("Modifying requirements before initialization is not supported."))
323 Вызывает checkf(static_cast<int32>(Presence) != static_cast<int32>(EMassFragmentPresence::MAX), TEXT("MAX presence is not a valid value for AddTagRequirement"))
325 Операция — static_assert(UE::Mass::CTag<T>, "Given struct doesn't represent a valid tag type. Make sure to inherit from FMassTag or one of its child-types.");
327 Если (UE::Mass::CSparse<T>)
329   Вызывает AddSparseRequirement(T::StaticStruct(), Presence)
331 Иначе
333   Выбор ветви — switch (Presence)
335     Ветка EMassFragmentPresence::All
336       Вызывает RequiredAllTags.Add<T>()
337       Выходит из ближайшего цикла или switch — break;
338     Ветка EMassFragmentPresence::Any
339       Вызывает RequiredAnyTags.Add<T>()
340       Выходит из ближайшего цикла или switch — break;
341     Ветка EMassFragmentPresence::None
342       Вызывает RequiredNoneTags.Add<T>()
343       Выходит из ближайшего цикла или switch — break;
344     Ветка EMassFragmentPresence::Optional
345       Вызывает RequiredOptionalTags.Add<T>()
346       Выходит из ближайшего цикла или switch — break;
348   Вызывает IncrementChangeCounter()
350 Возвращает *this
```

<a id="sym-1461750"></a>

## FMassFragmentRequirements::AddTagRequirements

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 355 · function

```
FMassFragmentRequirements & FMassFragmentRequirements::AddTagRequirements(const FMassTagBitSet & TagBitSet)
```

Границы Ctags · строки 355–360

```
357 Операция — static_assert(Presence == EMassFragmentPresence::None || Presence == EMassFragmentPresence::All || Presence == EMassFragmentPresence::Any , "The only valid values for AddTagRequirements are All, Any and None");
359 Возвращает *this
```

<a id="sym-1461751"></a>

## FMassFragmentRequirements::ClearTagRequirements

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 363 · prototype

```
FMassFragmentRequirements & FMassFragmentRequirements::ClearTagRequirements(const FMassTagBitSet & TagsToRemoveBitSet)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459531)

Комментарий исходника

```
Clears given tags out of all collected requirements, including negative ones
```

<a id="sym-1461752"></a>

## FMassFragmentRequirements::AddSparseRequirement

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 369 · function

```
FMassFragmentRequirements & FMassFragmentRequirements::AddSparseRequirement(const EMassFragmentPresence Presence=EMassFragmentPresence::All)
```

Границы Ctags · строки 369–392

```
371 Вызывает check(Presence != EMassFragmentPresence::MAX)
372 Вызывает checkf(bInitialized, TEXT("Modifying requirements before initialization is not supported."))
374 Выбор ветви — switch (Presence)
376   Ветка EMassFragmentPresence::All
377     Вызывает RequiredAllSparseElements.Add<T>()
378     Выходит из ближайшего цикла или switch — break;
379   Ветка EMassFragmentPresence::Any
380     Вызывает RequiredAnySparseElements.Add<T>()
381     Выходит из ближайшего цикла или switch — break;
382   Ветка EMassFragmentPresence::None
383     Вызывает RequiredNoneSparseElements.Add<T>()
384     Выходит из ближайшего цикла или switch — break;
385   Ветка EMassFragmentPresence::Optional
386     Вызывает RequiredOptionalSparseElements.Add<T>()
387     Выходит из ближайшего цикла или switch — break;
390 Вызывает IncrementChangeCounter()
391 Возвращает *this
```

<a id="sym-1461753"></a>

## FMassFragmentRequirements::AddSparseRequirement

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 397 · function

```
FMassFragmentRequirements & FMassFragmentRequirements::AddSparseRequirement(TNotNull<const UScriptStruct * > ElementType,const EMassFragmentPresence Presence=EMassFragmentPresence::All)
```

Границы Ctags · строки 397–421

```
399 Вызывает check(Presence != EMassFragmentPresence::MAX)
400 Вызывает checkf(bInitialized, TEXT("Modifying requirements before initialization is not supported."))
401 Вызывает checkf(UE::Mass::IsSparse(ElementType), TEXT("%s doesn't represent a valid sparse element type. Make sure to inherit from FMassSparseFragment or FMassSparseTag."), *ElementType->GetName())
403 Выбор ветви — switch (Presence)
405   Ветка EMassFragmentPresence::All
406     Вызывает RequiredAllSparseElements.Add(ElementType)
407     Выходит из ближайшего цикла или switch — break;
408   Ветка EMassFragmentPresence::Any
409     Вызывает RequiredAnySparseElements.Add(ElementType)
410     Выходит из ближайшего цикла или switch — break;
411   Ветка EMassFragmentPresence::None
412     Вызывает RequiredNoneSparseElements.Add(ElementType)
413     Выходит из ближайшего цикла или switch — break;
414   Ветка EMassFragmentPresence::Optional
415     Вызывает RequiredOptionalSparseElements.Add(ElementType)
416     Выходит из ближайшего цикла или switch — break;
419 Вызывает IncrementChangeCounter()
420 Возвращает *this
```

<a id="sym-1461754"></a>

## FMassFragmentRequirements::AddChunkRequirement

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 424 · function

```
FMassFragmentRequirements & FMassFragmentRequirements::AddChunkRequirement(const EMassFragmentAccess AccessMode,const EMassFragmentPresence Presence=EMassFragmentPresence::All)
```

Границы Ctags · строки 424–448

```
426 Операция — static_assert(UE::Mass::CChunkFragment<T>, "Given struct doesn't represent a valid chunk fragment type. Make sure to inherit from FMassChunkFragment or one of its child-types.");
427 Вызывает checkf(bInitialized, TEXT("Modifying requirements before initialization is not supported."))
428 Вызывает checkf(ChunkFragmentRequirements.FindByPredicate([](const FMassFragmentRequirementDescription& Item) { return Item.StructType == T::StaticStruct(); }) == nullptr , TEXT("Duplicated requirements are not supported. %s already present"), *T::StaticStruct()->GetName())
430 Вызывает checkf(Presence != EMassFragmentPresence::Any, TEXT("\'Any\' is not a valid Presence value for AddChunkRequirement."))
432 Выбор ветви — switch (Presence)
434   Ветка EMassFragmentPresence::All
435     Вызывает RequiredAllChunkFragments.Add<T>()
436     Вызывает ChunkFragmentRequirements.Emplace(T::StaticStruct(), AccessMode, Presence)
437     Выходит из ближайшего цикла или switch — break;
438   Ветка EMassFragmentPresence::Optional
439     Вызывает RequiredOptionalChunkFragments.Add<T>()
440     Вызывает ChunkFragmentRequirements.Emplace(T::StaticStruct(), AccessMode, Presence)
441     Выходит из ближайшего цикла или switch — break;
442   Ветка EMassFragmentPresence::None
443     Вызывает RequiredNoneChunkFragments.Add<T>()
444     Выходит из ближайшего цикла или switch — break;
446 Вызывает IncrementChangeCounter()
447 Возвращает *this
```

<a id="sym-1461755"></a>

## FMassFragmentRequirements::AddChunkRequirement::__anon638ca0d40302

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 428 · function

```
FMassFragmentRequirements::AddChunkRequirement::__anon638ca0d40302(const FMassFragmentRequirementDescription& Item)
```

Лямбда AST · строки 428–428

```
428 Захват лямбды — []
428 Возвращает Item.StructType == T::StaticStruct()
```

<a id="sym-1461756"></a>

## FMassFragmentRequirements::AddChunkRequirement

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 450 · function

```
FMassFragmentRequirements & FMassFragmentRequirements::AddChunkRequirement(TNotNull<const UScriptStruct * > ChunkFragmentType,const EMassFragmentAccess AccessMode,const EMassFragmentPresence Presence=EMassFragmentPresence::All)
```

Границы Ctags · строки 450–473

```
452 Вызывает checkf(bInitialized, TEXT("Modifying requirements before initialization is not supported."))
453 Вызывает checkf(ChunkFragmentRequirements.FindByPredicate([&ChunkFragmentType](const FMassFragmentRequirementDescription& Item) { return Item.StructType == ChunkFragmentType; }) == nullptr , TEXT("Duplicated requirements are not supported. %s already present"), *ChunkFragmentType->GetName())
455 Вызывает checkf(Presence != EMassFragmentPresence::Any, TEXT("\'Any\' is not a valid Presence value for AddChunkRequirement."))
457 Выбор ветви — switch (Presence)
459   Ветка EMassFragmentPresence::All
460     Вызывает RequiredAllChunkFragments.Add(ChunkFragmentType)
461     Вызывает ChunkFragmentRequirements.Emplace(ChunkFragmentType, AccessMode, Presence)
462     Выходит из ближайшего цикла или switch — break;
463   Ветка EMassFragmentPresence::Optional
464     Вызывает RequiredOptionalChunkFragments.Add(ChunkFragmentType)
465     Вызывает ChunkFragmentRequirements.Emplace(ChunkFragmentType, AccessMode, Presence)
466     Выходит из ближайшего цикла или switch — break;
467   Ветка EMassFragmentPresence::None
468     Вызывает RequiredNoneChunkFragments.Add(ChunkFragmentType)
469     Выходит из ближайшего цикла или switch — break;
471 Вызывает IncrementChangeCounter()
472 Возвращает *this
```

<a id="sym-1461757"></a>

## FMassFragmentRequirements::AddChunkRequirement::__anon638ca0d40402

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 453 · function

```
FMassFragmentRequirements::AddChunkRequirement::__anon638ca0d40402(const FMassFragmentRequirementDescription& Item)
```

Лямбда AST · строки 453–453

```
453 Захват лямбды — [&ChunkFragmentType]
453 Возвращает Item.StructType == ChunkFragmentType
```

<a id="sym-1461758"></a>

## FMassFragmentRequirements::AddConstSharedRequirement

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 476 · function

```
FMassFragmentRequirements & FMassFragmentRequirements::AddConstSharedRequirement(const EMassFragmentPresence Presence=EMassFragmentPresence::All)
```

Границы Ctags · строки 476–500

```
478 Операция — static_assert(UE::Mass::CConstSharedFragment<T>, "Given struct doesn't represent a valid const shared fragment type. Make sure to inherit from FMassConstSharedFragment or one of its child-types.");
479 Вызывает checkf(bInitialized, TEXT("Modifying requirements before initialization is not supported."))
480 Вызывает checkf(ConstSharedFragmentRequirements.FindByPredicate([](const FMassFragmentRequirementDescription& Item) { return Item.StructType == T::StaticStruct(); }) == nullptr , TEXT("Duplicated requirements are not supported. %s already present"), *T::StaticStruct()->GetName())
482 Вызывает checkf(Presence != EMassFragmentPresence::Any, TEXT("\'Any\' is not a valid Presence value for AddConstSharedRequirement."))
484 Выбор ветви — switch (Presence)
486   Ветка EMassFragmentPresence::All
487     Вызывает RequiredAllConstSharedFragments.Add<T>()
488     Вызывает ConstSharedFragmentRequirements.Emplace(T::StaticStruct(), EMassFragmentAccess::ReadOnly, Presence)
489     Выходит из ближайшего цикла или switch — break;
490   Ветка EMassFragmentPresence::Optional
491     Вызывает RequiredOptionalConstSharedFragments.Add<T>()
492     Вызывает ConstSharedFragmentRequirements.Emplace(T::StaticStruct(), EMassFragmentAccess::ReadOnly, Presence)
493     Выходит из ближайшего цикла или switch — break;
494   Ветка EMassFragmentPresence::None
495     Вызывает RequiredNoneConstSharedFragments.Add<T>()
496     Выходит из ближайшего цикла или switch — break;
498 Вызывает IncrementChangeCounter()
499 Возвращает *this
```

<a id="sym-1461759"></a>

## FMassFragmentRequirements::AddConstSharedRequirement::__anon638ca0d40502

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 480 · function

```
FMassFragmentRequirements::AddConstSharedRequirement::__anon638ca0d40502(const FMassFragmentRequirementDescription& Item)
```

Лямбда AST · строки 480–480

```
480 Захват лямбды — []
480 Возвращает Item.StructType == T::StaticStruct()
```

<a id="sym-1461760"></a>

## FMassFragmentRequirements::AddConstSharedRequirement

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 502 · function

```
FMassFragmentRequirements & FMassFragmentRequirements::AddConstSharedRequirement(const UScriptStruct * FragmentType,const EMassFragmentPresence Presence=EMassFragmentPresence::All)
```

Границы Ctags · строки 502–531

```
504 Если (!ensureMsgf(UE::Mass::IsA<FMassConstSharedFragment>(FragmentType) , TEXT("Given struct doesn't represent a valid const shared fragment type. Make sure to inherit from FMassConstSharedFragment or one of its child-types.")))
507   Возвращает *this
510 Вызывает checkf(bInitialized, TEXT("Modifying requirements before initialization is not supported."))
511 Вызывает checkf(ConstSharedFragmentRequirements.FindByPredicate([FragmentType](const FMassFragmentRequirementDescription& Item) { return Item.StructType == FragmentType; }) == nullptr , TEXT("Duplicated requirements are not supported. %s already present"), *FragmentType->GetName())
513 Вызывает checkf(Presence != EMassFragmentPresence::Any, TEXT("\'Any\' is not a valid Presence value for AddConstSharedRequirement."))
515 Выбор ветви — switch (Presence)
517   Ветка EMassFragmentPresence::All
518     Вызывает RequiredAllConstSharedFragments.Add(FragmentType)
519     Вызывает ConstSharedFragmentRequirements.Emplace(FragmentType, EMassFragmentAccess::ReadOnly, Presence)
520     Выходит из ближайшего цикла или switch — break;
521   Ветка EMassFragmentPresence::Optional
522     Вызывает RequiredOptionalConstSharedFragments.Add(FragmentType)
523     Вызывает ConstSharedFragmentRequirements.Emplace(FragmentType, EMassFragmentAccess::ReadOnly, Presence)
524     Выходит из ближайшего цикла или switch — break;
525   Ветка EMassFragmentPresence::None
526     Вызывает RequiredNoneConstSharedFragments.Add(FragmentType)
527     Выходит из ближайшего цикла или switch — break;
529 Вызывает IncrementChangeCounter()
530 Возвращает *this
```

<a id="sym-1461761"></a>

## FMassFragmentRequirements::AddConstSharedRequirement::__anon638ca0d40602

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 511 · function

```
FMassFragmentRequirements::AddConstSharedRequirement::__anon638ca0d40602(const FMassFragmentRequirementDescription& Item)
```

Лямбда AST · строки 511–511

```
511 Захват лямбды — [FragmentType]
511 Возвращает Item.StructType == FragmentType
```

<a id="sym-1461762"></a>

## FMassFragmentRequirements::AddSharedRequirement

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 534 · function

```
FMassFragmentRequirements & FMassFragmentRequirements::AddSharedRequirement(const EMassFragmentAccess AccessMode,const EMassFragmentPresence Presence=EMassFragmentPresence::All)
```

Границы Ctags · строки 534–566

```
536 Операция — static_assert(UE::Mass::CSharedFragment<T>, "Given struct doesn't represent a valid shared fragment type. Make sure to inherit from FMassSharedFragment or one of its child-types.");
537 Вызывает checkf(bInitialized, TEXT("Modifying requirements before initialization is not supported."))
538 Вызывает checkf(SharedFragmentRequirements.FindByPredicate([](const FMassFragmentRequirementDescription& Item) { return Item.StructType == T::StaticStruct(); }) == nullptr , TEXT("Duplicated requirements are not supported. %s already present"), *T::StaticStruct()->GetName())
540 Вызывает checkf(Presence != EMassFragmentPresence::Any, TEXT("\'Any\' is not a valid Presence value for AddSharedRequirement."))
542 Выбор ветви — switch (Presence)
544   Ветка EMassFragmentPresence::All
545     Вызывает RequiredAllSharedFragments.Add<T>()
546     Вызывает SharedFragmentRequirements.Emplace(T::StaticStruct(), AccessMode, Presence)
547     Если (AccessMode == EMassFragmentAccess::ReadWrite)
549       Обновляет bRequiresGameThreadExecution операцией |= с TMassSharedFragmentTraits<T>::GameThreadOnly
551     Выходит из ближайшего цикла или switch — break;
552   Ветка EMassFragmentPresence::Optional
553     Вызывает RequiredOptionalSharedFragments.Add<T>()
554     Вызывает SharedFragmentRequirements.Emplace(T::StaticStruct(), AccessMode, Presence)
555     Если (AccessMode == EMassFragmentAccess::ReadWrite)
557       Обновляет bRequiresGameThreadExecution операцией |= с TMassSharedFragmentTraits<T>::GameThreadOnly
559     Выходит из ближайшего цикла или switch — break;
560   Ветка EMassFragmentPresence::None
561     Вызывает RequiredNoneSharedFragments.Add<T>()
562     Выходит из ближайшего цикла или switch — break;
564 Вызывает IncrementChangeCounter()
565 Возвращает *this
```

<a id="sym-1461763"></a>

## FMassFragmentRequirements::AddSharedRequirement::__anon638ca0d40702

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 538 · function

```
FMassFragmentRequirements::AddSharedRequirement::__anon638ca0d40702(const FMassFragmentRequirementDescription& Item)
```

Лямбда AST · строки 538–538

```
538 Захват лямбды — []
538 Возвращает Item.StructType == T::StaticStruct()
```

<a id="sym-1461764"></a>

## FMassFragmentRequirements::AddSharedRequirement

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 568 · function

```
FMassFragmentRequirements & FMassFragmentRequirements::AddSharedRequirement(TNotNull<const UScriptStruct * > SharedFragmentType,const EMassFragmentAccess AccessMode,const EMassFragmentPresence Presence=EMassFragmentPresence::All)
```

Границы Ctags · строки 568–600

```
570 Вызывает checkf(UE::Mass::IsA<FMassSharedFragment>(SharedFragmentType), TEXT("Given struct doesn't represent a valid shared fragment type. Make sure to inherit from FMassSharedFragment or one of its child-types."))
571 Вызывает checkf(bInitialized, TEXT("Modifying requirements before initialization is not supported."))
572 Вызывает checkf(SharedFragmentRequirements.FindByPredicate([&SharedFragmentType](const FMassFragmentRequirementDescription& Item) { return Item.StructType == SharedFragmentType; }) == nullptr , TEXT("Duplicated requirements are not supported. %s already present"), *SharedFragmentType->GetName())
574 Вызывает checkf(Presence != EMassFragmentPresence::Any, TEXT("\'Any\' is not a valid Presence value for AddSharedRequirement."))
576 Выбор ветви — switch (Presence)
578   Ветка EMassFragmentPresence::All
579     Вызывает RequiredAllSharedFragments.Add(SharedFragmentType)
580     Вызывает SharedFragmentRequirements.Emplace(SharedFragmentType, AccessMode, Presence)
581     Если (AccessMode == EMassFragmentAccess::ReadWrite)
583       Обновляет bRequiresGameThreadExecution операцией |= с IsGameThreadOnlySharedFragment(SharedFragmentType)
585     Выходит из ближайшего цикла или switch — break;
586   Ветка EMassFragmentPresence::Optional
587     Вызывает RequiredOptionalSharedFragments.Add(SharedFragmentType)
588     Вызывает SharedFragmentRequirements.Emplace(SharedFragmentType, AccessMode, Presence)
589     Если (AccessMode == EMassFragmentAccess::ReadWrite)
591       Обновляет bRequiresGameThreadExecution операцией |= с IsGameThreadOnlySharedFragment(SharedFragmentType)
593     Выходит из ближайшего цикла или switch — break;
594   Ветка EMassFragmentPresence::None
595     Вызывает RequiredNoneSharedFragments.Add(SharedFragmentType)
596     Выходит из ближайшего цикла или switch — break;
598 Вызывает IncrementChangeCounter()
599 Возвращает *this
```

<a id="sym-1461765"></a>

## FMassFragmentRequirements::AddSharedRequirement::__anon638ca0d40802

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 572 · function

```
FMassFragmentRequirements::AddSharedRequirement::__anon638ca0d40802(const FMassFragmentRequirementDescription& Item)
```

Лямбда AST · строки 572–572

```
572 Захват лямбды — [&SharedFragmentType]
572 Возвращает Item.StructType == SharedFragmentType
```

<a id="sym-1461766"></a>

## FMassFragmentRequirements::AddLinkedEntityRequirement

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 609 · function

```
FMassFragmentRequirements & FMassFragmentRequirements::AddLinkedEntityRequirement(TNotNull<const UScriptStruct * > FragmentType,const EMassFragmentAccess AccessMode,TNotNull<const UScriptStruct * > LinkType=FMassEntityLinkFragment::StaticStruct ())
```

Границы Ctags · строки 609–649

```
611 Вызывает checkf(bInitialized, TEXT("Modifying requirements before initialization is not supported."))
612 Вызывает checkf(UE::Mass::IsA<FMassFragment>(FragmentType), TEXT("Fragment must inherit FMassFragment."))
613 Вызывает checkfSlow(LinkedEntityFragmentRequirements.FindByPredicate([FragmentType](const FMassFragmentRequirementDescription& Item) { return Item.StructType == FragmentType; }) == nullptr , TEXT("Duplicated linked entity requirements are not supported. %s already present"), *GetNameSafe(FragmentType))
616 Объявляет — const bool bHasLinkType = ConstSharedFragmentRequirements.ContainsByPredicate([LinkType](const FMassFragmentRequirementDescription& Item) { return Item.StructType == LinkType; });
622 Если (!bHasLinkType)
624   Вызывает checkfSlow(ConstSharedFragmentRequirements.ContainsByPredicate([](const FMassFragmentRequirementDescription& Item) { return Item.StructType->IsChildOf(FMassEntityLinkFragment::StaticStruct()); }) == false , TEXT("A query can not use more than one Entity Link type. Use Indirect Fragment access instead, or separate queries."))
630   Вызывает AddConstSharedRequirement(LinkType)
634 Вызывает LinkedEntityFragmentRequirements.Emplace(FragmentType, AccessMode, EMassFragmentPresence::Any)
636 Выбор ветви — switch (AccessMode)
638   Ветка EMassFragmentAccess::ReadOnly
639     Вызывает IndirectReadOnlyFragments.Add(FragmentType)
640     Выходит из ближайшего цикла или switch — break;
641   Ветка EMassFragmentAccess::ReadWrite
642     Вызывает IndirectReadWriteFragments.Add(FragmentType)
643     Выходит из ближайшего цикла или switch — break;
647 Вызывает IncrementChangeCounter()
648 Возвращает *this
```

<a id="sym-1461767"></a>

## FMassFragmentRequirements::AddLinkedEntityRequirement::__anon638ca0d40902

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 613 · function

```
FMassFragmentRequirements::AddLinkedEntityRequirement::__anon638ca0d40902(const FMassFragmentRequirementDescription& Item)
```

Лямбда AST · строки 613–613

```
613 Захват лямбды — [FragmentType]
613 Возвращает Item.StructType == FragmentType
```

<a id="sym-1461768"></a>

## FMassFragmentRequirements::AddLinkedEntityRequirement::__anon638ca0d40a02

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 618 · function

```
FMassFragmentRequirements::AddLinkedEntityRequirement::__anon638ca0d40a02(const FMassFragmentRequirementDescription& Item)
```

Лямбда AST · строки 618–620

```
617 Захват лямбды — [LinkType]
619 Возвращает Item.StructType == LinkType
```

<a id="sym-1461769"></a>

## FMassFragmentRequirements::AddLinkedEntityRequirement::__anon638ca0d40b02

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 625 · function

```
FMassFragmentRequirements::AddLinkedEntityRequirement::__anon638ca0d40b02(const FMassFragmentRequirementDescription& Item)
```

Лямбда AST · строки 625–627

```
624 Захват лямбды — []
626 Возвращает Item.StructType->IsChildOf(FMassEntityLinkFragment::StaticStruct())
```

<a id="sym-1461770"></a>

## FMassFragmentRequirements::AddLinkedEntityRequirement

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 659 · function

```
FMassFragmentRequirements & FMassFragmentRequirements::AddLinkedEntityRequirement(const EMassFragmentAccess AccessMode)
```

Границы Ctags · строки 659–663

```
661 Вызывает MASS_STATIC_CHECK_FRAGMENT(T)
662 Возвращает AddLinkedEntityRequirement(T::StaticStruct(), AccessMode, TLinkFragment::StaticStruct())
```

<a id="sym-1461771"></a>

## FMassFragmentRequirements::HasConstIndirectEntityRequirement

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 666 · function

```
bool FMassFragmentRequirements::HasConstIndirectEntityRequirement()
```

AST · строки 666–670

```
668 Объявляет — const int32 TypeIndex = FMassFragmentBitSet::GetTypeIndex<T>();
669 Возвращает IndirectReadOnlyFragments.IsBitSet(TypeIndex) || IndirectReadWriteFragments.IsBitSet(TypeIndex)
```

<a id="sym-1461772"></a>

## FMassFragmentRequirements::HasMutableIndirectEntityRequirement

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 673 · function

```
bool FMassFragmentRequirements::HasMutableIndirectEntityRequirement()
```

AST · строки 673–676

```
675 Возвращает IndirectReadWriteFragments.IsBitSet(FMassFragmentBitSet::GetTypeIndex<T>())
```

<a id="sym-1461773"></a>

## FMassFragmentRequirements::AddIndirectFragmentRequirement

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 683 · function

```
FMassFragmentRequirements & FMassFragmentRequirements::AddIndirectFragmentRequirement(TNotNull<const UScriptStruct * > FragmentType,const EMassFragmentAccess AccessMode)
```

Границы Ctags · строки 683–701

```
685 Вызывает checkf(bInitialized, TEXT("Modifying requirements before initialization is not supported."))
686 Вызывает checkfSlow(UE::Mass::IsA<FMassFragment>(FragmentType), TEXT("Fragment must inherit FMassFragment."))
688 Выбор ветви — switch (AccessMode)
690   Ветка EMassFragmentAccess::ReadOnly
691     Вызывает IndirectReadOnlyFragments.Add(FragmentType)
692     Выходит из ближайшего цикла или switch — break;
693   Ветка EMassFragmentAccess::ReadWrite
694     Вызывает IndirectReadWriteFragments.Add(FragmentType)
695     Выходит из ближайшего цикла или switch — break;
699 Вызывает IncrementChangeCounter()
700 Возвращает *this
```

<a id="sym-1461774"></a>

## FMassFragmentRequirements::AddIndirectFragmentRequirement

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 709 · function

```
FMassFragmentRequirements & FMassFragmentRequirements::AddIndirectFragmentRequirement(const EMassFragmentAccess AccessMode)
```

Границы Ctags · строки 709–713

```
711 Вызывает MASS_STATIC_CHECK_FRAGMENT(T)
712 Возвращает AddIndirectFragmentRequirement(T::StaticStruct(), AccessMode)
```

<a id="sym-1461775"></a>

## FMassFragmentRequirements::Reset

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 715 · prototype

```
void FMassFragmentRequirements::Reset()
```

[Разбор связанной реализации](symbols-1460.md#sym-1459542)

<a id="sym-1461776"></a>

## FMassFragmentRequirements::CheckValidity

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 724 · prototype

```
bool FMassFragmentRequirements::CheckValidity() const
```

[Разбор связанной реализации](symbols-1460.md#sym-1459536)

Комментарий исходника

```
The function validates requirements we make for queries. See the FMassFragmentRequirements struct description for details.
Even though the code of the function is non-trivial the consecutive calls will be essentially free due to the result 
being cached (note that the caching gets invalidated if the composition changes).
Note: sparse-elements-only requirements are not valid. Use FMassSparseElementIterator instead
@return whether this query's requirements follow the rules.
```

<a id="sym-1461777"></a>

## FMassFragmentRequirements::GetFragmentRequirements

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 726 · prototype

```
TConstArrayView<FMassFragmentRequirementDescription> FMassFragmentRequirements::GetFragmentRequirements() const
```

[Разбор связанной реализации](symbols-1462.md#sym-1461852)

<a id="sym-1461778"></a>

## FMassFragmentRequirements::GetChunkFragmentRequirements

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 727 · prototype

```
TConstArrayView<FMassFragmentRequirementDescription> FMassFragmentRequirements::GetChunkFragmentRequirements() const
```

[Разбор связанной реализации](symbols-1462.md#sym-1461853)

<a id="sym-1461779"></a>

## FMassFragmentRequirements::GetConstSharedFragmentRequirements

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 728 · prototype

```
TConstArrayView<FMassFragmentRequirementDescription> FMassFragmentRequirements::GetConstSharedFragmentRequirements() const
```

[Разбор связанной реализации](symbols-1462.md#sym-1461854)

<a id="sym-1461780"></a>

## FMassFragmentRequirements::GetSharedFragmentRequirements

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 729 · prototype

```
TConstArrayView<FMassFragmentRequirementDescription> FMassFragmentRequirements::GetSharedFragmentRequirements() const
```

[Разбор связанной реализации](symbols-1462.md#sym-1461855)

<a id="sym-1461781"></a>

## FMassFragmentRequirements::GetRequiredAllFragments

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 730 · prototype

```
const FMassFragmentBitSet & FMassFragmentRequirements::GetRequiredAllFragments() const
```

[Разбор связанной реализации](symbols-1462.md#sym-1461856)

<a id="sym-1461782"></a>

## FMassFragmentRequirements::GetRequiredAnyFragments

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 731 · prototype

```
const FMassFragmentBitSet & FMassFragmentRequirements::GetRequiredAnyFragments() const
```

[Разбор связанной реализации](symbols-1462.md#sym-1461857)

<a id="sym-1461783"></a>

## FMassFragmentRequirements::GetRequiredOptionalFragments

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 732 · prototype

```
const FMassFragmentBitSet & FMassFragmentRequirements::GetRequiredOptionalFragments() const
```

[Разбор связанной реализации](symbols-1462.md#sym-1461858)

<a id="sym-1461784"></a>

## FMassFragmentRequirements::GetRequiredNoneFragments

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 733 · prototype

```
const FMassFragmentBitSet & FMassFragmentRequirements::GetRequiredNoneFragments() const
```

[Разбор связанной реализации](symbols-1462.md#sym-1461859)

<a id="sym-1461785"></a>

## FMassFragmentRequirements::GetIndirectReadOnlyFragments

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 734 · prototype

```
const FMassFragmentBitSet & FMassFragmentRequirements::GetIndirectReadOnlyFragments() const
```

[Разбор связанной реализации](symbols-1462.md#sym-1461877)

<a id="sym-1461786"></a>

## FMassFragmentRequirements::GetIndirectReadWriteFragments

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 735 · prototype

```
const FMassFragmentBitSet & FMassFragmentRequirements::GetIndirectReadWriteFragments() const
```

[Разбор связанной реализации](symbols-1462.md#sym-1461878)

<a id="sym-1461787"></a>

## FMassFragmentRequirements::GetRequiredAllTags

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 736 · prototype

```
const FMassTagBitSet & FMassFragmentRequirements::GetRequiredAllTags() const
```

[Разбор связанной реализации](symbols-1462.md#sym-1461860)

<a id="sym-1461788"></a>

## FMassFragmentRequirements::GetRequiredAnyTags

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 737 · prototype

```
const FMassTagBitSet & FMassFragmentRequirements::GetRequiredAnyTags() const
```

[Разбор связанной реализации](symbols-1462.md#sym-1461861)

<a id="sym-1461789"></a>

## FMassFragmentRequirements::GetRequiredNoneTags

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 738 · prototype

```
const FMassTagBitSet & FMassFragmentRequirements::GetRequiredNoneTags() const
```

[Разбор связанной реализации](symbols-1462.md#sym-1461862)

<a id="sym-1461790"></a>

## FMassFragmentRequirements::GetRequiredOptionalTags

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 739 · prototype

```
const FMassTagBitSet & FMassFragmentRequirements::GetRequiredOptionalTags() const
```

[Разбор связанной реализации](symbols-1462.md#sym-1461863)

<a id="sym-1461791"></a>

## FMassFragmentRequirements::GetRequiredAllChunkFragments

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 740 · prototype

```
const FMassChunkFragmentBitSet & FMassFragmentRequirements::GetRequiredAllChunkFragments() const
```

[Разбор связанной реализации](symbols-1462.md#sym-1461864)

<a id="sym-1461792"></a>

## FMassFragmentRequirements::GetRequiredOptionalChunkFragments

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 741 · prototype

```
const FMassChunkFragmentBitSet & FMassFragmentRequirements::GetRequiredOptionalChunkFragments() const
```

[Разбор связанной реализации](symbols-1462.md#sym-1461865)

<a id="sym-1461793"></a>

## FMassFragmentRequirements::GetRequiredNoneChunkFragments

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 742 · prototype

```
const FMassChunkFragmentBitSet & FMassFragmentRequirements::GetRequiredNoneChunkFragments() const
```

[Разбор связанной реализации](symbols-1462.md#sym-1461866)

<a id="sym-1461794"></a>

## FMassFragmentRequirements::GetRequiredAllSharedFragments

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 743 · prototype

```
const FMassSharedFragmentBitSet & FMassFragmentRequirements::GetRequiredAllSharedFragments() const
```

[Разбор связанной реализации](symbols-1462.md#sym-1461867)

<a id="sym-1461795"></a>

## FMassFragmentRequirements::GetRequiredOptionalSharedFragments

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 744 · prototype

```
const FMassSharedFragmentBitSet & FMassFragmentRequirements::GetRequiredOptionalSharedFragments() const
```

[Разбор связанной реализации](symbols-1462.md#sym-1461868)

<a id="sym-1461796"></a>

## FMassFragmentRequirements::GetRequiredNoneSharedFragments

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 745 · prototype

```
const FMassSharedFragmentBitSet & FMassFragmentRequirements::GetRequiredNoneSharedFragments() const
```

[Разбор связанной реализации](symbols-1462.md#sym-1461869)

<a id="sym-1461797"></a>

## FMassFragmentRequirements::GetRequiredAllConstSharedFragments

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 746 · prototype

```
const FMassConstSharedFragmentBitSet & FMassFragmentRequirements::GetRequiredAllConstSharedFragments() const
```

[Разбор связанной реализации](symbols-1462.md#sym-1461870)

<a id="sym-1461798"></a>

## FMassFragmentRequirements::GetRequiredOptionalConstSharedFragments

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 747 · prototype

```
const FMassConstSharedFragmentBitSet & FMassFragmentRequirements::GetRequiredOptionalConstSharedFragments() const
```

[Разбор связанной реализации](symbols-1462.md#sym-1461871)

<a id="sym-1461799"></a>

## FMassFragmentRequirements::GetRequiredNoneConstSharedFragments

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 748 · prototype

```
const FMassConstSharedFragmentBitSet & FMassFragmentRequirements::GetRequiredNoneConstSharedFragments() const
```

[Разбор связанной реализации](symbols-1462.md#sym-1461872)

<a id="sym-1461800"></a>

## FMassFragmentRequirements::GetRequiredAllSparseElements

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 749 · prototype

```
const FMassElementBitSet & FMassFragmentRequirements::GetRequiredAllSparseElements() const
```

[Разбор связанной реализации](symbols-1462.md#sym-1461873)

<a id="sym-1461801"></a>

## FMassFragmentRequirements::GetRequiredAnySparseElements

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 750 · prototype

```
const FMassElementBitSet & FMassFragmentRequirements::GetRequiredAnySparseElements() const
```

[Разбор связанной реализации](symbols-1462.md#sym-1461874)

<a id="sym-1461802"></a>

## FMassFragmentRequirements::GetRequiredOptionalSparseElements

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 751 · prototype

```
const FMassElementBitSet & FMassFragmentRequirements::GetRequiredOptionalSparseElements() const
```

[Разбор связанной реализации](symbols-1462.md#sym-1461875)

<a id="sym-1461803"></a>

## FMassFragmentRequirements::GetRequiredNoneSparseElements

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 752 · prototype

```
const FMassElementBitSet & FMassFragmentRequirements::GetRequiredNoneSparseElements() const
```

[Разбор связанной реализации](symbols-1462.md#sym-1461876)

<a id="sym-1461804"></a>

## FMassFragmentRequirements::IsInitialized

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 754 · prototype

```
bool FMassFragmentRequirements::IsInitialized() const
```

[Разбор связанной реализации](symbols-1462.md#sym-1461879)

<a id="sym-1461805"></a>

## FMassFragmentRequirements::IsEmpty

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 755 · prototype

```
bool FMassFragmentRequirements::IsEmpty() const
```

[Разбор связанной реализации](symbols-1460.md#sym-1459537)

<a id="sym-1461806"></a>

## FMassFragmentRequirements::HasPositiveRequirements

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 756 · prototype

```
bool FMassFragmentRequirements::HasPositiveRequirements() const
```

[Разбор связанной реализации](symbols-1462.md#sym-1461880)

<a id="sym-1461807"></a>

## FMassFragmentRequirements::HasNegativeRequirements

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 757 · prototype

```
bool FMassFragmentRequirements::HasNegativeRequirements() const
```

[Разбор связанной реализации](symbols-1462.md#sym-1461881)

<a id="sym-1461808"></a>

## FMassFragmentRequirements::HasOptionalRequirements

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 758 · prototype

```
bool FMassFragmentRequirements::HasOptionalRequirements() const
```

[Разбор связанной реализации](symbols-1462.md#sym-1461882)

<a id="sym-1461809"></a>

## FMassFragmentRequirements::HasSparseRequirements

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 759 · prototype

```
bool FMassFragmentRequirements::HasSparseRequirements() const
```

[Разбор связанной реализации](symbols-1462.md#sym-1461883)

<a id="sym-1461810"></a>

## FMassFragmentRequirements::HasLinkedEntityRequirements

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 760 · prototype

```
bool FMassFragmentRequirements::HasLinkedEntityRequirements() const
```

[Разбор связанной реализации](symbols-1462.md#sym-1461884)

<a id="sym-1461811"></a>

## FMassFragmentRequirements::DoesArchetypeMatchRequirements

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 767 · prototype

```
bool FMassFragmentRequirements::DoesArchetypeMatchRequirements(const FMassArchetypeHandle & ArchetypeHandle) const
```

[Разбор связанной реализации](symbols-1460.md#sym-1459539)

Комментарий исходника

```
Note that DoesArchetypeMatchRequirements functions do not check sparse elements. Sparse elements are not
a part of immutable composition of a given archetype and can change at runtime, and as such cannot be used
for filtering archetypes when the results of that filtering get cached (like in FMassEntityQuery)
```

<a id="sym-1461812"></a>

## FMassFragmentRequirements::DoesArchetypeMatchRequirements

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 768 · prototype

```
bool FMassFragmentRequirements::DoesArchetypeMatchRequirements(const FMassElementBitSet & ArchetypeCompositionBitSet) const
```

[Разбор связанной реализации](symbols-1460.md#sym-1459540)

<a id="sym-1461813"></a>

## FMassFragmentRequirements::DoesArchetypeMatchRequirements

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 769 · function

```
bool FMassFragmentRequirements::DoesArchetypeMatchRequirements(const FMassArchetypeCompositionDescriptor & ArchetypeComposition) const
```

AST · строки 769–772

```
771 Возвращает DoesArchetypeMatchRequirements(ArchetypeComposition.GetElementsBitSet())
```

<a id="sym-1461814"></a>

## FMassFragmentRequirements::DoesMatchAnyOptionals

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 773 · prototype

```
bool FMassFragmentRequirements::DoesMatchAnyOptionals(const FMassElementBitSet & ArchetypeCompositionBitSet) const
```

[Разбор связанной реализации](symbols-1460.md#sym-1459538)

<a id="sym-1461815"></a>

## FMassFragmentRequirements::DoesMatchAnyOptionals

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 774 · function

```
bool FMassFragmentRequirements::DoesMatchAnyOptionals(const FMassArchetypeCompositionDescriptor & ArchetypeComposition) const
```

AST · строки 774–777

```
776 Возвращает DoesMatchAnyOptionals(ArchetypeComposition.GetElementsBitSet())
```

<a id="sym-1461816"></a>

## FMassFragmentRequirements::DoesRequireGameThreadExecution

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 779 · prototype

```
bool FMassFragmentRequirements::DoesRequireGameThreadExecution() const
```

[Разбор связанной реализации](symbols-1462.md#sym-1461885)

<a id="sym-1461817"></a>

## FMassFragmentRequirements::ExportRequirements

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 780 · prototype

```
void FMassFragmentRequirements::ExportRequirements(FMassExecutionRequirements & OutRequirements) const
```

[Разбор связанной реализации](symbols-1460.md#sym-1459541)

<a id="sym-1461818"></a>

## FMassFragmentRequirements::SortRequirements

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 785 · prototype

```
void FMassFragmentRequirements::SortRequirements()
```

[Разбор связанной реализации](symbols-1460.md#sym-1459533)

<a id="sym-1461819"></a>

## FMassFragmentRequirements::IncrementChangeCounter

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 787 · prototype

```
void FMassFragmentRequirements::IncrementChangeCounter()
```

[Разбор связанной реализации](symbols-1462.md#sym-1461886)

<a id="sym-1461820"></a>

## FMassFragmentRequirements::ConsumeIncrementalChangesCount

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 788 · prototype

```
void FMassFragmentRequirements::ConsumeIncrementalChangesCount()
```

[Разбор связанной реализации](symbols-1462.md#sym-1461887)

<a id="sym-1461821"></a>

## FMassFragmentRequirements::HasIncrementalChanges

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 789 · prototype

```
bool FMassFragmentRequirements::HasIncrementalChanges() const
```

[Разбор связанной реализации](symbols-1462.md#sym-1461888)

<a id="sym-1461822"></a>

## FMassFragmentRequirements::IsGameThreadOnlySharedFragment

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 796 · prototype

```
bool FMassFragmentRequirements::IsGameThreadOnlySharedFragment(TNotNull<const UScriptStruct * > SharedFragmentType) const
```

[Разбор связанной реализации](symbols-1460.md#sym-1459534)

Комментарий исходника

```
A helper function that passes the query over to CachedEntityManager.
Main purpose is to have the implementation in cpp and not include the EntityManager header here
@todo this function always returns True at the moment, proper implementation waiting for implementation of "type trait information" (WIP)
```

<a id="sym-1461823"></a>

## FMassFragmentRequirements::CacheProperties

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 855 · prototype

```
void FMassFragmentRequirements::CacheProperties() const
```

[Разбор связанной реализации](symbols-1460.md#sym-1459535)

<a id="sym-1461824"></a>

## FMassFragmentRequirements::FMassFragmentRequirements

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 874 · prototype

```
FMassFragmentRequirements::FMassFragmentRequirements(std::initializer_list<UScriptStruct * > InitList)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459545)

<a id="sym-1461825"></a>

## FMassFragmentRequirements::FMassFragmentRequirements

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 877 · prototype

```
FMassFragmentRequirements::FMassFragmentRequirements(TConstArrayView<const UScriptStruct * > InitList)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459546)

<a id="sym-1461826"></a>

## FMassEntityCreationRequirements::AddCreatedArchetype

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 888 · function

```
void FMassEntityCreationRequirements::AddCreatedArchetype(const FMassElementBitSet & InComposition)
```

Передаёт управление Compositions.Add с аргументами InComposition. Сам вызов записан как отдельная инструкция.

AST · строки 888–891

```
890 Вызывает Compositions.Add(InComposition)
```

<a id="sym-1461827"></a>

## FMassEntityCreationRequirements::AddCreatedArchetype

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 893 · function

```
void FMassEntityCreationRequirements::AddCreatedArchetype(FMassElementBitSet && InComposition)
```

AST · строки 893–896

```
895 Вызывает Compositions.Add(MoveTemp(InComposition))
```

<a id="sym-1461828"></a>

## FMassEntityCreationRequirements::ExportRequirements

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 899 · prototype

```
void FMassEntityCreationRequirements::ExportRequirements(FMassExecutionRequirements & OutRequirements) const
```

[Разбор связанной реализации](symbols-1460.md#sym-1459543)

Комментарий исходника

```
Export as "write" access to all fragment types contained in the declared archetypes
```

<a id="sym-1461829"></a>

## FMassEntityCreationRequirements::ResolveArchetypes

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 902 · prototype

```
void FMassEntityCreationRequirements::ResolveArchetypes(const FMassEntityManager & EntityManager)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459544)

Комментарий исходника

```
Populates ArchetypeHandles with all created entity archetypes (EntityManager creates those that don't exist)
```

<a id="sym-1461830"></a>

## FMassEntityCreationRequirements::GetCreatedArchetypes

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 905 · function

```
const TArray<FMassArchetypeHandle> & FMassEntityCreationRequirements::GetCreatedArchetypes()
```

Границы Ctags · строки 905–908

```
907 Возвращает ArchetypeHandles
```

<a id="sym-1461831"></a>

## FMassEntityCreationRequirements::Contains

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 911 · function

```
bool FMassEntityCreationRequirements::Contains(const FMassElementBitSet & Composition) const
```

AST · строки 911–917

```
913 Возвращает Compositions.ContainsByPredicate([&Composition](const FMassElementBitSet& ElementBitSet) { return ElementBitSet.IsEquivalent(Composition); })
```

<a id="sym-1461832"></a>

## FMassEntityCreationRequirements::Contains::__anon638ca0d40c02

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 914 · function

```
FMassEntityCreationRequirements::Contains::__anon638ca0d40c02(const FMassElementBitSet& ElementBitSet)
```

Лямбда AST · строки 914–916

```
913 Захват лямбды — [&Composition]
915 Возвращает ElementBitSet.IsEquivalent(Composition)
```

<a id="sym-1461833"></a>

## FMassEntityCreationRequirements::ClearCreatedArchetypeHandles

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 920 · function

```
void FMassEntityCreationRequirements::ClearCreatedArchetypeHandles()
```

Передаёт управление ArchetypeHandles.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 920–923

```
922 Вызывает ArchetypeHandles.Reset()
```

<a id="sym-1461834"></a>

## FMassEntityCreationRequirements::Reset

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 925 · function

```
void FMassEntityCreationRequirements::Reset()
```

AST · строки 925–929

```
927 Вызывает ArchetypeHandles.Reset()
928 Вызывает Compositions.Reset()
```

<a id="sym-1461835"></a>

## FMassEntityCreationRequirements::IsEmpty

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 931 · function

```
bool FMassEntityCreationRequirements::IsEmpty() const
```

AST · строки 931–934

```
933 Возвращает Compositions.Num() == 0
```

<a id="sym-1461836"></a>

## FMassEntityCreationRequirements::GetCompositions

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 936 · function

```
const TArray<FMassElementBitSet> & FMassEntityCreationRequirements::GetCompositions() const
```

Границы Ctags · строки 936–939

```
938 Возвращает Compositions
```

<a id="sym-1461837"></a>

## FMassEntityCreationRequirements::HasAny

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 941 · function

```
bool FMassEntityCreationRequirements::HasAny(const FMassEntityCreationRequirements & Other) const
```

AST · строки 941–954

```
943 Если (!Compositions.IsEmpty())
945   Перебор — for (const FMassElementBitSet& Composition : Compositions)
947     Если (Other.Contains(Composition))
949       Возвращает true
953 Возвращает false
```

<a id="sym-1461838"></a>

## FMassFragmentRequirementDescription::FMassFragmentRequirementDescription

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 965 · function

```
FMassFragmentRequirementDescription::FMassFragmentRequirementDescription(const UScriptStruct * InStruct,const EMassFragmentAccess InAccessMode,const EMassFragmentPresence InPresence)
```

AST · строки 965–971

```
966 Инициализирует — : StructType(InStruct) , AccessMode(InAccessMode) , Presence(InPresence)
970 Вызывает check(InStruct)
```

<a id="sym-1461839"></a>

## FMassFragmentRequirementDescription::RequiresBinding

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 973 · function

```
bool FMassFragmentRequirementDescription::RequiresBinding() const
```

AST · строки 973–976

```
975 Возвращает (AccessMode != EMassFragmentAccess::None)
```

<a id="sym-1461840"></a>

## FMassFragmentRequirementDescription::IsOptional

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 978 · function

```
bool FMassFragmentRequirementDescription::IsOptional() const
```

AST · строки 978–981

```
980 Возвращает (Presence == EMassFragmentPresence::Optional || Presence == EMassFragmentPresence::Any)
```

<a id="sym-1461841"></a>

## FMassFragmentRequirementDescription::GetStructureSize

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 983 · function

```
int32 FMassFragmentRequirementDescription::GetStructureSize() const
```

Возвращает результат StructType->GetStructureSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 983–986

```
985 Возвращает StructType->GetStructureSize()
```

<a id="sym-1461842"></a>

## FMassFragmentRequirementDescription::GetFName

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 988 · function

```
FName FMassFragmentRequirementDescription::GetFName() const
```

Возвращает результат StructType->GetFName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 988–991

```
990 Возвращает StructType->GetFName()
```

<a id="sym-1461843"></a>

## FMassSubsystemRequirements::GetRequiredConstSubsystems

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 993 · function

```
const FMassExternalSubsystemBitSet & FMassSubsystemRequirements::GetRequiredConstSubsystems() const
```

Границы Ctags · строки 993–996

```
995 Возвращает RequiredConstSubsystems
```

<a id="sym-1461844"></a>

## FMassSubsystemRequirements::GetRequiredMutableSubsystems

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 998 · function

```
const FMassExternalSubsystemBitSet & FMassSubsystemRequirements::GetRequiredMutableSubsystems() const
```

Границы Ctags · строки 998–1001

```
1000 Возвращает RequiredMutableSubsystems
```

<a id="sym-1461845"></a>

## FMassSubsystemRequirements::IsEmpty

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 1003 · function

```
bool FMassSubsystemRequirements::IsEmpty() const
```

AST · строки 1003–1006

```
1005 Возвращает RequiredConstSubsystems.IsEmpty() && RequiredMutableSubsystems.IsEmpty()
```

<a id="sym-1461846"></a>

## FMassSubsystemRequirements::DoesRequireGameThreadExecution

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 1008 · function

```
bool FMassSubsystemRequirements::DoesRequireGameThreadExecution() const
```

AST · строки 1008–1011

```
1010 Возвращает bRequiresGameThreadExecution
```

<a id="sym-1461847"></a>

## GetTypeHash

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 1013 · function

```
uint32 GetTypeHash(const FMassSubsystemRequirements & Instance)
```

AST · строки 1013–1016

```
1015 Возвращает HashCombine(GetTypeHash(Instance.RequiredConstSubsystems), GetTypeHash(Instance.RequiredMutableSubsystems))
```

<a id="sym-1461848"></a>

## FMassFragmentRequirements::AddTagRequirements

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 1019 · function

```
FMassFragmentRequirements & FMassFragmentRequirements::AddTagRequirements(const FMassTagBitSet & TagBitSet)
```

Границы Ctags · строки 1019–1025

```
1021 Обновляет RequiredAllTags операцией += с TagBitSet
1023 Вызывает IncrementChangeCounter()
1024 Возвращает *this
```

<a id="sym-1461849"></a>

## FMassFragmentRequirements::AddTagRequirements

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 1028 · function

```
FMassFragmentRequirements & FMassFragmentRequirements::AddTagRequirements(const FMassTagBitSet & TagBitSet)
```

Границы Ctags · строки 1028–1034

```
1030 Обновляет RequiredAnyTags операцией += с TagBitSet
1032 Вызывает IncrementChangeCounter()
1033 Возвращает *this
```

<a id="sym-1461850"></a>

## FMassFragmentRequirements::AddTagRequirements

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 1037 · function

```
FMassFragmentRequirements & FMassFragmentRequirements::AddTagRequirements(const FMassTagBitSet & TagBitSet)
```

Границы Ctags · строки 1037–1043

```
1039 Обновляет RequiredNoneTags операцией += с TagBitSet
1041 Вызывает IncrementChangeCounter()
1042 Возвращает *this
```

<a id="sym-1461851"></a>

## FMassFragmentRequirements::AddTagRequirements

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 1046 · function

```
FMassFragmentRequirements & FMassFragmentRequirements::AddTagRequirements(const FMassTagBitSet & TagBitSet)
```

Границы Ctags · строки 1046–1052

```
1048 Обновляет RequiredOptionalTags операцией += с TagBitSet
1050 Вызывает IncrementChangeCounter()
1051 Возвращает *this
```

<a id="sym-1461852"></a>

## FMassFragmentRequirements::GetFragmentRequirements

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 1054 · function

```
TConstArrayView<FMassFragmentRequirementDescription> FMassFragmentRequirements::GetFragmentRequirements() const
```

AST · строки 1054–1057

```
1056 Возвращает FragmentRequirements
```

<a id="sym-1461853"></a>

## FMassFragmentRequirements::GetChunkFragmentRequirements

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 1059 · function

```
TConstArrayView<FMassFragmentRequirementDescription> FMassFragmentRequirements::GetChunkFragmentRequirements() const
```

AST · строки 1059–1062

```
1061 Возвращает ChunkFragmentRequirements
```

<a id="sym-1461854"></a>

## FMassFragmentRequirements::GetConstSharedFragmentRequirements

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 1064 · function

```
TConstArrayView<FMassFragmentRequirementDescription> FMassFragmentRequirements::GetConstSharedFragmentRequirements() const
```

AST · строки 1064–1067

```
1066 Возвращает ConstSharedFragmentRequirements
```

<a id="sym-1461855"></a>

## FMassFragmentRequirements::GetSharedFragmentRequirements

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 1069 · function

```
TConstArrayView<FMassFragmentRequirementDescription> FMassFragmentRequirements::GetSharedFragmentRequirements() const
```

AST · строки 1069–1072

```
1071 Возвращает SharedFragmentRequirements
```

<a id="sym-1461856"></a>

## FMassFragmentRequirements::GetRequiredAllFragments

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 1074 · function

```
const FMassFragmentBitSet & FMassFragmentRequirements::GetRequiredAllFragments() const
```

Границы Ctags · строки 1074–1077

```
1076 Возвращает RequiredAllFragments
```

<a id="sym-1461857"></a>

## FMassFragmentRequirements::GetRequiredAnyFragments

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 1079 · function

```
const FMassFragmentBitSet & FMassFragmentRequirements::GetRequiredAnyFragments() const
```

Границы Ctags · строки 1079–1082

```
1081 Возвращает RequiredAnyFragments
```

<a id="sym-1461858"></a>

## FMassFragmentRequirements::GetRequiredOptionalFragments

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 1084 · function

```
const FMassFragmentBitSet & FMassFragmentRequirements::GetRequiredOptionalFragments() const
```

Границы Ctags · строки 1084–1087

```
1086 Возвращает RequiredOptionalFragments
```

<a id="sym-1461859"></a>

## FMassFragmentRequirements::GetRequiredNoneFragments

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 1089 · function

```
const FMassFragmentBitSet & FMassFragmentRequirements::GetRequiredNoneFragments() const
```

Границы Ctags · строки 1089–1092

```
1091 Возвращает RequiredNoneFragments
```

<a id="sym-1461860"></a>

## FMassFragmentRequirements::GetRequiredAllTags

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 1094 · function

```
const FMassTagBitSet & FMassFragmentRequirements::GetRequiredAllTags() const
```

Границы Ctags · строки 1094–1097

```
1096 Возвращает RequiredAllTags
```

<a id="sym-1461861"></a>

## FMassFragmentRequirements::GetRequiredAnyTags

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 1099 · function

```
const FMassTagBitSet & FMassFragmentRequirements::GetRequiredAnyTags() const
```

Границы Ctags · строки 1099–1102

```
1101 Возвращает RequiredAnyTags
```

<a id="sym-1461862"></a>

## FMassFragmentRequirements::GetRequiredNoneTags

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 1104 · function

```
const FMassTagBitSet & FMassFragmentRequirements::GetRequiredNoneTags() const
```

Границы Ctags · строки 1104–1107

```
1106 Возвращает RequiredNoneTags
```

<a id="sym-1461863"></a>

## FMassFragmentRequirements::GetRequiredOptionalTags

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 1109 · function

```
const FMassTagBitSet & FMassFragmentRequirements::GetRequiredOptionalTags() const
```

Границы Ctags · строки 1109–1112

```
1111 Возвращает RequiredOptionalTags
```

<a id="sym-1461864"></a>

## FMassFragmentRequirements::GetRequiredAllChunkFragments

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 1114 · function

```
const FMassChunkFragmentBitSet & FMassFragmentRequirements::GetRequiredAllChunkFragments() const
```

Границы Ctags · строки 1114–1117

```
1116 Возвращает RequiredAllChunkFragments
```

<a id="sym-1461865"></a>

## FMassFragmentRequirements::GetRequiredOptionalChunkFragments

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 1119 · function

```
const FMassChunkFragmentBitSet & FMassFragmentRequirements::GetRequiredOptionalChunkFragments() const
```

Границы Ctags · строки 1119–1122

```
1121 Возвращает RequiredOptionalChunkFragments
```

<a id="sym-1461866"></a>

## FMassFragmentRequirements::GetRequiredNoneChunkFragments

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 1124 · function

```
const FMassChunkFragmentBitSet & FMassFragmentRequirements::GetRequiredNoneChunkFragments() const
```

Границы Ctags · строки 1124–1127

```
1126 Возвращает RequiredNoneChunkFragments
```

<a id="sym-1461867"></a>

## FMassFragmentRequirements::GetRequiredAllSharedFragments

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 1129 · function

```
const FMassSharedFragmentBitSet & FMassFragmentRequirements::GetRequiredAllSharedFragments() const
```

Границы Ctags · строки 1129–1132

```
1131 Возвращает RequiredAllSharedFragments
```

<a id="sym-1461868"></a>

## FMassFragmentRequirements::GetRequiredOptionalSharedFragments

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 1134 · function

```
const FMassSharedFragmentBitSet & FMassFragmentRequirements::GetRequiredOptionalSharedFragments() const
```

Границы Ctags · строки 1134–1137

```
1136 Возвращает RequiredOptionalSharedFragments
```

<a id="sym-1461869"></a>

## FMassFragmentRequirements::GetRequiredNoneSharedFragments

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 1139 · function

```
const FMassSharedFragmentBitSet & FMassFragmentRequirements::GetRequiredNoneSharedFragments() const
```

Границы Ctags · строки 1139–1142

```
1141 Возвращает RequiredNoneSharedFragments
```

<a id="sym-1461870"></a>

## FMassFragmentRequirements::GetRequiredAllConstSharedFragments

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 1144 · function

```
const FMassConstSharedFragmentBitSet & FMassFragmentRequirements::GetRequiredAllConstSharedFragments() const
```

Границы Ctags · строки 1144–1147

```
1146 Возвращает RequiredAllConstSharedFragments
```

<a id="sym-1461871"></a>

## FMassFragmentRequirements::GetRequiredOptionalConstSharedFragments

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 1149 · function

```
const FMassConstSharedFragmentBitSet & FMassFragmentRequirements::GetRequiredOptionalConstSharedFragments() const
```

Границы Ctags · строки 1149–1152

```
1151 Возвращает RequiredOptionalConstSharedFragments
```

<a id="sym-1461872"></a>

## FMassFragmentRequirements::GetRequiredNoneConstSharedFragments

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 1154 · function

```
const FMassConstSharedFragmentBitSet & FMassFragmentRequirements::GetRequiredNoneConstSharedFragments() const
```

Границы Ctags · строки 1154–1157

```
1156 Возвращает RequiredNoneConstSharedFragments
```

<a id="sym-1461873"></a>

## FMassFragmentRequirements::GetRequiredAllSparseElements

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 1159 · function

```
const FMassElementBitSet & FMassFragmentRequirements::GetRequiredAllSparseElements() const
```

Границы Ctags · строки 1159–1162

```
1161 Возвращает RequiredAllSparseElements
```

<a id="sym-1461874"></a>

## FMassFragmentRequirements::GetRequiredAnySparseElements

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 1164 · function

```
const FMassElementBitSet & FMassFragmentRequirements::GetRequiredAnySparseElements() const
```

Границы Ctags · строки 1164–1167

```
1166 Возвращает RequiredAnySparseElements
```

<a id="sym-1461875"></a>

## FMassFragmentRequirements::GetRequiredOptionalSparseElements

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 1169 · function

```
const FMassElementBitSet & FMassFragmentRequirements::GetRequiredOptionalSparseElements() const
```

Границы Ctags · строки 1169–1172

```
1171 Возвращает RequiredOptionalSparseElements
```

<a id="sym-1461876"></a>

## FMassFragmentRequirements::GetRequiredNoneSparseElements

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 1174 · function

```
const FMassElementBitSet & FMassFragmentRequirements::GetRequiredNoneSparseElements() const
```

Границы Ctags · строки 1174–1177

```
1176 Возвращает RequiredNoneSparseElements
```

<a id="sym-1461877"></a>

## FMassFragmentRequirements::GetIndirectReadOnlyFragments

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 1179 · function

```
const FMassFragmentBitSet & FMassFragmentRequirements::GetIndirectReadOnlyFragments() const
```

Границы Ctags · строки 1179–1182

```
1181 Возвращает IndirectReadOnlyFragments
```

<a id="sym-1461878"></a>

## FMassFragmentRequirements::GetIndirectReadWriteFragments

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 1184 · function

```
const FMassFragmentBitSet & FMassFragmentRequirements::GetIndirectReadWriteFragments() const
```

Границы Ctags · строки 1184–1187

```
1186 Возвращает IndirectReadWriteFragments
```

<a id="sym-1461879"></a>

## FMassFragmentRequirements::IsInitialized

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 1189 · function

```
bool FMassFragmentRequirements::IsInitialized() const
```

AST · строки 1189–1192

```
1191 Возвращает bInitialized
```

<a id="sym-1461880"></a>

## FMassFragmentRequirements::HasPositiveRequirements

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 1194 · function

```
bool FMassFragmentRequirements::HasPositiveRequirements() const
```

AST · строки 1194–1197

```
1196 Возвращает bHasPositiveRequirements
```

<a id="sym-1461881"></a>

## FMassFragmentRequirements::HasNegativeRequirements

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 1199 · function

```
bool FMassFragmentRequirements::HasNegativeRequirements() const
```

AST · строки 1199–1202

```
1201 Возвращает bHasNegativeRequirements
```

<a id="sym-1461882"></a>

## FMassFragmentRequirements::HasOptionalRequirements

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 1204 · function

```
bool FMassFragmentRequirements::HasOptionalRequirements() const
```

AST · строки 1204–1207

```
1206 Возвращает bHasOptionalRequirements
```

<a id="sym-1461883"></a>

## FMassFragmentRequirements::HasSparseRequirements

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 1209 · function

```
bool FMassFragmentRequirements::HasSparseRequirements() const
```

AST · строки 1209–1212

```
1211 Возвращает bHasSparseRequirements
```

<a id="sym-1461884"></a>

## FMassFragmentRequirements::HasLinkedEntityRequirements

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 1214 · function

```
bool FMassFragmentRequirements::HasLinkedEntityRequirements() const
```

AST · строки 1214–1217

```
1216 Возвращает !LinkedEntityFragmentRequirements.IsEmpty()
```

<a id="sym-1461885"></a>

## FMassFragmentRequirements::DoesRequireGameThreadExecution

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 1219 · function

```
bool FMassFragmentRequirements::DoesRequireGameThreadExecution() const
```

AST · строки 1219–1222

```
1221 Возвращает bRequiresGameThreadExecution
```

<a id="sym-1461886"></a>

## FMassFragmentRequirements::IncrementChangeCounter

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 1224 · function

```
void FMassFragmentRequirements::IncrementChangeCounter()
```

AST · строки 1224–1228

```
1226 Операция — ++IncrementalChangesCount
1227 Записывает в bPropertiesCached значение false
```

<a id="sym-1461887"></a>

## FMassFragmentRequirements::ConsumeIncrementalChangesCount

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 1230 · function

```
void FMassFragmentRequirements::ConsumeIncrementalChangesCount()
```

Выполняет присваивание IncrementalChangesCount из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1230–1233

```
1232 Записывает в IncrementalChangesCount значение 0
```

<a id="sym-1461888"></a>

## FMassFragmentRequirements::HasIncrementalChanges

Source/Runtime/MassEntity/Public/MassRequirements.h, строка 1235 · function

```
bool FMassFragmentRequirements::HasIncrementalChanges() const
```

Результат определяет оператор > для левого операнда IncrementalChangesCount и правого операнда 0.

AST · строки 1235–1238

```
1237 Возвращает IncrementalChangesCount > 0
```

<a id="sym-1461889"></a>

## UMassModuleSettings::PostInitProperties

Source/Runtime/MassEntity/Public/MassSettings.h, строка 21 · prototype

```
UE_API void UMassModuleSettings::PostInitProperties()
```

[Разбор связанной реализации](symbols-1460.md#sym-1459547)

<a id="sym-1461890"></a>

## UMassSettings::RegisterModuleSettings

Source/Runtime/MassEntity/Public/MassSettings.h, строка 31 · prototype

```
UE_API void UMassSettings::RegisterModuleSettings(UMassModuleSettings & SettingsCDO)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459548)

<a id="sym-1461891"></a>

## UE::Mass::FSparseElementsStorage::FTypeConfig::FTypeConfig

Source/Runtime/MassEntity/Public/MassSparseElementsStorage.h, строка 54 · function

```
UE::Mass::FSparseElementsStorage::FTypeConfig::FTypeConfig(TNotNull<const UScriptStruct * > InElementType)
```

AST · строки 54–58

```
55 Инициализирует — : AllocSizePerElement(InElementType->GetStructureSize()) , ElementType(InElementType)
57 Пустое тело функции.
```

<a id="sym-1461892"></a>

## UE::Mass::FSparseElementsStorage::FTypeConfig::FTypeConfig

Source/Runtime/MassEntity/Public/MassSparseElementsStorage.h, строка 59 · prototype

```
UE::Mass::FSparseElementsStorage::FTypeConfig::FTypeConfig(const FTypeConfig &)
```

Явное объявление · строки 59–59

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1461893"></a>

## UE::Mass::FSparseElementsStorage::FTypeConfig::GetElementSize

Source/Runtime/MassEntity/Public/MassSparseElementsStorage.h, строка 61 · function

```
SIZE_T UE::Mass::FSparseElementsStorage::FTypeConfig::GetElementSize() const
```

AST · строки 61–64

```
63 Возвращает AllocSizePerElement
```

<a id="sym-1461894"></a>

## UE::Mass::FSparseElementsStorage::FTypeConfig::GetType

Source/Runtime/MassEntity/Public/MassSparseElementsStorage.h, строка 66 · function

```
const UScriptStruct * UE::Mass::FSparseElementsStorage::FTypeConfig::GetType() const
```

AST · строки 66–69

```
68 Возвращает ElementType
```

<a id="sym-1461895"></a>

## UE::Mass::FSparseElementsStorage::FTypeConfig::SetElementsPerChunk

Source/Runtime/MassEntity/Public/MassSparseElementsStorage.h, строка 75 · function

```
uint32 UE::Mass::FSparseElementsStorage::FTypeConfig::SetElementsPerChunk(uint32 InElementsPerChunk)
```

AST · строки 75–85

```
77 Объявляет — constexpr uint32 MinElementsPerChunk = 1u << 5;
78 Объявляет — constexpr uint32 MaxChunkShift = 32 - 5;
79 Записывает в InElementsPerChunk значение FMath::Max(InElementsPerChunk, MinElementsPerChunk)
80 Записывает в ChunkIndexShift значение FMath::FloorLog2(InElementsPerChunk)
81 Вызывает check(ChunkIndexShift < MaxChunkShift)
82 Записывает в ElementsPerChunk значение (1u << ChunkIndexShift)
83 Записывает в ElementIndexMask значение ElementsPerChunk - 1
84 Возвращает ElementsPerChunk
```

<a id="sym-1461896"></a>

## UE::Mass::FSparseElementsStorage::FTypeConfig::GetChunkIndexShift

Source/Runtime/MassEntity/Public/MassSparseElementsStorage.h, строка 87 · function

```
uint32 UE::Mass::FSparseElementsStorage::FTypeConfig::GetChunkIndexShift() const
```

AST · строки 87–90

```
89 Возвращает ChunkIndexShift
```

<a id="sym-1461897"></a>

## UE::Mass::FSparseElementsStorage::FTypeConfig::GetElementsPerChunk

Source/Runtime/MassEntity/Public/MassSparseElementsStorage.h, строка 92 · function

```
uint32 UE::Mass::FSparseElementsStorage::FTypeConfig::GetElementsPerChunk() const
```

AST · строки 92–95

```
94 Возвращает ElementsPerChunk
```

<a id="sym-1461898"></a>

## UE::Mass::FSparseElementsStorage::FTypeConfig::FTypeConfig

Source/Runtime/MassEntity/Public/MassSparseElementsStorage.h, строка 99 · prototype

```
UE::Mass::FSparseElementsStorage::FTypeConfig::FTypeConfig()
```

[Разбор связанной реализации](symbols-1460.md#sym-1459551)

<a id="sym-1461899"></a>

## UE::Mass::FSparseElementsStorage::FPackedStructDataChunk::FPackedStructDataChunk

Source/Runtime/MassEntity/Public/MassSparseElementsStorage.h, строка 115 · prototype

```
UE::Mass::FSparseElementsStorage::FPackedStructDataChunk::FPackedStructDataChunk()
```

Явное объявление · строки 115–115

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1461900"></a>

## UE::Mass::FSparseElementsStorage::FPackedStructDataChunk::FPackedStructDataChunk

Source/Runtime/MassEntity/Public/MassSparseElementsStorage.h, строка 117 · prototype

```
UE::Mass::FSparseElementsStorage::FPackedStructDataChunk::FPackedStructDataChunk(const FPackedStructDataChunk &)
```

Явное объявление · строки 117–117

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1461901"></a>

## UE::Mass::FSparseElementsStorage::FPackedStructDataChunk::operator =

Source/Runtime/MassEntity/Public/MassSparseElementsStorage.h, строка 118 · prototype

```
FPackedStructDataChunk & UE::Mass::FSparseElementsStorage::FPackedStructDataChunk::operator =(const FPackedStructDataChunk &)
```

Явное объявление · строки 118–118

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1461902"></a>

## UE::Mass::FSparseElementsStorage::FPackedStructDataChunk::FPackedStructDataChunk

Source/Runtime/MassEntity/Public/MassSparseElementsStorage.h, строка 121 · function

```
UE::Mass::FSparseElementsStorage::FPackedStructDataChunk::FPackedStructDataChunk(FPackedStructDataChunk && Other)
```

AST · строки 121–128

```
122 Инициализирует — : RawMemory(Other.RawMemory) , OccupationMask(MoveTemp(Other.OccupationMask)) , NumElements(Other.NumElements)
126 Записывает в Other.RawMemory значение nullptr
127 Записывает в Other.NumElements значение 0
```

<a id="sym-1461903"></a>

## UE::Mass::FSparseElementsStorage::FPackedStructDataChunk::operator =

Source/Runtime/MassEntity/Public/MassSparseElementsStorage.h, строка 130 · function

```
FPackedStructDataChunk & UE::Mass::FSparseElementsStorage::FPackedStructDataChunk::operator =(FPackedStructDataChunk && Other)
```

Границы Ctags · строки 130–147

```
132 Если (this != &Other)
134   Если (RawMemory)
136     Вызывает FMemory::Free(RawMemory)
139   Записывает в RawMemory значение Other.RawMemory
140   Записывает в OccupationMask значение MoveTemp(Other.OccupationMask)
141   Записывает в NumElements значение Other.NumElements
143   Записывает в Other.RawMemory значение nullptr
144   Записывает в Other.NumElements значение 0
146 Возвращает *this
```

<a id="sym-1461904"></a>

## UE::Mass::FSparseElementsStorage::FPackedStructDataChunk::~FPackedStructDataChunk

Source/Runtime/MassEntity/Public/MassSparseElementsStorage.h, строка 149 · function

```
UE::Mass::FSparseElementsStorage::FPackedStructDataChunk::~FPackedStructDataChunk()
```

AST · строки 149–156

```
151 Если (RawMemory != nullptr)
153   Вызывает FMemory::Free(RawMemory)
154   Записывает в RawMemory значение nullptr
```

<a id="sym-1461905"></a>

## UE::Mass::FSparseElementsStorage::FPackedStructDataChunk::Init

Source/Runtime/MassEntity/Public/MassSparseElementsStorage.h, строка 158 · function

```
void UE::Mass::FSparseElementsStorage::FPackedStructDataChunk::Init(const int32 MaxElements,const SIZE_T ElementSize)
```

AST · строки 158–162

```
160 Вызывает OccupationMask.Init(false, MaxElements)
161 Записывает в RawMemory значение static_cast<uint8*>(FMemory::Malloc(MaxElements * ElementSize))
```

<a id="sym-1461906"></a>

## UE::Mass::FSparseElementsStorage::FPackedStructDataChunk::IsInitialized

Source/Runtime/MassEntity/Public/MassSparseElementsStorage.h, строка 164 · function

```
bool UE::Mass::FSparseElementsStorage::FPackedStructDataChunk::IsInitialized() const
```

Результат определяет оператор != для левого операнда RawMemory и правого операнда nullptr.

AST · строки 164–167

```
166 Возвращает RawMemory != nullptr
```

<a id="sym-1461907"></a>

## UE::Mass::FSparseElementsStorage::FPackedStructDataChunk::HasElement

Source/Runtime/MassEntity/Public/MassSparseElementsStorage.h, строка 169 · function

```
bool UE::Mass::FSparseElementsStorage::FPackedStructDataChunk::HasElement(const uint32 ElementIndex)
```

AST · строки 169–173

```
171 Вызывает checkSlow(OccupationMask.IsValidIndex(ElementIndex))
172 Возвращает OccupationMask[ElementIndex]
```

<a id="sym-1461908"></a>

## UE::Mass::FSparseElementsStorage::FPackedStructDataChunk::GetElement

Source/Runtime/MassEntity/Public/MassSparseElementsStorage.h, строка 176 · function

```
uint8 * UE::Mass::FSparseElementsStorage::FPackedStructDataChunk::GetElement(const uint32 ElementIndex,const SIZE_T ElementSize)
```

AST · строки 176–180

```
178 Вызывает checkSlow(OccupationMask.IsValidIndex(ElementIndex))
179 Возвращает OccupationMask[ElementIndex] ? &RawMemory[ElementSize * ElementIndex] : nullptr
```

<a id="sym-1461909"></a>

## UE::Mass::FSparseElementsStorage::FPackedStructDataChunk::GetElement

Source/Runtime/MassEntity/Public/MassSparseElementsStorage.h, строка 182 · function

```
const uint8 * UE::Mass::FSparseElementsStorage::FPackedStructDataChunk::GetElement(const uint32 ElementIndex,const SIZE_T ElementSize) const
```

AST · строки 182–186

```
184 Вызывает checkSlow(OccupationMask.IsValidIndex(ElementIndex))
185 Возвращает OccupationMask[ElementIndex] ? &RawMemory[ElementSize * ElementIndex] : nullptr
```

<a id="sym-1461910"></a>

## UE::Mass::FSparseElementsStorage::FPackedStructDataChunk::Add

Source/Runtime/MassEntity/Public/MassSparseElementsStorage.h, строка 189 · function

```
uint8 * UE::Mass::FSparseElementsStorage::FPackedStructDataChunk::Add(const uint32 ElementIndex,const SIZE_T ElementSize)
```

AST · строки 189–195

```
191 Вызывает checkSlow(HasElement(ElementIndex) == false)
192 Записывает в OccupationMask[ElementIndex] значение true
193 Операция — ++NumElements
194 Возвращает &RawMemory[ElementSize * ElementIndex]
```

<a id="sym-1461911"></a>

## UE::Mass::FSparseElementsStorage::FPackedStructDataChunk::Remove

Source/Runtime/MassEntity/Public/MassSparseElementsStorage.h, строка 197 · function

```
uint8 * UE::Mass::FSparseElementsStorage::FPackedStructDataChunk::Remove(const uint32 ElementIndex,const SIZE_T ElementSize)
```

AST · строки 197–206

```
199 Если (HasElement(ElementIndex))
201   Записывает в OccupationMask[ElementIndex] значение false
202   Операция — --NumElements
203   Возвращает &RawMemory[ElementSize * ElementIndex]
205 Возвращает nullptr
```

<a id="sym-1461912"></a>

## UE::Mass::FSparseElementsStorage::FPackedStructDataChunk::GetElementUnsafe

Source/Runtime/MassEntity/Public/MassSparseElementsStorage.h, строка 209 · function

```
uint8 * UE::Mass::FSparseElementsStorage::FPackedStructDataChunk::GetElementUnsafe(const uint32 ElementIndex,const SIZE_T ElementSize) const
```

AST · строки 209–212

```
211 Возвращает &RawMemory[ElementSize * ElementIndex]
```

<a id="sym-1461913"></a>

## UE::Mass::FSparseElementsStorage::FTypePool::FTypePool

Source/Runtime/MassEntity/Public/MassSparseElementsStorage.h, строка 217 · prototype

```
UE::Mass::FSparseElementsStorage::FTypePool::FTypePool()
```

Явное объявление · строки 217–217

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1461914"></a>

## UE::Mass::FSparseElementsStorage::FTypePool::FTypePool

Source/Runtime/MassEntity/Public/MassSparseElementsStorage.h, строка 218 · function

```
UE::Mass::FSparseElementsStorage::FTypePool::FTypePool(const FTypeConfig & InConfig)
```

AST · строки 218–221

```
219 Инициализирует — : Config(InConfig)
220 Пустое тело функции.
```

<a id="sym-1461915"></a>

## UE::Mass::FSparseElementsStorage::FTypePool::~FTypePool

Source/Runtime/MassEntity/Public/MassSparseElementsStorage.h, строка 222 · prototype

```
UE_API UE::Mass::FSparseElementsStorage::FTypePool::~FTypePool()
```

[Разбор связанной реализации](symbols-1460.md#sym-1459552)

<a id="sym-1461916"></a>

## UE::Mass::FSparseElementsStorage::FTypePool::Add

Source/Runtime/MassEntity/Public/MassSparseElementsStorage.h, строка 224 · prototype

```
TNotNull<uint8 * > UE::Mass::FSparseElementsStorage::FTypePool::Add(uint32 EntityIndex)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459553)

<a id="sym-1461917"></a>

## UE::Mass::FSparseElementsStorage::FTypePool::Add

Source/Runtime/MassEntity/Public/MassSparseElementsStorage.h, строка 225 · prototype

```
TNotNull<uint8 * > UE::Mass::FSparseElementsStorage::FTypePool::Add(uint32 EntityIndex,TNotNull<const uint8 * > SourceData)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459554)

<a id="sym-1461918"></a>

## UE::Mass::FSparseElementsStorage::FTypePool::AddMove

Source/Runtime/MassEntity/Public/MassSparseElementsStorage.h, строка 226 · prototype

```
TNotNull<uint8 * > UE::Mass::FSparseElementsStorage::FTypePool::AddMove(uint32 EntityIndex,TNotNull<uint8 * > SourceData)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459555)

<a id="sym-1461919"></a>

## UE::Mass::FSparseElementsStorage::FTypePool::Add_GetView

Source/Runtime/MassEntity/Public/MassSparseElementsStorage.h, строка 227 · prototype

```
FStructView UE::Mass::FSparseElementsStorage::FTypePool::Add_GetView(uint32 EntityIndex)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459556)

<a id="sym-1461920"></a>

## UE::Mass::FSparseElementsStorage::FTypePool::Remove

Source/Runtime/MassEntity/Public/MassSparseElementsStorage.h, строка 228 · prototype

```
bool UE::Mass::FSparseElementsStorage::FTypePool::Remove(uint32 EntityIndex)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459557)

<a id="sym-1461921"></a>

## UE::Mass::FSparseElementsStorage::FTypePool::Get

Source/Runtime/MassEntity/Public/MassSparseElementsStorage.h, строка 229 · prototype

```
FConstStructView UE::Mass::FSparseElementsStorage::FTypePool::Get(uint32 EntityIndex) const
```

[Разбор связанной реализации](symbols-1460.md#sym-1459558)

<a id="sym-1461922"></a>

## UE::Mass::FSparseElementsStorage::FTypePool::GetMutable

Source/Runtime/MassEntity/Public/MassSparseElementsStorage.h, строка 230 · prototype

```
FStructView UE::Mass::FSparseElementsStorage::FTypePool::GetMutable(uint32 EntityIndex)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459559)

<a id="sym-1461923"></a>

## UE::Mass::FSparseElementsStorage::FTypePool::GetOrCreateMutable

Source/Runtime/MassEntity/Public/MassSparseElementsStorage.h, строка 231 · prototype

```
FStructView UE::Mass::FSparseElementsStorage::FTypePool::GetOrCreateMutable(uint32 EntityIndex)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459560)

<a id="sym-1461924"></a>

## UE::Mass::FSparseElementsStorage::FTypePool::GetNumElements

Source/Runtime/MassEntity/Public/MassSparseElementsStorage.h, строка 233 · function

```
uint32 UE::Mass::FSparseElementsStorage::FTypePool::GetNumElements() const
```

AST · строки 233–236

```
235 Возвращает NumElements
```

<a id="sym-1461925"></a>

## UE::Mass::FSparseElementsStorage::FTypePool::GetDummyPool

Source/Runtime/MassEntity/Public/MassSparseElementsStorage.h, строка 238 · prototype

```
UE_API FTypePool & UE::Mass::FSparseElementsStorage::FTypePool::GetDummyPool()
```

[Разбор связанной реализации](symbols-1460.md#sym-1459564)

<a id="sym-1461926"></a>

## UE::Mass::FSparseElementsStorage::FTypePool::GetChunkIndex

Source/Runtime/MassEntity/Public/MassSparseElementsStorage.h, строка 243 · function

```
uint32 UE::Mass::FSparseElementsStorage::FTypePool::GetChunkIndex(const uint32 EntityIndex) const
```

AST · строки 243–246

```
245 Возвращает EntityIndex >> Config.ChunkIndexShift
```

<a id="sym-1461927"></a>

## UE::Mass::FSparseElementsStorage::FTypePool::GetElementIndex

Source/Runtime/MassEntity/Public/MassSparseElementsStorage.h, строка 248 · function

```
uint32 UE::Mass::FSparseElementsStorage::FTypePool::GetElementIndex(const uint32 EntityIndex) const
```

AST · строки 248–251

```
250 Возвращает EntityIndex & Config.ElementIndexMask
```

<a id="sym-1461928"></a>

## UE::Mass::FSparseElementsStorage::FTypePool::GetPackedData

Source/Runtime/MassEntity/Public/MassSparseElementsStorage.h, строка 253 · prototype

```
FPackedStructDataChunk * UE::Mass::FSparseElementsStorage::FTypePool::GetPackedData(uint32 ChunkIndex)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459561)

<a id="sym-1461929"></a>

## UE::Mass::FSparseElementsStorage::FTypePool::GetPackedData

Source/Runtime/MassEntity/Public/MassSparseElementsStorage.h, строка 254 · prototype

```
const FPackedStructDataChunk * UE::Mass::FSparseElementsStorage::FTypePool::GetPackedData(uint32 ChunkIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1461930"></a>

## UE::Mass::FSparseElementsStorage::FTypePool::GetOrCreatePackedData

Source/Runtime/MassEntity/Public/MassSparseElementsStorage.h, строка 255 · prototype

```
FPackedStructDataChunk & UE::Mass::FSparseElementsStorage::FTypePool::GetOrCreatePackedData(uint32 ChunkIndex)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459563)

<a id="sym-1461931"></a>

## UE::Mass::FSparseElementsStorage::FTypePool::GetChunkAndElementIndex

Source/Runtime/MassEntity/Public/MassSparseElementsStorage.h, строка 257 · function

```
void UE::Mass::FSparseElementsStorage::FTypePool::GetChunkAndElementIndex(const uint32 EntityIndex,uint32 & OutChunkIndex,uint32 & OutElementIndex) const
```

AST · строки 257–261

```
259 Записывает в OutChunkIndex значение GetChunkIndex(EntityIndex)
260 Записывает в OutElementIndex значение GetElementIndex(EntityIndex)
```

<a id="sym-1461932"></a>

## UE::Mass::FSparseElementsStorage::Deinitialize

Source/Runtime/MassEntity/Public/MassSparseElementsStorage.h, строка 270 · prototype

```
UE_API void UE::Mass::FSparseElementsStorage::Deinitialize()
```

[Разбор связанной реализации](symbols-1460.md#sym-1459566)

<a id="sym-1461933"></a>

## UE::Mass::FSparseElementsStorage::CreateElementIterator

Source/Runtime/MassEntity/Public/MassSparseElementsStorage.h, строка 276 · prototype

```
FSparseElementIterator UE::Mass::FSparseElementsStorage::CreateElementIterator(TNotNull<const UScriptStruct * > ElementType)
```

[Разбор связанной реализации](symbols-1462.md#sym-1461968)

Комментарий исходника

```
Creates and instance of FSparseElementIterator that can be used to iterate over all available
instances of sparse fragment of type ElementType
```

<a id="sym-1461934"></a>

## UE::Mass::FSparseElementsStorage::AddElementToEntity

Source/Runtime/MassEntity/Public/MassSparseElementsStorage.h, строка 278 · prototype

```
UE_API FStructView UE::Mass::FSparseElementsStorage::AddElementToEntity(FMassEntityHandle EntityHandle,TNotNull<const UScriptStruct * > ElementType)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459570)

<a id="sym-1461935"></a>

## UE::Mass::FSparseElementsStorage::AddElementToEntity

Source/Runtime/MassEntity/Public/MassSparseElementsStorage.h, строка 282 · function

```
requires CFragment<T> T & UE::Mass::FSparseElementsStorage::AddElementToEntity(FMassEntityHandle EntityHandle)
```

Границы Ctags · строки 282–285

```
284 Возвращает AddElementToEntity(EntityHandle, T::StaticStruct()).template Get<T>()
```

<a id="sym-1461936"></a>

## UE::Mass::FSparseElementsStorage::AddElementInstanceToEntity

Source/Runtime/MassEntity/Public/MassSparseElementsStorage.h, строка 287 · function

```
FStructView UE::Mass::FSparseElementsStorage::AddElementInstanceToEntity(FMassEntityHandle EntityHandle,const FConstStructView Instance)
```

AST · строки 287–294

```
289 Объявляет — const UScriptStruct* FragmentType = Instance.GetScriptStruct();
290 Вызывает checkfSlow(IsA<FMassFragment>(FragmentType) && IsSparse(FragmentType), TEXT("%s is not a sparse fragment type"), *GetNameSafe(FragmentType))
291 Объявляет — FStructView ElementInstance = AddElementToEntity(EntityHandle, Instance.GetScriptStruct());
292 Вызывает FragmentType->CopyScriptStruct(ElementInstance.GetMemory(), Instance.GetMemory())
293 Возвращает ElementInstance
```

<a id="sym-1461937"></a>

## UE::Mass::FSparseElementsStorage::RemoveElementFromEntity

Source/Runtime/MassEntity/Public/MassSparseElementsStorage.h, строка 296 · prototype

```
UE_API bool UE::Mass::FSparseElementsStorage::RemoveElementFromEntity(FMassEntityHandle EntityHandle,TNotNull<const UScriptStruct * > ElementType)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459571)

<a id="sym-1461938"></a>

## UE::Mass::FSparseElementsStorage::RemoveElementFromEntity

Source/Runtime/MassEntity/Public/MassSparseElementsStorage.h, строка 300 · function

```
requires CFragment<T> bool UE::Mass::FSparseElementsStorage::RemoveElementFromEntity(FMassEntityHandle EntityHandle)
```

AST · строки 300–303

```
302 Возвращает RemoveElementFromEntity(EntityHandle, T::StaticStruct())
```

<a id="sym-1461939"></a>

## UE::Mass::FSparseElementsStorage::BatchAddElementToEntities

Source/Runtime/MassEntity/Public/MassSparseElementsStorage.h, строка 308 · prototype

```
void UE::Mass::FSparseElementsStorage::BatchAddElementToEntities(TArray<FMassEntityHandle> & InOutEntityHandles,TNotNull<const UScriptStruct * > ElementType,TArray<FStructView> * OutAddedElements=nullptr)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459573)

Комментарий исходника

```
@param InOutEntityHandles may get modified by the function - sorted and invalid handles removed
```

<a id="sym-1461940"></a>

## UE::Mass::FSparseElementsStorage::BatchAddElementToEntities

Source/Runtime/MassEntity/Public/MassSparseElementsStorage.h, строка 309 · prototype

```
void UE::Mass::FSparseElementsStorage::BatchAddElementToEntities(TArrayView<const FMassEntityHandle> InEntityHandles,TNotNull<const UScriptStruct * > ElementType,TArray<FStructView> * OutAddedElements=nullptr)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459574)

<a id="sym-1461941"></a>

## UE::Mass::FSparseElementsStorage::BatchAddElementToEntities

Source/Runtime/MassEntity/Public/MassSparseElementsStorage.h, строка 313 · function

```
requires CFragment<T> void UE::Mass::FSparseElementsStorage::BatchAddElementToEntities(TArray<FMassEntityHandle> & InOutEntityHandles,TArray<FStructView> * OutAddedElements=nullptr)
```

AST · строки 313–316

```
315 Вызывает BatchAddElementToEntities(InOutEntityHandles, T::StaticStruct(), OutAddedElements)
```

<a id="sym-1461942"></a>

## UE::Mass::FSparseElementsStorage::BatchAddElementInstancesToEntities

Source/Runtime/MassEntity/Public/MassSparseElementsStorage.h, строка 318 · prototype

```
void UE::Mass::FSparseElementsStorage::BatchAddElementInstancesToEntities(TArrayView<const FMassEntityHandle> InEntityHandles,const FStructArrayView & FragmentPayload)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459575)

<a id="sym-1461943"></a>

## UE::Mass::FSparseElementsStorage::BatchAddElementInstancesToEntities

Source/Runtime/MassEntity/Public/MassSparseElementsStorage.h, строка 322 · prototype

```
void UE::Mass::FSparseElementsStorage::BatchAddElementInstancesToEntities(TArrayView<const FMassEntityHandle> InEntityHandles,FConstStructView FragmentInstance)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459576)

Комментарий исходника

```
Adds FragmentInstance (type and values) to each entity indicated by InEntityHandles
```

<a id="sym-1461944"></a>

## UE::Mass::FSparseElementsStorage::BatchRemoveElementFromEntities

Source/Runtime/MassEntity/Public/MassSparseElementsStorage.h, строка 328 · prototype

```
int32 UE::Mass::FSparseElementsStorage::BatchRemoveElementFromEntities(TArray<FMassEntityHandle> & InOutEntityHandles,TNotNull<const UScriptStruct * > ElementType)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459577)

Комментарий исходника

```
@param InOutEntityHandles may get modified by the function - sorted and invalid handles removed 
@return num element instances actually removed
```

<a id="sym-1461945"></a>

## UE::Mass::FSparseElementsStorage::BatchRemoveElementFromEntities

Source/Runtime/MassEntity/Public/MassSparseElementsStorage.h, строка 329 · prototype

```
int32 UE::Mass::FSparseElementsStorage::BatchRemoveElementFromEntities(TArrayView<const FMassEntityHandle> InEntityHandles,TNotNull<const UScriptStruct * > ElementType)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459578)

<a id="sym-1461946"></a>

## UE::Mass::FSparseElementsStorage::BatchRemoveElementFromEntities

Source/Runtime/MassEntity/Public/MassSparseElementsStorage.h, строка 334 · function

```
requires CFragment<T> int32 UE::Mass::FSparseElementsStorage::BatchRemoveElementFromEntities(TArray<FMassEntityHandle> & InOutEntityHandles)
```

AST · строки 334–337

```
336 Возвращает BatchRemoveElementFromEntities(InOutEntityHandles, T::StaticStruct())
```

<a id="sym-1461947"></a>

## UE::Mass::FSparseElementsStorage::RemoveEntity

Source/Runtime/MassEntity/Public/MassSparseElementsStorage.h, строка 340 · prototype

```
UE_API void UE::Mass::FSparseElementsStorage::RemoveEntity(FMassEntityHandle EntityHandle,const FMassElementBitSet & Elements)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459581)

Комментарий исходника

```
Clears sparse elements instances belonging to entities indicated by EntityHandles
```

<a id="sym-1461948"></a>

## UE::Mass::FSparseElementsStorage::GetNumElementsOfType

Source/Runtime/MassEntity/Public/MassSparseElementsStorage.h, строка 345 · function

```
uint32 UE::Mass::FSparseElementsStorage::GetNumElementsOfType(TNotNull<const UScriptStruct * > ElementType) const
```

AST · строки 345–349

```
347 Объявляет — const FTypePool* TypePool = GetTypePool(ElementType);
348 Возвращает TypePool ? TypePool->GetNumElements() : 0
```

<a id="sym-1461949"></a>

## UE::Mass::FSparseElementsStorage::GetNumElementsOfType

Source/Runtime/MassEntity/Public/MassSparseElementsStorage.h, строка 353 · function

```
requires CFragment<T> uint32 UE::Mass::FSparseElementsStorage::GetNumElementsOfType() const
```

AST · строки 353–356

```
355 Возвращает GetNumElementsOfType(T::StaticStruct())
```

<a id="sym-1461950"></a>

## UE::Mass::FSparseElementsStorage::HasAnyElementsOfType

Source/Runtime/MassEntity/Public/MassSparseElementsStorage.h, строка 361 · function

```
bool UE::Mass::FSparseElementsStorage::HasAnyElementsOfType(TNotNull<const UScriptStruct * > ElementType) const
```

AST · строки 361–365

```
363 Объявляет — const FTypePool* TypePool = GetTypePool(ElementType);
364 Возвращает TypePool && (TypePool->GetNumElements() > 0)
```

<a id="sym-1461951"></a>

## UE::Mass::FSparseElementsStorage::HasAnyElementsOfType

Source/Runtime/MassEntity/Public/MassSparseElementsStorage.h, строка 369 · function

```
requires CFragment<T> bool UE::Mass::FSparseElementsStorage::HasAnyElementsOfType() const
```

AST · строки 369–372

```
371 Возвращает HasAnyElementsOfType(T::StaticStruct())
```

<a id="sym-1461952"></a>

## UE::Mass::FSparseElementsStorage::GetMutableElementDataForEntity

Source/Runtime/MassEntity/Public/MassSparseElementsStorage.h, строка 374 · prototype

```
UE_API FStructView UE::Mass::FSparseElementsStorage::GetMutableElementDataForEntity(const FMassEntityHandle EntityHandle,TNotNull<const UScriptStruct * > ElementType)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459579)

<a id="sym-1461953"></a>

## UE::Mass::FSparseElementsStorage::GetElementDataForEntity

Source/Runtime/MassEntity/Public/MassSparseElementsStorage.h, строка 375 · prototype

```
UE_API FConstStructView UE::Mass::FSparseElementsStorage::GetElementDataForEntity(const FMassEntityHandle EntityHandle,TNotNull<const UScriptStruct * > ElementType) const
```

[Разбор связанной реализации](symbols-1460.md#sym-1459580)

<a id="sym-1461954"></a>

## UE::Mass::FSparseElementsStorage::ConfigureType

Source/Runtime/MassEntity/Public/MassSparseElementsStorage.h, строка 377 · prototype

```
UE_API void UE::Mass::FSparseElementsStorage::ConfigureType(TNotNull<const UScriptStruct * > ElementType,FTypeConfig & Config)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459582)

<a id="sym-1461955"></a>

## UE::Mass::FSparseElementsStorage::BatchAddElementToEntities

Source/Runtime/MassEntity/Public/MassSparseElementsStorage.h, строка 381 · prototype

```
void UE::Mass::FSparseElementsStorage::BatchAddElementToEntities(TContainer InEntityHandles,TNotNull<const UScriptStruct * > ElementType,TArray<FStructView> * OutAddedElements)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459572)

<a id="sym-1461956"></a>

## UE::Mass::FSparseElementsStorage::GetOrCreateTypePool

Source/Runtime/MassEntity/Public/MassSparseElementsStorage.h, строка 386 · prototype

```
FTypePool & UE::Mass::FSparseElementsStorage::GetOrCreateTypePool(TNotNull<const UScriptStruct * > ElementType,const int32 InTypeIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459567)

Комментарий исходника

```
@param InTypeIndex if INDEX_NONE then the index will be calculated based on ElementType
```

<a id="sym-1461957"></a>

## UE::Mass::FSparseElementsStorage::GetTypePool

Source/Runtime/MassEntity/Public/MassSparseElementsStorage.h, строка 387 · prototype

```
UE_API const FTypePool * UE::Mass::FSparseElementsStorage::GetTypePool(TNotNull<const UScriptStruct * > ElementType) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1461958"></a>

## UE::Mass::FSparseElementsStorage::GetTypePool

Source/Runtime/MassEntity/Public/MassSparseElementsStorage.h, строка 388 · prototype

```
UE_API FTypePool * UE::Mass::FSparseElementsStorage::GetTypePool(TNotNull<const UScriptStruct * > ElementType)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459569)

<a id="sym-1461959"></a>

## UE::Mass::FSparseElementIterator::FSparseElementIterator

Source/Runtime/MassEntity/Public/MassSparseElementsStorage.h, строка 394 · function

```
UE::Mass::FSparseElementIterator::FSparseElementIterator()
```

AST · строки 394–397

```
395 Инициализирует — : Pool(FSparseElementsStorage::FTypePool::GetDummyPool())
396 Пустое тело функции.
```

<a id="sym-1461960"></a>

## UE::Mass::FSparseElementIterator::FSparseElementIterator

Source/Runtime/MassEntity/Public/MassSparseElementsStorage.h, строка 401 · function

```
UE::Mass::FSparseElementIterator::FSparseElementIterator(const FSparseElementsStorage::FTypePool & InPool)
```

AST · строки 401–405

```
402 Инициализирует — : Pool(InPool), ChunkIndex(0)
404 Операция — ++(*this)
```

<a id="sym-1461961"></a>

## UE::Mass::FSparseElementIterator::IsValid

Source/Runtime/MassEntity/Public/MassSparseElementsStorage.h, строка 407 · function

```
bool UE::Mass::FSparseElementIterator::IsValid() const
```

AST · строки 407–411

```
409 Возвращает Pool.Chunks.IsValidIndex(ChunkIndex) && ElementIndex < Pool.Config.GetElementsPerChunk()
```

<a id="sym-1461962"></a>

## UE::Mass::FSparseElementIterator::operator bool

Source/Runtime/MassEntity/Public/MassSparseElementsStorage.h, строка 413 · function

```
UE::Mass::FSparseElementIterator::operator bool() const
```

Возвращает результат IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 413–416

```
415 Возвращает IsValid()
```

<a id="sym-1461963"></a>

## UE::Mass::FSparseElementIterator::operator ++

Source/Runtime/MassEntity/Public/MassSparseElementsStorage.h, строка 418 · function

```
void UE::Mass::FSparseElementIterator::operator ++()
```

AST · строки 418–442

```
420 Цикл с условием — while (ChunkIndex < Pool.Chunks.Num())
422   Объявляет — const FSparseElementsStorage::FPackedStructDataChunk& Chunk = Pool.Chunks[ChunkIndex];
423   Если (Chunk.IsInitialized())
425     Вызывает checkfSlow(Chunk.OccupationMask.IsEmpty() == false, TEXT("Initialized chunks are expected to have their OccupationMask filled with data."))
427     Объявляет — TBitArray<>::FConstIterator It(Chunk.OccupationMask, ElementIndex + 1);
428     Цикл с условием — while (static_cast<uint32>(It.GetIndex()) < Pool.Config.GetElementsPerChunk())
430       Если (It.GetValue())
432         Записывает в ElementIndex значение It.GetIndex()
433         Завершает вызов без значения
435       Операция — ++It
439   Операция — ++ChunkIndex
440   Записывает в ElementIndex значение INDEX_NONE
```

<a id="sym-1461964"></a>

## UE::Mass::FSparseElementIterator::GetElementView

Source/Runtime/MassEntity/Public/MassSparseElementsStorage.h, строка 444 · function

```
FStructView UE::Mass::FSparseElementIterator::GetElementView() const
```

AST · строки 444–451

```
446 Вызывает checkSlow(IsValid())
447 Объявляет — const FSparseElementsStorage::FPackedStructDataChunk& Chunk = Pool.Chunks[ChunkIndex];
448 Вызывает checkSlow(Chunk.OccupationMask.IsValidIndex(ElementIndex) && Chunk.OccupationMask[ElementIndex])
449 Объявляет — uint8* Memory = &Chunk.RawMemory[ElementIndex * Pool.Config.GetElementSize()];
450 Возвращает FStructView(Pool.Config.GetType(), Memory)
```

<a id="sym-1461965"></a>

## UE::Mass::FSparseElementIterator::operator *

Source/Runtime/MassEntity/Public/MassSparseElementsStorage.h, строка 453 · function

```
FStructView UE::Mass::FSparseElementIterator::operator *() const
```

Возвращает результат GetElementView без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 453–456

```
455 Возвращает GetElementView()
```

<a id="sym-1461966"></a>

## UE::Mass::FSparseElementIterator::GetEntityIndex

Source/Runtime/MassEntity/Public/MassSparseElementsStorage.h, строка 458 · function

```
int32 UE::Mass::FSparseElementIterator::GetEntityIndex() const
```

AST · строки 458–461

```
460 Возвращает ChunkIndex * Pool.Config.GetElementsPerChunk() + ElementIndex
```

<a id="sym-1461967"></a>

## UE::Mass::FSparseElementIterator::GetEntityHandle

Source/Runtime/MassEntity/Public/MassSparseElementsStorage.h, строка 463 · prototype

```
UE_API FMassEntityHandle UE::Mass::FSparseElementIterator::GetEntityHandle(const FMassEntityManager & EntityManager) const
```

[Разбор связанной реализации](symbols-1460.md#sym-1459565)

<a id="sym-1461968"></a>

## UE::Mass::FSparseElementsStorage::CreateElementIterator

Source/Runtime/MassEntity/Public/MassSparseElementsStorage.h, строка 474 · function

```
FSparseElementIterator UE::Mass::FSparseElementsStorage::CreateElementIterator(TNotNull<const UScriptStruct * > ElementType)
```

AST · строки 474–478

```
476 Объявляет — FTypePool* TypePool = GetTypePool(ElementType);
477 Возвращает TypePool ? FSparseElementIterator(*TypePool) : FSparseElementIterator()
```

<a id="sym-1461969"></a>

## FMassSubsystemAccess::FMassSubsystemAccess

Source/Runtime/MassEntity/Public/MassSubsystemAccess.h, строка 25 · prototype

```
FMassSubsystemAccess::FMassSubsystemAccess(FMassEntityManager * InEntityManager=nullptr)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459584)

<a id="sym-1461970"></a>

## FMassSubsystemAccess::FMassSubsystemAccess

Source/Runtime/MassEntity/Public/MassSubsystemAccess.h, строка 28 · prototype

```
FMassSubsystemAccess::FMassSubsystemAccess(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459585)

<a id="sym-1461971"></a>

## FMassSubsystemAccess::GetMutableSubsystem

Source/Runtime/MassEntity/Public/MassSubsystemAccess.h, строка 34 · function

```
T * FMassSubsystemAccess::GetMutableSubsystem()
```

AST · строки 34–44

```
36 Объявляет — const int32 SystemIndex = FMassExternalSubsystemBitSet::GetTypeIndex<T>();
37 Если (ensureMsgf(MutableSubsystemsBitSet.IsBitSet(SystemIndex) , TEXT("Undeclared read/write access to subsystem %s"), *GetNameSafe(T::StaticClass())))
40   Возвращает GetSubsystemInternal<T>(SystemIndex)
43 Возвращает nullptr
```

<a id="sym-1461972"></a>

## FMassSubsystemAccess::GetMutableSubsystemChecked

Source/Runtime/MassEntity/Public/MassSubsystemAccess.h, строка 47 · function

```
T & FMassSubsystemAccess::GetMutableSubsystemChecked()
```

Границы Ctags · строки 47–52

```
49 Объявляет — T* InstancePtr = GetMutableSubsystem<T>();
50 Вызывает check(InstancePtr)
51 Возвращает *InstancePtr
```

<a id="sym-1461973"></a>

## FMassSubsystemAccess::GetSubsystem

Source/Runtime/MassEntity/Public/MassSubsystemAccess.h, строка 55 · function

```
const T * FMassSubsystemAccess::GetSubsystem()
```

AST · строки 55–64

```
57 Объявляет — const int32 SystemIndex = FMassExternalSubsystemBitSet::GetTypeIndex<T>();
58 Если (ensureMsgf(ConstSubsystemsBitSet.IsBitSet(SystemIndex) || MutableSubsystemsBitSet.IsBitSet(SystemIndex) , TEXT("Undeclared read-only access to subsystem %s"), *GetNameSafe(T::StaticClass())))
61   Возвращает GetSubsystemInternal<T>(SystemIndex)
63 Возвращает nullptr
```

<a id="sym-1461974"></a>

## FMassSubsystemAccess::GetSubsystemChecked

Source/Runtime/MassEntity/Public/MassSubsystemAccess.h, строка 67 · function

```
const T & FMassSubsystemAccess::GetSubsystemChecked()
```

Границы Ctags · строки 67–72

```
69 Объявляет — const T* InstancePtr = GetSubsystem<T>();
70 Вызывает check(InstancePtr)
71 Возвращает *InstancePtr
```

<a id="sym-1461975"></a>

## FMassSubsystemAccess::GetMutableSubsystem

Source/Runtime/MassEntity/Public/MassSubsystemAccess.h, строка 78 · function

```
T * FMassSubsystemAccess::GetMutableSubsystem(const TSubclassOf<USubsystem> SubsystemClass)
```

AST · строки 78–89

```
80 Вызывает check(SubsystemClass)
81 Объявляет — const int32 SystemIndex = FMassExternalSubsystemBitSet::GetTypeIndex(*SubsystemClass);
82 Если (ensureMsgf(MutableSubsystemsBitSet.IsBitSet(SystemIndex) , TEXT("Undeclared read/write access to subsystem %s"), *GetNameSafe(SubsystemClass)))
85   Возвращает GetSubsystemInternal<T>(SystemIndex, SubsystemClass)
88 Возвращает nullptr
```

<a id="sym-1461976"></a>

## FMassSubsystemAccess::GetMutableSubsystemChecked

Source/Runtime/MassEntity/Public/MassSubsystemAccess.h, строка 92 · function

```
T & FMassSubsystemAccess::GetMutableSubsystemChecked(const TSubclassOf<USubsystem> SubsystemClass)
```

Границы Ctags · строки 92–98

```
94 Вызывает check(SubsystemClass)
95 Объявляет — T* InstancePtr = GetMutableSubsystem<T>(SubsystemClass);
96 Вызывает check(InstancePtr)
97 Возвращает *InstancePtr
```

<a id="sym-1461977"></a>

## FMassSubsystemAccess::GetSubsystem

Source/Runtime/MassEntity/Public/MassSubsystemAccess.h, строка 101 · function

```
const T * FMassSubsystemAccess::GetSubsystem(const TSubclassOf<USubsystem> SubsystemClass)
```

AST · строки 101–111

```
103 Вызывает check(SubsystemClass)
104 Объявляет — const int32 SystemIndex = FMassExternalSubsystemBitSet::GetTypeIndex(*SubsystemClass);
105 Если (ensureMsgf(ConstSubsystemsBitSet.IsBitSet(SystemIndex) || MutableSubsystemsBitSet.IsBitSet(SystemIndex) , TEXT("Undeclared read-only access to subsystem %s"), *GetNameSafe(SubsystemClass)))
108   Возвращает GetSubsystemInternal<T>(SystemIndex, SubsystemClass)
110 Возвращает nullptr
```

<a id="sym-1461978"></a>

## FMassSubsystemAccess::GetSubsystemChecked

Source/Runtime/MassEntity/Public/MassSubsystemAccess.h, строка 114 · function

```
const T & FMassSubsystemAccess::GetSubsystemChecked(const TSubclassOf<USubsystem> SubsystemClass)
```

Границы Ctags · строки 114–120

```
116 Вызывает check(SubsystemClass)
117 Объявляет — const T* InstancePtr = GetSubsystem<T>(SubsystemClass);
118 Вызывает check(InstancePtr)
119 Возвращает *InstancePtr
```

<a id="sym-1461979"></a>

## FMassSubsystemAccess::CacheSubsystemRequirements

Source/Runtime/MassEntity/Public/MassSubsystemAccess.h, строка 125 · prototype

```
bool FMassSubsystemAccess::CacheSubsystemRequirements(const FMassSubsystemRequirements & SubsystemRequirements)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459588)

Комментарий исходника

```
-----------------------------------------------------------------------------
remaining API
-----------------------------------------------------------------------------
```

<a id="sym-1461980"></a>

## FMassSubsystemAccess::SetSubsystemRequirements

Source/Runtime/MassEntity/Public/MassSubsystemAccess.h, строка 126 · prototype

```
void FMassSubsystemAccess::SetSubsystemRequirements(const FMassSubsystemRequirements & SubsystemRequirements)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459590)

<a id="sym-1461981"></a>

## FMassSubsystemAccess::GetSubsystemRequirementBits

Source/Runtime/MassEntity/Public/MassSubsystemAccess.h, строка 128 · function

```
void FMassSubsystemAccess::GetSubsystemRequirementBits(FMassExternalSubsystemBitSet & OutConstSubsystemsBitSet,FMassExternalSubsystemBitSet & OutMutableSubsystemsBitSet)
```

AST · строки 128–132

```
130 Записывает в OutConstSubsystemsBitSet значение ConstSubsystemsBitSet
131 Записывает в OutMutableSubsystemsBitSet значение MutableSubsystemsBitSet
```

<a id="sym-1461982"></a>

## FMassSubsystemAccess::SetSubsystemRequirementBits

Source/Runtime/MassEntity/Public/MassSubsystemAccess.h, строка 134 · function

```
void FMassSubsystemAccess::SetSubsystemRequirementBits(const FMassExternalSubsystemBitSet & InConstSubsystemsBitSet,const FMassExternalSubsystemBitSet & InMutableSubsystemsBitSet)
```

AST · строки 134–138

```
136 Записывает в ConstSubsystemsBitSet значение InConstSubsystemsBitSet
137 Записывает в MutableSubsystemsBitSet значение InMutableSubsystemsBitSet
```

<a id="sym-1461983"></a>

## FMassSubsystemAccess::DoesRequireWorld

Source/Runtime/MassEntity/Public/MassSubsystemAccess.h, строка 141 · function

```
bool FMassSubsystemAccess::DoesRequireWorld()
```

AST · строки 141–148

```
143 Объявляет — constexpr bool bIsWorldSubsystem = TIsDerivedFrom<T, UWorldSubsystem>::IsDerived;
144 Объявляет — constexpr bool bIsGameInstanceSubsystem = TIsDerivedFrom<T, UGameInstanceSubsystem>::IsDerived;
145 Объявляет — constexpr bool bIsLocalPlayerSubsystem = TIsDerivedFrom<T, ULocalPlayerSubsystem>::IsDerived;
147 Возвращает (bIsWorldSubsystem || bIsGameInstanceSubsystem || bIsLocalPlayerSubsystem)
```

<a id="sym-1461984"></a>

## FMassSubsystemAccess::FetchSubsystemInstance

Source/Runtime/MassEntity/Public/MassSubsystemAccess.h, строка 151 · function

```
T * FMassSubsystemAccess::FetchSubsystemInstance(UWorld * World)
```

AST · строки 151–172

```
153 Вызывает check(World)
154 Если (TIsDerivedFrom<T, UWorldSubsystem>::IsDerived)
156   Возвращает UWorld::GetSubsystem<T>(World)
158 Иначе
158   Если (TIsDerivedFrom<T, UGameInstanceSubsystem>::IsDerived)
160     Возвращает UGameInstance::GetSubsystem<T>(World->GetGameInstance())
162   Иначе
162     Если (TIsDerivedFrom<T, ULocalPlayerSubsystem>::IsDerived)
166       Возвращает ULocalPlayer::GetSubsystem<T>(World->GetFirstLocalPlayerFromController())
168     Иначе
170       Вызывает checkf(false, TEXT("FMassSubsystemAccess::FetchSubsystemInstance: Unhandled world-related USubsystem class %s"), *T::StaticClass()->GetName())
```

<a id="sym-1461985"></a>

## FMassSubsystemAccess::FetchSubsystemInstance

Source/Runtime/MassEntity/Public/MassSubsystemAccess.h, строка 175 · function

```
T * FMassSubsystemAccess::FetchSubsystemInstance()
```

AST с фрагментами · строки 175–191

```
177 Если (TIsDerivedFrom<T, UEngineSubsystem>::IsDerived)
179   Возвращает GEngine->GetEngineSubsystem<T>()
181 Ветка препроцессора — #if WITH_EDITOR
182   Вложенное определение — else if constexpr (TIsDerivedFrom<T, UEditorSubsystem>::IsDerived)
187 Операция — else { checkf(false, TEXT("FMassSubsystemAccess::FetchSubsystemInstance: Unhandled world-less USubsystem class %s"), *T::StaticClass()->GetName()); }
```

<a id="sym-1461986"></a>

## FMassSubsystemAccess::FetchSubsystemInstance

Source/Runtime/MassEntity/Public/MassSubsystemAccess.h, строка 193 · prototype

```
USubsystem * FMassSubsystemAccess::FetchSubsystemInstance(UWorld * World,TSubclassOf<USubsystem> SubsystemClass)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459587)

<a id="sym-1461987"></a>

## FMassSubsystemAccess::GetSubsystemInternal

Source/Runtime/MassEntity/Public/MassSubsystemAccess.h, строка 197 · function

```
T * FMassSubsystemAccess::GetSubsystemInternal(const int32 SystemIndex)
```

AST · строки 197–219

```
199 Вызывает checkSlow(SystemIndex != INDEX_NONE)
200 Если (UNLIKELY(Subsystems.IsValidIndex(SystemIndex) == false))
202   Вызывает Subsystems.AddZeroed(SystemIndex - Subsystems.Num() + 1)
205 Объявляет — T* SystemInstance = (T*)Subsystems[SystemIndex];
206 Если (SystemInstance == nullptr)
208   Если (DoesRequireWorld<T>())
210     Записывает в SystemInstance значение FetchSubsystemInstance<std::remove_const_t<T>>(GetWorld())
212   Иначе
214     Записывает в SystemInstance значение FetchSubsystemInstance<std::remove_const_t<T>>()
216   Записывает в Subsystems[SystemIndex] значение SystemInstance
218 Возвращает SystemInstance
```

<a id="sym-1461988"></a>

## FMassSubsystemAccess::GetSubsystemInternal

Source/Runtime/MassEntity/Public/MassSubsystemAccess.h, строка 222 · function

```
T * FMassSubsystemAccess::GetSubsystemInternal(const int32 SystemIndex,const TSubclassOf<USubsystem> SubsystemClass)
```

AST · строки 222–237

```
224 Вызывает checkSlow(SystemIndex != INDEX_NONE)
225 Если (UNLIKELY(Subsystems.IsValidIndex(SystemIndex) == false))
227   Вызывает Subsystems.AddZeroed(SystemIndex - Subsystems.Num() + 1)
230 Объявляет — USubsystem* SystemInstance = (T*)Subsystems[SystemIndex];
231 Если (SystemInstance == nullptr)
233   Записывает в SystemInstance значение FetchSubsystemInstance(GetWorld(), SubsystemClass)
234   Записывает в Subsystems[SystemIndex] значение SystemInstance
236 Возвращает Cast<T>(SystemInstance)
```

<a id="sym-1461989"></a>

## FMassSubsystemAccess::GetWorld

Source/Runtime/MassEntity/Public/MassSubsystemAccess.h, строка 239 · prototype

```
UWorld * FMassSubsystemAccess::GetWorld() const
```

[Разбор связанной реализации](symbols-1460.md#sym-1459586)

<a id="sym-1461990"></a>

## FMassSubsystemAccess::CacheSubsystem

Source/Runtime/MassEntity/Public/MassSubsystemAccess.h, строка 240 · prototype

```
bool FMassSubsystemAccess::CacheSubsystem(const uint32 SystemIndex)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459589)

<a id="sym-1461991"></a>

## UE::Mass::Subsystems::RegisterSubsystemType

Source/Runtime/MassEntity/Public/MassSubsystemBase.h, строка 26 · prototype

```
void UE::Mass::Subsystems::RegisterSubsystemType(FSubsystemCollectionBase & Collection,TSubclassOf<USubsystem> SubsystemClass,FSubsystemTypeTraits && Traits)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459592)

<a id="sym-1461992"></a>

## UE::Mass::Subsystems::RegisterSubsystemType

Source/Runtime/MassEntity/Public/MassSubsystemBase.h, строка 27 · prototype

```
void UE::Mass::Subsystems::RegisterSubsystemType(TSharedRef<FMassEntityManager> EntityManager,TSubclassOf<USubsystem> SubsystemClass,FSubsystemTypeTraits && Traits)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459591)

<a id="sym-1461993"></a>

## UMassSubsystemBase::AreRuntimeMassSubsystemsAllowed

Source/Runtime/MassEntity/Public/MassSubsystemBase.h, строка 41 · prototype

```
UE_API bool UMassSubsystemBase::AreRuntimeMassSubsystemsAllowed(UObject * Outer)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459594)

<a id="sym-1461994"></a>

## UMassSubsystemBase::GetInitializationState

Source/Runtime/MassEntity/Public/MassSubsystemBase.h, строка 42 · function

```
UE::Mass::Subsystems::FInitializationState UMassSubsystemBase::GetInitializationState() const
```

AST · строки 42–45

```
44 Возвращает InitializationState
```

<a id="sym-1461995"></a>

## UMassSubsystemBase::ShouldCreateSubsystem

Source/Runtime/MassEntity/Public/MassSubsystemBase.h, строка 49 · prototype

```
UE_API bool UMassSubsystemBase::ShouldCreateSubsystem(UObject * Outer) const
```

[Разбор связанной реализации](symbols-1460.md#sym-1459595)

Комментарий исходника

```
~USubsystem interface
```

<a id="sym-1461996"></a>

## UMassSubsystemBase::Initialize

Source/Runtime/MassEntity/Public/MassSubsystemBase.h, строка 50 · prototype

```
UE_API void UMassSubsystemBase::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459596)

<a id="sym-1461997"></a>

## UMassSubsystemBase::PostInitialize

Source/Runtime/MassEntity/Public/MassSubsystemBase.h, строка 51 · prototype

```
UE_API void UMassSubsystemBase::PostInitialize()
```

[Разбор связанной реализации](symbols-1460.md#sym-1459597)

<a id="sym-1461998"></a>

## UMassSubsystemBase::Deinitialize

Source/Runtime/MassEntity/Public/MassSubsystemBase.h, строка 52 · prototype

```
UE_API void UMassSubsystemBase::Deinitialize()
```

[Разбор связанной реализации](symbols-1460.md#sym-1459598)

<a id="sym-1461999"></a>

## UMassSubsystemBase::OnWorldBeginPlay

Source/Runtime/MassEntity/Public/MassSubsystemBase.h, строка 53 · prototype

```
UE_API void UMassSubsystemBase::OnWorldBeginPlay(UWorld & InWorld)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459599)

<a id="sym-1462000"></a>

## UMassSubsystemBase::HandleLateCreation

Source/Runtime/MassEntity/Public/MassSubsystemBase.h, строка 60 · prototype

```
UE_API void UMassSubsystemBase::HandleLateCreation()
```

[Разбор связанной реализации](symbols-1460.md#sym-1459600)

Комментарий исходника

```
Needs to be called in Initialize for subsystems we want to behave properly when dynamically added after UWorld::BeginPlay
(for example via GameplayFeatureActions). This is required for subsystems relying on their PostInitialize and/or OnWorldBeginPlay called.
```

