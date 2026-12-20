# Записи 1416001–1417000

[По модулям](README.md) · [Предыдущий том](symbols-1416.md) · [Следующий том](symbols-1418.md)

<a id="sym-1416001"></a>

## FGeometryDynamicCollection::FInitialVelocityFacade::Fill

Source/Runtime/Experimental/Chaos/Public/GeometryCollectionProxyData.h, строка 162 · prototype

```
void FGeometryDynamicCollection::FInitialVelocityFacade::Fill(const FVector3f & InitialLinearVelocity,const FVector3f & InitialAngularVelocity)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400572)

<a id="sym-1416002"></a>

## FGeometryDynamicCollection::FInitialVelocityFacade::CopyFrom

Source/Runtime/Experimental/Chaos/Public/GeometryCollectionProxyData.h, строка 163 · prototype

```
void FGeometryDynamicCollection::FInitialVelocityFacade::CopyFrom(const FGeometryDynamicCollection & SourceCollection)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400573)

<a id="sym-1416003"></a>

## FGeometryDynamicCollection::GetInitialVelocityFacade

Source/Runtime/Experimental/Chaos/Public/GeometryCollectionProxyData.h, строка 169 · function

```
FInitialVelocityFacade FGeometryDynamicCollection::GetInitialVelocityFacade()
```

Возвращает результат FInitialVelocityFacade с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 169–169

```
169 Возвращает FInitialVelocityFacade(*this)
```

<a id="sym-1416004"></a>

## FGeometryDynamicCollection::GetInitialVelocityFacade

Source/Runtime/Experimental/Chaos/Public/GeometryCollectionProxyData.h, строка 170 · function

```
FInitialVelocityFacade FGeometryDynamicCollection::GetInitialVelocityFacade() const
```

Возвращает результат FInitialVelocityFacade с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 170–170

```
170 Возвращает FInitialVelocityFacade(*this)
```

<a id="sym-1416005"></a>

## FGeometryDynamicCollection::CopyInitialVelocityAttributesFrom

Source/Runtime/Experimental/Chaos/Public/GeometryCollectionProxyData.h, строка 172 · prototype

```
void FGeometryDynamicCollection::CopyInitialVelocityAttributesFrom(const FGeometryDynamicCollection & SourceCollection)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400567)

<a id="sym-1416006"></a>

## FGeometryDynamicCollection::MakeDirty

Source/Runtime/Experimental/Chaos/Public/GeometryCollectionProxyData.h, строка 174 · function

```
void FGeometryDynamicCollection::MakeDirty()
```

Выполняет присваивание bDirty из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 174–174

```
174 Записывает в bDirty значение true
```

<a id="sym-1416007"></a>

## FGeometryDynamicCollection::MakeClean

Source/Runtime/Experimental/Chaos/Public/GeometryCollectionProxyData.h, строка 175 · function

```
void FGeometryDynamicCollection::MakeClean()
```

Выполняет присваивание bDirty из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 175–175

```
175 Записывает в bDirty значение false
```

<a id="sym-1416008"></a>

## FGeometryDynamicCollection::IsDirty

Source/Runtime/Experimental/Chaos/Public/GeometryCollectionProxyData.h, строка 176 · function

```
bool FGeometryDynamicCollection::IsDirty() const
```

AST · строки 176–176

```
176 Возвращает bDirty
```

<a id="sym-1416009"></a>

## FGeometryDynamicCollection::Reset

Source/Runtime/Experimental/Chaos/Public/GeometryCollectionProxyData.h, строка 178 · function

```
void FGeometryDynamicCollection::Reset()
```

AST · строки 178–182

```
180 Вызывает Super::Reset()
181 Вызывает MakeDirty()
```

<a id="sym-1416010"></a>

## FGeometryCollectionDynamicStateFacade::FGeometryCollectionDynamicStateFacade

Source/Runtime/Experimental/Chaos/Public/GeometryCollectionProxyData.h, строка 201 · prototype

```
FGeometryCollectionDynamicStateFacade::FGeometryCollectionDynamicStateFacade(FGeometryDynamicCollection & InCollection)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400574)

<a id="sym-1416011"></a>

## FGeometryCollectionDynamicStateFacade::IsValid

Source/Runtime/Experimental/Chaos/Public/GeometryCollectionProxyData.h, строка 204 · prototype

```
bool FGeometryCollectionDynamicStateFacade::IsValid() const
```

[Разбор связанной реализации](symbols-1401.md#sym-1400575)

Комментарий исходника

```
returns true if all the necessary attributes are present
```

<a id="sym-1416012"></a>

## FGeometryCollectionDynamicStateFacade::IsActive

Source/Runtime/Experimental/Chaos/Public/GeometryCollectionProxyData.h, строка 207 · prototype

```
bool FGeometryCollectionDynamicStateFacade::IsActive(int32 TransformIndex) const
```

[Разбор связанной реализации](symbols-1401.md#sym-1400576)

Комментарий исходника

```
return true if the transform is active
```

<a id="sym-1416013"></a>

## FGeometryCollectionDynamicStateFacade::IsDynamicOrSleeping

Source/Runtime/Experimental/Chaos/Public/GeometryCollectionProxyData.h, строка 210 · prototype

```
bool FGeometryCollectionDynamicStateFacade::IsDynamicOrSleeping(int32 TransformIndex) const
```

[Разбор связанной реализации](symbols-1401.md#sym-1400577)

Комментарий исходника

```
return true if the transform is in a dynamic or sleeping state
```

<a id="sym-1416014"></a>

## FGeometryCollectionDynamicStateFacade::IsSleeping

Source/Runtime/Experimental/Chaos/Public/GeometryCollectionProxyData.h, строка 213 · prototype

```
bool FGeometryCollectionDynamicStateFacade::IsSleeping(int32 TransformIndex) const
```

[Разбор связанной реализации](symbols-1401.md#sym-1400578)

Комментарий исходника

```
return true if the transform is in a sleeping state
```

<a id="sym-1416015"></a>

## FGeometryCollectionDynamicStateFacade::HasChildren

Source/Runtime/Experimental/Chaos/Public/GeometryCollectionProxyData.h, строка 216 · prototype

```
bool FGeometryCollectionDynamicStateFacade::HasChildren(int32 TransformIndex) const
```

[Разбор связанной реализации](symbols-1401.md#sym-1400579)

Комментарий исходника

```
whether there's children attached to this transform (Cluster)
```

<a id="sym-1416016"></a>

## FGeometryCollectionDynamicStateFacade::HasBrokenOff

Source/Runtime/Experimental/Chaos/Public/GeometryCollectionProxyData.h, строка 219 · prototype

```
bool FGeometryCollectionDynamicStateFacade::HasBrokenOff(int32 TransformIndex) const
```

[Разбор связанной реализации](symbols-1401.md#sym-1400580)

Комментарий исходника

```
return true if the transform has broken off its parent
```

<a id="sym-1416017"></a>

## FGeometryCollectionDynamicStateFacade::HasInternalClusterParent

Source/Runtime/Experimental/Chaos/Public/GeometryCollectionProxyData.h, строка 222 · prototype

```
bool FGeometryCollectionDynamicStateFacade::HasInternalClusterParent(int32 TransformIndex) const
```

[Разбор связанной реализации](symbols-1401.md#sym-1400581)

Комментарий исходника

```
return true if the transform has an internal cluster parent
```

<a id="sym-1416018"></a>

## FGeometryCollectionDynamicStateFacade::HasDynamicInternalClusterParent

Source/Runtime/Experimental/Chaos/Public/GeometryCollectionProxyData.h, строка 225 · prototype

```
bool FGeometryCollectionDynamicStateFacade::HasDynamicInternalClusterParent(int32 TransformIndex) const
```

[Разбор связанной реализации](symbols-1401.md#sym-1400582)

Комментарий исходника

```
return true if the transform has an internal cluster parent in a dynamic state
```

<a id="sym-1416019"></a>

## FGeometryCollectionDynamicStateFacade::HasClusterUnionParent

Source/Runtime/Experimental/Chaos/Public/GeometryCollectionProxyData.h, строка 228 · prototype

```
bool FGeometryCollectionDynamicStateFacade::HasClusterUnionParent(int32 TransformIndex) const
```

[Разбор связанной реализации](symbols-1401.md#sym-1400583)

Комментарий исходника

```
Return true if the transform has a cluster union parent.
```

<a id="sym-1416020"></a>

## FGeometryCollectionResults::FGeometryCollectionResults

Source/Runtime/Experimental/Chaos/Public/GeometryCollectionProxyData.h, строка 250 · prototype

```
FGeometryCollectionResults::FGeometryCollectionResults()
```

[Разбор связанной реализации](symbols-1401.md#sym-1400774)

<a id="sym-1416021"></a>

## FGeometryCollectionResults::GetNumEntries

Source/Runtime/Experimental/Chaos/Public/GeometryCollectionProxyData.h, строка 252 · function

```
int32 FGeometryCollectionResults::GetNumEntries() const
```

Возвращает результат States.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 252–252

```
252 Возвращает States.Num()
```

<a id="sym-1416022"></a>

## FGeometryCollectionResults::Reset

Source/Runtime/Experimental/Chaos/Public/GeometryCollectionProxyData.h, строка 254 · prototype

```
void FGeometryCollectionResults::Reset()
```

[Разбор связанной реализации](symbols-1401.md#sym-1400775)

<a id="sym-1416023"></a>

## FGeometryCollectionResults::InitArrays

Source/Runtime/Experimental/Chaos/Public/GeometryCollectionProxyData.h, строка 256 · function

```
void FGeometryCollectionResults::InitArrays(const FGeometryDynamicCollection & Collection)
```

AST · строки 256–266

```
258 Объявляет — const int32 NumTransforms = Collection.NumElements(FGeometryCollection::TransformGroup);
259 Вызывает ModifiedTransformIndices.Init(false, NumTransforms)
260 Ветка препроцессора — #if WITH_EDITORONLY_DATA
261   Если (Damages.Num() != NumTransforms)
263     Вызывает Damages.SetNumUninitialized(NumTransforms)
```

<a id="sym-1416024"></a>

## FGeometryCollectionResults::SetDamages

Source/Runtime/Experimental/Chaos/Public/GeometryCollectionProxyData.h, строка 308 · function

```
void FGeometryCollectionResults::SetDamages(int32 TransformIndex,const FDamageData & DamageData)
```

AST · строки 308–311

```
310 Записывает в Damages[TransformIndex] значение DamageData
```

<a id="sym-1416025"></a>

## FGeometryCollectionResults::GetDamages

Source/Runtime/Experimental/Chaos/Public/GeometryCollectionProxyData.h, строка 313 · function

```
const FDamageData & FGeometryCollectionResults::GetDamages(int32 TransformIndex) const
```

Возвращает результат индексирования Damages значением TransformIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Damages.

Границы Ctags · строки 313–316

```
315 Возвращает Damages[TransformIndex]
```

<a id="sym-1416026"></a>

## FGeometryCollectionResults::GetEntryIndexByTransformIndex

Source/Runtime/Experimental/Chaos/Public/GeometryCollectionProxyData.h, строка 319 · function

```
FEntryIndex FGeometryCollectionResults::GetEntryIndexByTransformIndex(int32 TransformIndex) const
```

AST · строки 319–326

```
321 Если (ModifiedTransformIndices[TransformIndex])
323   Возвращает ModifiedTransformIndices.CountSetBits(0, TransformIndex + 1) - 1
325 Возвращает INDEX_NONE
```

<a id="sym-1416027"></a>

## FGeometryCollectionResults::GetState

Source/Runtime/Experimental/Chaos/Public/GeometryCollectionProxyData.h, строка 328 · function

```
const FStateData & FGeometryCollectionResults::GetState(FEntryIndex EntryIndex) const
```

Возвращает результат индексирования States значением EntryIndex. Проверка допустимости индекса внутри оператора [] зависит от типа States.

Границы Ctags · строки 328–331

```
330 Возвращает States[EntryIndex]
```

<a id="sym-1416028"></a>

## FGeometryCollectionResults::GetPositions

Source/Runtime/Experimental/Chaos/Public/GeometryCollectionProxyData.h, строка 333 · function

```
const FPositionData & FGeometryCollectionResults::GetPositions(FEntryIndex EntryIndex) const
```

Возвращает результат индексирования Positions значением EntryIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Positions.

Границы Ctags · строки 333–336

```
335 Возвращает Positions[EntryIndex]
```

<a id="sym-1416029"></a>

## FGeometryCollectionResults::GetVelocities

Source/Runtime/Experimental/Chaos/Public/GeometryCollectionProxyData.h, строка 338 · function

```
const FVelocityData & FGeometryCollectionResults::GetVelocities(FEntryIndex EntryIndex) const
```

Возвращает результат индексирования Velocities значением EntryIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Velocities.

Границы Ctags · строки 338–341

```
340 Возвращает Velocities[EntryIndex]
```

<a id="sym-1416030"></a>

## FGeometryCollectionResults::SetSolverDt

Source/Runtime/Experimental/Chaos/Public/GeometryCollectionProxyData.h, строка 343 · function

```
void FGeometryCollectionResults::SetSolverDt(const Chaos::FReal SolverDtIn)
```

Выполняет присваивание SolverDt из SolverDtIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 343–346

```
345 Записывает в SolverDt значение SolverDtIn
```

<a id="sym-1416031"></a>

## FGeometryCollectionResults::SetState

Source/Runtime/Experimental/Chaos/Public/GeometryCollectionProxyData.h, строка 348 · function

```
void FGeometryCollectionResults::SetState(int32 EntryIndex,const FStateData & StateData)
```

AST · строки 348–351

```
350 Записывает в States[EntryIndex] значение StateData
```

<a id="sym-1416032"></a>

## FGeometryCollectionResults::AddEntry

Source/Runtime/Experimental/Chaos/Public/GeometryCollectionProxyData.h, строка 353 · function

```
FEntryIndex FGeometryCollectionResults::AddEntry(int32 TransformIndex)
```

AST · строки 353–361

```
355 Записывает в ModifiedTransformIndices[TransformIndex] значение true
356 Объявляет — const FEntryIndex EntryIndex = States.AddDefaulted();
357 Вызывает ensure(GetEntryIndexByTransformIndex(TransformIndex) == EntryIndex)
358 Вызывает Positions.AddDefaulted()
359 Вызывает Velocities.AddDefaulted()
360 Возвращает EntryIndex
```

<a id="sym-1416033"></a>

## FGeometryCollectionResults::SetPositions

Source/Runtime/Experimental/Chaos/Public/GeometryCollectionProxyData.h, строка 363 · function

```
void FGeometryCollectionResults::SetPositions(FEntryIndex EntryIndex,const FPositionData & PositionData)
```

AST · строки 363–366

```
365 Записывает в Positions[EntryIndex] значение PositionData
```

<a id="sym-1416034"></a>

## FGeometryCollectionResults::SetVelocities

Source/Runtime/Experimental/Chaos/Public/GeometryCollectionProxyData.h, строка 368 · function

```
void FGeometryCollectionResults::SetVelocities(FEntryIndex EntryIndex,const FVelocityData & VelocityData)
```

AST · строки 368–371

```
370 Записывает в Velocities[EntryIndex] значение VelocityData
```

<a id="sym-1416035"></a>

## FGeometryCollectionResults::GetModifiedTransformIndices

Source/Runtime/Experimental/Chaos/Public/GeometryCollectionProxyData.h, строка 373 · function

```
const TBitArray<> & FGeometryCollectionResults::GetModifiedTransformIndices() const
```

Границы Ctags · строки 373–376

```
375 Возвращает ModifiedTransformIndices
```

<a id="sym-1416036"></a>

## Chaos::FPBDRigidDirtyParticlesBuffer::FPBDRigidDirtyParticlesBuffer

Source/Runtime/Experimental/Chaos/Public/PBDRigidActiveParticlesBuffer.h, строка 30 · prototype

```
Chaos::FPBDRigidDirtyParticlesBuffer::FPBDRigidDirtyParticlesBuffer(const Chaos::EMultiBufferMode & InBufferMode,bool bInSingleThreaded)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400584)

<a id="sym-1416037"></a>

## Chaos::FPBDRigidDirtyParticlesBuffer::CaptureSolverData

Source/Runtime/Experimental/Chaos/Public/PBDRigidActiveParticlesBuffer.h, строка 32 · prototype

```
void Chaos::FPBDRigidDirtyParticlesBuffer::CaptureSolverData(FPBDRigidsSolver * Solver)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400585)

<a id="sym-1416038"></a>

## Chaos::FPBDRigidDirtyParticlesBuffer::ReadLock

Source/Runtime/Experimental/Chaos/Public/PBDRigidActiveParticlesBuffer.h, строка 34 · prototype

```
void Chaos::FPBDRigidDirtyParticlesBuffer::ReadLock()
```

[Разбор связанной реализации](symbols-1401.md#sym-1400587)

<a id="sym-1416039"></a>

## Chaos::FPBDRigidDirtyParticlesBuffer::ReadUnlock

Source/Runtime/Experimental/Chaos/Public/PBDRigidActiveParticlesBuffer.h, строка 35 · prototype

```
void Chaos::FPBDRigidDirtyParticlesBuffer::ReadUnlock()
```

[Разбор связанной реализации](symbols-1401.md#sym-1400588)

<a id="sym-1416040"></a>

## Chaos::FPBDRigidDirtyParticlesBuffer::WriteLock

Source/Runtime/Experimental/Chaos/Public/PBDRigidActiveParticlesBuffer.h, строка 36 · prototype

```
void Chaos::FPBDRigidDirtyParticlesBuffer::WriteLock()
```

[Разбор связанной реализации](symbols-1401.md#sym-1400589)

<a id="sym-1416041"></a>

## Chaos::FPBDRigidDirtyParticlesBuffer::WriteUnlock

Source/Runtime/Experimental/Chaos/Public/PBDRigidActiveParticlesBuffer.h, строка 37 · prototype

```
void Chaos::FPBDRigidDirtyParticlesBuffer::WriteUnlock()
```

[Разбор связанной реализации](symbols-1401.md#sym-1400590)

<a id="sym-1416042"></a>

## Chaos::FPBDRigidDirtyParticlesBuffer::GetSolverOutData

Source/Runtime/Experimental/Chaos/Public/PBDRigidActiveParticlesBuffer.h, строка 40 · function

```
const FPBDRigidDirtyParticlesBufferOut * Chaos::FPBDRigidDirtyParticlesBuffer::GetSolverOutData() const
```

Возвращает результат SolverDataOut->GetConsumerBuffer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает SolverDataOut->GetConsumerBuffer()
```

<a id="sym-1416043"></a>

## Chaos::FPBDRigidDirtyParticlesBuffer::BufferPhysicsResults

Source/Runtime/Experimental/Chaos/Public/PBDRigidActiveParticlesBuffer.h, строка 48 · prototype

```
void Chaos::FPBDRigidDirtyParticlesBuffer::BufferPhysicsResults(FPBDRigidsSolver * Solver)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400586)

Комментарий исходника

```
Fill data from solver destined for the game thread - used to limit the number of objects updated on the game thread
```

<a id="sym-1416044"></a>

## Chaos::FPBDRigidDirtyParticlesBuffer::FlipDataOut

Source/Runtime/Experimental/Chaos/Public/PBDRigidActiveParticlesBuffer.h, строка 53 · function

```
void Chaos::FPBDRigidDirtyParticlesBuffer::FlipDataOut()
```

Передаёт управление SolverDataOut->FlipProducer без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 53–56

```
55 Вызывает SolverDataOut->FlipProducer()
```

<a id="sym-1416045"></a>

## Chaos::FPBDRigidDirtyParticlesBufferAccessor::FPBDRigidDirtyParticlesBufferAccessor

Source/Runtime/Experimental/Chaos/Public/PBDRigidActiveParticlesBuffer.h, строка 69 · function

```
Chaos::FPBDRigidDirtyParticlesBufferAccessor::FPBDRigidDirtyParticlesBufferAccessor(FPBDRigidDirtyParticlesBuffer * InManager)
```

AST · строки 69–73

```
69 Инициализирует — : Manager(InManager)
71 Вызывает check(InManager)
72 Вызывает Manager->ReadLock()
```

<a id="sym-1416046"></a>

## Chaos::FPBDRigidDirtyParticlesBufferAccessor::GetSolverOutData

Source/Runtime/Experimental/Chaos/Public/PBDRigidActiveParticlesBuffer.h, строка 75 · function

```
const FPBDRigidDirtyParticlesBufferOut * Chaos::FPBDRigidDirtyParticlesBufferAccessor::GetSolverOutData() const
```

Возвращает результат Manager->GetSolverOutData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–78

```
77 Возвращает Manager->GetSolverOutData()
```

<a id="sym-1416047"></a>

## Chaos::FPBDRigidDirtyParticlesBufferAccessor::~FPBDRigidDirtyParticlesBufferAccessor

Source/Runtime/Experimental/Chaos/Public/PBDRigidActiveParticlesBuffer.h, строка 80 · function

```
Chaos::FPBDRigidDirtyParticlesBufferAccessor::~FPBDRigidDirtyParticlesBufferAccessor()
```

Передаёт управление Manager->ReadUnlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 80–83

```
82 Вызывает Manager->ReadUnlock()
```

<a id="sym-1416048"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 44 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FSolverParticleUnregisteredGT,Chaos::FSingleParticlePhysicsProxy *,Chaos::FUniqueIdx)
```

Явное объявление · строки 44–44

```
Объявляет многоадресный делегат. Аргументы объявления — (FSolverParticleUnregisteredGT,Chaos::FSingleParticlePhysicsProxy *,Chaos::FUniqueIdx). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1416049"></a>

## ChaosTest::AdvanceSolverNoPushHelper

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 49 · prototype

```
void ChaosTest::AdvanceSolverNoPushHelper(TSolver * Solver,Chaos::FReal Dt)
```

Реализация для этой записи пока не установлена.

<a id="sym-1416050"></a>

## Chaos::Private::IsUsingSingleThreadPullData

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 56 · prototype

```
UE_INTERNAL bool Chaos::Private::IsUsingSingleThreadPullData()
```

Реализация для этой записи пока не установлена.

<a id="sym-1416051"></a>

## Chaos::TSolverSimMaterialScope::TSolverSimMaterialScope

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 81 · prototype

```
Chaos::TSolverSimMaterialScope::TSolverSimMaterialScope()
```

Явное объявление · строки 81–81

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1416052"></a>

## Chaos::FPBDRigidsSolver::FPBDRigidsSolver

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 90 · prototype

```
Chaos::FPBDRigidsSolver::FPBDRigidsSolver(const EMultiBufferMode BufferingModeIn,UObject * InOwner,FReal AsyncDt)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400605)

<a id="sym-1416053"></a>

## Chaos::FPBDRigidsSolver::~FPBDRigidsSolver

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 91 · prototype

```
Chaos::FPBDRigidsSolver::~FPBDRigidsSolver()
```

[Разбор связанной реализации](symbols-1401.md#sym-1400706)

<a id="sym-1416054"></a>

## Chaos::FPBDRigidsSolver::ChangeBufferMode

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 126 · prototype

```
void Chaos::FPBDRigidsSolver::ChangeBufferMode(Chaos::EMultiBufferMode InBufferMode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1416055"></a>

## Chaos::FPBDRigidsSolver::RegisterObject

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 132 · prototype

```
void Chaos::FPBDRigidsSolver::RegisterObject(FSingleParticlePhysicsProxy * Proxy)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400614)

<a id="sym-1416056"></a>

## Chaos::FPBDRigidsSolver::UnregisterObject

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 133 · prototype

```
void Chaos::FPBDRigidsSolver::UnregisterObject(FSingleParticlePhysicsProxy * Proxy)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400619)

<a id="sym-1416057"></a>

## Chaos::FPBDRigidsSolver::RegisterObject

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 135 · prototype

```
void Chaos::FPBDRigidsSolver::RegisterObject(FGeometryCollectionPhysicsProxy * InProxy)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400623)

<a id="sym-1416058"></a>

## Chaos::FPBDRigidsSolver::UnregisterObject

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 136 · prototype

```
void Chaos::FPBDRigidsSolver::UnregisterObject(FGeometryCollectionPhysicsProxy * InProxy)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400624)

<a id="sym-1416059"></a>

## Chaos::FPBDRigidsSolver::RegisterObject

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 138 · prototype

```
void Chaos::FPBDRigidsSolver::RegisterObject(FClusterUnionPhysicsProxy * Proxy)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400626)

<a id="sym-1416060"></a>

## Chaos::FPBDRigidsSolver::UnregisterObject

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 139 · prototype

```
void Chaos::FPBDRigidsSolver::UnregisterObject(FClusterUnionPhysicsProxy * Proxy)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400627)

<a id="sym-1416061"></a>

## Chaos::FPBDRigidsSolver::RegisterObject

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 141 · prototype

```
void Chaos::FPBDRigidsSolver::RegisterObject(Chaos::FJointConstraint * GTConstraint)
```

Реализация для этой записи пока не установлена.

<a id="sym-1416062"></a>

## Chaos::FPBDRigidsSolver::UnregisterObject

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 142 · prototype

```
void Chaos::FPBDRigidsSolver::UnregisterObject(Chaos::FJointConstraint * GTConstraint)
```

Реализация для этой записи пока не установлена.

<a id="sym-1416063"></a>

## Chaos::FPBDRigidsSolver::RegisterObject

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 144 · prototype

```
void Chaos::FPBDRigidsSolver::RegisterObject(Chaos::FSuspensionConstraint * GTConstraint)
```

Реализация для этой записи пока не установлена.

<a id="sym-1416064"></a>

## Chaos::FPBDRigidsSolver::UnregisterObject

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 145 · prototype

```
void Chaos::FPBDRigidsSolver::UnregisterObject(Chaos::FSuspensionConstraint * GTConstraint)
```

Реализация для этой записи пока не установлена.

<a id="sym-1416065"></a>

## Chaos::FPBDRigidsSolver::RegisterObject

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 147 · prototype

```
void Chaos::FPBDRigidsSolver::RegisterObject(Chaos::FCharacterGroundConstraint * GTConstraint)
```

Реализация для этой записи пока не установлена.

<a id="sym-1416066"></a>

## Chaos::FPBDRigidsSolver::UnregisterObject

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 148 · prototype

```
void Chaos::FPBDRigidsSolver::UnregisterObject(Chaos::FCharacterGroundConstraint * GTConstraint)
```

Реализация для этой записи пока не установлена.

<a id="sym-1416067"></a>

## Chaos::FPBDRigidsSolver::AddParticleUnregisteredGTCallback

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 152 · prototype

```
UE_INTERNAL FDelegateHandle Chaos::FPBDRigidsSolver::AddParticleUnregisteredGTCallback(FSolverParticleUnregisteredGT::FDelegate InDelegate)
```

Комментарий исходника

```
Fired on the game thread when a single particle physics proxy is unregistered.
Called during UnregisterObject before the proxy is enqueued for destruction.
```

<a id="sym-1416068"></a>

## Chaos::FPBDRigidsSolver::RemoveParticleUnregisteredGTCallback

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 153 · prototype

```
UE_INTERNAL bool Chaos::FPBDRigidsSolver::RemoveParticleUnregisteredGTCallback(FDelegateHandle InHandle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1416069"></a>

## Chaos::FPBDRigidsSolver::GetDirtyParticlesBuffer

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 160 · function

```
FDirtyParticlesBuffer * Chaos::FPBDRigidsSolver::GetDirtyParticlesBuffer() const
```

Возвращает результат MDirtyParticlesBuffer.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 160–160

```
160 Возвращает MDirtyParticlesBuffer.Get()
```

<a id="sym-1416070"></a>

## Chaos::FPBDRigidsSolver::NumJointConstraints

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 162 · prototype

```
int32 Chaos::FPBDRigidsSolver::NumJointConstraints() const
```

[Разбор связанной реализации](symbols-1401.md#sym-1400679)

<a id="sym-1416071"></a>

## Chaos::FPBDRigidsSolver::NumCollisionConstraints

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 163 · prototype

```
int32 Chaos::FPBDRigidsSolver::NumCollisionConstraints() const
```

[Разбор связанной реализации](symbols-1401.md#sym-1400680)

<a id="sym-1416072"></a>

## Chaos::FPBDRigidsSolver::Reset

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 170 · prototype

```
void Chaos::FPBDRigidsSolver::Reset()
```

[Разбор связанной реализации](symbols-1401.md#sym-1400643)

<a id="sym-1416073"></a>

## Chaos::FPBDRigidsSolver::StartingSceneSimulation

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 173 · prototype

```
void Chaos::FPBDRigidsSolver::StartingSceneSimulation()
```

[Разбор связанной реализации](symbols-1401.md#sym-1400645)

<a id="sym-1416074"></a>

## Chaos::FPBDRigidsSolver::CompleteSceneSimulation

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 176 · prototype

```
void Chaos::FPBDRigidsSolver::CompleteSceneSimulation()
```

[Разбор связанной реализации](symbols-1401.md#sym-1400669)

<a id="sym-1416075"></a>

## Chaos::FPBDRigidsSolver::UpdateGameThreadStructures

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 179 · prototype

```
void Chaos::FPBDRigidsSolver::UpdateGameThreadStructures()
```

[Разбор связанной реализации](symbols-1401.md#sym-1400678)

<a id="sym-1416076"></a>

## Chaos::FPBDRigidsSolver::SetCurrentFrame

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 184 · function

```
void Chaos::FPBDRigidsSolver::SetCurrentFrame(const int32 CurrentFrameIn)
```

Выполняет присваивание CurrentFrame из CurrentFrameIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 184–184

```
184 Записывает в CurrentFrame значение CurrentFrameIn
```

<a id="sym-1416077"></a>

## Chaos::FPBDRigidsSolver::GetCurrentFrame

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 185 · function

```
int32 & Chaos::FPBDRigidsSolver::GetCurrentFrame()
```

Границы Ctags · строки 185–185

```
185 Возвращает CurrentFrame
```

<a id="sym-1416078"></a>

## Chaos::FPBDRigidsSolver::GetCVDFrameNumber

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 188 · function

```
int32 Chaos::FPBDRigidsSolver::GetCVDFrameNumber() const
```

AST · строки 188–188

```
188 Возвращает CurrentFrame
```

<a id="sym-1416079"></a>

## Chaos::FPBDRigidsSolver::SetPositionIterations

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 192 · function

```
void Chaos::FPBDRigidsSolver::SetPositionIterations(const int32 InNumIterations)
```

AST · строки 192–192

```
192 Вызывает GetEvolution()->SetNumPositionIterations(InNumIterations)
```

<a id="sym-1416080"></a>

## Chaos::FPBDRigidsSolver::SetVelocityIterations

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 193 · function

```
void Chaos::FPBDRigidsSolver::SetVelocityIterations(const int32 InNumIterations)
```

AST · строки 193–193

```
193 Вызывает GetEvolution()->SetNumVelocityIterations(InNumIterations)
```

<a id="sym-1416081"></a>

## Chaos::FPBDRigidsSolver::SetProjectionIterations

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 194 · function

```
void Chaos::FPBDRigidsSolver::SetProjectionIterations(const int32 InNumIterations)
```

AST · строки 194–194

```
194 Вызывает GetEvolution()->SetNumProjectionIterations(InNumIterations)
```

<a id="sym-1416082"></a>

## Chaos::FPBDRigidsSolver::SetCollisionCullDistance

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 195 · function

```
void Chaos::FPBDRigidsSolver::SetCollisionCullDistance(const FReal InCullDistance)
```

AST · строки 195–195

```
195 Вызывает GetEvolution()->GetCollisionConstraints().SetCullDistance(InCullDistance)
```

<a id="sym-1416083"></a>

## Chaos::FPBDRigidsSolver::SetVelocityBoundsExpansion

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 196 · prototype

```
void Chaos::FPBDRigidsSolver::SetVelocityBoundsExpansion(const FReal BoundsVelocityMultiplier,const FReal MaxBoundsVelocityExpansion)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400647)

<a id="sym-1416084"></a>

## Chaos::FPBDRigidsSolver::SetVelocityBoundsExpansionMACD

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 197 · prototype

```
void Chaos::FPBDRigidsSolver::SetVelocityBoundsExpansionMACD(const FReal BoundsVelocityMultiplier,const FReal MaxBoundsVelocityExpansion)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400648)

<a id="sym-1416085"></a>

## Chaos::FPBDRigidsSolver::SetCollisionMaxPushOutVelocity

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 198 · function

```
void Chaos::FPBDRigidsSolver::SetCollisionMaxPushOutVelocity(const FReal InMaxPushOutVelocity)
```

AST · строки 198–198

```
198 Вызывает GetEvolution()->GetCollisionConstraints().SetMaxPushOutVelocity(InMaxPushOutVelocity)
```

<a id="sym-1416086"></a>

## Chaos::FPBDRigidsSolver::SetCollisionDepenetrationVelocity

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 199 · function

```
void Chaos::FPBDRigidsSolver::SetCollisionDepenetrationVelocity(const FRealSingle InVelocity)
```

AST · строки 199–199

```
199 Вызывает GetEvolution()->GetCollisionConstraints().SetDepenetrationVelocity(InVelocity)
```

<a id="sym-1416087"></a>

## Chaos::FPBDRigidsSolver::SetGenerateCollisionData

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 202 · function

```
void Chaos::FPBDRigidsSolver::SetGenerateCollisionData(bool bDoGenerate)
```

AST · строки 202–202

```
202 Вызывает GetEventFilters()->SetGenerateCollisionEvents(bDoGenerate)
```

<a id="sym-1416088"></a>

## Chaos::FPBDRigidsSolver::SetGenerateBreakingData

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 203 · function

```
void Chaos::FPBDRigidsSolver::SetGenerateBreakingData(bool bDoGenerate)
```

AST · строки 203–207

```
205 Вызывает GetEventFilters()->SetGenerateBreakingEvents(bDoGenerate)
206 Вызывает GetEvolution()->GetRigidClustering().SetGenerateClusterBreaking(bDoGenerate)
```

<a id="sym-1416089"></a>

## Chaos::FPBDRigidsSolver::SetGenerateTrailingData

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 208 · function

```
void Chaos::FPBDRigidsSolver::SetGenerateTrailingData(bool bDoGenerate)
```

AST · строки 208–208

```
208 Вызывает GetEventFilters()->SetGenerateTrailingEvents(bDoGenerate)
```

<a id="sym-1416090"></a>

## Chaos::FPBDRigidsSolver::SetGenerateRemovalData

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 209 · function

```
void Chaos::FPBDRigidsSolver::SetGenerateRemovalData(bool bDoGenerate)
```

AST · строки 209–209

```
209 Вызывает GetEventFilters()->SetGenerateRemovalEvents(bDoGenerate)
```

<a id="sym-1416091"></a>

## Chaos::FPBDRigidsSolver::SetCollisionFilterSettings

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 210 · function

```
void Chaos::FPBDRigidsSolver::SetCollisionFilterSettings(const FSolverCollisionFilterSettings & InCollisionFilterSettings)
```

AST · строки 210–210

```
210 Вызывает GetEventFilters()->GetCollisionFilter()->UpdateFilterSettings(InCollisionFilterSettings)
```

<a id="sym-1416092"></a>

## Chaos::FPBDRigidsSolver::SetBreakingFilterSettings

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 211 · function

```
void Chaos::FPBDRigidsSolver::SetBreakingFilterSettings(const FSolverBreakingFilterSettings & InBreakingFilterSettings)
```

AST · строки 211–211

```
211 Вызывает GetEventFilters()->GetBreakingFilter()->UpdateFilterSettings(InBreakingFilterSettings)
```

<a id="sym-1416093"></a>

## Chaos::FPBDRigidsSolver::SetTrailingFilterSettings

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 212 · function

```
void Chaos::FPBDRigidsSolver::SetTrailingFilterSettings(const FSolverTrailingFilterSettings & InTrailingFilterSettings)
```

AST · строки 212–212

```
212 Вызывает GetEventFilters()->GetTrailingFilter()->UpdateFilterSettings(InTrailingFilterSettings)
```

<a id="sym-1416094"></a>

## Chaos::FPBDRigidsSolver::SetRemovalFilterSettings

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 213 · function

```
void Chaos::FPBDRigidsSolver::SetRemovalFilterSettings(const FSolverRemovalFilterSettings & InRemovalFilterSettings)
```

AST · строки 213–213

```
213 Вызывает GetEventFilters()->GetRemovalFilter()->UpdateFilterSettings(InRemovalFilterSettings)
```

<a id="sym-1416095"></a>

## Chaos::FPBDRigidsSolver::IsDetemerministic

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 220 · prototype

```
bool Chaos::FPBDRigidsSolver::IsDetemerministic() const
```

[Разбор связанной реализации](symbols-1401.md#sym-1400700)

Комментарий исходника

```
@brief True if the simulation is running in deterministic mode
This will be true if determinism is explicitly requested (via SetIsDeterministic()) or if required
by some other system like Rewind/Resim support.
```

<a id="sym-1416096"></a>

## Chaos::FPBDRigidsSolver::SetIsDeterministic

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 227 · prototype

```
void Chaos::FPBDRigidsSolver::SetIsDeterministic(const bool bInIsDeterministic)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400701)

Комментарий исходника

```
@brief Request that the sim be deterministic (or not)
@note Even if set to false, the sim may still be deterministic if some other feature is enabled and requires it.
@see IsDetemerministic()
```

<a id="sym-1416097"></a>

## Chaos::FPBDRigidsSolver::GetJointConstraints

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 230 · function

```
FPBDJointConstraints & Chaos::FPBDRigidsSolver::GetJointConstraints()
```

Границы Ctags · строки 230–230

```
230 Возвращает MEvolution->GetJointCombinedConstraints().LinearConstraints
```

<a id="sym-1416098"></a>

## Chaos::FPBDRigidsSolver::GetJointConstraints

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 232 · function

```
const FPBDJointConstraints & Chaos::FPBDRigidsSolver::GetJointConstraints() const
```

Границы Ctags · строки 232–232

```
232 Возвращает MEvolution->GetJointCombinedConstraints().LinearConstraints
```

<a id="sym-1416099"></a>

## Chaos::FPBDRigidsSolver::GetJointCombinedConstraints

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 235 · function

```
FJointConstraints & Chaos::FPBDRigidsSolver::GetJointCombinedConstraints()
```

Возвращает результат MEvolution->GetJointCombinedConstraints без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 235–235

```
235 Возвращает MEvolution->GetJointCombinedConstraints()
```

<a id="sym-1416100"></a>

## Chaos::FPBDRigidsSolver::GetJointCombinedConstraints

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 236 · function

```
const FJointConstraints & Chaos::FPBDRigidsSolver::GetJointCombinedConstraints() const
```

Возвращает результат MEvolution->GetJointCombinedConstraints без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 236–236

```
236 Возвращает MEvolution->GetJointCombinedConstraints()
```

<a id="sym-1416101"></a>

## Chaos::FPBDRigidsSolver::GetSuspensionConstraints

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 238 · function

```
FPBDSuspensionConstraints & Chaos::FPBDRigidsSolver::GetSuspensionConstraints()
```

Возвращает результат MEvolution->GetSuspensionConstraints без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 238–238

```
238 Возвращает MEvolution->GetSuspensionConstraints()
```

<a id="sym-1416102"></a>

## Chaos::FPBDRigidsSolver::GetSuspensionConstraints

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 239 · function

```
const FPBDSuspensionConstraints & Chaos::FPBDRigidsSolver::GetSuspensionConstraints() const
```

Возвращает результат MEvolution->GetSuspensionConstraints без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 239–239

```
239 Возвращает MEvolution->GetSuspensionConstraints()
```

<a id="sym-1416103"></a>

## Chaos::FPBDRigidsSolver::SetSuspensionTarget

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 240 · prototype

```
void Chaos::FPBDRigidsSolver::SetSuspensionTarget(Chaos::FSuspensionConstraint * GTConstraint,const FVector & TargetPos,const FVector & Normal,bool Enabled,const IPhysicsProxyBase * GroundProxy=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1416104"></a>

## Chaos::FPBDRigidsSolver::GetCharacterGroundConstraints

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 242 · function

```
FCharacterGroundConstraintContainer & Chaos::FPBDRigidsSolver::GetCharacterGroundConstraints()
```

Возвращает результат MEvolution->GetCharacterGroundConstraints без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 242–242

```
242 Возвращает MEvolution->GetCharacterGroundConstraints()
```

<a id="sym-1416105"></a>

## Chaos::FPBDRigidsSolver::GetCharacterGroundConstraints

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 243 · function

```
const FCharacterGroundConstraintContainer & Chaos::FPBDRigidsSolver::GetCharacterGroundConstraints() const
```

Возвращает результат MEvolution->GetCharacterGroundConstraints без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 243–243

```
243 Возвращает MEvolution->GetCharacterGroundConstraints()
```

<a id="sym-1416106"></a>

## Chaos::FPBDRigidsSolver::EnableRewindCapture

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 245 · prototype

```
void Chaos::FPBDRigidsSolver::EnableRewindCapture(int32 NumFrames,bool InUseCollisionResimCache,TUniquePtr<IRewindCallback> && RewindCallback)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400639)

<a id="sym-1416107"></a>

## Chaos::FPBDRigidsSolver::EnableRewindCapture

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 246 · prototype

```
void Chaos::FPBDRigidsSolver::EnableRewindCapture(int32 NumFrames,bool InUseCollisionResimCache)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400640)

<a id="sym-1416108"></a>

## Chaos::FPBDRigidsSolver::EnableRewindCapture

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 247 · prototype

```
void Chaos::FPBDRigidsSolver::EnableRewindCapture(int32 NumFrames)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400641)

<a id="sym-1416109"></a>

## Chaos::FPBDRigidsSolver::EnableRewindCapture

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 248 · prototype

```
void Chaos::FPBDRigidsSolver::EnableRewindCapture()
```

[Разбор связанной реализации](symbols-1401.md#sym-1400642)

<a id="sym-1416110"></a>

## Chaos::FPBDRigidsSolver::GetEvolution

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 251 · function

```
FPBDRigidsEvolution * Chaos::FPBDRigidsSolver::GetEvolution()
```

Возвращает результат MEvolution.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 251–251

```
251 Возвращает MEvolution.Get()
```

<a id="sym-1416111"></a>

## Chaos::FPBDRigidsSolver::GetEvolution

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 252 · function

```
FPBDRigidsEvolution * Chaos::FPBDRigidsSolver::GetEvolution() const
```

Возвращает результат MEvolution.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 252–252

```
252 Возвращает MEvolution.Get()
```

<a id="sym-1416112"></a>

## Chaos::FPBDRigidsSolver::GetParticles

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 254 · function

```
FParticlesType & Chaos::FPBDRigidsSolver::GetParticles()
```

Границы Ctags · строки 254–254

```
254 Возвращает Particles
```

<a id="sym-1416113"></a>

## Chaos::FPBDRigidsSolver::GetParticles

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 255 · function

```
const FParticlesType & Chaos::FPBDRigidsSolver::GetParticles() const
```

Границы Ctags · строки 255–255

```
255 Возвращает Particles
```

<a id="sym-1416114"></a>

## Chaos::FPBDRigidsSolver::GetEventManager

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 258 · function

```
FEventManager * Chaos::FPBDRigidsSolver::GetEventManager()
```

Возвращает результат MEventManager.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 258–258

```
258 Возвращает MEventManager.Get()
```

<a id="sym-1416115"></a>

## Chaos::FPBDRigidsSolver::FlipEventManagerBuffer

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 259 · function

```
void Chaos::FPBDRigidsSolver::FlipEventManagerBuffer()
```

Передаёт управление MEventManager->FlipBuffersIfRequired без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 259–259

```
259 Вызывает MEventManager->FlipBuffersIfRequired()
```

<a id="sym-1416116"></a>

## Chaos::FPBDRigidsSolver::GetEventFilters

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 262 · function

```
FSolverEventFilters * Chaos::FPBDRigidsSolver::GetEventFilters()
```

Возвращает результат MSolverEventFilters.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 262–262

```
262 Возвращает MSolverEventFilters.Get()
```

<a id="sym-1416117"></a>

## Chaos::FPBDRigidsSolver::GetEventFilters

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 263 · function

```
FSolverEventFilters * Chaos::FPBDRigidsSolver::GetEventFilters() const
```

Возвращает результат MSolverEventFilters.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 263–263

```
263 Возвращает MSolverEventFilters.Get()
```

<a id="sym-1416118"></a>

## Chaos::FPBDRigidsSolver::SyncEvents_GameThread

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 266 · prototype

```
void Chaos::FPBDRigidsSolver::SyncEvents_GameThread()
```

[Разбор связанной реализации](symbols-1401.md#sym-1400653)

<a id="sym-1416119"></a>

## Chaos::FPBDRigidsSolver::PreIntegrateDebugDraw

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 269 · prototype

```
void Chaos::FPBDRigidsSolver::PreIntegrateDebugDraw(FReal Dt) const
```

[Разбор связанной реализации](symbols-1401.md#sym-1400685)

<a id="sym-1416120"></a>

## Chaos::FPBDRigidsSolver::PreSolveDebugDraw

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 270 · prototype

```
void Chaos::FPBDRigidsSolver::PreSolveDebugDraw(FReal Dt) const
```

[Разбор связанной реализации](symbols-1401.md#sym-1400686)

<a id="sym-1416121"></a>

## Chaos::FPBDRigidsSolver::PostTickDebugDraw

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 271 · prototype

```
void Chaos::FPBDRigidsSolver::PostTickDebugDraw(FReal Dt) const
```

[Разбор связанной реализации](symbols-1401.md#sym-1400687)

<a id="sym-1416122"></a>

## Chaos::FPBDRigidsSolver::PostEvolutionVDBPush

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 275 · function

```
void Chaos::FPBDRigidsSolver::PostEvolutionVDBPush() const
```

Границы Ctags · строки 275–275

```
275 Пустое тело функции.
```

<a id="sym-1416123"></a>

## Chaos::FPBDRigidsSolver::GetGeometryCollectionPhysicsProxies_Internal

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 277 · function

```
TArray<FGeometryCollectionPhysicsProxy * > & Chaos::FPBDRigidsSolver::GetGeometryCollectionPhysicsProxies_Internal()
```

Границы Ctags · строки 277–280

```
279 Возвращает GeometryCollectionPhysicsProxies_Internal
```

<a id="sym-1416124"></a>

## Chaos::FPBDRigidsSolver::GetGeometryCollectionPhysicsProxiesField_Internal

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 282 · function

```
TArray<FGeometryCollectionPhysicsProxy * > & Chaos::FPBDRigidsSolver::GetGeometryCollectionPhysicsProxiesField_Internal()
```

Границы Ctags · строки 282–285

```
284 Возвращает GeometryCollectionPhysicsProxiesField_Internal
```

<a id="sym-1416125"></a>

## Chaos::FPBDRigidsSolver::GetJointConstraintPhysicsProxies_Internal

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 287 · function

```
const TArray<FJointConstraintPhysicsProxy * > & Chaos::FPBDRigidsSolver::GetJointConstraintPhysicsProxies_Internal() const
```

Границы Ctags · строки 287–290

```
289 Возвращает JointConstraintPhysicsProxies_Internal
```

<a id="sym-1416126"></a>

## Chaos::FPBDRigidsSolver::UpdateMaterial

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 293 · prototype

```
void Chaos::FPBDRigidsSolver::UpdateMaterial(Chaos::FMaterialHandle InHandle,const Chaos::FChaosPhysicsMaterial & InNewData)
```

Комментарий исходника

```
Events hooked up to the Chaos material manager
```

<a id="sym-1416127"></a>

## Chaos::FPBDRigidsSolver::CreateMaterial

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 294 · prototype

```
void Chaos::FPBDRigidsSolver::CreateMaterial(Chaos::FMaterialHandle InHandle,const Chaos::FChaosPhysicsMaterial & InNewData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1416128"></a>

## Chaos::FPBDRigidsSolver::DestroyMaterial

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 295 · prototype

```
void Chaos::FPBDRigidsSolver::DestroyMaterial(Chaos::FMaterialHandle InHandle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1416129"></a>

## Chaos::FPBDRigidsSolver::UpdateMaterialMask

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 296 · prototype

```
void Chaos::FPBDRigidsSolver::UpdateMaterialMask(Chaos::FMaterialMaskHandle InHandle,const Chaos::FChaosPhysicsMaterialMask & InNewData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1416130"></a>

## Chaos::FPBDRigidsSolver::CreateMaterialMask

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 297 · prototype

```
void Chaos::FPBDRigidsSolver::CreateMaterialMask(Chaos::FMaterialMaskHandle InHandle,const Chaos::FChaosPhysicsMaterialMask & InNewData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1416131"></a>

## Chaos::FPBDRigidsSolver::DestroyMaterialMask

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 298 · prototype

```
void Chaos::FPBDRigidsSolver::DestroyMaterialMask(Chaos::FMaterialMaskHandle InHandle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1416132"></a>

## Chaos::FPBDRigidsSolver::GetQueryMaterials_External

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 301 · function

```
const THandleArray<FChaosPhysicsMaterial> & Chaos::FPBDRigidsSolver::GetQueryMaterials_External() const
```

Границы Ctags · строки 301–301

```
301 Возвращает QueryMaterials_External
```

<a id="sym-1416133"></a>

## Chaos::FPBDRigidsSolver::GetQueryMaterialMasks_External

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 302 · function

```
const THandleArray<FChaosPhysicsMaterialMask> & Chaos::FPBDRigidsSolver::GetQueryMaterialMasks_External() const
```

Границы Ctags · строки 302–302

```
302 Возвращает QueryMaterialMasks_External
```

<a id="sym-1416134"></a>

## Chaos::FPBDRigidsSolver::GetSimMaterials

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 303 · function

```
const THandleArray<FChaosPhysicsMaterial> & Chaos::FPBDRigidsSolver::GetSimMaterials() const
```

Границы Ctags · строки 303–303

```
303 Возвращает SimMaterials
```

<a id="sym-1416135"></a>

## Chaos::FPBDRigidsSolver::GetSimMaterialMasks

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 304 · function

```
const THandleArray<FChaosPhysicsMaterialMask> & Chaos::FPBDRigidsSolver::GetSimMaterialMasks() const
```

Границы Ctags · строки 304–304

```
304 Возвращает SimMaterialMasks
```

<a id="sym-1416136"></a>

## Chaos::FPBDRigidsSolver::SyncQueryMaterials_External

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 307 · prototype

```
void Chaos::FPBDRigidsSolver::SyncQueryMaterials_External()
```

[Разбор связанной реализации](symbols-1401.md#sym-1400698)

Комментарий исходника

```
Copy the simulation material list to the query material list, to be done when the SQ commits an update
```

<a id="sym-1416137"></a>

## Chaos::FPBDRigidsSolver::RewindUsesCollisionResimCache

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 310 · function

```
bool Chaos::FPBDRigidsSolver::RewindUsesCollisionResimCache() const
```

Возвращает результат GetUseCollisionResimCache без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 310–310

```
310 Возвращает GetUseCollisionResimCache()
```

<a id="sym-1416138"></a>

## Chaos::FPBDRigidsSolver::FinalizeRewindData

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 313 · function

```
void Chaos::FPBDRigidsSolver::FinalizeRewindData(const TParticleView<FPBDRigidParticles> & DirtyParticles)
```

Границы Ctags · строки 313–313

```
313 Пустое тело функции.
```

<a id="sym-1416139"></a>

## Chaos::FPBDRigidsSolver::GetPerSolverField

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 315 · function

```
FPerSolverFieldSystem & Chaos::FPBDRigidsSolver::GetPerSolverField()
```

Границы Ctags · строки 315–315

```
315 Возвращает *PerSolverField
```

<a id="sym-1416140"></a>

## Chaos::FPBDRigidsSolver::GetPerSolverField

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 316 · function

```
const FPerSolverFieldSystem & Chaos::FPBDRigidsSolver::GetPerSolverField() const
```

Границы Ctags · строки 316–316

```
316 Возвращает *PerSolverField
```

<a id="sym-1416141"></a>

## Chaos::FPBDRigidsSolver::UpdateExternalAccelerationStructure_External

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 318 · prototype

```
void Chaos::FPBDRigidsSolver::UpdateExternalAccelerationStructure_External(ISpatialAccelerationCollection<FAccelerationStructureHandle,FReal,3> * & ExternalStructure)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400699)

<a id="sym-1416142"></a>

## Chaos::FPBDRigidsSolver::GetInternalAccelerationStructure_Internal

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 319 · function

```
const ISpatialAccelerationCollection<FAccelerationStructureHandle,FReal,3> * Chaos::FPBDRigidsSolver::GetInternalAccelerationStructure_Internal() const
```

Возвращает результат MEvolution->GetSpatialAcceleration без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 319–322

```
321 Возвращает MEvolution->GetSpatialAcceleration()
```

<a id="sym-1416143"></a>

## Chaos::FPBDRigidsSolver::ApplyConfig

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 325 · prototype

```
void Chaos::FPBDRigidsSolver::ApplyConfig(const FChaosSolverConfiguration & InConfig)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400704)

Комментарий исходника

```
Apply a solver configuration to this solver, set externally by the owner of a solver (see UPhysicsSettings for world solver settings)
```

<a id="sym-1416144"></a>

## Chaos::FPBDRigidsSolver::KillSafeAsyncTasks

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 327 · function

```
void Chaos::FPBDRigidsSolver::KillSafeAsyncTasks()
```

AST · строки 327–330

```
329 Вызывает GetEvolution()->KillSafeAsyncTasks()
```

<a id="sym-1416145"></a>

## Chaos::FPBDRigidsSolver::AreAnyTasksPending

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 332 · function

```
bool Chaos::FPBDRigidsSolver::AreAnyTasksPending() const
```

AST · строки 332–340

```
334 Если (IsPendingTasksComplete() == false || GetEvolution()->AreAnyTasksPending())
336   Возвращает true
339 Возвращает false
```

<a id="sym-1416146"></a>

## Chaos::FPBDRigidsSolver::BeginDestroy

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 342 · prototype

```
void Chaos::FPBDRigidsSolver::BeginDestroy()
```

[Разбор связанной реализации](symbols-1401.md#sym-1400677)

<a id="sym-1416147"></a>

## Chaos::FPBDRigidsSolver::FieldParameterUpdateCallback

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 345 · prototype

```
void Chaos::FPBDRigidsSolver::FieldParameterUpdateCallback(Chaos::FPBDPositionConstraints & PositionTarget,TMap<int32,int32> & TargetedParticles)
```

Комментарий исходника

```
Update the particles parameters based on field evaluation
```

<a id="sym-1416148"></a>

## Chaos::FPBDRigidsSolver::FieldForcesUpdateCallback

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 350 · prototype

```
void Chaos::FPBDRigidsSolver::FieldForcesUpdateCallback()
```

[Разбор связанной реализации](symbols-1401.md#sym-1400708)

Комментарий исходника

```
Update the particles forces based on field evaluation
```

<a id="sym-1416149"></a>

## Chaos::FPBDRigidsSolver::ResetStatCounters

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 353 · prototype

```
void Chaos::FPBDRigidsSolver::ResetStatCounters()
```

[Разбор связанной реализации](symbols-1401.md#sym-1400681)

Комментарий исходника

```
Update the counter in Stats and the CSV profiler
```

<a id="sym-1416150"></a>

## Chaos::FPBDRigidsSolver::UpdateStatCounters

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 354 · prototype

```
void Chaos::FPBDRigidsSolver::UpdateStatCounters() const
```

[Разбор связанной реализации](symbols-1401.md#sym-1400682)

<a id="sym-1416151"></a>

## Chaos::FPBDRigidsSolver::UpdateExpensiveStatCounters

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 355 · prototype

```
void Chaos::FPBDRigidsSolver::UpdateExpensiveStatCounters() const
```

[Разбор связанной реализации](symbols-1401.md#sym-1400683)

<a id="sym-1416152"></a>

## Chaos::FPBDRigidsSolver::GetParticleProxy_PT

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 358 · prototype

```
FSingleParticlePhysicsProxy * Chaos::FPBDRigidsSolver::GetParticleProxy_PT(const FUniqueIdx & Idx)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400688)

Комментарий исходника

```
Access particle proxy from physics thread useful for cross thread communication
```

<a id="sym-1416153"></a>

## Chaos::FPBDRigidsSolver::GetParticleProxy_PT

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 359 · prototype

```
const FSingleParticlePhysicsProxy * Chaos::FPBDRigidsSolver::GetParticleProxy_PT(const FUniqueIdx & Idx) const
```

[Разбор связанной реализации](symbols-1401.md#sym-1400689)

<a id="sym-1416154"></a>

## Chaos::FPBDRigidsSolver::GetParticleProxy_PT

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 360 · prototype

```
FSingleParticlePhysicsProxy * Chaos::FPBDRigidsSolver::GetParticleProxy_PT(const FGeometryParticleHandle & Handle)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400690)

<a id="sym-1416155"></a>

## Chaos::FPBDRigidsSolver::GetParticleProxy_PT

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 361 · prototype

```
const FSingleParticlePhysicsProxy * Chaos::FPBDRigidsSolver::GetParticleProxy_PT(const FGeometryParticleHandle & Handle) const
```

[Разбор связанной реализации](symbols-1401.md#sym-1400691)

<a id="sym-1416156"></a>

## Chaos::FPBDRigidsSolver::SetParticleDynamicMisc

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 364 · prototype

```
void Chaos::FPBDRigidsSolver::SetParticleDynamicMisc(FPBDRigidParticleHandle * Rigid,const FParticleDynamicMisc & DynamicMisc)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400703)

Комментарий исходника

```
Interop utilities
```

<a id="sym-1416157"></a>

## Chaos::FPBDRigidsSolver::ApplyCallbacks_Internal

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 367 · prototype

```
void Chaos::FPBDRigidsSolver::ApplyCallbacks_Internal()
```

[Разбор связанной реализации](symbols-1401.md#sym-1400615)

Комментарий исходника

```
Apply callbacks internally
```

<a id="sym-1416158"></a>

## Chaos::FPBDRigidsSolver::GetSerializer

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 368 · prototype

```
FSolverSerializer & Chaos::FPBDRigidsSolver::GetSerializer()
```

[Разбор связанной реализации](symbols-1401.md#sym-1400616)

<a id="sym-1416159"></a>

## Chaos::FPBDRigidsSolver::OnEvolutionPreIntegrate

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 370 · prototype

```
void Chaos::FPBDRigidsSolver::OnEvolutionPreIntegrate(FReal Dt)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400611)

<a id="sym-1416160"></a>

## Chaos::FPBDRigidsSolver::OnEvolutionPostIntegrate

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 371 · prototype

```
void Chaos::FPBDRigidsSolver::OnEvolutionPostIntegrate(FReal Dt)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400612)

<a id="sym-1416161"></a>

## Chaos::FPBDRigidsSolver::OnDebugNameChanged

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 376 · prototype

```
void Chaos::FPBDRigidsSolver::OnDebugNameChanged()
```

[Разбор связанной реализации](symbols-1401.md#sym-1400613)

<a id="sym-1416162"></a>

## Chaos::FPBDRigidsSolver::DispatchTasksBufferPhysicsResults

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 383 · prototype

```
int32 Chaos::FPBDRigidsSolver::DispatchTasksBufferPhysicsResults(int32 DispatchBatchIndex,int32 NumDirty,LambdaType ReturnHandle)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400670)

<a id="sym-1416163"></a>

## Chaos::FPBDRigidsSolver::BufferPhysicsResults

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 385 · prototype

```
void Chaos::FPBDRigidsSolver::BufferPhysicsResults()
```

[Разбор связанной реализации](symbols-1401.md#sym-1400674)

<a id="sym-1416164"></a>

## Chaos::FPBDRigidsSolver::BufferPhysicsResultsSingleThreaded

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 386 · prototype

```
void Chaos::FPBDRigidsSolver::BufferPhysicsResultsSingleThreaded(TArray<FSingleParticlePhysicsProxy * > & ActiveRigid,TArray<FGeometryCollectionPhysicsProxy * > & ActiveGC,TArray<FClusterUnionPhysicsProxy * > & ActiveClusterUnions)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400673)

<a id="sym-1416165"></a>

## Chaos::FPBDRigidsSolver::PrepareAdvanceBy

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 392 · prototype

```
void Chaos::FPBDRigidsSolver::PrepareAdvanceBy(const FReal DeltaTime)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400649)

<a id="sym-1416166"></a>

## Chaos::FPBDRigidsSolver::AdvanceSolverBy

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 393 · prototype

```
void Chaos::FPBDRigidsSolver::AdvanceSolverBy(const FSubStepInfo & SubStepInfo)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400650)

<a id="sym-1416167"></a>

## Chaos::FPBDRigidsSolver::PushPhysicsState

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 394 · prototype

```
void Chaos::FPBDRigidsSolver::PushPhysicsState(const FReal ExternalDt,const int32 NumSteps,const int32 NumExternalSteps)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400654)

<a id="sym-1416168"></a>

## Chaos::FPBDRigidsSolver::SetExternalTimestampConsumed_Internal

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 395 · prototype

```
void Chaos::FPBDRigidsSolver::SetExternalTimestampConsumed_Internal(const int32 Timestamp)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400652)

<a id="sym-1416169"></a>

## Chaos::FPBDRigidsSolver::ClearCollisionEventsForProxy

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 397 · prototype

```
void Chaos::FPBDRigidsSolver::ClearCollisionEventsForProxy(const IPhysicsProxyBase * Proxy)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400617)

<a id="sym-1416170"></a>

## Chaos::FPBDRigidsSolver::ApplyCVars

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 399 · prototype

```
void Chaos::FPBDRigidsSolver::ApplyCVars()
```

[Разбор связанной реализации](symbols-1401.md#sym-1400705)

<a id="sym-1416171"></a>

## Chaos::FPBDRigidsSolver::UpdateIsDeterministic

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 401 · prototype

```
void Chaos::FPBDRigidsSolver::UpdateIsDeterministic()
```

[Разбор связанной реализации](symbols-1401.md#sym-1400702)

<a id="sym-1416172"></a>

## Chaos::FPBDRigidsSolver::DebugDrawShapes

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 403 · prototype

```
void Chaos::FPBDRigidsSolver::DebugDrawShapes(const bool bShowStatic,const bool bShowKinematic,const bool bShowDynamic) const
```

[Разбор связанной реализации](symbols-1401.md#sym-1400684)

<a id="sym-1416173"></a>

## Chaos::FPBDRigidsSolver::FPendingDestroyInfo::operator ==

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 460 · function

```
const bool Chaos::FPBDRigidsSolver::FPendingDestroyInfo::operator ==(const FPendingDestroyInfo Other) const
```

Результат определяет оператор == для левого операнда Proxy и правого операнда Other.Proxy.

AST · строки 460–463

```
462 Возвращает Proxy == Other.Proxy
```

<a id="sym-1416174"></a>

## Chaos::FPBDRigidsSolver::FPendingProxyDestroyInfo::operator ==

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 472 · function

```
const bool Chaos::FPBDRigidsSolver::FPendingProxyDestroyInfo::operator ==(const FPendingProxyDestroyInfo Other) const
```

Результат определяет оператор == для левого операнда Proxy и правого операнда Other.Proxy.

AST · строки 472–475

```
474 Возвращает Proxy == Other.Proxy
```

<a id="sym-1416175"></a>

## Chaos::FPBDRigidsSolver::ProcessSinglePushedData_Internal

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 482 · prototype

```
void Chaos::FPBDRigidsSolver::ProcessSinglePushedData_Internal(FPushPhysicsData & PushData)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400657)

<a id="sym-1416176"></a>

## Chaos::FPBDRigidsSolver::ProcessPushedData_Internal

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 483 · prototype

```
void Chaos::FPBDRigidsSolver::ProcessPushedData_Internal(FPushPhysicsData & PushData)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400664)

<a id="sym-1416177"></a>

## Chaos::FPBDRigidsSolver::DestroyPendingProxies_Internal

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 484 · prototype

```
void Chaos::FPBDRigidsSolver::DestroyPendingProxies_Internal()
```

[Разбор связанной реализации](symbols-1401.md#sym-1400646)

<a id="sym-1416178"></a>

## Chaos::FPBDRigidsSolver::ProcessSkippedFramePushData_Internal

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 489 · prototype

```
void Chaos::FPBDRigidsSolver::ProcessSkippedFramePushData_Internal(FPushPhysicsData & PushData,int32 SkippedFrame)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400665)

Комментарий исходника

```
Process callback lifecycle (add/remove) and SimCommands from a skipped frame's PushData.
 Skips dirty proxy processing and input assignment. Used during adaptive resim coalescing.
 Caller must set MTime to the correct value for the skipped frame before calling.
```

<a id="sym-1416179"></a>

## Chaos::FPBDRigidsSolver::ConditionalApplyRewind_Internal

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 491 · prototype

```
void Chaos::FPBDRigidsSolver::ConditionalApplyRewind_Internal()
```

[Разбор связанной реализации](symbols-1401.md#sym-1400667)

<a id="sym-1416180"></a>

## Chaos::FPBDRigidsSolver::IsResimming

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 494 · function

```
bool Chaos::FPBDRigidsSolver::IsResimming() const
```

AST · строки 494–494

```
494 Возвращает GetEvolution()->IsResimming()
```

<a id="sym-1416181"></a>

## Chaos::FPBDRigidsSolver::SetIsResimming

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 497 · prototype

```
void Chaos::FPBDRigidsSolver::SetIsResimming(bool bIsResimming)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400668)

Комментарий исходника

```
Sets if we are resimming or not
```

<a id="sym-1416182"></a>

## Chaos::FPBDRigidsSolver::SetDebugDrawScene

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 501 · prototype

```
void Chaos::FPBDRigidsSolver::SetDebugDrawScene(const ChaosDD::Private::FChaosDDScenePtr & InCDDScene)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400651)

<a id="sym-1416183"></a>

## Chaos::TSolverSimMaterialScope::TSolverSimMaterialScope

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 514 · prototype

```
Chaos::TSolverSimMaterialScope::TSolverSimMaterialScope()
```

Явное объявление · строки 514–514

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1416184"></a>

## Chaos::TSolverSimMaterialScope::TSolverSimMaterialScope

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 517 · function

```
Chaos::TSolverSimMaterialScope::TSolverSimMaterialScope(FPhysicsSolverBase * InSolver)
```

AST · строки 517–522

```
518 Инициализирует — : Solver(InSolver)
520 Вызывает check(Solver)
521 Вызывает Solver->SimMaterialLock.ReadLock()
```

<a id="sym-1416185"></a>

## Chaos::TSolverSimMaterialScope::~TSolverSimMaterialScope

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 524 · function

```
Chaos::TSolverSimMaterialScope::~TSolverSimMaterialScope()
```

Передаёт управление Solver->SimMaterialLock.ReadUnlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 524–527

```
526 Вызывает Solver->SimMaterialLock.ReadUnlock()
```

<a id="sym-1416186"></a>

## Chaos::TSolverSimMaterialScope::TSolverSimMaterialScope

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 536 · prototype

```
Chaos::TSolverSimMaterialScope::TSolverSimMaterialScope()
```

Явное объявление · строки 536–536

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1416187"></a>

## Chaos::TSolverSimMaterialScope::TSolverSimMaterialScope

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 538 · function

```
Chaos::TSolverSimMaterialScope::TSolverSimMaterialScope(FPhysicsSolverBase * InSolver)
```

AST · строки 538–543

```
539 Инициализирует — : Solver(InSolver)
541 Вызывает check(Solver)
542 Вызывает Solver->SimMaterialLock.WriteLock()
```

<a id="sym-1416188"></a>

## Chaos::TSolverSimMaterialScope::~TSolverSimMaterialScope

Source/Runtime/Experimental/Chaos/Public/PBDRigidsSolver.h, строка 545 · function

```
Chaos::TSolverSimMaterialScope::~TSolverSimMaterialScope()
```

Передаёт управление Solver->SimMaterialLock.WriteUnlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 545–548

```
547 Вызывает Solver->SimMaterialLock.WriteUnlock()
```

<a id="sym-1416189"></a>

## FAnalyticImplicitGroup::FAnalyticImplicitGroup

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/AnalyticImplicitGroup.h, строка 26 · function

```
FAnalyticImplicitGroup::FAnalyticImplicitGroup()
```

AST · строки 26–33

```
27 Инициализирует — : BoneName(NAME_None) , BoneIndex(INDEX_NONE) , ParentBoneIndex(INDEX_NONE) , RigidBodyId(INDEX_NONE) , RigidBodyState(EObjectStateTypeEnum::Chaos_Object_Kinematic) , Parent(nullptr)
33 Пустое тело функции.
```

<a id="sym-1416190"></a>

## FAnalyticImplicitGroup::FAnalyticImplicitGroup

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/AnalyticImplicitGroup.h, строка 34 · function

```
FAnalyticImplicitGroup::FAnalyticImplicitGroup(const FName & InBoneName,const int32 InBoneIndex)
```

AST · строки 34–41

```
35 Инициализирует — : BoneName(InBoneName) , BoneIndex(InBoneIndex) , ParentBoneIndex(INDEX_NONE) , RigidBodyId(INDEX_NONE) , RigidBodyState(EObjectStateTypeEnum::Chaos_Object_Kinematic) , Parent(nullptr)
41 Пустое тело функции.
```

<a id="sym-1416191"></a>

## FAnalyticImplicitGroup::FAnalyticImplicitGroup

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/AnalyticImplicitGroup.h, строка 42 · prototype

```
FAnalyticImplicitGroup::FAnalyticImplicitGroup(const FAnalyticImplicitGroup &)
```

Явное объявление · строки 42–42

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1416192"></a>

## FAnalyticImplicitGroup::FAnalyticImplicitGroup

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/AnalyticImplicitGroup.h, строка 43 · function

```
FAnalyticImplicitGroup::FAnalyticImplicitGroup(FAnalyticImplicitGroup && Other)
```

AST · строки 43–61

```
44 Инициализирует — : BoneName(MoveTemp(Other.BoneName)) , BoneIndex(MoveTemp(Other.BoneIndex)) , ParentBoneIndex(MoveTemp(Other.ParentBoneIndex)) , RigidBodyId(MoveTemp(Other.RigidBodyId)) , RigidBodyState(MoveTemp(Other.RigidBodyState)) , Spheres(MoveTemp(Other.Spheres)) , Boxes(MoveTemp(Other.Boxes)) , Capsules(MoveTemp(Other.Capsules)) , TaperedCylinders(MoveTemp(Other.TaperedCylinders)) , ConvexHulls(MoveTemp(Other.ConvexHulls)) , LevelSets(MoveTemp(Other.LevelSets)) , Transforms(MoveTemp(Other.Transforms)) , Parent(MoveTemp(Other.Parent)) , Children(MoveTemp(Other.Children))
61 Пустое тело функции.
```

<a id="sym-1416193"></a>

## FAnalyticImplicitGroup::~FAnalyticImplicitGroup

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/AnalyticImplicitGroup.h, строка 62 · function

```
FAnalyticImplicitGroup::~FAnalyticImplicitGroup()
```

AST · строки 62–70

```
64 Перебор — for (Chaos::FSphere* Sphere : Spheres)
64   Если (Sphere)
64     Операция — delete Sphere
65 Перебор — for (Chaos::TBox<Chaos::FReal, 3>* Box : Boxes)
65   Если (Box)
65     Операция — delete Box
66 Перебор — for (Chaos::FCapsule* Capsule : Capsules)
66   Если (Capsule)
66     Операция — delete Capsule
67 Перебор — for (Chaos::FTaperedCylinder* TaperedCylinder : TaperedCylinders)
67   Если (TaperedCylinder)
67     Операция — delete TaperedCylinder
68 Перебор — for (Chaos::FConvex* ConvexHull : ConvexHulls)
68   Если (ConvexHull)
68     Операция — delete ConvexHull
69 Перебор — for (Chaos::FLevelSet* LevelSet : LevelSets)
69   Если (LevelSet)
69     Операция — delete LevelSet
```

<a id="sym-1416194"></a>

## FAnalyticImplicitGroup::Init

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/AnalyticImplicitGroup.h, строка 72 · function

```
void FAnalyticImplicitGroup::Init(const int32 NumStructures,const bool DoCollGeom=true)
```

AST · строки 72–80

```
74 Вызывает Transforms.Reserve(NumStructures)
75 Если (DoCollGeom)
77   Вызывает CollisionPoints.SetNum(NumStructures)
78   Вызывает CollisionTriangles.SetNum(NumStructures)
```

<a id="sym-1416195"></a>

## FAnalyticImplicitGroup::NumStructures

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/AnalyticImplicitGroup.h, строка 83 · function

```
int32 FAnalyticImplicitGroup::NumStructures() const
```

Возвращает результат Transforms.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–83

```
83 Возвращает Transforms.Num()
```

<a id="sym-1416196"></a>

## FAnalyticImplicitGroup::IsValid

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/AnalyticImplicitGroup.h, строка 85 · function

```
bool FAnalyticImplicitGroup::IsValid()
```

Результат определяет оператор != для левого операнда BoneIndex и правого операнда INDEX_NONE.

AST · строки 85–85

```
85 Возвращает BoneIndex != INDEX_NONE
```

<a id="sym-1416197"></a>

## FAnalyticImplicitGroup::GetBoneName

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/AnalyticImplicitGroup.h, строка 87 · function

```
const FName & FAnalyticImplicitGroup::GetBoneName() const
```

Границы Ctags · строки 87–87

```
87 Возвращает BoneName
```

<a id="sym-1416198"></a>

## FAnalyticImplicitGroup::GetBoneIndex

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/AnalyticImplicitGroup.h, строка 88 · function

```
const int32 FAnalyticImplicitGroup::GetBoneIndex() const
```

AST · строки 88–88

```
88 Возвращает BoneIndex
```

<a id="sym-1416199"></a>

## FAnalyticImplicitGroup::SetParentBoneIndex

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/AnalyticImplicitGroup.h, строка 90 · function

```
void FAnalyticImplicitGroup::SetParentBoneIndex(const int32 InParentBoneIndex)
```

Выполняет присваивание ParentBoneIndex из InParentBoneIndex. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 90–90

```
90 Записывает в ParentBoneIndex значение InParentBoneIndex
```

<a id="sym-1416200"></a>

## FAnalyticImplicitGroup::GetParentBoneIndex

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/AnalyticImplicitGroup.h, строка 91 · function

```
const int32 FAnalyticImplicitGroup::GetParentBoneIndex() const
```

AST · строки 91–91

```
91 Возвращает ParentBoneIndex
```

<a id="sym-1416201"></a>

## FAnalyticImplicitGroup::SetRigidBodyId

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/AnalyticImplicitGroup.h, строка 93 · function

```
void FAnalyticImplicitGroup::SetRigidBodyId(const int32 InRigidBodyId)
```

Выполняет присваивание RigidBodyId из InRigidBodyId. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 93–93

```
93 Записывает в RigidBodyId значение InRigidBodyId
```

<a id="sym-1416202"></a>

## FAnalyticImplicitGroup::GetRigidBodyId

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/AnalyticImplicitGroup.h, строка 94 · function

```
int32 FAnalyticImplicitGroup::GetRigidBodyId() const
```

AST · строки 94–94

```
94 Возвращает RigidBodyId
```

<a id="sym-1416203"></a>

## FAnalyticImplicitGroup::SetRigidBodyState

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/AnalyticImplicitGroup.h, строка 96 · function

```
void FAnalyticImplicitGroup::SetRigidBodyState(const EObjectStateTypeEnum State)
```

Выполняет присваивание RigidBodyState из State. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 96–96

```
96 Записывает в RigidBodyState значение State
```

<a id="sym-1416204"></a>

## FAnalyticImplicitGroup::GetRigidBodyState

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/AnalyticImplicitGroup.h, строка 97 · function

```
EObjectStateTypeEnum FAnalyticImplicitGroup::GetRigidBodyState() const
```

AST · строки 97–97

```
97 Возвращает RigidBodyState
```

<a id="sym-1416205"></a>

## FAnalyticImplicitGroup::Add

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/AnalyticImplicitGroup.h, строка 99 · function

```
int32 FAnalyticImplicitGroup::Add(const FTransform & InitialXf,Chaos::FSphere * Sphere)
```

AST · строки 99–99

```
99 Вызывает Spheres.Add(Sphere)
99 Возвращает Transforms.Insert(InitialXf, Spheres.Num()-1)
```

<a id="sym-1416206"></a>

## FAnalyticImplicitGroup::Add

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/AnalyticImplicitGroup.h, строка 100 · function

```
int32 FAnalyticImplicitGroup::Add(const FTransform & InitialXf,Chaos::TBox<Chaos::FReal,3> * Box)
```

AST · строки 100–100

```
100 Вызывает Boxes.Add(Box)
100 Возвращает Transforms.Insert(InitialXf, Spheres.Num()+Boxes.Num()-1)
```

<a id="sym-1416207"></a>

## FAnalyticImplicitGroup::Add

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/AnalyticImplicitGroup.h, строка 101 · function

```
int32 FAnalyticImplicitGroup::Add(const FTransform & InitialXf,Chaos::FCapsule * Capsule)
```

AST · строки 101–101

```
101 Вызывает Capsules.Add(Capsule)
101 Возвращает Transforms.Insert(InitialXf, Spheres.Num()+Boxes.Num()+Capsules.Num()-1)
```

<a id="sym-1416208"></a>

## FAnalyticImplicitGroup::Add

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/AnalyticImplicitGroup.h, строка 102 · function

```
int32 FAnalyticImplicitGroup::Add(const FTransform & InitialXf,Chaos::FTaperedCylinder * TaperedCylinder)
```

AST · строки 102–102

```
102 Вызывает TaperedCylinders.Add(TaperedCylinder)
102 Возвращает Transforms.Insert(InitialXf, Spheres.Num()+Boxes.Num()+Capsules.Num()+TaperedCylinders.Num()-1)
```

<a id="sym-1416209"></a>

## FAnalyticImplicitGroup::Add

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/AnalyticImplicitGroup.h, строка 103 · function

```
int32 FAnalyticImplicitGroup::Add(const FTransform & InitialXf,Chaos::FConvex * ConvexHull)
```

AST · строки 103–103

```
103 Вызывает ConvexHulls.Add(ConvexHull)
103 Возвращает Transforms.Insert(InitialXf, Spheres.Num()+Boxes.Num()+Capsules.Num()+TaperedCylinders.Num()+ConvexHulls.Num()-1)
```

<a id="sym-1416210"></a>

## FAnalyticImplicitGroup::Add

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/AnalyticImplicitGroup.h, строка 104 · function

```
int32 FAnalyticImplicitGroup::Add(const FTransform & InitialXf,Chaos::FLevelSet * LevelSet)
```

AST · строки 104–104

```
104 Вызывает LevelSets.Add(LevelSet)
104 Возвращает Transforms.Add(InitialXf)
```

<a id="sym-1416211"></a>

## FAnalyticImplicitGroup::SetCollisionTopology

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/AnalyticImplicitGroup.h, строка 106 · function

```
void FAnalyticImplicitGroup::SetCollisionTopology(const int32 Index,TArray<Chaos::FVec3> && Points,TArray<Chaos::TVec3<int32>> && Triangles)
```

AST · строки 106–110

```
110 Записывает в CollisionPoints[Index] значение MoveTemp(Points)
110 Записывает в CollisionTriangles[Index] значение MoveTemp(Triangles)
```

<a id="sym-1416212"></a>

## FAnalyticImplicitGroup::GetInitialStructureTransforms

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/AnalyticImplicitGroup.h, строка 112 · function

```
const TArray<FTransform> & FAnalyticImplicitGroup::GetInitialStructureTransforms() const
```

Границы Ctags · строки 112–112

```
112 Возвращает Transforms
```

<a id="sym-1416213"></a>

## FAnalyticImplicitGroup::ResetTransforms

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/AnalyticImplicitGroup.h, строка 113 · function

```
void FAnalyticImplicitGroup::ResetTransforms()
```

AST · строки 113–113

```
113 Вызывает Transforms.Init(FTransform::Identity, Transforms.Num())
```

<a id="sym-1416214"></a>

## FAnalyticImplicitGroup::BuildMassProperties

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/AnalyticImplicitGroup.h, строка 115 · function

```
Chaos::FMassProperties FAnalyticImplicitGroup::BuildMassProperties(const Chaos::FReal Density,Chaos::FReal & TotalMass)
```

AST · строки 115–259

```
121 Вызывает checkSlow(!Spheres.Contains(nullptr) && !Boxes.Contains(nullptr) && !Capsules.Contains(nullptr) && !TaperedCylinders.Contains(nullptr) && !ConvexHulls.Contains(nullptr) && !LevelSets.Contains(nullptr))
124 Объявляет — const int32 Num = NumStructures();
125 Объявляет — TArray<Chaos::FMassProperties> MPArray;
126 Объявляет — TArray<Chaos::FAABB3> BBoxes;
127 Вызывает MPArray.SetNum(Num)
128 Вызывает BBoxes.SetNum(Num)
130 Объявляет — int32 TransformIndex = 0;
131 Перебор — for (Chaos::FSphere* Sphere : Spheres)
133   Объявляет — const FTransform& Xf = Transforms[TransformIndex];
134   Записывает в BBoxes[TransformIndex] значение Sphere->BoundingBox().TransformedAABB(Xf)
135   Объявляет — Chaos::FMassProperties &MP = MPArray[TransformIndex++];
136   Записывает в MP.Volume значение Sphere->GetVolume()
137   Записывает в MP.CenterOfMass значение Xf.TransformPositionNoScale(Sphere->GetCenterOfMass())
138   Записывает в MP.RotationOfMass значение Xf.TransformRotation(Sphere->GetRotationOfMass())
140 Перебор — for (Chaos::TBox<Chaos::FReal, 3>* Box : Boxes)
142   Объявляет — const FTransform& Xf = Transforms[TransformIndex];
143   Записывает в BBoxes[TransformIndex] значение Box->BoundingBox().TransformedAABB(Xf)
144   Объявляет — Chaos::FMassProperties&MP = MPArray[TransformIndex++];
145   Записывает в MP.Volume значение Box->GetVolume()
146   Записывает в MP.CenterOfMass значение Xf.TransformPositionNoScale(Box->GetCenterOfMass())
147   Записывает в MP.RotationOfMass значение Xf.TransformRotation(Box->GetRotationOfMass())
149 Перебор — for (Chaos::FCapsule* Capsule : Capsules)
151   Объявляет — const FTransform& Xf = Transforms[TransformIndex];
152   Записывает в BBoxes[TransformIndex] значение Capsule->BoundingBox().TransformedAABB(Xf)
153   Объявляет — Chaos::FMassProperties &MP = MPArray[TransformIndex++];
154   Записывает в MP.Volume значение Capsule->GetVolume()
155   Записывает в MP.CenterOfMass значение Xf.TransformPositionNoScale(FVector3d(Capsule->GetCenterOfMassf()))
156   Записывает в MP.RotationOfMass значение Xf.TransformRotation(Capsule->GetRotationOfMass())
158 Перебор — for (Chaos::FTaperedCylinder* TaperedCylinder : TaperedCylinders)
160   Объявляет — const FTransform& Xf = Transforms[TransformIndex];
161   Записывает в BBoxes[TransformIndex] значение TaperedCylinder->BoundingBox().TransformedAABB(Xf)
162   Объявляет — Chaos::FMassProperties &MP = MPArray[TransformIndex++];
163   Записывает в MP.Volume значение TaperedCylinder->GetVolume()
164   Записывает в MP.CenterOfMass значение Xf.TransformPositionNoScale(TaperedCylinder->GetCenterOfMass())
165   Записывает в MP.RotationOfMass значение Xf.TransformRotation(TaperedCylinder->GetRotationOfMass())
167 Перебор — for (Chaos::FConvex* Convex : ConvexHulls)
169   Объявляет — const FTransform& Xf = Transforms[TransformIndex];
170   Записывает в BBoxes[TransformIndex] значение Convex->BoundingBox().TransformedAABB(Xf)
171   Объявляет — Chaos::FMassProperties &MP = MPArray[TransformIndex++];
172   Записывает в MP.Volume значение Convex->BoundingBox().GetVolume()
173   Записывает в MP.CenterOfMass значение Xf.TransformPositionNoScale(Convex->BoundingBox().Center())
174   Записывает в MP.RotationOfMass значение Xf.TransformRotation(Convex->BoundingBox().GetRotationOfMass())
176 Перебор — for (Chaos::FLevelSet* LevelSet : LevelSets)
178   Объявляет — const FTransform& Xf = Transforms[TransformIndex];
179   Записывает в BBoxes[TransformIndex] значение LevelSet->BoundingBox().TransformedAABB(Xf)
180   Объявляет — Chaos::FMassProperties &MP = MPArray[TransformIndex++];
181   Записывает в MP.Volume значение LevelSet->BoundingBox().GetVolume()
182   Записывает в MP.CenterOfMass значение Xf.TransformPositionNoScale(LevelSet->BoundingBox().Center())
183   Записывает в MP.RotationOfMass значение Xf.TransformRotation(LevelSet->BoundingBox().GetRotationOfMass())
189 Цикл — for (int32 i=0; i < Num-1; i++)
191   Объявляет — const Chaos::FAABB3& BoxI = BBoxes[i];
192   Цикл — for (int32 j = i+1; j < Num; j++)
194     Объявляет — const Chaos::FAABB3& BoxJ = BBoxes[j];
195     Если (BoxI.Intersects(BoxJ))
197       Объявляет — Chaos::FAABB3 BoxIJ = BoxI.GetIntersection(BoxJ);
198       Объявляет — const Chaos::FReal VolIJ = BoxIJ.GetVolume();
199       Если (VolIJ > UE_KINDA_SMALL_NUMBER)
201         Объявляет — const Chaos::FReal VolI = BoxI.GetVolume();
202         Объявляет — const Chaos::FReal VolJ = BoxJ.GetVolume();
203         Объявляет — const Chaos::FReal PctOverlapI = VolI > UE_KINDA_SMALL_NUMBER ? VolIJ / VolI : 0.f;
204         Объявляет — const Chaos::FReal PctOverlapJ = VolJ > UE_KINDA_SMALL_NUMBER ? VolIJ / VolJ : 0.f;
206         Обновляет MPArray[i].Volume операцией *= с static_cast<Chaos::FReal>(1.0 - PctOverlapI / 2.0)
207         Обновляет MPArray[j].Volume операцией *= с static_cast<Chaos::FReal>(1.0 - PctOverlapJ / 2.0)
213 Записывает в TotalMass значение 0.f
214 Записывает в TransformIndex значение 0
215 Перебор — for (Chaos::FSphere* Sphere : Spheres)
217   Объявляет — Chaos::FMassProperties &MP = MPArray[TransformIndex++];
218   Объявляет — Chaos::FReal Mass = Density * MP.Volume;
219   Обновляет TotalMass операцией += с Mass
220   Записывает в MP.InertiaTensor значение Sphere->GetInertiaTensor(Mass)
222 Перебор — for (Chaos::TBox<Chaos::FReal, 3>* Box : Boxes)
224   Объявляет — Chaos::FMassProperties &MP = MPArray[TransformIndex++];
225   Объявляет — Chaos::FReal Mass = Density * MP.Volume;
226   Обновляет TotalMass операцией += с Mass
227   Записывает в MP.InertiaTensor значение Box->GetInertiaTensor(Mass)
229 Перебор — for (Chaos::FCapsule* Capsule : Capsules)
231   Объявляет — Chaos::FMassProperties &MP = MPArray[TransformIndex++];
232   Объявляет — Chaos::FReal Mass = Density * MP.Volume;
233   Обновляет TotalMass операцией += с Mass
234   Записывает в MP.InertiaTensor значение Capsule->GetInertiaTensor(Mass)
236 Перебор — for (Chaos::FTaperedCylinder* TaperedCylinder : TaperedCylinders)
238   Объявляет — Chaos::FMassProperties &MP = MPArray[TransformIndex++];
239   Объявляет — Chaos::FReal Mass = Density * MP.Volume;
240   Обновляет TotalMass операцией += с Mass
241   Записывает в MP.InertiaTensor значение TaperedCylinder->GetInertiaTensor(Mass)
243 Перебор — for (Chaos::FConvex* Convex : ConvexHulls)
245   Объявляет — Chaos::FMassProperties &MP = MPArray[TransformIndex++];
246   Объявляет — Chaos::FReal Mass = Density * MP.Volume;
247   Обновляет TotalMass операцией += с Mass
248   Записывает в MP.InertiaTensor значение Convex->BoundingBox().GetInertiaTensor(Mass)
250 Перебор — for (Chaos::FLevelSet* LevelSet : LevelSets)
252   Объявляет — Chaos::FMassProperties &MP = MPArray[TransformIndex++];
253   Объявляет — Chaos::FReal Mass = Density * MP.Volume;
254   Обновляет TotalMass операцией += с Mass
255   Записывает в MP.InertiaTensor значение LevelSet->BoundingBox().GetInertiaTensor(Mass)
258 Возвращает Chaos::Combine(MPArray)
```

<a id="sym-1416215"></a>

## FAnalyticImplicitGroup::BuildSamplePoints

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/AnalyticImplicitGroup.h, строка 261 · function

```
TArray<Chaos::FVec3> * FAnalyticImplicitGroup::BuildSamplePoints(const Chaos::FReal ParticlesPerUnitArea,const int32 MinParticles,const int32 MaxParticles)
```

AST · строки 261–378

```
268 Вызывает checkSlow(!Spheres.Contains(nullptr) && !Boxes.Contains(nullptr) && !Capsules.Contains(nullptr) && !TaperedCylinders.Contains(nullptr) && !ConvexHulls.Contains(nullptr) && !LevelSets.Contains(nullptr))
271 Вызывает ContiguousCollisionPoints.Reset()
272 Объявляет — const int32 Num = NumStructures();
273 Если (Num == 0)
275   Возвращает &ContiguousCollisionPoints
278 Объявляет — int32 TransformIndex = 0;
279 Перебор — for (Chaos::FSphere* Sphere : Spheres)
281   Объявляет — TArray<Chaos::FVec3>& Points = CollisionPoints[TransformIndex];
282   Если (!Points.Num())
283     Записывает в Points значение Sphere->ComputeSamplePoints(ParticlesPerUnitArea, MinParticles, MaxParticles)
284   Вызывает CullDeepPoints(Points, TransformIndex)
285   Операция — TransformIndex++
287 Перебор — for (Chaos::TBox<Chaos::FReal, 3>* Box : Boxes)
289   Объявляет — TArray<Chaos::FVec3>& Points = CollisionPoints[TransformIndex];
290   Если (!Points.Num())
291     Записывает в Points значение Box->ComputeSamplePoints()
292   Вызывает CullDeepPoints(Points, TransformIndex)
293   Операция — TransformIndex++
295 Перебор — for (Chaos::FCapsule* Capsule : Capsules)
297   Объявляет — TArray<Chaos::FVec3>& Points = CollisionPoints[TransformIndex];
298   Если (!Points.Num())
299     Записывает в Points значение Capsule->ComputeSamplePoints(ParticlesPerUnitArea, MinParticles, MaxParticles)
300   Вызывает CullDeepPoints(Points, TransformIndex)
301   Операция — TransformIndex++
303 Перебор — for (Chaos::FTaperedCylinder* TaperedCylinder : TaperedCylinders)
305   Объявляет — TArray<Chaos::FVec3>& Points = CollisionPoints[TransformIndex];
306   Если (!Points.Num())
307     Записывает в Points значение TaperedCylinder->ComputeSamplePoints(ParticlesPerUnitArea, false, MinParticles, MaxParticles)
308   Вызывает CullDeepPoints(Points, TransformIndex)
309   Операция — TransformIndex++
311 Перебор — for (Chaos::FConvex* Convex : ConvexHulls)
313   Объявляет — TArray<Chaos::FVec3>& Points = CollisionPoints[TransformIndex];
314   Если (!Points.Num())
316     Объявляет — const Chaos::FAABB3& BBox = Convex->BoundingBox();
317     Объявляет — Chaos::FSphere Sphere(BBox.Center(), BBox.Extents().Size() / 2);
318     Записывает в Points значение Sphere.ComputeSamplePoints(ParticlesPerUnitArea, MinParticles, MaxParticles)
319     Объявляет — Chaos::FVec3 Normal;
320     Перебор — for (Chaos::FVec3 &Pt : Points)
322       Объявляет — const Chaos::FReal Phi = Convex->PhiWithNormal(Pt, Normal);
323       Обновляет Pt операцией += с Normal * -Phi
327   Вызывает CullDeepPoints(Points, TransformIndex)
328   Операция — TransformIndex++
330 Перебор — for (Chaos::FLevelSet* LevelSet : LevelSets)
332   Объявляет — TArray<Chaos::FVec3>& Points = CollisionPoints[TransformIndex];
333   Если (!Points.Num())
335     Объявляет — const Chaos::FAABB3& BBox = LevelSet->BoundingBox();
336     Объявляет — Chaos::FSphere Sphere(BBox.Center(), BBox.Extents().Size() / 2);
337     Записывает в Points значение Sphere.ComputeSamplePoints(ParticlesPerUnitArea, MinParticles, MaxParticles)
338     Объявляет — Chaos::FVec3 Normal;
339     Перебор — for (Chaos::FVec3 &Pt : Points)
341       Объявляет — const Chaos::FReal Phi = LevelSet->PhiWithNormal(Pt, Normal);
342       Обновляет Pt операцией += с Normal * -Phi
346   Вызывает CullDeepPoints(Points, TransformIndex)
347   Операция — TransformIndex++
350 Если (Num > 1)
352   Объявляет — int32 NumPoints = 0;
353   Перебор — for (const auto& PtArray : CollisionPoints)
354     Обновляет NumPoints операцией += с PtArray.Num()
355   Вызывает ContiguousCollisionPoints.Reserve(NumPoints)
357 Цикл — for (TransformIndex = 0; TransformIndex < Num; TransformIndex++)
359   Объявляет — TArray<Chaos::FVec3> &PtArray = CollisionPoints[TransformIndex];
360   Объявляет — const FTransform& Xf = Transforms[TransformIndex];
361   Если (!Xf.Equals(FTransform::Identity))
363     Перебор — for (Chaos::FVec3& Pt : PtArray)
364       Записывает в Pt значение Xf.TransformPosition(Pt)
366   Если (Num == 1)
369     Вызывает ContiguousCollisionPoints.Empty()
370     Возвращает &PtArray
372   Вызывает ContiguousCollisionPoints.Append(PtArray)
376 Вызывает CollisionPoints.Empty()
377 Возвращает &ContiguousCollisionPoints
```

<a id="sym-1416216"></a>

## FAnalyticImplicitGroup::BuildSampleTopology

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/AnalyticImplicitGroup.h, строка 380 · function

```
TArray<Chaos::TVec3<int32>> FAnalyticImplicitGroup::BuildSampleTopology() const
```

AST · строки 380–401

```
382 Объявляет — int32 NumTris = 0;
383 Перебор — for (const TArray<Chaos::TVec3<int32>>& Tris : CollisionTriangles)
385   Обновляет NumTris операцией += с Tris.Num()
388 Объявляет — TArray<Chaos::TVec3<int32>> AllTriangles;
389 Вызывает AllTriangles.Reserve(NumTris)
390 Объявляет — int32 Offset = 0;
391 Цикл — for (int32 Index=0; Index < CollisionTriangles.Num(); Index++)
393   Перебор — for (const Chaos::TVec3<int32>& Tri : CollisionTriangles[Index])
395     Вызывает AllTriangles.Add(Tri + Offset)
397   Обновляет Offset операцией += с CollisionPoints[Index].Num()
400 Возвращает AllTriangles
```

<a id="sym-1416217"></a>

## FAnalyticImplicitGroup::BuildSimImplicitObject

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/AnalyticImplicitGroup.h, строка 408 · function

```
Chaos::FImplicitObject * FAnalyticImplicitGroup::BuildSimImplicitObject()
```

AST · строки 408–462

```
414 Объявляет — const int32 Num = NumStructures();
415 Если (Num == 0)
417   Возвращает nullptr
419 Иначе
419   Если (Num == 1)
421     Если (Transforms[0].Equals(FTransform::Identity))
423       Возвращает TransferImplicitObj(0)
425     Иначе
428       Объявляет — Chaos::FImplicitObjectPtr ObjPtr(TransferImplicitObj(0));
429       Возвращает new Chaos::TImplicitObjectTransformed<Chaos::FReal, 3, true>( MoveTemp(ObjPtr), Chaos::FRigidTransform3(Transforms[0]))
434   Иначе
438     Объявляет — TArray<Chaos::FImplicitObjectPtr> ImplicitObjects;
439     Вызывает ImplicitObjects.Reserve(Num)
440     Цикл — for (int i = 0; i < Num; i++)
442       Объявляет — Chaos::FImplicitObjectPtr ObjPtr(TransferImplicitObj(i));
444       Объявляет — const FTransform &Xf = Transforms[i];
445       Если (Xf.Equals(FTransform::Identity))
449         Вызывает ImplicitObjects.Add(MoveTemp(ObjPtr))
451       Иначе
453         Вызывает ImplicitObjects.Add( Chaos::FImplicitObjectPtr( new Chaos::TImplicitObjectTransformed<Chaos::FReal, 3, true>( MoveTemp(ObjPtr), Chaos::FRigidTransform3(Xf))))
460     Возвращает new Chaos::FImplicitObjectUnion(MoveTemp(ImplicitObjects))
```

<a id="sym-1416218"></a>

## FAnalyticImplicitGroup::SetParent

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/AnalyticImplicitGroup.h, строка 467 · function

```
void FAnalyticImplicitGroup::SetParent(FAnalyticImplicitGroup * InParent)
```

Выполняет присваивание Parent из InParent. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 467–468

```
468 Записывает в Parent значение InParent
```

<a id="sym-1416219"></a>

## FAnalyticImplicitGroup::GetParent

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/AnalyticImplicitGroup.h, строка 469 · function

```
const FAnalyticImplicitGroup * FAnalyticImplicitGroup::GetParent() const
```

AST · строки 469–470

```
470 Возвращает Parent
```

<a id="sym-1416220"></a>

## FAnalyticImplicitGroup::AddChild

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/AnalyticImplicitGroup.h, строка 472 · function

```
void FAnalyticImplicitGroup::AddChild(FAnalyticImplicitGroup * Child)
```

Передаёт управление Children.Add с аргументами Child. Сам вызов записан как отдельная инструкция.

AST · строки 472–473

```
473 Вызывает Children.Add(Child)
```

<a id="sym-1416221"></a>

## FAnalyticImplicitGroup::GetChildren

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/AnalyticImplicitGroup.h, строка 474 · function

```
const TArray<FAnalyticImplicitGroup * > & FAnalyticImplicitGroup::GetChildren() const
```

Границы Ctags · строки 474–475

```
475 Возвращает Children
```

<a id="sym-1416222"></a>

## FAnalyticImplicitGroup::ClearHierarchy

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/AnalyticImplicitGroup.h, строка 477 · function

```
void FAnalyticImplicitGroup::ClearHierarchy()
```

AST · строки 477–478

```
478 Записывает в Parent значение nullptr
478 Вызывает Children.Reset()
```

<a id="sym-1416223"></a>

## FAnalyticImplicitGroup::CullDeepPoints

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/AnalyticImplicitGroup.h, строка 481 · function

```
void FAnalyticImplicitGroup::CullDeepPoints(TArray<Chaos::FVec3> & Points,const TImplicitShape & Shape,const FTransform & Xf)
```

AST · строки 481–510

```
483 Объявляет — const Chaos::FAABB3& BBox = Shape.BoundingBox();
484 Объявляет — const Chaos::FReal Tolerance = -BBox.Extents().Max() / (Chaos::FReal)100.;
485 Если (Xf.Equals(FTransform::Identity))
487   Цикл — for (int32 i = Points.Num(); i--; )
489     Объявляет — const Chaos::FVec3& LocalPoint = Points[i];
490     Объявляет — const Chaos::FReal Phi = Shape.SignedDistance(LocalPoint);
491     Если (Phi < Tolerance)
493       Вызывает Points.RemoveAt(i)
497 Иначе
499   Объявляет — const FTransform InvXf = Xf.Inverse();
500   Цикл — for (int32 i = Points.Num(); i--; )
502     Объявляет — const Chaos::FVec3 LocalPoint = InvXf.TransformPosition(Points[i]);
503     Объявляет — const Chaos::FReal Phi = Shape.SignedDistance(LocalPoint);
504     Если (Phi < Tolerance)
506       Вызывает Points.RemoveAt(i)
```

<a id="sym-1416224"></a>

## FAnalyticImplicitGroup::CullDeepPoints

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/AnalyticImplicitGroup.h, строка 512 · function

```
void FAnalyticImplicitGroup::CullDeepPoints(TArray<Chaos::FVec3> & Points,const int32 SkipIndex)
```

AST · строки 512–563

```
514 Объявляет — int32 TransformIndex = 0;
515 Перебор — for (Chaos::FSphere* Sphere : Spheres)
517   Если (TransformIndex != SkipIndex)
519     Вызывает CullDeepPoints(Points, *Sphere, Transforms[TransformIndex])
521   Операция — TransformIndex++
523 Перебор — for (Chaos::TBox<Chaos::FReal, 3>* Box : Boxes)
525   Если (TransformIndex != SkipIndex)
527     Вызывает CullDeepPoints(Points, *Box, Transforms[TransformIndex])
529   Операция — TransformIndex++
531 Перебор — for (Chaos::FCapsule* Capsule : Capsules)
533   Если (TransformIndex != SkipIndex)
535     Вызывает CullDeepPoints(Points, *Capsule, Transforms[TransformIndex])
537   Операция — TransformIndex++
539 Перебор — for (Chaos::FTaperedCylinder* TaperedCylinder : TaperedCylinders)
541   Если (TransformIndex != SkipIndex)
543     Вызывает CullDeepPoints(Points, *TaperedCylinder, Transforms[TransformIndex])
545   Операция — TransformIndex++
547 Перебор — for (Chaos::FConvex* Convex : ConvexHulls)
549   Если (TransformIndex != SkipIndex)
551     Вызывает CullDeepPoints(Points, *Convex, Transforms[TransformIndex])
553   Операция — TransformIndex++
555 Перебор — for (Chaos::FLevelSet* LevelSet : LevelSets)
557   Если (TransformIndex != SkipIndex)
559     Вызывает CullDeepPoints(Points, *LevelSet, Transforms[TransformIndex])
561   Операция — TransformIndex++
```

<a id="sym-1416225"></a>

## FAnalyticImplicitGroup::TransferImplicitObj

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/AnalyticImplicitGroup.h, строка 565 · function

```
Chaos::FImplicitObject * FAnalyticImplicitGroup::TransferImplicitObj(int32 Idx)
```

AST · строки 565–617

```
567 Объявляет — Chaos::FImplicitObject* Obj = nullptr;
568 Если (Idx < Spheres.Num())
570   Записывает в Obj значение Spheres[Idx]
571   Записывает в Spheres[Idx] значение nullptr
572   Возвращает Obj
574 Обновляет Idx операцией -= с Spheres.Num()
576 Если (Idx < Boxes.Num())
578   Записывает в Obj значение Boxes[Idx]
579   Записывает в Boxes[Idx] значение nullptr
580   Возвращает Obj
582 Обновляет Idx операцией -= с Boxes.Num()
584 Если (Idx < Capsules.Num())
586   Записывает в Obj значение Capsules[Idx]
587   Записывает в Capsules[Idx] значение nullptr
588   Возвращает Obj
590 Обновляет Idx операцией -= с Capsules.Num()
592 Если (Idx < TaperedCylinders.Num())
594   Записывает в Obj значение TaperedCylinders[Idx]
595   Записывает в TaperedCylinders[Idx] значение nullptr
596   Возвращает Obj
598 Обновляет Idx операцией -= с TaperedCylinders.Num()
600 Если (Idx < ConvexHulls.Num())
602   Записывает в Obj значение ConvexHulls[Idx]
603   Записывает в ConvexHulls[Idx] значение nullptr
604   Возвращает Obj
606 Обновляет Idx операцией -= с ConvexHulls.Num()
608 Если (Idx < LevelSets.Num())
610   Записывает в Obj значение LevelSets[Idx]
611   Записывает в LevelSets[Idx] значение nullptr
612   Возвращает Obj
615 Вызывает check(false)
616 Возвращает Obj
```

<a id="sym-1416226"></a>

## Chaos::FCharacterGroundConstraintProxy::FCharacterGroundConstraintProxy

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/CharacterGroundConstraintProxy.h, строка 22 · prototype

```
Chaos::FCharacterGroundConstraintProxy::FCharacterGroundConstraintProxy(FCharacterGroundConstraint * InConstraintGT,FCharacterGroundConstraintHandle * InConstraintPT=nullptr,UObject * InOwner=nullptr)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400710)

<a id="sym-1416227"></a>

## Chaos::FCharacterGroundConstraintProxy::GetGameThreadAPI

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/CharacterGroundConstraintProxy.h, строка 27 · function

```
FCharacterGroundConstraint * Chaos::FCharacterGroundConstraintProxy::GetGameThreadAPI()
```

AST · строки 27–27

```
27 Возвращает Constraint_GT
```

<a id="sym-1416228"></a>

## Chaos::FCharacterGroundConstraintProxy::GetGameThreadAPI

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/CharacterGroundConstraintProxy.h, строка 28 · function

```
const FCharacterGroundConstraint * Chaos::FCharacterGroundConstraintProxy::GetGameThreadAPI() const
```

AST · строки 28–28

```
28 Возвращает Constraint_GT
```

<a id="sym-1416229"></a>

## Chaos::FCharacterGroundConstraintProxy::GetPhysicsThreadAPI

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/CharacterGroundConstraintProxy.h, строка 30 · function

```
FCharacterGroundConstraintHandle * Chaos::FCharacterGroundConstraintProxy::GetPhysicsThreadAPI()
```

AST · строки 30–30

```
30 Возвращает Constraint_PT
```

<a id="sym-1416230"></a>

## Chaos::FCharacterGroundConstraintProxy::GetPhysicsThreadAPI

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/CharacterGroundConstraintProxy.h, строка 31 · function

```
const FCharacterGroundConstraintHandle * Chaos::FCharacterGroundConstraintProxy::GetPhysicsThreadAPI() const
```

AST · строки 31–31

```
31 Возвращает Constraint_PT
```

<a id="sym-1416231"></a>

## Chaos::FCharacterGroundConstraintProxy::InitializeOnPhysicsThread

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/CharacterGroundConstraintProxy.h, строка 37 · prototype

```
void Chaos::FCharacterGroundConstraintProxy::InitializeOnPhysicsThread(FPBDRigidsSolver * InSolver,FDirtyPropertiesManager & Manager,int32 DataIdx,FDirtyChaosProperties & RemoteData)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400711)

Комментарий исходника

```
Gets the data from the game thread via the RemoteData and creates a constraint on the physics thread
```

<a id="sym-1416232"></a>

## Chaos::FCharacterGroundConstraintProxy::PushStateOnGameThread

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/CharacterGroundConstraintProxy.h, строка 40 · prototype

```
void Chaos::FCharacterGroundConstraintProxy::PushStateOnGameThread(FDirtyPropertiesManager & Manager,int32 DataIdx,FDirtyChaosProperties & RemoteData)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400713)

Комментарий исходника

```
Pushes any changed data from the game thread constraint to the remote data
```

<a id="sym-1416233"></a>

## Chaos::FCharacterGroundConstraintProxy::PushStateOnPhysicsThread

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/CharacterGroundConstraintProxy.h, строка 43 · prototype

```
void Chaos::FCharacterGroundConstraintProxy::PushStateOnPhysicsThread(FPBDRigidsSolver * InSolver,const FDirtyPropertiesManager & Manager,int32 DataIdx,const FDirtyChaosProperties & RemoteData)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400712)

Комментарий исходника

```
Reads changed data from the game thread constraint into the physics thread constraint via the remote data
```

<a id="sym-1416234"></a>

## Chaos::FCharacterGroundConstraintProxy::DestroyOnGameThread

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/CharacterGroundConstraintProxy.h, строка 46 · prototype

```
void Chaos::FCharacterGroundConstraintProxy::DestroyOnGameThread()
```

[Разбор связанной реализации](symbols-1401.md#sym-1400714)

Комментарий исходника

```
Deletes the game thread constraint
```

<a id="sym-1416235"></a>

## Chaos::FCharacterGroundConstraintProxy::DestroyOnPhysicsThread

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/CharacterGroundConstraintProxy.h, строка 49 · prototype

```
void Chaos::FCharacterGroundConstraintProxy::DestroyOnPhysicsThread(FPBDRigidsSolver * InSolver)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400715)

Комментарий исходника

```
Removes references to the physics thread constraint and deletes it
```

<a id="sym-1416236"></a>

## Chaos::FCharacterGroundConstraintProxy::GetHandleUnsafe

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/CharacterGroundConstraintProxy.h, строка 54 · function

```
void * Chaos::FCharacterGroundConstraintProxy::GetHandleUnsafe() const
```

AST · строки 54–54

```
54 Возвращает Constraint_PT
```

<a id="sym-1416237"></a>

## Chaos::FCharacterGroundConstraintProxy::BufferPhysicsResults

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/CharacterGroundConstraintProxy.h, строка 60 · prototype

```
void Chaos::FCharacterGroundConstraintProxy::BufferPhysicsResults(FDirtyCharacterGroundConstraintData & Buffer)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400716)

Комментарий исходника

```
Write the output constraint data from the physics thread to the buffer
```

<a id="sym-1416238"></a>

## Chaos::FCharacterGroundConstraintProxy::PullFromPhysicsState

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/CharacterGroundConstraintProxy.h, строка 63 · prototype

```
bool Chaos::FCharacterGroundConstraintProxy::PullFromPhysicsState(const FDirtyCharacterGroundConstraintData & Buffer,const int32 SolverSyncTimestamp)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400717)

Комментарий исходника

```
Write the output constraint data from the buffer to the game thread
```

<a id="sym-1416239"></a>

## Chaos::FClusterUnionPhysicsProxy::FClusterUnionPhysicsProxy

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/ClusterUnionPhysicsProxy.h, строка 70 · prototype

```
Chaos::FClusterUnionPhysicsProxy::FClusterUnionPhysicsProxy()
```

Явное объявление · строки 70–70

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1416240"></a>

## Chaos::FClusterUnionPhysicsProxy::FClusterUnionPhysicsProxy

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/ClusterUnionPhysicsProxy.h, строка 71 · prototype

```
Chaos::FClusterUnionPhysicsProxy::FClusterUnionPhysicsProxy(UObject * InOwner,const FClusterCreationParameters & InParameters,const FClusterUnionInitData & InInitData)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400722)

<a id="sym-1416241"></a>

## Chaos::FClusterUnionPhysicsProxy::AddPhysicsObjects_External

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/ClusterUnionPhysicsProxy.h, строка 74 · prototype

```
void Chaos::FClusterUnionPhysicsProxy::AddPhysicsObjects_External(const TArray<FPhysicsObjectHandle> & Objects)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400726)

Комментарий исходника

```
Add physics objects to the cluster union. Should only be called from the game thread.
```

<a id="sym-1416242"></a>

## Chaos::FClusterUnionPhysicsProxy::GetSyncedData_External

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/ClusterUnionPhysicsProxy.h, строка 75 · function

```
const FClusterUnionSyncedData & Chaos::FClusterUnionPhysicsProxy::GetSyncedData_External() const
```

Границы Ctags · строки 75–75

```
75 Возвращает SyncedData_External
```

<a id="sym-1416243"></a>

## Chaos::FClusterUnionPhysicsProxy::RemovePhysicsObjects_External

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/ClusterUnionPhysicsProxy.h, строка 78 · prototype

```
void Chaos::FClusterUnionPhysicsProxy::RemovePhysicsObjects_External(const TSet<FPhysicsObjectHandle> & Objects)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400728)

Комментарий исходника

```
Remove physics objects from the cluster union.
```

<a id="sym-1416244"></a>

## Chaos::FClusterUnionPhysicsProxy::SetIsAnchored_External

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/ClusterUnionPhysicsProxy.h, строка 81 · prototype

```
void Chaos::FClusterUnionPhysicsProxy::SetIsAnchored_External(bool bIsAnchored)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400730)

Комментарий исходника

```
Set/Remove any anchors on the cluster particle.
```

<a id="sym-1416245"></a>

## Chaos::FClusterUnionPhysicsProxy::GetObjectState_External

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/ClusterUnionPhysicsProxy.h, строка 84 · prototype

```
EObjectStateType Chaos::FClusterUnionPhysicsProxy::GetObjectState_External() const
```

[Разбор связанной реализации](symbols-1401.md#sym-1400732)

Комментарий исходника

```
Set Object State.
```

<a id="sym-1416246"></a>

## Chaos::FClusterUnionPhysicsProxy::SetObjectState_External

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/ClusterUnionPhysicsProxy.h, строка 85 · prototype

```
void Chaos::FClusterUnionPhysicsProxy::SetObjectState_External(EObjectStateType State)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400733)

<a id="sym-1416247"></a>

## Chaos::FClusterUnionPhysicsProxy::GetSleepType_External

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/ClusterUnionPhysicsProxy.h, строка 87 · prototype

```
ESleepType Chaos::FClusterUnionPhysicsProxy::GetSleepType_External() const
```

[Разбор связанной реализации](symbols-1401.md#sym-1400735)

<a id="sym-1416248"></a>

## Chaos::FClusterUnionPhysicsProxy::SetSleepType_External

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/ClusterUnionPhysicsProxy.h, строка 88 · prototype

```
void Chaos::FClusterUnionPhysicsProxy::SetSleepType_External(const ESleepType SleepType)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400736)

<a id="sym-1416249"></a>

## Chaos::FClusterUnionPhysicsProxy::GetDisabled_External

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/ClusterUnionPhysicsProxy.h, строка 90 · prototype

```
bool Chaos::FClusterUnionPhysicsProxy::GetDisabled_External() const
```

[Разбор связанной реализации](symbols-1401.md#sym-1400738)

<a id="sym-1416250"></a>

## Chaos::FClusterUnionPhysicsProxy::SetDisabled_External

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/ClusterUnionPhysicsProxy.h, строка 91 · prototype

```
void Chaos::FClusterUnionPhysicsProxy::SetDisabled_External(const bool Disabled)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400739)

<a id="sym-1416251"></a>

## Chaos::FClusterUnionPhysicsProxy::GetGravityEnabled_External

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/ClusterUnionPhysicsProxy.h, строка 93 · prototype

```
bool Chaos::FClusterUnionPhysicsProxy::GetGravityEnabled_External() const
```

[Разбор связанной реализации](symbols-1401.md#sym-1400741)

<a id="sym-1416252"></a>

## Chaos::FClusterUnionPhysicsProxy::SetGravityEnabled_External

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/ClusterUnionPhysicsProxy.h, строка 94 · prototype

```
void Chaos::FClusterUnionPhysicsProxy::SetGravityEnabled_External(const bool Enabled)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400742)

<a id="sym-1416253"></a>

## Chaos::FClusterUnionPhysicsProxy::Wake_External

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/ClusterUnionPhysicsProxy.h, строка 97 · prototype

```
void Chaos::FClusterUnionPhysicsProxy::Wake_External()
```

[Разбор связанной реализации](symbols-1401.md#sym-1400744)

Комментарий исходника

```
Explicitly wake the physics object. The wakes the physics object if it is sleeping and resets any sleep state (whether awake or sleeping)
```

<a id="sym-1416254"></a>

## Chaos::FClusterUnionPhysicsProxy::SetMass_External

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/ClusterUnionPhysicsProxy.h, строка 101 · prototype

```
void Chaos::FClusterUnionPhysicsProxy::SetMass_External(Chaos::FReal Mass)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400746)

Комментарий исходника

```
Set the cluster mass.
NOTE: When a cluster breaks its mass will be recalculated from the remaining children on the PT, effectively undoing this work.
```

<a id="sym-1416255"></a>

## Chaos::FClusterUnionPhysicsProxy::SetGeometry_External

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/ClusterUnionPhysicsProxy.h, строка 104 · prototype

```
void Chaos::FClusterUnionPhysicsProxy::SetGeometry_External(const Chaos::FImplicitObjectPtr & Geometry,const TArray<FPBDRigidParticle * > & ShapeParticles)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400751)

Комментарий исходника

```
Set GT geometry - this is only for smoothing over any changes until the PT syncs back to the GT.
```

<a id="sym-1416256"></a>

## Chaos::FClusterUnionPhysicsProxy::MergeGeometry_External

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/ClusterUnionPhysicsProxy.h, строка 107 · prototype

```
void Chaos::FClusterUnionPhysicsProxy::MergeGeometry_External(TArray<Chaos::FImplicitObjectPtr> && ImplicitGeometries,const TArray<FPBDRigidParticle * > & ShapeParticles)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400749)

Комментарий исходника

```
Merge GT geometry into the existing union
```

<a id="sym-1416257"></a>

## Chaos::FClusterUnionPhysicsProxy::RemoveShapes_External

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/ClusterUnionPhysicsProxy.h, строка 110 · prototype

```
void Chaos::FClusterUnionPhysicsProxy::RemoveShapes_External(const TArray<FPBDRigidParticle * > & ShapeParticles)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400748)

Комментарий исходника

```
Remove GT shapes from the existing unions
```

<a id="sym-1416258"></a>

## Chaos::FClusterUnionPhysicsProxy::SetSharedGeometry_External

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/ClusterUnionPhysicsProxy.h, строка 113 · function

```
void Chaos::FClusterUnionPhysicsProxy::SetSharedGeometry_External(const TSharedPtr<Chaos::FImplicitObject,ESPMode::ThreadSafe> & Geometry,const TArray<FPBDRigidParticle * > & ShapeParticles)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 113–116

```
115 Вызывает check(false)
```

<a id="sym-1416259"></a>

## Chaos::FClusterUnionPhysicsProxy::Initialize_External

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/ClusterUnionPhysicsProxy.h, строка 122 · prototype

```
void Chaos::FClusterUnionPhysicsProxy::Initialize_External()
```

[Разбор связанной реализации](symbols-1401.md#sym-1400723)

Комментарий исходника

```
Cluster union proxy initialization happens in two first on the game thread (external) then on the
physics thread (internal). Cluster unions are a primarily physics concept so the things exposed to
an external context is just there to be able to safely query the state on the physics thread and to
be able to add/remove things to the proxy itself (rather than to move it, for example).
```

<a id="sym-1416260"></a>

## Chaos::FClusterUnionPhysicsProxy::IsInitializedOnPhysicsThread

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/ClusterUnionPhysicsProxy.h, строка 124 · function

```
bool Chaos::FClusterUnionPhysicsProxy::IsInitializedOnPhysicsThread() const
```

AST · строки 124–124

```
124 Возвращает bIsInitializedOnPhysicsThread
```

<a id="sym-1416261"></a>

## Chaos::FClusterUnionPhysicsProxy::Initialize_Internal

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/ClusterUnionPhysicsProxy.h, строка 125 · prototype

```
void Chaos::FClusterUnionPhysicsProxy::Initialize_Internal(FPBDRigidsSolver * RigidsSolver,FPBDRigidsSolver::FParticlesType & Particles)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400724)

<a id="sym-1416262"></a>

## Chaos::FClusterUnionPhysicsProxy::GetParticle_External

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/ClusterUnionPhysicsProxy.h, строка 127 · function

```
FExternalParticle * Chaos::FClusterUnionPhysicsProxy::GetParticle_External() const
```

Возвращает результат Particle_External.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 127–127

```
127 Возвращает Particle_External.Get()
```

<a id="sym-1416263"></a>

## Chaos::FClusterUnionPhysicsProxy::GetParticle_Internal

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/ClusterUnionPhysicsProxy.h, строка 128 · function

```
FInternalParticle * Chaos::FClusterUnionPhysicsProxy::GetParticle_Internal() const
```

AST · строки 128–128

```
128 Возвращает Particle_Internal
```

<a id="sym-1416264"></a>

## Chaos::FClusterUnionPhysicsProxy::GetHandleUnsafe

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/ClusterUnionPhysicsProxy.h, строка 129 · function

```
void * Chaos::FClusterUnionPhysicsProxy::GetHandleUnsafe() const
```

AST · строки 129–129

```
129 Возвращает Particle_Internal
```

<a id="sym-1416265"></a>

## Chaos::FClusterUnionPhysicsProxy::GetPhysicsObjectHandle

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/ClusterUnionPhysicsProxy.h, строка 130 · function

```
FPhysicsObjectHandle Chaos::FClusterUnionPhysicsProxy::GetPhysicsObjectHandle() const
```

Возвращает результат PhysicsObject.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 130–130

```
130 Возвращает PhysicsObject.Get()
```

<a id="sym-1416266"></a>

## Chaos::FClusterUnionPhysicsProxy::HasChildren_External

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/ClusterUnionPhysicsProxy.h, строка 132 · function

```
bool Chaos::FClusterUnionPhysicsProxy::HasChildren_External() const
```

AST · строки 132–132

```
132 Возвращает !SyncedData_External.ChildParticles.IsEmpty()
```

<a id="sym-1416267"></a>

## Chaos::FClusterUnionPhysicsProxy::HasChildren_Internal

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/ClusterUnionPhysicsProxy.h, строка 133 · prototype

```
bool Chaos::FClusterUnionPhysicsProxy::HasChildren_Internal() const
```

[Разбор связанной реализации](symbols-1401.md#sym-1400725)

<a id="sym-1416268"></a>

## Chaos::FClusterUnionPhysicsProxy::IsAnchored_External

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/ClusterUnionPhysicsProxy.h, строка 135 · function

```
bool Chaos::FClusterUnionPhysicsProxy::IsAnchored_External() const
```

AST · строки 135–135

```
135 Возвращает SyncedData_External.bIsAnchored
```

<a id="sym-1416269"></a>

## Chaos::FClusterUnionPhysicsProxy::SetXR_External

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/ClusterUnionPhysicsProxy.h, строка 137 · prototype

```
void Chaos::FClusterUnionPhysicsProxy::SetXR_External(const FVector & X,const FQuat & R)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400761)

<a id="sym-1416270"></a>

## Chaos::FClusterUnionPhysicsProxy::SetLinearVelocity_External

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/ClusterUnionPhysicsProxy.h, строка 138 · prototype

```
void Chaos::FClusterUnionPhysicsProxy::SetLinearVelocity_External(const FVector & V)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400762)

<a id="sym-1416271"></a>

## Chaos::FClusterUnionPhysicsProxy::SetAngularVelocity_External

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/ClusterUnionPhysicsProxy.h, строка 139 · prototype

```
void Chaos::FClusterUnionPhysicsProxy::SetAngularVelocity_External(const FVector & W)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400763)

<a id="sym-1416272"></a>

## Chaos::FClusterUnionPhysicsProxy::SetChildToParent_External

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/ClusterUnionPhysicsProxy.h, строка 140 · prototype

```
void Chaos::FClusterUnionPhysicsProxy::SetChildToParent_External(FPhysicsObjectHandle Child,const FTransform & RelativeTransform,bool bLock)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400764)

<a id="sym-1416273"></a>

## Chaos::FClusterUnionPhysicsProxy::BulkSetChildToParent_External

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/ClusterUnionPhysicsProxy.h, строка 141 · prototype

```
void Chaos::FClusterUnionPhysicsProxy::BulkSetChildToParent_External(const TArray<FPhysicsObjectHandle> & Objects,const TArray<FTransform> & Transforms,bool bLock)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400765)

<a id="sym-1416274"></a>

## Chaos::FClusterUnionPhysicsProxy::ChangeMainParticleStatus_External

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/ClusterUnionPhysicsProxy.h, строка 142 · prototype

```
void Chaos::FClusterUnionPhysicsProxy::ChangeMainParticleStatus_External(const TArray<FPhysicsObjectHandle> & Objects,bool bIsMain)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400769)

<a id="sym-1416275"></a>

## Chaos::FClusterUnionPhysicsProxy::PushToPhysicsState

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/ClusterUnionPhysicsProxy.h, строка 148 · prototype

```
void Chaos::FClusterUnionPhysicsProxy::PushToPhysicsState(const FDirtyPropertiesManager & Manager,int32 DataIdx,const FDirtyProxy & Dirty)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400753)

Комментарий исходника

```

These functions take care of marshaling data back and forth between the game thread
and the physics thread.
```

<a id="sym-1416276"></a>

## Chaos::FClusterUnionPhysicsProxy::PullFromPhysicsState

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/ClusterUnionPhysicsProxy.h, строка 149 · prototype

```
bool Chaos::FClusterUnionPhysicsProxy::PullFromPhysicsState(const FDirtyClusterUnionData & PullData,int32 SolverSyncTimestamp,const FDirtyClusterUnionData * NextPullData=nullptr,const FRealSingle * Alpha=nullptr,const FDirtyRigidParticleReplicationErrorData * Error=nullptr,const Chaos::FReal AsyncFixedTimeStep=0)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400754)

<a id="sym-1416277"></a>

## Chaos::FClusterUnionPhysicsProxy::BufferPhysicsResults_Internal

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/ClusterUnionPhysicsProxy.h, строка 151 · prototype

```
void Chaos::FClusterUnionPhysicsProxy::BufferPhysicsResults_Internal(FDirtyClusterUnionData & BufferData)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400757)

<a id="sym-1416278"></a>

## Chaos::FClusterUnionPhysicsProxy::BufferPhysicsResults_External

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/ClusterUnionPhysicsProxy.h, строка 152 · prototype

```
void Chaos::FClusterUnionPhysicsProxy::BufferPhysicsResults_External(FDirtyClusterUnionData & BufferData)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400758)

<a id="sym-1416279"></a>

## Chaos::FClusterUnionPhysicsProxy::SyncRemoteData

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/ClusterUnionPhysicsProxy.h, строка 154 · prototype

```
void Chaos::FClusterUnionPhysicsProxy::SyncRemoteData(FDirtyPropertiesManager & Manager,int32 DataIdx,FDirtyChaosProperties & RemoteData) const
```

[Разбор связанной реализации](symbols-1401.md#sym-1400759)

<a id="sym-1416280"></a>

## Chaos::FClusterUnionPhysicsProxy::ClearAccumulatedData

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/ClusterUnionPhysicsProxy.h, строка 155 · prototype

```
void Chaos::FClusterUnionPhysicsProxy::ClearAccumulatedData()
```

[Разбор связанной реализации](symbols-1401.md#sym-1400760)

<a id="sym-1416281"></a>

## Chaos::FClusterUnionPhysicsProxy::GetInterpolationData

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/ClusterUnionPhysicsProxy.h, строка 157 · function

```
FProxyInterpolationBase * Chaos::FClusterUnionPhysicsProxy::GetInterpolationData()
```

Возвращает результат InterpolationData.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 157–157

```
157 Возвращает InterpolationData.Get()
```

<a id="sym-1416282"></a>

## Chaos::FClusterUnionPhysicsProxy::GetInterpolationData

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/ClusterUnionPhysicsProxy.h, строка 158 · function

```
const FProxyInterpolationBase * Chaos::FClusterUnionPhysicsProxy::GetInterpolationData() const
```

Возвращает результат InterpolationData.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 158–158

```
158 Возвращает InterpolationData.Get()
```

<a id="sym-1416283"></a>

## Chaos::FClusterUnionPhysicsProxy::GetClusterUnionIndex

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/ClusterUnionPhysicsProxy.h, строка 160 · function

```
FClusterUnionIndex Chaos::FClusterUnionPhysicsProxy::GetClusterUnionIndex() const
```

AST · строки 160–160

```
160 Возвращает ClusterUnionIndex
```

<a id="sym-1416284"></a>

## Chaos::FClusterUnionPhysicsProxy::ForceSetGeometryChildParticles_External

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/ClusterUnionPhysicsProxy.h, строка 162 · function

```
void Chaos::FClusterUnionPhysicsProxy::ForceSetGeometryChildParticles_External(TArray<FExternalParticle * > && InParticles)
```

Выполняет присваивание GeometryChildParticles_External из InParticles. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 162–162

```
162 Записывает в GeometryChildParticles_External значение InParticles
```

<a id="sym-1416285"></a>

## Chaos::FClusterUnionPhysicsProxy::SetEnableStrainOnCollision_External

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/ClusterUnionPhysicsProxy.h, строка 164 · prototype

```
void Chaos::FClusterUnionPhysicsProxy::SetEnableStrainOnCollision_External(bool bEnable)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400767)

<a id="sym-1416286"></a>

## Chaos::FClusterUnionPhysicsProxy::GetEnableStrainOnCollision_Internal

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/ClusterUnionPhysicsProxy.h, строка 165 · function

```
bool Chaos::FClusterUnionPhysicsProxy::GetEnableStrainOnCollision_Internal() const
```

AST · строки 165–165

```
165 Возвращает bEnableStrainOnCollision_Internal
```

<a id="sym-1416287"></a>

## Chaos::FClusterUnionPhysicsProxy::GetOrCreateErrorInterpolationData

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/ClusterUnionPhysicsProxy.h, строка 186 · function

```
ErrorDataType * Chaos::FClusterUnionPhysicsProxy::GetOrCreateErrorInterpolationData()
```

AST · строки 186–198

```
188 Если (!InterpolationData.IsValid())
190   Записывает в InterpolationData значение MakeUnique<ErrorDataType>()
192 Иначе
192   Если (InterpolationData.Get()->GetInterpolationType() != ErrorDataType::InterpolationType)
194     Записывает в InterpolationData значение MakeUnique<ErrorDataType>(InterpolationData.Get()->GetPullDataInterpIdx_External(), InterpolationData.Get()->GetInterpChannel_External())
197 Возвращает static_cast<ErrorDataType*>(InterpolationData.Get())
```

<a id="sym-1416288"></a>

## Chaos::FClusterUnionPhysicsProxy::GetErrorInterpolationData

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/ClusterUnionPhysicsProxy.h, строка 201 · function

```
const ErrorDataType * Chaos::FClusterUnionPhysicsProxy::GetErrorInterpolationData() const
```

AST · строки 201–204

```
203 Возвращает static_cast<ErrorDataType*>(InterpolationData.Get())
```

<a id="sym-1416289"></a>

## Chaos::FClusterUnionPhysicsProxy::ResetInterpolationData

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/ClusterUnionPhysicsProxy.h, строка 206 · function

```
void Chaos::FClusterUnionPhysicsProxy::ResetInterpolationData()
```

Передаёт управление InterpolationData.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 206–209

```
208 Вызывает InterpolationData.Reset()
```

<a id="sym-1416290"></a>

## Chaos::FClusterUnionPhysicsProxy::IsSimulating

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/ClusterUnionPhysicsProxy.h, строка 219 · function

```
bool Chaos::FClusterUnionPhysicsProxy::IsSimulating() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 219–219

```
219 Возвращает true
```

<a id="sym-1416291"></a>

## Chaos::FClusterUnionPhysicsProxy::UpdateKinematicBodiesCallback

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/ClusterUnionPhysicsProxy.h, строка 220 · function

```
void Chaos::FClusterUnionPhysicsProxy::UpdateKinematicBodiesCallback(const FParticlesType & InParticles,const float InDt,const float InTime,FKinematicProxy & InKinematicProxy)
```

AST · строки 220–220

```
220 Пустое тело функции.
```

<a id="sym-1416292"></a>

## Chaos::FClusterUnionPhysicsProxy::StartFrameCallback

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/ClusterUnionPhysicsProxy.h, строка 221 · function

```
void Chaos::FClusterUnionPhysicsProxy::StartFrameCallback(const float InDt,const float InTime)
```

AST · строки 221–221

```
221 Пустое тело функции.
```

<a id="sym-1416293"></a>

## Chaos::FClusterUnionPhysicsProxy::EndFrameCallback

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/ClusterUnionPhysicsProxy.h, строка 222 · function

```
void Chaos::FClusterUnionPhysicsProxy::EndFrameCallback(const float InDt)
```

AST · строки 222–222

```
222 Пустое тело функции.
```

<a id="sym-1416294"></a>

## Chaos::FClusterUnionPhysicsProxy::CreateRigidBodyCallback

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/ClusterUnionPhysicsProxy.h, строка 223 · function

```
void Chaos::FClusterUnionPhysicsProxy::CreateRigidBodyCallback(FParticlesType & InOutParticles)
```

AST · строки 223–223

```
223 Пустое тело функции.
```

<a id="sym-1416295"></a>

## Chaos::FClusterUnionPhysicsProxy::DisableCollisionsCallback

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/ClusterUnionPhysicsProxy.h, строка 224 · function

```
void Chaos::FClusterUnionPhysicsProxy::DisableCollisionsCallback(TSet<TTuple<int32,int32>> & InPairs)
```

AST · строки 224–224

```
224 Пустое тело функции.
```

<a id="sym-1416296"></a>

## Chaos::FClusterUnionPhysicsProxy::AddForceCallback

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/ClusterUnionPhysicsProxy.h, строка 225 · function

```
void Chaos::FClusterUnionPhysicsProxy::AddForceCallback(FParticlesType & InParticles,const float InDt,const int32 InIndex)
```

AST · строки 225–225

```
225 Пустое тело функции.
```

<a id="sym-1416297"></a>

## Chaos::FClusterUnionPhysicsProxy::BindParticleCallbackMapping

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/ClusterUnionPhysicsProxy.h, строка 226 · function

```
void Chaos::FClusterUnionPhysicsProxy::BindParticleCallbackMapping(Chaos::TArrayCollectionArray<PhysicsProxyWrapper> & PhysicsProxyReverseMap,Chaos::TArrayCollectionArray<int32> & ParticleIDReverseMap)
```

AST · строки 226–226

```
226 Пустое тело функции.
```

<a id="sym-1416298"></a>

## Chaos::FClusterUnionPhysicsProxy::ConcreteType

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/ClusterUnionPhysicsProxy.h, строка 227 · function

```
EPhysicsProxyType Chaos::FClusterUnionPhysicsProxy::ConcreteType()
```

AST · строки 227–227

```
227 Возвращает EPhysicsProxyType::ClusterUnionProxy
```

<a id="sym-1416299"></a>

## Chaos::FClusterUnionPhysicsProxy::SyncBeforeDestroy

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/ClusterUnionPhysicsProxy.h, строка 228 · function

```
void Chaos::FClusterUnionPhysicsProxy::SyncBeforeDestroy()
```

AST · строки 228–228

```
228 Пустое тело функции.
```

<a id="sym-1416300"></a>

## Chaos::FClusterUnionPhysicsProxy::OnRemoveFromScene

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/ClusterUnionPhysicsProxy.h, строка 229 · function

```
void Chaos::FClusterUnionPhysicsProxy::OnRemoveFromScene()
```

AST · строки 229–229

```
229 Пустое тело функции.
```

<a id="sym-1416301"></a>

## Chaos::FClusterUnionPhysicsProxy::IsDirty

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/ClusterUnionPhysicsProxy.h, строка 230 · function

```
bool Chaos::FClusterUnionPhysicsProxy::IsDirty()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 230–230

```
230 Возвращает false
```

<a id="sym-1416302"></a>

## Chaos::BuildFieldSamplePoints

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/FieldSystemProxyHelper.h, строка 30 · function

```
bool Chaos::BuildFieldSamplePoints(PhysicsProxy * LocalProxy,Chaos::FPBDRigidsSolver * RigidSolver,const FFieldSystemCommand & FieldCommand,FFieldExecutionDatas & ExecutionDatas,EFieldResolutionType & PrevResolutionType,EFieldFilterType & PrevFilterType,EFieldObjectType & PrevObjectType,EFieldPositionType & PrevPositionType)
```

AST · строки 30–151

```
40 Если (!LocalProxy || !RigidSolver)
42   Возвращает false
44 Объявляет — const EFieldResolutionType ResolutionType = FieldCommand.HasMetaData(FFieldSystemMetaData::EMetaType::ECommandData_ProcessingResolution) ? FieldCommand.GetMetaDataAs<FFieldSystemMetaDataProcessingResolution>( FFieldSystemMetaData::EMetaType::ECommandData_ProcessingResolution)->ProcessingResolution : EFieldResolutionType::Field_Resolution_Minimal;
50 Объявляет — EFieldFilterType FilterType = EFieldFilterType::Field_Filter_Max;
51 Объявляет — EFieldObjectType ObjectType = EFieldObjectType::Field_Object_Max;
52 Объявляет — EFieldPositionType PositionType = EFieldPositionType::Field_Position_Max;
54 Если (FieldCommand.HasMetaData(FFieldSystemMetaData::EMetaType::ECommandData_Filter))
56   Объявляет — const FFieldSystemMetaDataFilter* MetaDataFilter = FieldCommand.GetMetaDataAs<FFieldSystemMetaDataFilter>(FFieldSystemMetaData::EMetaType::ECommandData_Filter);
57   Записывает в FilterType значение MetaDataFilter->FilterType
58   Записывает в ObjectType значение MetaDataFilter->ObjectType
59   Записывает в PositionType значение MetaDataFilter->PositionType
62 Объявляет — TArray<Chaos::FGeometryParticleHandle*>& FilteredHandles = ExecutionDatas.ParticleHandles[(uint8)EFieldCommandHandlesType::FilteredHandles];
63 Объявляет — TArray<Chaos::FGeometryParticleHandle*>& InsideHandles = ExecutionDatas.ParticleHandles[(uint8)EFieldCommandHandlesType::InsideHandles];
67 Если (FilterType != EFieldFilterType::Field_Filter_Max)
69   Вызывает LocalProxy->GetFilteredParticleHandles(FilteredHandles, RigidSolver, FilterType, ObjectType)
71 Иначе
73   Вызывает LocalProxy->GetRelevantParticleHandles(FilteredHandles, RigidSolver, ResolutionType)
76 Записывает в PrevResolutionType значение ResolutionType
77 Записывает в PrevFilterType значение FilterType
78 Записывает в PrevObjectType значение ObjectType
79 Записывает в PrevPositionType значение PositionType
81 Вызывает ExecutionDatas.SamplePositions.SetNum(FilteredHandles.Num(), EAllowShrinking::No)
82 Вызывает ExecutionDatas.SampleIndices.SetNum(FilteredHandles.Num(), EAllowShrinking::No)
83 Вызывает InsideHandles.SetNum(FilteredHandles.Num(), EAllowShrinking::No)
85 Объявляет — auto FillExecutionDatas = [&ExecutionDatas,&FieldCommand,&InsideHandles](FVec3 SamplePosition, Chaos::FGeometryParticleHandle* ParticleHandle, int32& HandleIndex) { if (FPBDRigidClusteredParticleHandle* ClusterHandle = ParticleHandle->CastToClustered()) { // Disabled clustered particles that are driven by a parent, contain particle // positions in local space. The field system requires the transformation of // the disabled child particles into world space. if (ClusterHandle->Disabled() == true) { FRigidTransform3 RelativeFrame = ClusterHandle->ChildToParent(); // go up the chain until no parent or a non-disabled parent ( should normally stop at a non disabled one ) FPBDRigidClusteredParticleHandle* ParentHandle = ClusterHandle->Parent(); while (ParentHandle && ParentHandle->Disabled()) { RelativeFrame = RelativeFrame * ParentHandle->ChildToParent(); ParentHandle = ParentHandle->Parent(); } if (ParentHandle && ParentHandle->Disabled() == false) { const FRigidTransform3 ParentWorldTM(ParentHandle->GetP(), ParentHandle->GetQ()); const FRigidTransform3 ChildFrame = RelativeFrame * ParentWorldTM; SamplePosition = ChildFrame.GetTranslation(); } } } if (FieldCommand.BoundingBox.IsInside(SamplePosition)) { ExecutionDatas.SamplePositions[HandleIndex] = SamplePosition; ExecutionDatas.SampleIndices[HandleIndex] = FFieldContextIndex(HandleIndex, HandleIndex); InsideHandles[HandleIndex] = ParticleHandle; ++HandleIndex; } };
123 Объявляет — int32 HandleIndex = 0;
124 Если (PositionType == EFieldPositionType::Field_Position_CenterOfMass)
126   Цикл — for (int32 Idx = 0; Idx < FilteredHandles.Num(); ++Idx)
128     Если (Chaos::FPBDRigidParticleHandle* RigidHandle = FilteredHandles[Idx]->CastToRigidParticle())
130       Объявляет — const FVec3 SamplePosition = FParticleUtilities::GetCoMWorldPosition(RigidHandle);
131       Вызывает FillExecutionDatas(SamplePosition, RigidHandle, HandleIndex)
135 Иначе
137   Цикл — for (int32 Idx = 0; Idx < FilteredHandles.Num(); ++Idx)
139     Если (Chaos::FGeometryParticleHandle* FilteredHandle = FilteredHandles[Idx])
141       Объявляет — const FVec3& SamplePosition = FilteredHandle->GetX();
142       Вызывает FillExecutionDatas(SamplePosition, FilteredHandle, HandleIndex)
146 Вызывает ExecutionDatas.SamplePositions.SetNum(HandleIndex, EAllowShrinking::No)
147 Вызывает ExecutionDatas.SampleIndices.SetNum(HandleIndex, EAllowShrinking::No)
148 Вызывает InsideHandles.SetNum(HandleIndex, EAllowShrinking::No)
150 Возвращает InsideHandles.Num() > 0
```

<a id="sym-1416303"></a>

## Chaos::BuildFieldSamplePoints::__anon70a116950102

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/FieldSystemProxyHelper.h, строка 86 · function

```
Chaos::BuildFieldSamplePoints::__anon70a116950102(FVec3 SamplePosition, Chaos::FGeometryParticleHandle* ParticleHandle, int32& HandleIndex)
```

Лямбда AST · строки 86–121

```
85 Захват лямбды — [&ExecutionDatas,&FieldCommand,&InsideHandles]
87 Если (FPBDRigidClusteredParticleHandle* ClusterHandle = ParticleHandle->CastToClustered())
92   Если (ClusterHandle->Disabled() == true)
94     Объявляет — FRigidTransform3 RelativeFrame = ClusterHandle->ChildToParent();
97     Объявляет — FPBDRigidClusteredParticleHandle* ParentHandle = ClusterHandle->Parent();
98     Цикл с условием — while (ParentHandle && ParentHandle->Disabled())
100       Записывает в RelativeFrame значение RelativeFrame * ParentHandle->ChildToParent()
101       Записывает в ParentHandle значение ParentHandle->Parent()
104     Если (ParentHandle && ParentHandle->Disabled() == false)
106       Объявляет — const FRigidTransform3 ParentWorldTM(ParentHandle->GetP(), ParentHandle->GetQ());
107       Объявляет — const FRigidTransform3 ChildFrame = RelativeFrame * ParentWorldTM;
108       Записывает в SamplePosition значение ChildFrame.GetTranslation()
114 Если (FieldCommand.BoundingBox.IsInside(SamplePosition))
116   Записывает в ExecutionDatas.SamplePositions[HandleIndex] значение SamplePosition
117   Записывает в ExecutionDatas.SampleIndices[HandleIndex] значение FFieldContextIndex(HandleIndex, HandleIndex)
118   Записывает в InsideHandles[HandleIndex] значение ParticleHandle
119   Операция — ++HandleIndex
```

<a id="sym-1416304"></a>

## Chaos::InitDynamicStateResults

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/FieldSystemProxyHelper.h, строка 159 · function

```
void Chaos::InitDynamicStateResults(const TArray<Chaos::FGeometryParticleHandle * > & ParticleHandles,FFieldContext & FieldContext,TArray<int32> & LocalResults)
```

AST · строки 159–167

```
161 Перебор — for (const FFieldContextIndex& Index : FieldContext.GetEvaluatedSamples())
163   Объявляет — const Chaos::EObjectStateType InitState = (ParticleHandles[Index.Sample]->ObjectState() != Chaos::EObjectStateType::Uninitialized) ? ParticleHandles[Index.Sample]->ObjectState() : Chaos::EObjectStateType::Dynamic;
165   Записывает в LocalResults[Index.Result] значение static_cast<int32>(InitState)
```

<a id="sym-1416305"></a>

## Chaos::InitActivateDisabledResults

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/FieldSystemProxyHelper.h, строка 175 · function

```
void Chaos::InitActivateDisabledResults(const TArray<Chaos::FGeometryParticleHandle * > & ParticleHandles,FFieldContext & FieldContext,TArray<int32> & LocalResults)
```

AST · строки 175–185

```
177 Перебор — for (const FFieldContextIndex& Index : FieldContext.GetEvaluatedSamples())
179   Объявляет — Chaos::FPBDRigidParticleHandle* RigidHandle = ParticleHandles[Index.Sample]->CastToRigidParticle();
180   Если (RigidHandle)
182     Записывает в LocalResults[Index.Result] значение RigidHandle->Disabled()
```

<a id="sym-1416306"></a>

## Chaos::SetParticleDynamicState

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/FieldSystemProxyHelper.h, строка 193 · function

```
void Chaos::SetParticleDynamicState(Chaos::FPBDRigidsSolver * RigidSolver,const Chaos::EObjectStateType FieldState,Chaos::FPBDRigidParticleHandle * RigidHandle)
```

AST · строки 193–218

```
196 Объявляет — const bool bIsGC = (RigidHandle->GetParticleType() == Chaos::EParticleType::GeometryCollection) || (RigidHandle->GetParticleType() == Chaos::EParticleType::Clustered && !RigidHandle->CastToClustered()->InternalCluster());
199 Если (!bIsGC)
201   Вызывает RigidSolver->GetEvolution()->SetParticleObjectState(RigidHandle, FieldState)
203 Иначе
209   Вызывает RigidHandle->SetObjectStateLowLevel(FieldState)
210   Если (!RigidHandle->Disabled())
212     Вызывает RigidSolver->GetEvolution()->GetIslandManager().AddParticle(RigidHandle)
215     Вызывает RigidSolver->GetEvolution()->GetParticles().EnableParticle(RigidHandle)
```

<a id="sym-1416307"></a>

## Chaos::ReportDynamicStateResult

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/FieldSystemProxyHelper.h, строка 230 · function

```
bool Chaos::ReportDynamicStateResult(Chaos::FPBDRigidsSolver * RigidSolver,const Chaos::EObjectStateType FieldState,Chaos::FPBDRigidParticleHandle * RigidHandle,const bool HasInitialLinearVelocity,const Chaos::FVec3 & InitialLinearVelocity,const bool HasInitialAngularVelocity,const Chaos::FVec3 & InitialAngularVelocity)
```

AST · строки 230–263

```
235 Объявляет — const Chaos::EObjectStateType HandleState = RigidHandle->ObjectState();
238 Объявляет — const bool bHasStateChanged = ((FieldState != Chaos::EObjectStateType::Dynamic) || (FieldState == Chaos::EObjectStateType::Dynamic && RigidHandle->M() > FLT_EPSILON)) && (HandleState != FieldState);
241 Если (bHasStateChanged)
243   Вызывает SetParticleDynamicState(RigidSolver, FieldState, RigidHandle)
245   Если (FieldState == Chaos::EObjectStateType::Kinematic || FieldState == Chaos::EObjectStateType::Static)
247     Вызывает RigidHandle->SetVf(Chaos::FVec3f(0))
248     Вызывает RigidHandle->SetWf(Chaos::FVec3f(0))
250   Иначе
250     Если (FieldState == Chaos::EObjectStateType::Dynamic)
252       Если (HasInitialLinearVelocity)
254         Вызывает RigidHandle->SetV(InitialLinearVelocity)
256       Если (HasInitialAngularVelocity)
258         Вызывает RigidHandle->SetW(InitialAngularVelocity)
262 Возвращает bHasStateChanged
```

<a id="sym-1416308"></a>

## Chaos::UpdateSolverParticlesState

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/FieldSystemProxyHelper.h, строка 270 · function

```
void Chaos::UpdateSolverParticlesState(Chaos::FPBDRigidsSolver * RigidSolver,const TFieldArrayView<FFieldContextIndex> & UpdatedParticleIndices,const TArray<Chaos::FGeometryParticleHandle * > & Particles)
```

AST · строки 270–309

```
272 Если (UpdatedParticleIndices.Num() > 0)
274   Объявляет — TSet<FPBDRigidClusteredParticleHandle*> TopParentClusters;
275   Перебор — for (const FFieldContextIndex& ParticleIndex: UpdatedParticleIndices)
277     Если (FPBDRigidClusteredParticleHandle* ClusteredHandle = Particles[ParticleIndex.Sample]->CastToClustered())
279       Объявляет — FPBDRigidClusteredParticleHandle* TopParent = ClusteredHandle;
280       Цикл с условием — while (FPBDRigidClusteredParticleHandle* DirectParent = TopParent->Parent())
282         Записывает в TopParent значение DirectParent
284       Вызывает TopParentClusters.Add(TopParent)
288   Объявляет — const FRigidClustering& Clustering = RigidSolver->GetEvolution()->GetRigidClustering();
289   Перебор — for (FPBDRigidClusteredParticleHandle* TopParentClusteredHandle: TopParentClusters)
291     Если (TopParentClusteredHandle && !TopParentClusteredHandle->Disabled())
293       Если (TopParentClusteredHandle->ClusterIds().NumChildren)
295         Вызывает UpdateKinematicProperties(TopParentClusteredHandle, Clustering.GetChildrenMap(), *RigidSolver->GetEvolution())
297       Иначе
301         Если (TopParentClusteredHandle->ObjectState() == EObjectStateType::Dynamic)
303           Вызывает RigidSolver->GetEvolution()->SetParticleKinematicTarget(TopParentClusteredHandle, FKinematicTarget())
```

<a id="sym-1416309"></a>

## Chaos::UpdateMaterialSleepingThreshold

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/FieldSystemProxyHelper.h, строка 317 · function

```
void Chaos::UpdateMaterialSleepingThreshold(Chaos::FPBDRigidsSolver * RigidSolver,Chaos::FPBDRigidParticleHandle * RigidHandle,const Chaos::FReal ResultThreshold)
```

AST · строки 317–339

```
320 Если (!RigidSolver->GetEvolution()->GetPerParticlePhysicsMaterial(RigidHandle).IsValid())
322   Объявляет — TUniquePtr<Chaos::FChaosPhysicsMaterial> NewMaterial = MakeUnique< Chaos::FChaosPhysicsMaterial>();
323   Записывает в NewMaterial->SleepingLinearThreshold значение ResultThreshold
324   Записывает в NewMaterial->SleepingAngularThreshold значение ResultThreshold
326   Вызывает RigidSolver->GetEvolution()->SetPhysicsMaterial(RigidHandle, MakeSerializable(NewMaterial))
327   Вызывает RigidSolver->GetEvolution()->SetPerParticlePhysicsMaterial(RigidHandle, NewMaterial)
329 Иначе
331   Объявляет — const TUniquePtr<Chaos::FChaosPhysicsMaterial>& InstanceMaterial = RigidSolver->GetEvolution()->GetPerParticlePhysicsMaterial(RigidHandle);
333   Если (ResultThreshold != InstanceMaterial->DisabledLinearThreshold)
335     Записывает в InstanceMaterial->SleepingLinearThreshold значение ResultThreshold
336     Записывает в InstanceMaterial->SleepingAngularThreshold значение ResultThreshold
```

<a id="sym-1416310"></a>

## Chaos::UpdateMaterialDisableThreshold

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/FieldSystemProxyHelper.h, строка 347 · function

```
void Chaos::UpdateMaterialDisableThreshold(Chaos::FPBDRigidsSolver * RigidSolver,Chaos::FPBDRigidParticleHandle * RigidHandle,const Chaos::FReal ResultThreshold)
```

AST · строки 347–369

```
350 Если (!RigidSolver->GetEvolution()->GetPerParticlePhysicsMaterial(RigidHandle).IsValid())
352   Объявляет — TUniquePtr<Chaos::FChaosPhysicsMaterial> NewMaterial = MakeUnique< Chaos::FChaosPhysicsMaterial>();
353   Записывает в NewMaterial->DisabledLinearThreshold значение ResultThreshold
354   Записывает в NewMaterial->DisabledAngularThreshold значение ResultThreshold
356   Вызывает RigidSolver->GetEvolution()->SetPhysicsMaterial(RigidHandle, MakeSerializable(NewMaterial))
357   Вызывает RigidSolver->GetEvolution()->SetPerParticlePhysicsMaterial(RigidHandle, NewMaterial)
359 Иначе
361   Объявляет — const TUniquePtr<Chaos::FChaosPhysicsMaterial>& InstanceMaterial = RigidSolver->GetEvolution()->GetPerParticlePhysicsMaterial(RigidHandle);
363   Если (ResultThreshold != InstanceMaterial->DisabledLinearThreshold)
365     Записывает в InstanceMaterial->DisabledLinearThreshold значение ResultThreshold
366     Записывает в InstanceMaterial->DisabledAngularThreshold значение ResultThreshold
```

<a id="sym-1416311"></a>

## Chaos::FieldIntegerParameterUpdate

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/FieldSystemProxyHelper.h, строка 381 · function

```
void Chaos::FieldIntegerParameterUpdate(Chaos::FPBDRigidsSolver * RigidSolver,const FFieldSystemCommand & FieldCommand,TArray<Chaos::FGeometryParticleHandle * > & ParticleHandles,FFieldContext & FieldContext,Chaos::FPBDPositionConstraints & PositionTarget,TMap<int32,int32> & TargetedParticles,TArray<int32> & FinalResults)
```

AST · строки 381–483

```
386 Объявляет — TFieldArrayView<int32> ResultsView(FinalResults, 0, FinalResults.Num());
388 Если (FieldCommand.PhysicsType == EFieldPhysicsType::Field_DynamicState)
390   Вызывает SCOPE_CYCLE_COUNTER(STAT_ParamUpdateField_DynamicState)
392   Вызывает InitDynamicStateResults(ParticleHandles, FieldContext, FinalResults)
394   Вызывает static_cast<const FFieldNode<int32>*>(FieldCommand.RootNode.Get())->Evaluate(FieldContext, ResultsView)
396   Объявляет — bool bHasStateChanged = false;
398   Объявляет — const TFieldArrayView<FFieldContextIndex>& EvaluatedSamples = FieldContext.GetEvaluatedSamples();
399   Перебор — for (const FFieldContextIndex& Index : EvaluatedSamples)
401     Объявляет — Chaos::FPBDRigidParticleHandle* RigidHandle = ParticleHandles[Index.Sample]->CastToRigidParticle();
402     Если (RigidHandle)
404       Объявляет — const int32 CurrResult = ResultsView[Index.Result];
405       Вызывает check(CurrResult < std::numeric_limits<int8>::max())
407       Объявляет — const int8 ResultState = static_cast<int8>(CurrResult);
408       Обновляет bHasStateChanged операцией |= с ReportDynamicStateResult(RigidSolver, static_cast<Chaos::EObjectStateType>(ResultState), RigidHandle, false, Chaos::FVec3(0), false, Chaos::FVec3(0))
412   Если (bHasStateChanged)
414     Вызывает UpdateSolverParticlesState(RigidSolver, EvaluatedSamples, ParticleHandles)
418 Иначе
418   Если (FieldCommand.PhysicsType == EFieldPhysicsType::Field_ActivateDisabled)
420     Вызывает SCOPE_CYCLE_COUNTER(STAT_ParamUpdateField_ActivateDisabled)
422     Вызывает InitActivateDisabledResults(ParticleHandles, FieldContext, FinalResults)
424     Вызывает static_cast<const FFieldNode<int32>*>(FieldCommand.RootNode.Get())->Evaluate(FieldContext, ResultsView)
425     Перебор — for (const FFieldContextIndex& Index : FieldContext.GetEvaluatedSamples())
427       Объявляет — Chaos::FPBDRigidParticleHandle* RigidHandle = ParticleHandles[Index.Sample]->CastToRigidParticle();
428       Если (RigidHandle && RigidHandle->Disabled() && ResultsView[Index.Result] == 0)
430         Вызывает RigidSolver->GetEvolution()->EnableParticle(RigidHandle)
431         Вызывает SetParticleDynamicState(RigidSolver, Chaos::EObjectStateType::Dynamic, RigidHandle)
436   Иначе
436     Если (FieldCommand.PhysicsType == EFieldPhysicsType::Field_CollisionGroup)
438       Вызывает SCOPE_CYCLE_COUNTER(STAT_ParamUpdateField_CollisionGroup)
440       Вызывает static_cast<const FFieldNode<int32>*>(FieldCommand.RootNode.Get())->Evaluate(FieldContext, ResultsView)
441       Перебор — for (const FFieldContextIndex& Index : FieldContext.GetEvaluatedSamples())
443         Объявляет — Chaos::FPBDRigidClusteredParticleHandle* RigidHandle = ParticleHandles[Index.Sample]->CastToClustered();
444         Если (RigidHandle)
446           Вызывает RigidHandle->SetCollisionGroup(ResultsView[Index.Result])
451     Иначе
451       Если (FieldCommand.PhysicsType == EFieldPhysicsType::Field_PositionStatic)
453         Вызывает SCOPE_CYCLE_COUNTER(STAT_ParamUpdateField_PositionStatic)
455         Вызывает static_cast<const FFieldNode<int32>*>(FieldCommand.RootNode.Get())->Evaluate(FieldContext, ResultsView)
456         Перебор — for (const FFieldContextIndex& Index : FieldContext.GetEvaluatedSamples())
458           Объявляет — Chaos::FPBDRigidClusteredParticleHandle* RigidHandle = ParticleHandles[Index.Sample]->CastToClustered();
459           Если (RigidHandle && ResultsView[Index.Result])
461             Если (TargetedParticles.Contains(Index.Sample))
463               Объявляет — const int32 ConstraintIndex = TargetedParticles[Index.Sample];
464               Вызывает PositionTarget.Replace(ConstraintIndex, ParticleHandles[Index.Sample]->GetX())
466             Иначе
468               Объявляет — const int32 ConstraintIndex = PositionTarget.NumConstraints();
469               Вызывает PositionTarget.AddConstraint(RigidHandle, RigidHandle->GetX())
470               Вызывает TargetedParticles.Add(Index.Sample, ConstraintIndex)
476       Иначе
476         Если (FieldCommand.PhysicsType == EFieldPhysicsType::Field_DynamicConstraint)
478           Вызывает SCOPE_CYCLE_COUNTER(STAT_ParamUpdateField_DynamicConstraint)
480           Вызывает UE_LOGF(LogChaos, Error, "Dynamic constraint target currently not supported by chaos")
```

<a id="sym-1416312"></a>

## Chaos::FieldScalarParameterUpdate

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/FieldSystemProxyHelper.h, строка 495 · function

```
void Chaos::FieldScalarParameterUpdate(Chaos::FPBDRigidsSolver * RigidSolver,const FFieldSystemCommand & FieldCommand,TArray<Chaos::FGeometryParticleHandle * > & ParticleHandles,FFieldContext & FieldContext,Chaos::FPBDPositionConstraints & PositionTarget,TMap<int32,int32> & TargetedParticles,TArray<float> & FinalResults)
```

AST · строки 495–584

```
500 Объявляет — TFieldArrayView<float> ResultsView(FinalResults, 0, FinalResults.Num());
502 Если (FieldCommand.PhysicsType == EFieldPhysicsType::Field_ExternalClusterStrain)
504   Вызывает SCOPE_CYCLE_COUNTER(STAT_ParamUpdateField_ExternalClusterStrain)
506   Объявляет — FRigidClustering& RigidClustering = RigidSolver->GetEvolution()->GetRigidClustering();
507   Вызывает static_cast<const FFieldNode<float>*>(FieldCommand.RootNode.Get())->Evaluate(FieldContext, ResultsView)
508   Перебор — for (const FFieldContextIndex& Index : FieldContext.GetEvaluatedSamples())
510     Объявляет — const float ExternalStrainValue = ResultsView[Index.Result];
511     Если (ExternalStrainValue > 0)
513       Если (Chaos::FPBDRigidClusteredParticleHandle* ClusteredParticle = ParticleHandles[Index.Sample]->CastToClustered())
515         Объявляет — const FRealSingle CurrentExternalStrains = ClusteredParticle->GetExternalStrain();
516         Вызывает RigidClustering.SetExternalStrain(ClusteredParticle, FMath::Max(CurrentExternalStrains, ExternalStrainValue))
522 Иначе
522   Если (FieldCommand.PhysicsType == EFieldPhysicsType::Field_Kill)
524     Вызывает SCOPE_CYCLE_COUNTER(STAT_ParamUpdateField_Kill)
526     Вызывает static_cast<const FFieldNode<float>*>(FieldCommand.RootNode.Get())->Evaluate(FieldContext, ResultsView)
527     Перебор — for (const FFieldContextIndex& Index : FieldContext.GetEvaluatedSamples())
529       Объявляет — Chaos::FPBDRigidParticleHandle* RigidHandle = ParticleHandles[Index.Sample]->CastToRigidParticle();
530       Если (RigidHandle && ResultsView[Index.Result] > 0.0)
532         Вызывает RigidSolver->GetEvolution()->DisableParticle(RigidHandle)
537   Иначе
537     Если (FieldCommand.PhysicsType == EFieldPhysicsType::Field_SleepingThreshold)
539       Вызывает SCOPE_CYCLE_COUNTER(STAT_ParamUpdateField_SleepingThreshold)
541       Вызывает static_cast<const FFieldNode<float>*>(FieldCommand.RootNode.Get())->Evaluate(FieldContext, ResultsView)
542       Перебор — for (const FFieldContextIndex& Index : FieldContext.GetEvaluatedSamples())
544         Объявляет — Chaos::FPBDRigidParticleHandle* RigidHandle = ParticleHandles[Index.Sample]->CastToRigidParticle();
545         Если (RigidHandle && ResultsView.Num() > 0)
547           Вызывает UpdateMaterialSleepingThreshold(RigidSolver, RigidHandle, ResultsView[Index.Result])
552     Иначе
552       Если (FieldCommand.PhysicsType == EFieldPhysicsType::Field_DisableThreshold)
554         Вызывает SCOPE_CYCLE_COUNTER(STAT_ParamUpdateField_DisableThreshold)
556         Вызывает static_cast<const FFieldNode<float>*>(FieldCommand.RootNode.Get())->Evaluate(FieldContext, ResultsView)
557         Перебор — for (const FFieldContextIndex& Index : FieldContext.GetEvaluatedSamples())
559           Объявляет — Chaos::FPBDRigidParticleHandle* RigidHandle = ParticleHandles[Index.Sample]->CastToRigidParticle();
561           Если (RigidHandle && RigidHandle->ObjectState() == Chaos::EObjectStateType::Dynamic && ResultsView.Num() > 0)
563             Вызывает UpdateMaterialDisableThreshold(RigidSolver, RigidHandle, ResultsView[Index.Result])
568       Иначе
568         Если (FieldCommand.PhysicsType == EFieldPhysicsType::Field_InternalClusterStrain)
570           Вызывает SCOPE_CYCLE_COUNTER(STAT_ParamUpdateField_InternalClusterStrain)
572           Объявляет — FRigidClustering& RigidClustering = RigidSolver->GetEvolution()->GetRigidClustering();
573           Вызывает static_cast<const FFieldNode<float>*>(FieldCommand.RootNode.Get())->Evaluate(FieldContext, ResultsView)
574           Перебор — for (const FFieldContextIndex& Index : FieldContext.GetEvaluatedSamples())
576             Объявляет — Chaos::FPBDRigidClusteredParticleHandle* RigidHandle = ParticleHandles[Index.Sample]->CastToClustered();
577             Если (RigidHandle && RigidHandle->ObjectState() == Chaos::EObjectStateType::Dynamic)
579               Вызывает RigidClustering.SetInternalStrain(RigidHandle, RigidHandle->GetInternalStrains() + ResultsView[Index.Result])
```

<a id="sym-1416313"></a>

## Chaos::FieldVectorParameterUpdate

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/FieldSystemProxyHelper.h, строка 596 · function

```
void Chaos::FieldVectorParameterUpdate(Chaos::FPBDRigidsSolver * RigidSolver,const FFieldSystemCommand & FieldCommand,TArray<Chaos::FGeometryParticleHandle * > & ParticleHandles,FFieldContext & FieldContext,Chaos::FPBDPositionConstraints & PositionTarget,TMap<int32,int32> & TargetedParticles,TArray<FVector> & FinalResults)
```

AST · строки 596–708

```
601 Объявляет — TFieldArrayView<FVector> ResultsView(FinalResults, 0, FinalResults.Num());
603 Объявляет — Chaos::FPBDRigidsSolver::FPBDRigidsEvolution* Evolution = RigidSolver->GetEvolution();
605 Если (FieldCommand.PhysicsType == EFieldPhysicsType::Field_LinearVelocity)
607   Вызывает SCOPE_CYCLE_COUNTER(STAT_ParamUpdateField_LinearVelocity)
609   Вызывает static_cast<const FFieldNode<FVector>*>(FieldCommand.RootNode.Get())->Evaluate(FieldContext, ResultsView)
610   Перебор — for (const FFieldContextIndex& Index : FieldContext.GetEvaluatedSamples())
612     Объявляет — const FVector DeltaV = ResultsView[Index.Result];
613     Если (!DeltaV.IsZero())
615       Объявляет — Chaos::FPBDRigidParticleHandle* RigidHandle = ParticleHandles[Index.Sample]->CastToRigidParticle();
616       Если (RigidHandle && RigidHandle->IsDynamic())
618         Вызывает RigidHandle->SetV(RigidHandle->GetV() + DeltaV)
619         Если (Evolution && RigidHandle->IsSleeping())
621           Вызывает Evolution->WakeParticle(RigidHandle)
628 Иначе
628   Если (FieldCommand.PhysicsType == EFieldPhysicsType::Field_LinearImpulse)
630     Вызывает SCOPE_CYCLE_COUNTER(STAT_ForceUpdateField_LinearImpulse)
632     Вызывает static_cast<const FFieldNode<FVector>*>(FieldCommand.RootNode.Get())->Evaluate(FieldContext, ResultsView)
633     Перебор — for (const FFieldContextIndex& Index : FieldContext.GetEvaluatedSamples())
635       Объявляет — const FVector DeltaImpulse = ResultsView[Index.Result];
636       Если (!DeltaImpulse.IsZero())
638         Объявляет — Chaos::FPBDRigidParticleHandle* RigidHandle = ParticleHandles[Index.Sample]->CastToRigidParticle();
639         Если (RigidHandle && RigidHandle->IsDynamic())
641           Объявляет — const FVec3 CurrentImpulseVelocity = RigidHandle->LinearImpulseVelocity();
642           Вызывает RigidHandle->SetLinearImpulseVelocity(CurrentImpulseVelocity + (DeltaImpulse * RigidHandle->InvM()))
643           Если (Evolution && RigidHandle->IsSleeping())
645             Вызывает Evolution->WakeParticle(RigidHandle)
652   Иначе
652     Если (FieldCommand.PhysicsType == EFieldPhysicsType::Field_AngularVelociy)
654       Вызывает SCOPE_CYCLE_COUNTER(STAT_ParamUpdateField_AngularVelocity)
656       Вызывает static_cast<const FFieldNode<FVector>*>(FieldCommand.RootNode.Get())->Evaluate(FieldContext, ResultsView)
658       Перебор — for (const FFieldContextIndex& Index : FieldContext.GetEvaluatedSamples())
660         Объявляет — const FVector DeltaW = ResultsView[Index.Result];
661         Если (!DeltaW.IsZero())
663           Объявляет — Chaos::FPBDRigidParticleHandle* RigidHandle = ParticleHandles[Index.Sample]->CastToRigidParticle();
664           Если (RigidHandle && RigidHandle->IsDynamic())
666             Вызывает RigidHandle->SetW(RigidHandle->GetW() + DeltaW)
667             Если (Evolution && RigidHandle->IsSleeping())
669               Вызывает Evolution->WakeParticle(RigidHandle)
676     Иначе
676       Если (FieldCommand.PhysicsType == EFieldPhysicsType::Field_PositionTarget)
678         Вызывает SCOPE_CYCLE_COUNTER(STAT_ParamUpdateField_PositionTarget)
680         Вызывает static_cast<const FFieldNode<FVector>*>(FieldCommand.RootNode.Get())->Evaluate(FieldContext, ResultsView)
681         Перебор — for (const FFieldContextIndex& Index : FieldContext.GetEvaluatedSamples())
683           Объявляет — Chaos::FPBDRigidClusteredParticleHandle* RigidHandle = ParticleHandles[Index.Sample]->CastToClustered();
684           Если (RigidHandle && ResultsView[Index.Result] != FVector(FLT_MAX))
686             Если (TargetedParticles.Contains(Index.Sample))
688               Объявляет — const int32 ConstraintIndex = TargetedParticles[Index.Sample];
689               Вызывает PositionTarget.Replace(ConstraintIndex, ResultsView[Index.Result])
691             Иначе
693               Объявляет — const int32 ConstraintIndex = PositionTarget.NumConstraints();
694               Вызывает PositionTarget.AddConstraint(RigidHandle, ResultsView[Index.Result])
695               Вызывает TargetedParticles.Add(Index.Sample, ConstraintIndex)
701       Иначе
701         Если (FieldCommand.PhysicsType == EFieldPhysicsType::Field_PositionAnimated)
703           Вызывает SCOPE_CYCLE_COUNTER(STAT_ParamUpdateField_PositionAnimated)
705           Вызывает UE_LOGF(LogChaos, Error, "Position Animated target currently not supported by chaos")
```

<a id="sym-1416314"></a>

## Chaos::FieldVectorForceUpdate

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/FieldSystemProxyHelper.h, строка 711 · function

```
void Chaos::FieldVectorForceUpdate(Chaos::FPBDRigidsSolver * RigidSolver,const FFieldSystemCommand & FieldCommand,TArray<Chaos::FGeometryParticleHandle * > & ParticleHandles,FFieldContext & FieldContext,TArray<FVector> & FinalResults)
```

AST · строки 711–754

```
714 Объявляет — TFieldArrayView<FVector> ResultsView(FinalResults, 0, FinalResults.Num());
716 Вызывает static_cast<const FFieldNode<FVector>*>(FieldCommand.RootNode.Get())->Evaluate(FieldContext, ResultsView)
718 Если (FieldCommand.PhysicsType == EFieldPhysicsType::Field_LinearForce)
720   Вызывает SCOPE_CYCLE_COUNTER(STAT_ForceUpdateField_LinearForce)
722   Перебор — for (const FFieldContextIndex& Index : FieldContext.GetEvaluatedSamples())
724     Объявляет — Chaos::FPBDRigidParticleHandle* RigidHandle = ParticleHandles[Index.Sample]->CastToRigidParticle();
725     Если (RigidHandle && !RigidHandle->Disabled() && (RigidHandle->ObjectState() == Chaos::EObjectStateType::Dynamic || RigidHandle->ObjectState() == Chaos::EObjectStateType::Sleeping))
727       Если (RigidHandle->Sleeping())
729         Вызывает RigidHandle->SetObjectStateLowLevel(Chaos::EObjectStateType::Dynamic)
731       Вызывает RigidHandle->AddForce(ResultsView[Index.Result])
736 Иначе
736   Если (FieldCommand.PhysicsType == EFieldPhysicsType::Field_AngularTorque)
738     Вызывает SCOPE_CYCLE_COUNTER(STAT_ForceUpdateField_AngularTorque)
740     Перебор — for (const FFieldContextIndex& Index : FieldContext.GetEvaluatedSamples())
742       Объявляет — Chaos::FPBDRigidParticleHandle* RigidHandle = ParticleHandles[Index.Sample]->CastToRigidParticle();
743       Если (RigidHandle && (RigidHandle->ObjectState() == Chaos::EObjectStateType::Dynamic || RigidHandle->ObjectState() == Chaos::EObjectStateType::Sleeping))
745         Если (RigidHandle->Sleeping())
747           Вызывает RigidHandle->SetObjectStateLowLevel(Chaos::EObjectStateType::Dynamic)
749         Вызывает RigidHandle->AddTorque(ResultsView[Index.Result])
```

<a id="sym-1416315"></a>

## IsParameterFieldValid

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/FieldSystemProxyHelper.h, строка 757 · function

```
bool IsParameterFieldValid(const FFieldSystemCommand & FieldCommand)
```

AST · строки 757–781

```
759 Если (FieldCommand.RootNode->Type() == FFieldNodeBase::EFieldType::EField_Int32)
761   Возвращает (FieldCommand.PhysicsType == EFieldPhysicsType::Field_DynamicState) || (FieldCommand.PhysicsType == EFieldPhysicsType::Field_ActivateDisabled) || (FieldCommand.PhysicsType == EFieldPhysicsType::Field_CollisionGroup)
766 Иначе
766   Если (FieldCommand.RootNode->Type() == FFieldNodeBase::EFieldType::EField_Float)
768     Возвращает (FieldCommand.PhysicsType == EFieldPhysicsType::Field_ExternalClusterStrain) || (FieldCommand.PhysicsType == EFieldPhysicsType::Field_Kill) || (FieldCommand.PhysicsType == EFieldPhysicsType::Field_SleepingThreshold) || (FieldCommand.PhysicsType == EFieldPhysicsType::Field_DisableThreshold) || (FieldCommand.PhysicsType == EFieldPhysicsType::Field_InternalClusterStrain)
774   Иначе
774     Если (FieldCommand.RootNode->Type() == FFieldNodeBase::EFieldType::EField_FVector)
776       Возвращает (FieldCommand.PhysicsType == EFieldPhysicsType::Field_LinearVelocity) || (FieldCommand.PhysicsType == EFieldPhysicsType::Field_AngularVelociy) || (FieldCommand.PhysicsType == EFieldPhysicsType::Field_LinearImpulse)
780 Возвращает false
```

<a id="sym-1416316"></a>

## IsForceFieldValid

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/FieldSystemProxyHelper.h, строка 783 · function

```
bool IsForceFieldValid(const FFieldSystemCommand & FieldCommand)
```

AST · строки 783–791

```
785 Если (FieldCommand.RootNode->Type() == FFieldNodeBase::EFieldType::EField_FVector)
787   Возвращает (FieldCommand.PhysicsType == EFieldPhysicsType::Field_LinearForce) || (FieldCommand.PhysicsType == EFieldPhysicsType::Field_AngularTorque)
790 Возвращает false
```

<a id="sym-1416317"></a>

## FGeometryCollectionItemIndex::CreateInternalClusterItemIndex

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 43 · function

```
FGeometryCollectionItemIndex FGeometryCollectionItemIndex::CreateInternalClusterItemIndex(int32 ClusterUniqueIdx)
```

Возвращает результат FGeometryCollectionItemIndex с аргументами ClusterUniqueIdx, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает FGeometryCollectionItemIndex(ClusterUniqueIdx, true)
```

<a id="sym-1416318"></a>

## FGeometryCollectionItemIndex::CreateTransformItemIndex

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 48 · function

```
FGeometryCollectionItemIndex FGeometryCollectionItemIndex::CreateTransformItemIndex(int32 TransformIndex)
```

Возвращает результат FGeometryCollectionItemIndex с аргументами TransformIndex, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает FGeometryCollectionItemIndex(TransformIndex, false)
```

<a id="sym-1416319"></a>

## FGeometryCollectionItemIndex::CreateFromExistingItemIndex

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 53 · function

```
FGeometryCollectionItemIndex FGeometryCollectionItemIndex::CreateFromExistingItemIndex(int32 ItemIndex)
```

AST · строки 53–58

```
55 Объявляет — FGeometryCollectionItemIndex Result(INDEX_NONE, false);
56 Записывает в Result.ItemIndex значение ItemIndex
57 Возвращает Result
```

<a id="sym-1416320"></a>

## FGeometryCollectionItemIndex::CreateInvalidItemIndex

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 60 · function

```
FGeometryCollectionItemIndex FGeometryCollectionItemIndex::CreateInvalidItemIndex()
```

Возвращает результат FGeometryCollectionItemIndex с аргументами INDEX_NONE, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–63

```
62 Возвращает FGeometryCollectionItemIndex(INDEX_NONE, false)
```

<a id="sym-1416321"></a>

## FGeometryCollectionItemIndex::FGeometryCollectionItemIndex

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 66 · function

```
FGeometryCollectionItemIndex::FGeometryCollectionItemIndex(const FGeometryCollectionItemIndex & Other)
```

AST · строки 66–68

```
67 Инициализирует — : ItemIndex(Other.ItemIndex)
68 Пустое тело функции.
```

<a id="sym-1416322"></a>

## FGeometryCollectionItemIndex::IsInternalCluster

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 70 · function

```
bool FGeometryCollectionItemIndex::IsInternalCluster() const
```

Результат определяет оператор < для левого операнда ItemIndex и правого операнда INDEX_NONE.

AST · строки 70–73

```
72 Возвращает ItemIndex < INDEX_NONE
```

<a id="sym-1416323"></a>

## FGeometryCollectionItemIndex::GetInternalClusterIndex

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 75 · function

```
int32 FGeometryCollectionItemIndex::GetInternalClusterIndex() const
```

AST · строки 75–79

```
77 Вызывает check(IsInternalCluster())
78 Возвращает (ItemIndex - InternalClusterBaseIndex)
```

<a id="sym-1416324"></a>

## FGeometryCollectionItemIndex::GetTransformIndex

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 81 · function

```
int32 FGeometryCollectionItemIndex::GetTransformIndex() const
```

AST · строки 81–85

```
83 Вызывает check(!IsInternalCluster())
84 Возвращает ItemIndex
```

<a id="sym-1416325"></a>

## FGeometryCollectionItemIndex::IsValid

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 87 · function

```
bool FGeometryCollectionItemIndex::IsValid() const
```

Результат определяет оператор != для левого операнда ItemIndex и правого операнда INDEX_NONE.

AST · строки 87–90

```
89 Возвращает ItemIndex != INDEX_NONE
```

<a id="sym-1416326"></a>

## FGeometryCollectionItemIndex::GetItemIndex

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 92 · function

```
int32 FGeometryCollectionItemIndex::GetItemIndex() const
```

AST · строки 92–95

```
94 Возвращает ItemIndex
```

<a id="sym-1416327"></a>

## FGeometryCollectionItemIndex::operator ==

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 97 · function

```
bool FGeometryCollectionItemIndex::operator ==(const FGeometryCollectionItemIndex & Other) const
```

Результат определяет оператор == для левого операнда ItemIndex и правого операнда Other.ItemIndex.

AST · строки 97–100

```
99 Возвращает ItemIndex == Other.ItemIndex
```

<a id="sym-1416328"></a>

## FGeometryCollectionItemIndex::FGeometryCollectionItemIndex

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 105 · function

```
FGeometryCollectionItemIndex::FGeometryCollectionItemIndex(int32 Index,bool bInternalCluster)
```

AST · строки 105–112

```
106 Инициализирует — : ItemIndex(INDEX_NONE)
108 Если (Index > INDEX_NONE)
110   Записывает в ItemIndex значение Index + (bInternalCluster? InternalClusterBaseIndex: 0)
```

<a id="sym-1416329"></a>

## FStubGeometryCollectionData::FStubGeometryCollectionData

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 122 · function

```
FStubGeometryCollectionData::FStubGeometryCollectionData(const FGeometryCollectionResults * DataIn=nullptr)
```

AST · строки 122–125

```
123 Инициализирует — : Base(Chaos::EParticleType::GeometryCollection) , Data(DataIn)
125 Пустое тело функции.
```

<a id="sym-1416330"></a>

## FStubGeometryCollectionData::Reset

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 127 · function

```
void FStubGeometryCollectionData::Reset()
```

Передаёт управление Base::Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 127–130

```
129 Вызывает Base::Reset()
```

<a id="sym-1416331"></a>

## FStubGeometryCollectionData::GetStateData

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 132 · function

```
const FGeometryCollectionResults * FStubGeometryCollectionData::GetStateData() const
```

AST · строки 132–132

```
132 Возвращает Data
```

<a id="sym-1416332"></a>

## FGeometryCollectionPhysicsProxy::FGeometryCollectionPhysicsProxy

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 154 · prototype

```
FGeometryCollectionPhysicsProxy::FGeometryCollectionPhysicsProxy()
```

Явное объявление · строки 154–154

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1416333"></a>

## FGeometryCollectionPhysicsProxy::FGeometryCollectionPhysicsProxy

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 163 · prototype

```
FGeometryCollectionPhysicsProxy::FGeometryCollectionPhysicsProxy(UObject * InOwner,FGeometryDynamicCollection & GameThreadCollection,const FSimulationParameters & SimulationParameters,FCollisionFilterData InSimFilter,FCollisionFilterData InQueryFilter,FGuid InCollectorGuid=FGuid::NewGuid (),const Chaos::EMultiBufferMode BufferMode=Chaos::EMultiBufferMode::TripleGuarded)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400783)

Комментарий исходника

```
\p InOwner
\p InDynamicCollection game thread owned geometry collection.
\p InInitFunc callback invoked from \c Initialize().
\p InCacheSyncFunc callback invoked from \c PullFromPhysicsState().
\p InFinalSyncFunc callback invoked from \c SyncBeforeDestory().
```

<a id="sym-1416334"></a>

## FGeometryCollectionPhysicsProxy::FGeometryCollectionPhysicsProxy

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 173 · prototype

```
FGeometryCollectionPhysicsProxy::FGeometryCollectionPhysicsProxy(UObject * InOwner,TSharedRef<FGeometryDynamicCollection> GameThreadCollection,const FSimulationParameters & SimulationParameters,FCollisionFilterData InSimFilter,FCollisionFilterData InQueryFilter,FGuid InCollectorGuid=FGuid::NewGuid (),const Chaos::EMultiBufferMode BufferMode=Chaos::EMultiBufferMode::TripleGuarded)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400784)

<a id="sym-1416335"></a>

## FGeometryCollectionPhysicsProxy::FGeometryCollectionPhysicsProxy

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 182 · prototype

```
FGeometryCollectionPhysicsProxy::FGeometryCollectionPhysicsProxy(UObject * InOwner,TSharedRef<FGeometryDynamicCollection> GameThreadCollection,const FSimulationParameters & SimulationParameters,const Chaos::Filter::FShapeFilterData & InShapeFilterData,const Chaos::Filter::FInstanceData & InShapeInstanceData,FGuid InCollectorGuid=FGuid::NewGuid (),const Chaos::EMultiBufferMode BufferMode=Chaos::EMultiBufferMode::TripleGuarded)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400785)

<a id="sym-1416336"></a>

## FGeometryCollectionPhysicsProxy::~FGeometryCollectionPhysicsProxy

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 191 · prototype

```
FGeometryCollectionPhysicsProxy::~FGeometryCollectionPhysicsProxy()
```

[Разбор связанной реализации](symbols-1401.md#sym-1400786)

<a id="sym-1416337"></a>

## FGeometryCollectionPhysicsProxy::Initialize

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 197 · prototype

```
void FGeometryCollectionPhysicsProxy::Initialize(Chaos::FPBDRigidsEvolutionBase * Evolution)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400791)

Комментарий исходника

```
Construct \c PTDynamicCollection, copying attributes from the game thread, 
and prepare for simulation.
```

<a id="sym-1416338"></a>

## FGeometryCollectionPhysicsProxy::Reset

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 198 · function

```
void FGeometryCollectionPhysicsProxy::Reset()
```

AST · строки 198–198

```
198 Пустое тело функции.
```

<a id="sym-1416339"></a>

## FGeometryCollectionPhysicsProxy::IsInitializedOnPhysicsThread

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 200 · function

```
bool FGeometryCollectionPhysicsProxy::IsInitializedOnPhysicsThread() const
```

AST · строки 200–200

```
200 Возвращает bIsInitializedOnPhysicsThread
```

<a id="sym-1416340"></a>

## FGeometryCollectionPhysicsProxy::InitializeBodiesPT

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 207 · prototype

```
void FGeometryCollectionPhysicsProxy::InitializeBodiesPT(Chaos::FPBDRigidsSolver * RigidsSolver,typename Chaos::FPBDRigidsSolver::FParticlesType & Particles)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400802)

Комментарий исходника

```
Finish initialization on the physics thread. 

Called by solver command registered by \c FPBDRigidsSolver::RegisterObject().
```

<a id="sym-1416341"></a>

## FGeometryCollectionPhysicsProxy::InitializeDynamicCollection

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 212 · prototype

```
void FGeometryCollectionPhysicsProxy::InitializeDynamicCollection(FGeometryDynamicCollection & DynamicCollection,const FGeometryCollection & RestCollection,const FSimulationParameters & Params)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400796)

<a id="sym-1416342"></a>

## FGeometryCollectionPhysicsProxy::IsSimulating

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 215 · function

```
bool FGeometryCollectionPhysicsProxy::IsSimulating() const
```

AST · строки 215–215

```
215 Возвращает Parameters.Simulating
```

<a id="sym-1416343"></a>

## FGeometryCollectionPhysicsProxy::NewData

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 223 · function

```
Chaos::FParticleData * FGeometryCollectionPhysicsProxy::NewData()
```

AST · строки 223–223

```
223 Вызывает BufferGameState()
223 Возвращает nullptr
```

<a id="sym-1416344"></a>

## FGeometryCollectionPhysicsProxy::BufferGameState

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 224 · prototype

```
void FGeometryCollectionPhysicsProxy::BufferGameState()
```

[Разбор связанной реализации](symbols-1401.md#sym-1400881)

<a id="sym-1416345"></a>

## FGeometryCollectionPhysicsProxy::ClearAccumulatedData

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 227 · function

```
void FGeometryCollectionPhysicsProxy::ClearAccumulatedData()
```

AST · строки 227–227

```
227 Пустое тело функции.
```

<a id="sym-1416346"></a>

## FGeometryCollectionPhysicsProxy::BufferPhysicsResults_Internal

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 230 · prototype

```
void FGeometryCollectionPhysicsProxy::BufferPhysicsResults_Internal(Chaos::FPBDRigidsSolver * CurrentSolver,Chaos::FDirtyGeometryCollectionData & BufferData)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400939)

Комментарий исходника

```
Push PT state into the \c PhysToGameInterchange.
```

<a id="sym-1416347"></a>

## FGeometryCollectionPhysicsProxy::BufferPhysicsResults_External

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 233 · prototype

```
void FGeometryCollectionPhysicsProxy::BufferPhysicsResults_External(Chaos::FDirtyGeometryCollectionData & BufferData)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400934)

Комментарий исходника

```
Push GT state into the \c PhysToGameInterchange for async physics
```

<a id="sym-1416348"></a>

## FGeometryCollectionPhysicsProxy::PushStateOnGameThread

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 236 · prototype

```
void FGeometryCollectionPhysicsProxy::PushStateOnGameThread(Chaos::FPBDRigidsSolver * InSolver)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400928)

Комментарий исходника

```
Push data from the game thread to the physics thread
```

<a id="sym-1416349"></a>

## FGeometryCollectionPhysicsProxy::PushToPhysicsState

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 239 · prototype

```
void FGeometryCollectionPhysicsProxy::PushToPhysicsState()
```

[Разбор связанной реализации](symbols-1401.md#sym-1400929)

Комментарий исходника

```
apply the state changes on the physics thread
```

<a id="sym-1416350"></a>

## FGeometryCollectionPhysicsProxy::FlipBuffer

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 242 · prototype

```
void FGeometryCollectionPhysicsProxy::FlipBuffer()
```

[Разбор связанной реализации](symbols-1401.md#sym-1400940)

Комментарий исходника

```
Does nothing as \c BufferPhysicsResults() already did this.
```

<a id="sym-1416351"></a>

## FGeometryCollectionPhysicsProxy::PullFromPhysicsState

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 248 · prototype

```
bool FGeometryCollectionPhysicsProxy::PullFromPhysicsState(const Chaos::FDirtyGeometryCollectionData & BufferData,const int32 SolverSyncTimestamp,const Chaos::FDirtyGeometryCollectionData * NextPullData=nullptr,const Chaos::FRealSingle * Alpha=nullptr,const Chaos::FDirtyRigidParticleReplicationErrorData * Error=nullptr,const Chaos::FReal AsyncFixedTimeStep=0)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400951)

Комментарий исходника

```
Pulls data out of the PhysToGameInterchange and updates \c GTDynamicCollection. 
Called from FPhysScene_ChaosInterface::SyncBodies(), NOT the solver.
```

<a id="sym-1416352"></a>

## FGeometryCollectionPhysicsProxy::IsDirty

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 250 · function

```
bool FGeometryCollectionPhysicsProxy::IsDirty()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 250–250

```
250 Возвращает false
```

<a id="sym-1416353"></a>

## FGeometryCollectionPhysicsProxy::ConcreteType

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 252 · function

```
EPhysicsProxyType FGeometryCollectionPhysicsProxy::ConcreteType()
```

AST · строки 252–252

```
252 Возвращает EPhysicsProxyType::GeometryCollectionType
```

<a id="sym-1416354"></a>

## FGeometryCollectionPhysicsProxy::SyncBeforeDestroy

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 254 · prototype

```
void FGeometryCollectionPhysicsProxy::SyncBeforeDestroy()
```

[Разбор связанной реализации](symbols-1401.md#sym-1400880)

<a id="sym-1416355"></a>

## FGeometryCollectionPhysicsProxy::OnRemoveFromSolver

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 255 · prototype

```
void FGeometryCollectionPhysicsProxy::OnRemoveFromSolver(Chaos::FPBDRigidsSolver * RBDSolver)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400878)

<a id="sym-1416356"></a>

## FGeometryCollectionPhysicsProxy::OnRemoveFromScene

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 256 · prototype

```
void FGeometryCollectionPhysicsProxy::OnRemoveFromScene()
```

[Разбор связанной реализации](symbols-1401.md#sym-1400879)

<a id="sym-1416357"></a>

## FGeometryCollectionPhysicsProxy::OnUnregisteredFromSolver

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 257 · prototype

```
void FGeometryCollectionPhysicsProxy::OnUnregisteredFromSolver()
```

[Разбор связанной реализации](symbols-1401.md#sym-1400877)

<a id="sym-1416358"></a>

## FGeometryCollectionPhysicsProxy::SetCollisionParticlesPerObjectFraction

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 259 · function

```
void FGeometryCollectionPhysicsProxy::SetCollisionParticlesPerObjectFraction(float CollisionParticlesPerObjectFractionIn)
```

Выполняет присваивание CollisionParticlesPerObjectFraction из CollisionParticlesPerObjectFractionIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 259–260

```
260 Записывает в CollisionParticlesPerObjectFraction значение CollisionParticlesPerObjectFractionIn
```

<a id="sym-1416359"></a>

## FGeometryCollectionPhysicsProxy::GetSolverClusterHandles

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 263 · function

```
TArray<FClusterHandle * > & FGeometryCollectionPhysicsProxy::GetSolverClusterHandles()
```

Границы Ctags · строки 263–263

```
263 Возвращает SolverClusterHandles
```

<a id="sym-1416360"></a>

## FGeometryCollectionPhysicsProxy::GetSolverParticleHandles

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 266 · function

```
TArray<FClusterHandle * > & FGeometryCollectionPhysicsProxy::GetSolverParticleHandles()
```

Границы Ctags · строки 266–266

```
266 Возвращает SolverParticleHandles
```

<a id="sym-1416361"></a>

## FGeometryCollectionPhysicsProxy::GetSolverClusterHandle_Internal

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 268 · function

```
FClusterHandle * FGeometryCollectionPhysicsProxy::GetSolverClusterHandle_Internal(int32 Index) const
```

AST · строки 268–276

```
270 Объявляет — const int32 ParticleIndex = FromTransformToParticleIndex[Index];
271 Если (ParticleIndex != INDEX_NONE)
273   Возвращает SolverClusterHandles[ParticleIndex]
275 Возвращает nullptr
```

<a id="sym-1416362"></a>

## FGeometryCollectionPhysicsProxy::GetConsumerResultsGT

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 278 · function

```
const FGeometryCollectionResults * FGeometryCollectionPhysicsProxy::GetConsumerResultsGT() const
```

Возвращает результат PhysToGameInterchange.PeekConsumerBuffer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 278–279

```
279 Возвращает PhysToGameInterchange.PeekConsumerBuffer()
```

<a id="sym-1416363"></a>

## FGeometryCollectionPhysicsProxy::BufferFieldCommand_External

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 282 · prototype

```
void FGeometryCollectionPhysicsProxy::BufferFieldCommand_External(FFieldSystemCommand && Command)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400976)

Комментарий исходника

```
Enqueue a field \p Command to be processed by \c ProcessCommands() or \c FieldForcesUpdateCallback(). Game thread only
```

<a id="sym-1416364"></a>

## FGeometryCollectionPhysicsProxy::BufferCommand

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 285 · prototype

```
void FGeometryCollectionPhysicsProxy::BufferCommand(Chaos::FPBDRigidsSolver * RigidsSolver,const FFieldSystemCommand & Command)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400978)

<a id="sym-1416365"></a>

## FGeometryCollectionPhysicsProxy::BufferFieldCommand_Internal

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 288 · prototype

```
void FGeometryCollectionPhysicsProxy::BufferFieldCommand_Internal(Chaos::FPBDRigidsSolver * RigidsSolver,const FFieldSystemCommand & Command)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400979)

Комментарий исходника

```
Enqueue a field \p Command to be processed by \c ProcessCommands() or \c FieldForcesUpdateCallback(). Physics thread only
```

<a id="sym-1416366"></a>

## FGeometryCollectionPhysicsProxy::FieldForcesUpdateCallback

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 290 · prototype

```
void FGeometryCollectionPhysicsProxy::FieldForcesUpdateCallback(Chaos::FPBDRigidsSolver * RigidSolver)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400981)

<a id="sym-1416367"></a>

## FGeometryCollectionPhysicsProxy::FieldParameterUpdateCallback

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 292 · prototype

```
void FGeometryCollectionPhysicsProxy::FieldParameterUpdateCallback(Chaos::FPBDRigidsSolver * RigidSolver,const bool bUpdateViews=true)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400980)

<a id="sym-1416368"></a>

## FGeometryCollectionPhysicsProxy::NeedToInitializeSharedCollisionStructures

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 294 · prototype

```
bool FGeometryCollectionPhysicsProxy::NeedToInitializeSharedCollisionStructures(const FGeometryCollection & RestCollection)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400969)

<a id="sym-1416369"></a>

## FGeometryCollectionPhysicsProxy::InitializeSharedCollisionStructures

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 295 · prototype

```
void FGeometryCollectionPhysicsProxy::InitializeSharedCollisionStructures(Chaos::FErrorReporter & ErrorReporter,FGeometryCollection & RestCollection,const FSharedSimulationParameters & SharedParams)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400970)

<a id="sym-1416370"></a>

## FGeometryCollectionPhysicsProxy::UpdateKinematicBodiesCallback

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 297 · function

```
void FGeometryCollectionPhysicsProxy::UpdateKinematicBodiesCallback(const FParticlesType & InParticles,const float InDt,const float InTime,FKinematicProxy & InKinematicProxy)
```

AST · строки 297–297

```
297 Пустое тело функции.
```

<a id="sym-1416371"></a>

## FGeometryCollectionPhysicsProxy::StartFrameCallback

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 298 · function

```
void FGeometryCollectionPhysicsProxy::StartFrameCallback(const float InDt,const float InTime)
```

AST · строки 298–298

```
298 Пустое тело функции.
```

<a id="sym-1416372"></a>

## FGeometryCollectionPhysicsProxy::EndFrameCallback

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 299 · function

```
void FGeometryCollectionPhysicsProxy::EndFrameCallback(const float InDt)
```

AST · строки 299–299

```
299 Пустое тело функции.
```

<a id="sym-1416373"></a>

## FGeometryCollectionPhysicsProxy::BindParticleCallbackMapping

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 300 · function

```
void FGeometryCollectionPhysicsProxy::BindParticleCallbackMapping(Chaos::TArrayCollectionArray<PhysicsProxyWrapper> & PhysicsProxyReverseMap,Chaos::TArrayCollectionArray<int32> & ParticleIDReverseMap)
```

AST · строки 300–300

```
300 Пустое тело функции.
```

<a id="sym-1416374"></a>

## FGeometryCollectionPhysicsProxy::CreateRigidBodyCallback

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 301 · function

```
void FGeometryCollectionPhysicsProxy::CreateRigidBodyCallback(FParticlesType & InOutParticles)
```

AST · строки 301–301

```
301 Пустое тело функции.
```

<a id="sym-1416375"></a>

## FGeometryCollectionPhysicsProxy::DisableCollisionsCallback

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 302 · function

```
void FGeometryCollectionPhysicsProxy::DisableCollisionsCallback(TSet<TTuple<int32,int32>> & InPairs)
```

AST · строки 302–302

```
302 Пустое тело функции.
```

<a id="sym-1416376"></a>

## FGeometryCollectionPhysicsProxy::AddForceCallback

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 303 · function

```
void FGeometryCollectionPhysicsProxy::AddForceCallback(FParticlesType & InParticles,const float InDt,const int32 InIndex)
```

AST · строки 303–303

```
303 Пустое тело функции.
```

<a id="sym-1416377"></a>

## FGeometryCollectionPhysicsProxy::IsGTCollectionDirty

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 305 · function

```
bool FGeometryCollectionPhysicsProxy::IsGTCollectionDirty() const
```

Возвращает результат GameThreadCollection.IsDirty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 305–305

```
305 Возвращает GameThreadCollection.IsDirty()
```

<a id="sym-1416378"></a>

## FGeometryCollectionPhysicsProxy::SetWorldTransform_External

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 308 · prototype

```
void FGeometryCollectionPhysicsProxy::SetWorldTransform_External(const FTransform & WorldTransform)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400884)

Комментарий исходника

```
set the world transform ( this needs to be called on the game thread )
```

<a id="sym-1416379"></a>

## FGeometryCollectionPhysicsProxy::UpdateWorldTransformCaches_External

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 313 · prototype

```
void FGeometryCollectionPhysicsProxy::UpdateWorldTransformCaches_External(const FTransform & WorldTransform)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400882)

Комментарий исходника

```
Update cached world transforms (GT side, and mirror Parameters.WorldTransform on PT)
without dispatching kinematic targets or cluster-union updates.
Use when the component moves on the game thread but the simulation must not be perturbed.
```

<a id="sym-1416380"></a>

## FGeometryCollectionPhysicsProxy::GetPreviousWorldTransform_External

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 315 · function

```
const FTransform & FGeometryCollectionPhysicsProxy::GetPreviousWorldTransform_External() const
```

Границы Ctags · строки 315–315

```
315 Возвращает PreviousWorldTransform_External
```

<a id="sym-1416381"></a>

## FGeometryCollectionPhysicsProxy::GetWorldTransform_External

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 316 · function

```
const FTransform & FGeometryCollectionPhysicsProxy::GetWorldTransform_External()
```

Границы Ctags · строки 316–316

```
316 Возвращает WorldTransform_External
```

<a id="sym-1416382"></a>

## FGeometryCollectionPhysicsProxy::SetUseStaticMeshCollisionForTraces_External

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 320 · prototype

```
void FGeometryCollectionPhysicsProxy::SetUseStaticMeshCollisionForTraces_External(bool bInUseStaticMeshCollisionForTraces)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400888)

Комментарий исходника

```
todo(chaos): Remove this and move to a cook time approach of the SM data based on the GC property
Set whether the GC should be using collision from the Static Mesh or the GC itself for game thread traces ( this needs to be called on the game thread )
```

<a id="sym-1416383"></a>

## FGeometryCollectionPhysicsProxy::GetParticles

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 323 · function

```
const TArray<FClusterHandle * > FGeometryCollectionPhysicsProxy::GetParticles() const
```

AST · строки 323–326

```
325 Возвращает SolverParticleHandles
```

<a id="sym-1416384"></a>

## FGeometryCollectionPhysicsProxy::GetUnorderedParticles_Internal

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 328 · function

```
const TArray<FClusterHandle * > FGeometryCollectionPhysicsProxy::GetUnorderedParticles_Internal() const
```

AST · строки 328–331

```
330 Возвращает SolverParticleHandles
```

<a id="sym-1416385"></a>

## FGeometryCollectionPhysicsProxy::GetParticle_Internal

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 333 · function

```
FClusterHandle * FGeometryCollectionPhysicsProxy::GetParticle_Internal(int32 Index) const
```

AST · строки 333–344

```
335 Если (FromTransformToParticleIndex.IsValidIndex(Index))
337   Объявляет — const int32 ParticleIndex = FromTransformToParticleIndex[Index];
338   Если (SolverParticleHandles.IsValidIndex(ParticleIndex))
340     Возвращает SolverParticleHandles[ParticleIndex]
343 Возвращает nullptr
```

<a id="sym-1416386"></a>

## FGeometryCollectionPhysicsProxy::GetSimParameters

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 346 · function

```
const FSimulationParameters & FGeometryCollectionPhysicsProxy::GetSimParameters() const
```

Границы Ctags · строки 346–349

```
348 Возвращает Parameters
```

<a id="sym-1416387"></a>

## FGeometryCollectionPhysicsProxy::GetSimParameters

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 351 · function

```
FSimulationParameters & FGeometryCollectionPhysicsProxy::GetSimParameters()
```

Границы Ctags · строки 351–354

```
353 Возвращает Parameters
```

<a id="sym-1416388"></a>

## FGeometryCollectionPhysicsProxy::GetPhysicsCollection

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 356 · function

```
FGeometryDynamicCollection & FGeometryCollectionPhysicsProxy::GetPhysicsCollection()
```

Границы Ctags · строки 356–359

```
358 Возвращает PhysicsThreadCollection
```

<a id="sym-1416389"></a>

## FGeometryCollectionPhysicsProxy::GetExternalCollection

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 361 · function

```
FGeometryDynamicCollection & FGeometryCollectionPhysicsProxy::GetExternalCollection()
```

Границы Ctags · строки 361–364

```
363 Возвращает GameThreadCollection
```

<a id="sym-1416390"></a>

## FGeometryCollectionPhysicsProxy::GetExternalParticles

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 367 · function

```
TArray<TUniquePtr<FParticle>> & FGeometryCollectionPhysicsProxy::GetExternalParticles()
```

Границы Ctags · строки 367–370

```
369 Возвращает GTParticles
```

<a id="sym-1416391"></a>

## FGeometryCollectionPhysicsProxy::GetUnorderedParticles_External

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 372 · function

```
TArray<TUniquePtr<FParticle>> & FGeometryCollectionPhysicsProxy::GetUnorderedParticles_External()
```

Границы Ctags · строки 372–375

```
374 Возвращает GTParticles
```

<a id="sym-1416392"></a>

## FGeometryCollectionPhysicsProxy::GetParticleByIndex_External

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 377 · prototype

```
FParticle * FGeometryCollectionPhysicsProxy::GetParticleByIndex_External(int32 Index)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400986)

<a id="sym-1416393"></a>

## FGeometryCollectionPhysicsProxy::GetParticleByIndex_External

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 378 · prototype

```
const FParticle * FGeometryCollectionPhysicsProxy::GetParticleByIndex_External(int32 Index) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 383](symbols-1417.md#sym-1416396) · [строка 384](symbols-1417.md#sym-1416397)

<a id="sym-1416394"></a>

## FGeometryCollectionPhysicsProxy::GetParticleByIndex_Internal

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 380 · prototype

```
FParticleHandle * FGeometryCollectionPhysicsProxy::GetParticleByIndex_Internal(int32 Index)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400988)

<a id="sym-1416395"></a>

## FGeometryCollectionPhysicsProxy::GetParticleByIndex_Internal

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 381 · prototype

```
const FParticleHandle * FGeometryCollectionPhysicsProxy::GetParticleByIndex_Internal(int32 Index) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 386](symbols-1417.md#sym-1416398) · [строка 387](symbols-1417.md#sym-1416399)

<a id="sym-1416396"></a>

## FGeometryCollectionPhysicsProxy::GetInitialRootParticle_External

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 383 · function

```
FParticle * FGeometryCollectionPhysicsProxy::GetInitialRootParticle_External()
```

Возвращает результат GetParticleByIndex_External с аргументами Parameters.InitialRootIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 383–383

```
383 Возвращает GetParticleByIndex_External(Parameters.InitialRootIndex)
```

<a id="sym-1416397"></a>

## FGeometryCollectionPhysicsProxy::GetInitialRootParticle_External

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 384 · function

```
const FParticle * FGeometryCollectionPhysicsProxy::GetInitialRootParticle_External() const
```

Возвращает результат GetParticleByIndex_External с аргументами Parameters.InitialRootIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 384–384

```
384 Возвращает GetParticleByIndex_External(Parameters.InitialRootIndex)
```

<a id="sym-1416398"></a>

## FGeometryCollectionPhysicsProxy::GetInitialRootParticle_Internal

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 386 · function

```
FParticleHandle * FGeometryCollectionPhysicsProxy::GetInitialRootParticle_Internal()
```

Возвращает результат GetParticleByIndex_Internal с аргументами Parameters.InitialRootIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 386–386

```
386 Возвращает GetParticleByIndex_Internal(Parameters.InitialRootIndex)
```

<a id="sym-1416399"></a>

## FGeometryCollectionPhysicsProxy::GetInitialRootParticle_Internal

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 387 · function

```
const FParticleHandle * FGeometryCollectionPhysicsProxy::GetInitialRootParticle_Internal() const
```

Возвращает результат GetParticleByIndex_Internal с аргументами Parameters.InitialRootIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 387–387

```
387 Возвращает GetParticleByIndex_Internal(Parameters.InitialRootIndex)
```

<a id="sym-1416400"></a>

## FGeometryCollectionPhysicsProxy::GetRelevantParticleHandles

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 392 · prototype

```
void FGeometryCollectionPhysicsProxy::GetRelevantParticleHandles(TArray<Chaos::TGeometryParticleHandle<Chaos::FReal,3> * > & Handles,const Chaos::FPBDRigidsSolver * RigidSolver,EFieldResolutionType ResolutionType)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400817)

Комментарий исходника

```
* Get all the geometry collection particle handles based on the processing resolution
```

<a id="sym-1416401"></a>

## FGeometryCollectionPhysicsProxy::GetFilteredParticleHandles

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 400 · prototype

```
void FGeometryCollectionPhysicsProxy::GetFilteredParticleHandles(TArray<Chaos::TGeometryParticleHandle<Chaos::FReal,3> * > & Handles,const Chaos::FPBDRigidsSolver * RigidSolver,const EFieldFilterType FilterType,const EFieldObjectType ObjectType)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400816)

Комментарий исходника

```
Get all the geometry collection particle handles filtered by object state
```

<a id="sym-1416402"></a>

## FGeometryCollectionPhysicsProxy::GetHandleUnsafe

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 407 · function

```
void * FGeometryCollectionPhysicsProxy::GetHandleUnsafe() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 407–407

```
407 Возвращает nullptr
```

<a id="sym-1416403"></a>

## FGeometryCollectionPhysicsProxy::GetTransformGroupIndexFromHandle

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 409 · function

```
int32 FGeometryCollectionPhysicsProxy::GetTransformGroupIndexFromHandle(const FParticleHandle * Handle) const
```

AST · строки 409–416

```
411 Если (const int32* TransformGroupIndex = HandleToTransformGroupIndex.Find(Handle))
413   Возвращает *TransformGroupIndex
415 Возвращает INDEX_NONE
```

<a id="sym-1416404"></a>

## FGeometryCollectionPhysicsProxy::GetTransformGroupIndicesFromHandles

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 418 · function

```
void FGeometryCollectionPhysicsProxy::GetTransformGroupIndicesFromHandles(const TArray<FParticleHandle * > Handles,TArray<int32> & IndicesOut) const
```

AST · строки 418–429

```
420 Вызывает IndicesOut.SetNumUninitialized(Handles.Num())
421 Цикл — for (int32 HandleIndex = 0; HandleIndex < Handles.Num(); ++HandleIndex)
423   Записывает в IndicesOut[HandleIndex] значение INDEX_NONE
424   Если (const int32* TransformGroupIndex = HandleToTransformGroupIndex.Find(Handles[HandleIndex]))
426     Записывает в IndicesOut[HandleIndex] значение (*TransformGroupIndex)
```

<a id="sym-1416405"></a>

## FGeometryCollectionPhysicsProxy::GetInternalClusterParentItemIndex_External

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 431 · function

```
FGeometryCollectionItemIndex FGeometryCollectionPhysicsProxy::GetInternalClusterParentItemIndex_External(int32 ChildTransformIndex) const
```

AST · строки 431–451

```
434 Если (FromTransformToParticleIndex.IsValidIndex(ChildTransformIndex))
436   Объявляет — const int32 ParticleIndex = FromTransformToParticleIndex[ChildTransformIndex];
438   Если (GTParticles.IsValidIndex(ParticleIndex))
440     Объявляет — const TUniquePtr<FParticle>& ChildGTParticle = GTParticles[ParticleIndex];
441     Если (const FGTParticleIndices* Indices = GTParticleToIndices.Find(ChildGTParticle.Get()))
443       Если (Indices->InternalClusterUniqueId != INDEX_NONE)
445         Возвращает FGeometryCollectionItemIndex::CreateInternalClusterItemIndex(Indices->InternalClusterUniqueId)
450 Возвращает FGeometryCollectionItemIndex::CreateInvalidItemIndex()
```

<a id="sym-1416406"></a>

## FGeometryCollectionPhysicsProxy::FindInternalClusterChildrenTransformIndices_External

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 453 · function

```
const TArray<int32> * FGeometryCollectionPhysicsProxy::FindInternalClusterChildrenTransformIndices_External(FGeometryCollectionItemIndex ItemIndex) const
```

AST · строки 453–460

```
455 Если (ensure(ItemIndex.IsInternalCluster()))
457   Возвращает InternalClusterUniqueIdxToChildrenTransformIndices.Find(ItemIndex.GetInternalClusterIndex())
459 Возвращает nullptr
```

<a id="sym-1416407"></a>

## FGeometryCollectionPhysicsProxy::GetItemIndexFromGTParticle_External

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 462 · function

```
FGeometryCollectionItemIndex FGeometryCollectionPhysicsProxy::GetItemIndexFromGTParticle_External(const FParticle * GTPParticle) const
```

AST · строки 462–478

```
465 Если (const FGTParticleIndices* Indices = GTParticleToIndices.Find(GTPParticle))
467   Если (Indices->InternalClusterUniqueId != INDEX_NONE)
469     Возвращает FGeometryCollectionItemIndex::CreateInternalClusterItemIndex(Indices->InternalClusterUniqueId)
472   Если (Indices->TransformGroupIndex != INDEX_NONE)
474     Возвращает FGeometryCollectionItemIndex::CreateTransformItemIndex(Indices->TransformGroupIndex)
477 Возвращает FGeometryCollectionItemIndex::CreateInvalidItemIndex()
```

<a id="sym-1416408"></a>

## FGeometryCollectionPhysicsProxy::GetItemIndexFromGTParticleNoInternalCluster_External

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 480 · function

```
FGeometryCollectionItemIndex FGeometryCollectionPhysicsProxy::GetItemIndexFromGTParticleNoInternalCluster_External(const FParticle * GTPParticle) const
```

AST · строки 480–490

```
482 Если (const FGTParticleIndices* Indices = GTParticleToIndices.Find(GTPParticle))
484   Если (Indices->TransformGroupIndex != INDEX_NONE)
486     Возвращает FGeometryCollectionItemIndex::CreateTransformItemIndex(Indices->TransformGroupIndex)
489 Возвращает FGeometryCollectionItemIndex::CreateInvalidItemIndex()
```

<a id="sym-1416409"></a>

## FGeometryCollectionPhysicsProxy::GetTransformName_External

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 492 · prototype

```
FName FGeometryCollectionPhysicsProxy::GetTransformName_External(FGeometryCollectionItemIndex ItemIndex) const
```

[Разбор связанной реализации](symbols-1401.md#sym-1400818)

<a id="sym-1416410"></a>

## FGeometryCollectionPhysicsProxy::GetIsObjectDynamic

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 494 · function

```
bool FGeometryCollectionPhysicsProxy::GetIsObjectDynamic() const
```

AST · строки 494–494

```
494 Возвращает IsObjectDynamic
```

<a id="sym-1416411"></a>

## FGeometryCollectionPhysicsProxy::DisableParticles_External

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 496 · prototype

```
void FGeometryCollectionPhysicsProxy::DisableParticles_External(TArray<int32> && TransformGroupIndices)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400819)

<a id="sym-1416412"></a>

## FGeometryCollectionPhysicsProxy::ApplyForceAt_External

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 498 · prototype

```
void FGeometryCollectionPhysicsProxy::ApplyForceAt_External(FVector Force,FVector WorldLocation)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400821)

<a id="sym-1416413"></a>

## FGeometryCollectionPhysicsProxy::ApplyImpulseAt_External

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 499 · prototype

```
void FGeometryCollectionPhysicsProxy::ApplyImpulseAt_External(FVector Force,FVector WorldLocation)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400823)

<a id="sym-1416414"></a>

## FGeometryCollectionPhysicsProxy::BreakClusters_External

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 500 · prototype

```
void FGeometryCollectionPhysicsProxy::BreakClusters_External(TArray<FGeometryCollectionItemIndex> && ItemIndices)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400825)

<a id="sym-1416415"></a>

## FGeometryCollectionPhysicsProxy::BreakActiveClusters_External

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 501 · prototype

```
void FGeometryCollectionPhysicsProxy::BreakActiveClusters_External()
```

[Разбор связанной реализации](symbols-1401.md#sym-1400827)

<a id="sym-1416416"></a>

## FGeometryCollectionPhysicsProxy::SetAnchoredByIndex_External

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 502 · prototype

```
void FGeometryCollectionPhysicsProxy::SetAnchoredByIndex_External(int32 Index,bool bAnchored)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400831)

<a id="sym-1416417"></a>

## FGeometryCollectionPhysicsProxy::SetAnchoredByTransformedBox_External

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 503 · prototype

```
void FGeometryCollectionPhysicsProxy::SetAnchoredByTransformedBox_External(const FBox & Box,const FTransform & Transform,bool bAnchored,int32 MaxLevel=INDEX_NONE)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400833)

<a id="sym-1416418"></a>

## FGeometryCollectionPhysicsProxy::RemoveAllAnchors_External

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 504 · prototype

```
void FGeometryCollectionPhysicsProxy::RemoveAllAnchors_External()
```

[Разбор связанной реализации](symbols-1401.md#sym-1400835)

<a id="sym-1416419"></a>

## FGeometryCollectionPhysicsProxy::ApplyExternalStrain_External

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 505 · prototype

```
void FGeometryCollectionPhysicsProxy::ApplyExternalStrain_External(FGeometryCollectionItemIndex ItemIndex,const FVector & WorldLocation,float Radius,int32 PropagationDepth,float PropagationFactor,float StrainValue)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400838)

<a id="sym-1416420"></a>

## FGeometryCollectionPhysicsProxy::ApplyInternalStrain_External

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 506 · prototype

```
void FGeometryCollectionPhysicsProxy::ApplyInternalStrain_External(FGeometryCollectionItemIndex ItemIndex,const FVector & WorldLocation,float Radius,int32 PropagationDepth,float PropagationFactor,float StrainValue)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400841)

<a id="sym-1416421"></a>

## FGeometryCollectionPhysicsProxy::ApplyBreakingLinearVelocity_External

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 507 · prototype

```
void FGeometryCollectionPhysicsProxy::ApplyBreakingLinearVelocity_External(FGeometryCollectionItemIndex ItemIndex,const FVector & LinearVelocity)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400845)

<a id="sym-1416422"></a>

## FGeometryCollectionPhysicsProxy::ApplyBreakingAngularVelocity_External

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 508 · prototype

```
void FGeometryCollectionPhysicsProxy::ApplyBreakingAngularVelocity_External(FGeometryCollectionItemIndex ItemIndex,const FVector & AngularVelocity)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400848)

<a id="sym-1416423"></a>

## FGeometryCollectionPhysicsProxy::ApplyLinearVelocity_External

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 509 · prototype

```
void FGeometryCollectionPhysicsProxy::ApplyLinearVelocity_External(FGeometryCollectionItemIndex ItemIndex,const FVector & LinearVelocity)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400851)

<a id="sym-1416424"></a>

## FGeometryCollectionPhysicsProxy::ApplyAngularVelocity_External

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 510 · prototype

```
void FGeometryCollectionPhysicsProxy::ApplyAngularVelocity_External(FGeometryCollectionItemIndex ItemIndex,const FVector & AngularVelocity)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400853)

<a id="sym-1416425"></a>

## FGeometryCollectionPhysicsProxy::SetLinearDamping_External

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 511 · prototype

```
void FGeometryCollectionPhysicsProxy::SetLinearDamping_External(float InDamping)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400916)

<a id="sym-1416426"></a>

## FGeometryCollectionPhysicsProxy::SetLinearDampingPerTransform_External

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 512 · prototype

```
void FGeometryCollectionPhysicsProxy::SetLinearDampingPerTransform_External(const TArray<int32> & TransformIndices,float InDamping)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400919)

<a id="sym-1416427"></a>

## FGeometryCollectionPhysicsProxy::SetAngularDamping_External

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 513 · prototype

```
void FGeometryCollectionPhysicsProxy::SetAngularDamping_External(float InDamping)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400922)

<a id="sym-1416428"></a>

## FGeometryCollectionPhysicsProxy::SetAngularDampingPerTransform_External

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 514 · prototype

```
void FGeometryCollectionPhysicsProxy::SetAngularDampingPerTransform_External(const TArray<int32> & TransformIndices,float InDamping)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400925)

<a id="sym-1416429"></a>

## FGeometryCollectionPhysicsProxy::SetProxyDirty_External

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 516 · prototype

```
void FGeometryCollectionPhysicsProxy::SetProxyDirty_External()
```

[Разбор связанной реализации](symbols-1401.md#sym-1400855)

<a id="sym-1416430"></a>

## FGeometryCollectionPhysicsProxy::SetEnableDamageFromCollision_External

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 518 · prototype

```
void FGeometryCollectionPhysicsProxy::SetEnableDamageFromCollision_External(bool bEnable)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400856)

<a id="sym-1416431"></a>

## FGeometryCollectionPhysicsProxy::SetNotifyBreakings_External

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 519 · prototype

```
void FGeometryCollectionPhysicsProxy::SetNotifyBreakings_External(bool bNotify)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400858)

<a id="sym-1416432"></a>

## FGeometryCollectionPhysicsProxy::SetNotifyRemovals_External

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 520 · prototype

```
void FGeometryCollectionPhysicsProxy::SetNotifyRemovals_External(bool bNotify)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400862)

<a id="sym-1416433"></a>

## FGeometryCollectionPhysicsProxy::SetNotifyCrumblings_External

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 521 · prototype

```
void FGeometryCollectionPhysicsProxy::SetNotifyCrumblings_External(bool bNotify,bool bIncludeChildren)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400863)

<a id="sym-1416434"></a>

## FGeometryCollectionPhysicsProxy::SetNotifyTrailings_External

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 522 · prototype

```
void FGeometryCollectionPhysicsProxy::SetNotifyTrailings_External(bool bNotify)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400860)

<a id="sym-1416435"></a>

## FGeometryCollectionPhysicsProxy::SetNotifyGlobalBreakings_External

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 524 · prototype

```
void FGeometryCollectionPhysicsProxy::SetNotifyGlobalBreakings_External(bool bNotify)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400865)

<a id="sym-1416436"></a>

## FGeometryCollectionPhysicsProxy::SetNotifyGlobalRemovals_External

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 525 · prototype

```
void FGeometryCollectionPhysicsProxy::SetNotifyGlobalRemovals_External(bool bNotify)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400867)

<a id="sym-1416437"></a>

## FGeometryCollectionPhysicsProxy::SetNotifyGlobalCrumblings_External

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 526 · prototype

```
void FGeometryCollectionPhysicsProxy::SetNotifyGlobalCrumblings_External(bool bNotify,bool bIncludeChildren)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400868)

<a id="sym-1416438"></a>

## FGeometryCollectionPhysicsProxy::SetNotifyGlobalTrailings_External

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 527 · prototype

```
void FGeometryCollectionPhysicsProxy::SetNotifyGlobalTrailings_External(bool bNotify)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400870)

<a id="sym-1416439"></a>

## FGeometryCollectionPhysicsProxy::ComputeMaterialBasedDamageThreshold_Internal

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 529 · prototype

```
float FGeometryCollectionPhysicsProxy::ComputeMaterialBasedDamageThreshold_Internal(Chaos::FPBDRigidClusteredParticleHandle & ClusteredParticle) const
```

[Разбор связанной реализации](symbols-1401.md#sym-1400810)

<a id="sym-1416440"></a>

## FGeometryCollectionPhysicsProxy::FlushDirtyParticles

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 531 · prototype

```
UE_INTERNAL void FGeometryCollectionPhysicsProxy::FlushDirtyParticles(Chaos::FPBDRigidsSolver & Solver)
```

Реализация для этой записи пока не установлена.

<a id="sym-1416441"></a>

## FGeometryCollectionPhysicsProxy::GetInterpolationData

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 533 · function

```
FProxyInterpolationBase * FGeometryCollectionPhysicsProxy::GetInterpolationData()
```

Возвращает результат InterpolationData.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 533–533

```
533 Возвращает InterpolationData.Get()
```

<a id="sym-1416442"></a>

## FGeometryCollectionPhysicsProxy::GetInterpolationData

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 534 · function

```
const FProxyInterpolationBase * FGeometryCollectionPhysicsProxy::GetInterpolationData() const
```

Возвращает результат InterpolationData.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 534–534

```
534 Возвращает InterpolationData.Get()
```

<a id="sym-1416443"></a>

## FGeometryCollectionPhysicsProxy::ResetInterpolationData

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 536 · function

```
void FGeometryCollectionPhysicsProxy::ResetInterpolationData()
```

Передаёт управление InterpolationData.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 536–539

```
538 Вызывает InterpolationData.Reset()
```

<a id="sym-1416444"></a>

## FGeometryCollectionPhysicsProxy::SetReplicationMode

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 548 · function

```
void FGeometryCollectionPhysicsProxy::SetReplicationMode(EReplicationMode Mode)
```

Выполняет присваивание ReplicationMode из Mode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 548–548

```
548 Записывает в ReplicationMode значение Mode
```

<a id="sym-1416445"></a>

## FGeometryCollectionPhysicsProxy::GetReplicationMode

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 549 · function

```
EReplicationMode FGeometryCollectionPhysicsProxy::GetReplicationMode() const
```

AST · строки 549–549

```
549 Возвращает ReplicationMode
```

<a id="sym-1416446"></a>

## FGeometryCollectionPhysicsProxy::UpdateFilterData_External

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 551 · prototype

```
void FGeometryCollectionPhysicsProxy::UpdateFilterData_External(const FCollisionFilterData & NewSimFilter,const FCollisionFilterData & NewQueryFilter)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400952)

<a id="sym-1416447"></a>

## FGeometryCollectionPhysicsProxy::UpdateFilterData_External

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 552 · prototype

```
void FGeometryCollectionPhysicsProxy::UpdateFilterData_External(const Chaos::Filter::FCombinedShapeFilterData & NewShapeFilter)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400953)

<a id="sym-1416448"></a>

## FGeometryCollectionPhysicsProxy::FParticleCollisionFilterData::FParticleCollisionFilterData

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 558 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FGeometryCollectionPhysicsProxy::FParticleCollisionFilterData::FParticleCollisionFilterData()
```

Явное объявление · строки 558–558

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1416449"></a>

## FGeometryCollectionPhysicsProxy::FParticleCollisionFilterData::FParticleCollisionFilterData

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 559 · prototype

```
FGeometryCollectionPhysicsProxy::FParticleCollisionFilterData::FParticleCollisionFilterData(const FParticleCollisionFilterData &)
```

Явное объявление · строки 559–559

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1416450"></a>

## FGeometryCollectionPhysicsProxy::FParticleCollisionFilterData::FParticleCollisionFilterData

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 560 · prototype

```
FGeometryCollectionPhysicsProxy::FParticleCollisionFilterData::FParticleCollisionFilterData(FParticleCollisionFilterData &&)
```

Явное объявление · строки 560–560

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1416451"></a>

## FGeometryCollectionPhysicsProxy::FParticleCollisionFilterData::operator =

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 562 · prototype

```
FParticleCollisionFilterData & FGeometryCollectionPhysicsProxy::FParticleCollisionFilterData::operator =(const FParticleCollisionFilterData &)
```

Явное объявление · строки 562–562

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1416452"></a>

## FGeometryCollectionPhysicsProxy::FParticleCollisionFilterData::operator =

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 563 · prototype

```
FParticleCollisionFilterData & FGeometryCollectionPhysicsProxy::FParticleCollisionFilterData::operator =(FParticleCollisionFilterData &&)
```

Явное объявление · строки 563–563

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1416453"></a>

## FGeometryCollectionPhysicsProxy::UpdatePerParticleFilterData_External

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 578 · prototype

```
void FGeometryCollectionPhysicsProxy::UpdatePerParticleFilterData_External(const TArray<FParticleCollisionFilterData> & Data)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400957)

<a id="sym-1416454"></a>

## FGeometryCollectionPhysicsProxy::SetDamageThresholds_External

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 580 · prototype

```
void FGeometryCollectionPhysicsProxy::SetDamageThresholds_External(const TArray<float> & DamageThresholds)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400889)

<a id="sym-1416455"></a>

## FGeometryCollectionPhysicsProxy::SetDamagePropagationData_External

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 581 · prototype

```
void FGeometryCollectionPhysicsProxy::SetDamagePropagationData_External(bool bEnabled,float BreakDamagePropagationFactor,float ShockDamagePropagationFactor)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400892)

<a id="sym-1416456"></a>

## FGeometryCollectionPhysicsProxy::SetDamageModel_External

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 582 · prototype

```
void FGeometryCollectionPhysicsProxy::SetDamageModel_External(EDamageModelTypeEnum DamageModel)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400895)

<a id="sym-1416457"></a>

## FGeometryCollectionPhysicsProxy::SetUseMaterialDamageModifiers_External

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 583 · prototype

```
void FGeometryCollectionPhysicsProxy::SetUseMaterialDamageModifiers_External(bool bUseMaterialDamageModifiers)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400898)

<a id="sym-1416458"></a>

## FGeometryCollectionPhysicsProxy::SetMaterialOverrideMassScaleMultiplier_External

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 584 · prototype

```
void FGeometryCollectionPhysicsProxy::SetMaterialOverrideMassScaleMultiplier_External(float InMultiplier)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400901)

<a id="sym-1416459"></a>

## FGeometryCollectionPhysicsProxy::SetEnableGravity_External

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 585 · prototype

```
void FGeometryCollectionPhysicsProxy::SetEnableGravity_External(bool EnableGravity_External)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400904)

<a id="sym-1416460"></a>

## FGeometryCollectionPhysicsProxy::SetGravityGroupIndex_External

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 586 · prototype

```
void FGeometryCollectionPhysicsProxy::SetGravityGroupIndex_External(int32 GravityGroupIndex)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400907)

<a id="sym-1416461"></a>

## FGeometryCollectionPhysicsProxy::SetOneWayInteractionLevel_External

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 587 · prototype

```
void FGeometryCollectionPhysicsProxy::SetOneWayInteractionLevel_External(int32 OneWayInteractionLevel)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400910)

<a id="sym-1416462"></a>

## FGeometryCollectionPhysicsProxy::SetPhysicsMaterial_External

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 588 · prototype

```
void FGeometryCollectionPhysicsProxy::SetPhysicsMaterial_External(const Chaos::FMaterialHandle & MaterialHandle)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400913)

<a id="sym-1416463"></a>

## FGeometryCollectionPhysicsProxy::CalculateAndSetLevel

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 595 · prototype

```
int32 FGeometryCollectionPhysicsProxy::CalculateAndSetLevel(int32 TransformGroupIdx,const TManagedArray<int32> & Parent,TManagedArray<int32> & Levels)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400876)

Комментарий исходника

```
Traverses the parents of TransformGroupIdx counting number of levels,
and sets levels array value for TransformGroupIdx and its parents if not yet initialized.
If level is already set, retrieve stored level.
Uninitialized level array should be correct size and defaulted to zeros.
```

<a id="sym-1416464"></a>

## FGeometryCollectionPhysicsProxy::SetPostPhysicsSyncCallback

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 597 · function

```
void FGeometryCollectionPhysicsProxy::SetPostPhysicsSyncCallback(TFunction<void ()> Callback)
```

Выполняет присваивание PostPhysicsSyncCallback из Callback. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 597–600

```
599 Записывает в PostPhysicsSyncCallback значение Callback
```

<a id="sym-1416465"></a>

## FGeometryCollectionPhysicsProxy::SetPostParticlesCreatedCallback

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 602 · function

```
void FGeometryCollectionPhysicsProxy::SetPostParticlesCreatedCallback(TFunction<void ()> Callback)
```

Выполняет присваивание PostParticlesCreatedCallback из Callback. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 602–605

```
604 Записывает в PostParticlesCreatedCallback значение Callback
```

<a id="sym-1416466"></a>

## FGeometryCollectionPhysicsProxy::GetInitialRootHandle_Internal

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 607 · prototype

```
FClusterHandle * FGeometryCollectionPhysicsProxy::GetInitialRootHandle_Internal() const
```

[Разбор связанной реализации](symbols-1401.md#sym-1400982)

<a id="sym-1416467"></a>

## FGeometryCollectionPhysicsProxy::GetAllPhysicsObjects

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 609 · prototype

```
TArray<Chaos::FPhysicsObjectHandle> FGeometryCollectionPhysicsProxy::GetAllPhysicsObjects() const
```

[Разбор связанной реализации](symbols-1401.md#sym-1400983)

<a id="sym-1416468"></a>

## FGeometryCollectionPhysicsProxy::GetAllPhysicsObjectIncludingNulls

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 610 · prototype

```
TArray<Chaos::FPhysicsObjectHandle> FGeometryCollectionPhysicsProxy::GetAllPhysicsObjectIncludingNulls() const
```

[Разбор связанной реализации](symbols-1401.md#sym-1400984)

<a id="sym-1416469"></a>

## FGeometryCollectionPhysicsProxy::GetPhysicsObjectByIndex

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 611 · prototype

```
Chaos::FPhysicsObjectHandle FGeometryCollectionPhysicsProxy::GetPhysicsObjectByIndex(int32 Index) const
```

[Разбор связанной реализации](symbols-1401.md#sym-1400985)

<a id="sym-1416470"></a>

## FGeometryCollectionPhysicsProxy::RebaseAllGameThreadCollectionTransformsOnNewWorldTransform_External

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 612 · prototype

```
void FGeometryCollectionPhysicsProxy::RebaseAllGameThreadCollectionTransformsOnNewWorldTransform_External()
```

[Разбор связанной реализации](symbols-1401.md#sym-1400990)

<a id="sym-1416471"></a>

## FGeometryCollectionPhysicsProxy::GetNumParticles

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 615 · function

```
int32 FGeometryCollectionPhysicsProxy::GetNumParticles() const
```

AST · строки 615–615

```
615 Возвращает NumTransforms
```

<a id="sym-1416472"></a>

## FGeometryCollectionPhysicsProxy::GetNumTransforms

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 616 · function

```
int32 FGeometryCollectionPhysicsProxy::GetNumTransforms() const
```

AST · строки 616–616

```
616 Возвращает NumTransforms
```

<a id="sym-1416473"></a>

## FGeometryCollectionPhysicsProxy::SetCreateTraceCollisionGeometryCallback

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 620 · function

```
void FGeometryCollectionPhysicsProxy::SetCreateTraceCollisionGeometryCallback(FCreateTraceCollisionGeometryCallback InCreateGeometryCallback)
```

Выполняет присваивание CreateTraceCollisionGeometryCallback из InCreateGeometryCallback. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 620–620

```
620 Записывает в CreateTraceCollisionGeometryCallback значение InCreateGeometryCallback
```

<a id="sym-1416474"></a>

## FGeometryCollectionPhysicsProxy::CreateChildrenGeometry_Internal

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 622 · prototype

```
void FGeometryCollectionPhysicsProxy::CreateChildrenGeometry_Internal()
```

[Разбор связанной реализации](symbols-1401.md#sym-1400806)

<a id="sym-1416475"></a>

## FGeometryCollectionPhysicsProxy::GetFromParticleToTransformIndex

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 624 · function

```
int32 FGeometryCollectionPhysicsProxy::GetFromParticleToTransformIndex(int32 Index) const
```

AST · строки 624–624

```
624 Вызывает check(FromParticleToTransformIndex.IsValidIndex(Index))
624 Возвращает FromParticleToTransformIndex[Index]
```

<a id="sym-1416476"></a>

## FGeometryCollectionPhysicsProxy::GetSkipChildToParentUpdateWhenInClusterUnion

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 626 · function

```
bool FGeometryCollectionPhysicsProxy::GetSkipChildToParentUpdateWhenInClusterUnion() const
```

AST · строки 626–626

```
626 Возвращает bSkipChildToParentUpdateWhenInClusterUnion
```

<a id="sym-1416477"></a>

## FGeometryCollectionPhysicsProxy::SetSkipChildToParentUpdateWhenInClusterUnion

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 627 · function

```
void FGeometryCollectionPhysicsProxy::SetSkipChildToParentUpdateWhenInClusterUnion(bool bValue)
```

Выполняет присваивание bSkipChildToParentUpdateWhenInClusterUnion из bValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 627–627

```
627 Записывает в bSkipChildToParentUpdateWhenInClusterUnion значение bValue
```

<a id="sym-1416478"></a>

## FGeometryCollectionPhysicsProxy::RebaseParticleGameThreadCollectionTransformOnNewWorldTransform_External

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 631 · prototype

```
bool FGeometryCollectionPhysicsProxy::RebaseParticleGameThreadCollectionTransformOnNewWorldTransform_External(int32 ParticleIndex,const TManagedArray<FTransform> & MassToLocal,bool bIsComponentTransformScaled,const FTransform & ComponentScaleTransform)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400991)

<a id="sym-1416479"></a>

## FGeometryCollectionPhysicsProxy::ComputeMaterialBasedDamageThreshold_Internal

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 633 · prototype

```
float FGeometryCollectionPhysicsProxy::ComputeMaterialBasedDamageThreshold_Internal(int32 TransformIndex) const
```

[Разбор связанной реализации](symbols-1401.md#sym-1400809)

<a id="sym-1416480"></a>

## FGeometryCollectionPhysicsProxy::ComputeUserDefinedDamageThreshold_Internal

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 642 · prototype

```
float FGeometryCollectionPhysicsProxy::ComputeUserDefinedDamageThreshold_Internal(int32 TransformIndex) const
```

[Разбор связанной реализации](symbols-1401.md#sym-1400811)

Комментарий исходника

```
Compute user defined damage threshold for a specific transform
this account for component level damage threshold as well as size specific ones
@param DynamicCollection dynamic collection to use
@param TransformIndex index of the transform to compute the threshold for
#return damage threshold value
```

<a id="sym-1416481"></a>

## FGeometryCollectionPhysicsProxy::AdjustMassForScale

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 645 · prototype

```
float FGeometryCollectionPhysicsProxy::AdjustMassForScale(float Mass) const
```

[Разбор связанной реализации](symbols-1401.md#sym-1400812)

Комментарий исходника

```
adjust scalar mass to account for per component scale properties ( from material override and world transform scale )
```

<a id="sym-1416482"></a>

## FGeometryCollectionPhysicsProxy::AdjustInertiaForScale

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 648 · prototype

```
Chaos::FVec3f FGeometryCollectionPhysicsProxy::AdjustInertiaForScale(const Chaos::FVec3f & Inertia) const
```

[Разбор связанной реализации](symbols-1401.md#sym-1400813)

Комментарий исходника

```
adjust inertia to account for per component scale properties ( from material override and world transform scale )
```

<a id="sym-1416483"></a>

## FGeometryCollectionPhysicsProxy::BuildNonClusters_Internal

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 650 · prototype

```
Chaos::TPBDGeometryCollectionParticleHandle<Chaos::FReal,3> * FGeometryCollectionPhysicsProxy::BuildNonClusters_Internal(const uint32 CollectionClusterIndex,Chaos::FPBDRigidsSolver * RigidsSolver,float Mass,Chaos::FVec3f Inertia,const Chaos::FUniqueIdx * ExistingIndex)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400814)

<a id="sym-1416484"></a>

## FGeometryCollectionPhysicsProxy::BuildClusters_Internal

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 660 · prototype

```
Chaos::FPBDRigidClusteredParticleHandle * FGeometryCollectionPhysicsProxy::BuildClusters_Internal(const uint32 CollectionClusterIndex,TArray<Chaos::FPBDRigidParticleHandle * > & ChildHandles,const TArray<int32> & ChildTransformGroupIndices,const Chaos::FClusterCreationParameters & Parameters,const Chaos::FUniqueIdx * ExistingIndex)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400815)

<a id="sym-1416485"></a>

## FGeometryCollectionPhysicsProxy::SetSleepingState

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 667 · prototype

```
void FGeometryCollectionPhysicsProxy::SetSleepingState(const Chaos::FPBDRigidsSolver & RigidsSolver)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400799)

<a id="sym-1416486"></a>

## FGeometryCollectionPhysicsProxy::DirtyAllParticles

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 668 · prototype

```
void FGeometryCollectionPhysicsProxy::DirtyAllParticles(const Chaos::FPBDRigidsSolver & RigidsSolver)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400800)

<a id="sym-1416487"></a>

## FGeometryCollectionPhysicsProxy::CalculateHierarchyLevel

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 674 · prototype

```
int32 FGeometryCollectionPhysicsProxy::CalculateHierarchyLevel(const FGeometryDynamicCollection & DynamicCollection,int32 TransformIndex)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400872)

Комментарий исходника

```
Traverses the parents of \p TransformIndex in \p GeometryCollection, counting
the number of levels until the next parent is \c INDEX_NONE.
```

<a id="sym-1416488"></a>

## FGeometryCollectionPhysicsProxy::SetClusteredParticleKinematicTarget_Internal

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 676 · prototype

```
void FGeometryCollectionPhysicsProxy::SetClusteredParticleKinematicTarget_Internal(Chaos::FPBDRigidClusteredParticleHandle * Handle,const FTransform & WorldTransform)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400930)

<a id="sym-1416489"></a>

## FGeometryCollectionPhysicsProxy::PrepareBufferData

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 678 · prototype

```
void FGeometryCollectionPhysicsProxy::PrepareBufferData(Chaos::FDirtyGeometryCollectionData & BufferData,const FGeometryDynamicCollection & ThreadCollection,Chaos::FReal SolverLastDt=0.0)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400933)

<a id="sym-1416490"></a>

## FGeometryCollectionPhysicsProxy::CreateNonClusteredParticles

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 680 · prototype

```
void FGeometryCollectionPhysicsProxy::CreateNonClusteredParticles(Chaos::FPBDRigidsSolver * RigidsSolver,const FGeometryCollection & RestCollection,const FGeometryDynamicCollection & DynamicCollection)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400797)

<a id="sym-1416491"></a>

## FGeometryCollectionPhysicsProxy::FindClusteredParticleHandleByItemIndex_Internal

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 682 · prototype

```
Chaos::FPBDRigidClusteredParticleHandle * FGeometryCollectionPhysicsProxy::FindClusteredParticleHandleByItemIndex_Internal(FGeometryCollectionItemIndex ItemIndex) const
```

[Разбор связанной реализации](symbols-1401.md#sym-1400798)

<a id="sym-1416492"></a>

## FGeometryCollectionPhysicsProxy::UpdateDamageThreshold_Internal

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 684 · prototype

```
void FGeometryCollectionPhysicsProxy::UpdateDamageThreshold_Internal()
```

[Разбор связанной реализации](symbols-1401.md#sym-1400801)

<a id="sym-1416493"></a>

## FGeometryCollectionPhysicsProxy::ScaleClusterGeometry_Internal

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 687 · prototype

```
void FGeometryCollectionPhysicsProxy::ScaleClusterGeometry_Internal(const FVector & WorldScale)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400886)

Комментарий исходника

```
Scale the cluster particles geometry (creates if necessary an additional TImplicitObjectScaled object into the implicits hierarchy)
```

<a id="sym-1416494"></a>

## FGeometryCollectionPhysicsProxy::SetWorldTransform_Internal

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 689 · prototype

```
void FGeometryCollectionPhysicsProxy::SetWorldTransform_Internal(const FTransform & WorldTransform,bool bInSkipChildToParentUpdateWhenInClusterUnion=false)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400887)

<a id="sym-1416495"></a>

## FGeometryCollectionPhysicsProxy::SetFilterData_Internal

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 690 · prototype

```
void FGeometryCollectionPhysicsProxy::SetFilterData_Internal(const FCollisionFilterData & NewSimFilter,const FCollisionFilterData & NewQueryFilter)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400955)

<a id="sym-1416496"></a>

## FGeometryCollectionPhysicsProxy::SetFilterData_Internal

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 691 · prototype

```
void FGeometryCollectionPhysicsProxy::SetFilterData_Internal(const Chaos::Filter::FCombinedShapeFilterData & NewShapeFilter)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400956)

<a id="sym-1416497"></a>

## FGeometryCollectionPhysicsProxy::SetPerParticleFilterData_Internal

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 692 · prototype

```
void FGeometryCollectionPhysicsProxy::SetPerParticleFilterData_Internal(const TArray<FParticleCollisionFilterData> & PerParticleData)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400959)

<a id="sym-1416498"></a>

## FGeometryCollectionPhysicsProxy::SetDamagePropagationData_Internal

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 693 · prototype

```
void FGeometryCollectionPhysicsProxy::SetDamagePropagationData_Internal(bool bEnabled,float BreakDamagePropagationFactor,float ShockDamagePropagationFactor)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400894)

<a id="sym-1416499"></a>

## FGeometryCollectionPhysicsProxy::SetEnableGravity_Internal

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 694 · prototype

```
void FGeometryCollectionPhysicsProxy::SetEnableGravity_Internal(bool bEnabled)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400906)

<a id="sym-1416500"></a>

## FGeometryCollectionPhysicsProxy::SetDamageThresholds_Internal

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 695 · prototype

```
void FGeometryCollectionPhysicsProxy::SetDamageThresholds_Internal(const TArray<float> & DamageThresholds)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400891)

<a id="sym-1416501"></a>

## FGeometryCollectionPhysicsProxy::SetDamageModel_Internal

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 696 · prototype

```
void FGeometryCollectionPhysicsProxy::SetDamageModel_Internal(EDamageModelTypeEnum DamageModel)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400897)

<a id="sym-1416502"></a>

## FGeometryCollectionPhysicsProxy::SetUseMaterialDamageModifiers_Internal

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 697 · prototype

```
void FGeometryCollectionPhysicsProxy::SetUseMaterialDamageModifiers_Internal(bool bUseMaterialDamageModifiers)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400900)

<a id="sym-1416503"></a>

## FGeometryCollectionPhysicsProxy::SetMaterialOverrideMassScaleMultiplier_Internal

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 698 · prototype

```
void FGeometryCollectionPhysicsProxy::SetMaterialOverrideMassScaleMultiplier_Internal(float InMultiplier)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400903)

<a id="sym-1416504"></a>

## FGeometryCollectionPhysicsProxy::SetGravityGroupIndex_Internal

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 699 · prototype

```
void FGeometryCollectionPhysicsProxy::SetGravityGroupIndex_Internal(int32 GravityGroupIndex)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400909)

<a id="sym-1416505"></a>

## FGeometryCollectionPhysicsProxy::SetOneWayInteractionLevel_Internal

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 700 · prototype

```
void FGeometryCollectionPhysicsProxy::SetOneWayInteractionLevel_Internal(int32 InOneWayInteractionLevel)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400912)

<a id="sym-1416506"></a>

## FGeometryCollectionPhysicsProxy::SetPhysicsMaterial_Internal

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 701 · prototype

```
void FGeometryCollectionPhysicsProxy::SetPhysicsMaterial_Internal(const Chaos::FMaterialHandle & MaterialHandle)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400915)

<a id="sym-1416507"></a>

## FGeometryCollectionPhysicsProxy::SetLinearDamping_Internal

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 702 · prototype

```
void FGeometryCollectionPhysicsProxy::SetLinearDamping_Internal(float InDamping)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400918)

<a id="sym-1416508"></a>

## FGeometryCollectionPhysicsProxy::SetLinearDampingPerTransform_Internal

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 703 · prototype

```
void FGeometryCollectionPhysicsProxy::SetLinearDampingPerTransform_Internal(const TArray<int32> & TransformIndices,float InDamping)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400921)

<a id="sym-1416509"></a>

## FGeometryCollectionPhysicsProxy::SetAngularDamping_Internal

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 704 · prototype

```
void FGeometryCollectionPhysicsProxy::SetAngularDamping_Internal(float InDamping)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400924)

<a id="sym-1416510"></a>

## FGeometryCollectionPhysicsProxy::SetAngularDampingPerTransform_Internal

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 705 · prototype

```
void FGeometryCollectionPhysicsProxy::SetAngularDampingPerTransform_Internal(const TArray<int32> & TransformIndices,float InDamping)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400927)

<a id="sym-1416511"></a>

## FGeometryCollectionPhysicsProxy::CalculateClustersToCreateFromChildren

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 709 · prototype

```
TBitArray<> FGeometryCollectionPhysicsProxy::CalculateClustersToCreateFromChildren(const FGeometryDynamicCollection & DynamicCollection,int32 NumTransforms)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400873)

<a id="sym-1416512"></a>

## FGeometryCollectionPhysicsProxy::CalculateEffectiveParticles

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 710 · prototype

```
int32 FGeometryCollectionPhysicsProxy::CalculateEffectiveParticles(const FGeometryDynamicCollection & DynamicCollection,int32 NumTransform,int32 MaxSimulatedLevel,bool bEnableClustering,const UObject * Owner,TBitArray<> & EffectiveParticles)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400875)

<a id="sym-1416513"></a>

## FGeometryCollectionPhysicsProxy::CreateGTParticles

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 712 · prototype

```
void FGeometryCollectionPhysicsProxy::CreateGTParticles(TManagedArray<Chaos::FImplicitObjectPtr> & Implicits,Chaos::FPBDRigidsEvolutionBase * Evolution,bool bInitializeRootOnly)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400792)

<a id="sym-1416514"></a>

## FGeometryCollectionPhysicsProxy::CreateChildrenGeometry_External

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 713 · prototype

```
void FGeometryCollectionPhysicsProxy::CreateChildrenGeometry_External()
```

[Разбор связанной реализации](symbols-1401.md#sym-1400795)

<a id="sym-1416515"></a>

## FGeometryCollectionPhysicsProxy::SyncParticles_External

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 714 · prototype

```
void FGeometryCollectionPhysicsProxy::SyncParticles_External()
```

[Разбор связанной реализации](symbols-1401.md#sym-1400807)

<a id="sym-1416516"></a>

## FGeometryCollectionPhysicsProxy::PullNonInterpolatableDataFromSinglePhysicsState

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 727 · prototype

```
bool FGeometryCollectionPhysicsProxy::PullNonInterpolatableDataFromSinglePhysicsState(const Chaos::FDirtyGeometryCollectionData & BufferData,bool bForcePullXRVW,const TBitArray<> * Seen)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400950)

Комментарий исходника

```
Since geometry collections only buffer data that has changed, when PullFromPhysicsState is given both PrevData and NextData it must
examine *both* PrevData and NextData for data about a particle (since that particle's data coudl be in PrevData and not NextData).
PullNonInterpolatableDataFromSinglePhysicsState will do the work to pull the non-interpolatable data (which could include X/R/V/W in certain scenarios)
to the game thread.

@param BufferData The buffered physics data to pull data from (could be PrevData or NextData).
@param bForcePullXRVW Whether or not to pull interpolatable data as non-interpolatable data (i.e. X/R/V/W). This happens only when NextData doesn't exist.
@param Seen The bit array of the previously handled FDirtyGeometryCollectionData (should be null in the case of handling NextData, and should be the TBitArray on NextData when handling PrevData).
@return A boolean indicating whether or not a change to the GT state was detected.
```

<a id="sym-1416517"></a>

## FGeometryCollectionPhysicsProxy::GetOrCreateFieldData_Internal

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 758 · prototype

```
FFieldData & FGeometryCollectionPhysicsProxy::GetOrCreateFieldData_Internal()
```

[Разбор связанной реализации](symbols-1401.md#sym-1400975)

<a id="sym-1416518"></a>

## FGeometryCollectionPhysicsProxy::GetOrCreateErrorInterpolationData

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 838 · function

```
ErrorDataType * FGeometryCollectionPhysicsProxy::GetOrCreateErrorInterpolationData()
```

AST · строки 838–850

```
840 Если (!InterpolationData.IsValid())
842   Записывает в InterpolationData значение MakeUnique<ErrorDataType>()
844 Иначе
844   Если (InterpolationData.Get()->GetInterpolationType() != ErrorDataType::InterpolationType)
846     Записывает в InterpolationData значение MakeUnique<ErrorDataType>(InterpolationData.Get()->GetPullDataInterpIdx_External(), InterpolationData.Get()->GetInterpChannel_External())
849 Возвращает static_cast<ErrorDataType*>(InterpolationData.Get())
```

<a id="sym-1416519"></a>

## FGeometryCollectionPhysicsProxy::GetErrorInterpolationData

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 853 · function

```
const ErrorDataType * FGeometryCollectionPhysicsProxy::GetErrorInterpolationData() const
```

AST · строки 853–856

```
855 Возвращает static_cast<ErrorDataType*>(InterpolationData.Get())
```

<a id="sym-1416520"></a>

## FDamageCollector::Reset

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 879 · prototype

```
void FDamageCollector::Reset(int32 NumTransforms)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400992)

<a id="sym-1416521"></a>

## FDamageCollector::Num

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 880 · function

```
int32 FDamageCollector::Num() const
```

Возвращает результат DamageData.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 880–880

```
880 Возвращает DamageData.Num()
```

<a id="sym-1416522"></a>

## FDamageCollector::operator []

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 881 · function

```
const FDamageData & FDamageCollector::operator [](int32 TransformIndex) const
```

Границы Ctags · строки 881–887

```
883 Объявляет — static FDamageData DefaultDamageData;
884 Если (DamageData.IsValidIndex(TransformIndex))
885   Возвращает DamageData[TransformIndex]
886 Возвращает DefaultDamageData
```

<a id="sym-1416523"></a>

## FDamageCollector::SampleDamage

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 888 · prototype

```
void FDamageCollector::SampleDamage(int32 TransformIndex,float Damage,float DamageThreshold)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400993)

<a id="sym-1416524"></a>

## FRuntimeDataCollector::Clear

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 897 · prototype

```
void FRuntimeDataCollector::Clear()
```

[Разбор связанной реализации](symbols-1401.md#sym-1400995)

<a id="sym-1416525"></a>

## FRuntimeDataCollector::AddCollector

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 898 · prototype

```
void FRuntimeDataCollector::AddCollector(const FGuid & Guid,int32 TransformNum)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400997)

<a id="sym-1416526"></a>

## FRuntimeDataCollector::RemoveCollector

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 899 · prototype

```
void FRuntimeDataCollector::RemoveCollector(const FGuid & Guid)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400998)

<a id="sym-1416527"></a>

## FRuntimeDataCollector::Find

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 901 · prototype

```
FDamageCollector * FRuntimeDataCollector::Find(const FGuid & Guid)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400996)

<a id="sym-1416528"></a>

## FRuntimeDataCollector::GetInstance

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 903 · prototype

```
FRuntimeDataCollector & FRuntimeDataCollector::GetInstance()
```

[Разбор связанной реализации](symbols-1401.md#sym-1400994)

<a id="sym-1416529"></a>

## CreateTriangleMesh

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 910 · prototype

```
TUniquePtr<Chaos::FTriangleMesh> CreateTriangleMesh(const int32 FaceStart,const int32 FaceCount,const TManagedArray<bool> & Visible,const TManagedArray<FIntVector> & Indices,bool bRotateWinding=true)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400777)

<a id="sym-1416530"></a>

## BuildSimulationData

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/GeometryCollectionPhysicsProxy.h, строка 911 · prototype

```
void BuildSimulationData(Chaos::FErrorReporter & ErrorReporter,FGeometryCollection & GeometryCollection,const FSharedSimulationParameters & SharedParams)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400974)

<a id="sym-1416531"></a>

## Chaos::FJointConstraintPhysicsProxy::FJointConstraintPhysicsProxy

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/JointConstraintProxy.h, строка 37 · prototype

```
Chaos::FJointConstraintPhysicsProxy::FJointConstraintPhysicsProxy()
```

Явное объявление · строки 37–37

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1416532"></a>

## Chaos::FJointConstraintPhysicsProxy::FJointConstraintPhysicsProxy

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/JointConstraintProxy.h, строка 38 · prototype

```
Chaos::FJointConstraintPhysicsProxy::FJointConstraintPhysicsProxy(FJointConstraint * InConstraint,FPBDJointConstraintHandle * InHandle,UObject * InOwner=nullptr)
```

[Разбор связанной реализации](symbols-1401.md#sym-1400999)

<a id="sym-1416533"></a>

## Chaos::FJointConstraintPhysicsProxy::GetParticleHandleFromProxy

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/JointConstraintProxy.h, строка 40 · prototype

```
FGeometryParticleHandle * Chaos::FJointConstraintPhysicsProxy::GetParticleHandleFromProxy(IPhysicsProxyBase * ProxyBase)
```

[Разбор связанной реализации](symbols-1401.md#sym-1401000)

<a id="sym-1416534"></a>

## Chaos::FJointConstraintPhysicsProxy::InitializeOnPhysicsThread

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/JointConstraintProxy.h, строка 46 · prototype

```
void Chaos::FJointConstraintPhysicsProxy::InitializeOnPhysicsThread(FPBDRigidsSolver * InSolver,FDirtyPropertiesManager & Manager,int32 DataIdx,FDirtyChaosProperties & RemoteData)
```

[Разбор связанной реализации](symbols-1402.md#sym-1401004)

<a id="sym-1416535"></a>

## Chaos::FJointConstraintPhysicsProxy::PushStateOnGameThread

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/JointConstraintProxy.h, строка 48 · prototype

```
void Chaos::FJointConstraintPhysicsProxy::PushStateOnGameThread(FDirtyPropertiesManager & Manager,int32 DataIdx,FDirtyChaosProperties & RemoteData)
```

[Разбор связанной реализации](symbols-1402.md#sym-1401007)

<a id="sym-1416536"></a>

## Chaos::FJointConstraintPhysicsProxy::PushStateOnPhysicsThread

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/JointConstraintProxy.h, строка 50 · prototype

```
void Chaos::FJointConstraintPhysicsProxy::PushStateOnPhysicsThread(FPBDRigidsSolver * InSolver,const FDirtyPropertiesManager & Manager,int32 DataIdx,const FDirtyChaosProperties & RemoteData)
```

[Разбор связанной реализации](symbols-1402.md#sym-1401008)

<a id="sym-1416537"></a>

## Chaos::FJointConstraintPhysicsProxy::DestroyOnPhysicsThread

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/JointConstraintProxy.h, строка 52 · prototype

```
void Chaos::FJointConstraintPhysicsProxy::DestroyOnPhysicsThread(FPBDRigidsSolver * InSolver)
```

[Разбор связанной реализации](symbols-1402.md#sym-1401005)

<a id="sym-1416538"></a>

## Chaos::FJointConstraintPhysicsProxy::DestroyOnGameThread

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/JointConstraintProxy.h, строка 54 · prototype

```
void Chaos::FJointConstraintPhysicsProxy::DestroyOnGameThread()
```

[Разбор связанной реализации](symbols-1402.md#sym-1401006)

<a id="sym-1416539"></a>

## Chaos::FJointConstraintPhysicsProxy::GetGameThreadAPI

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/JointConstraintProxy.h, строка 56 · function

```
Chaos::FJointConstraintHandle_External & Chaos::FJointConstraintPhysicsProxy::GetGameThreadAPI()
```

Границы Ctags · строки 56–59

```
58 Возвращает (Chaos::FJointConstraintHandle_External&)*this
```

<a id="sym-1416540"></a>

## Chaos::FJointConstraintPhysicsProxy::GetGameThreadAPI

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/JointConstraintProxy.h, строка 61 · function

```
const Chaos::FJointConstraintHandle_External & Chaos::FJointConstraintPhysicsProxy::GetGameThreadAPI() const
```

Границы Ctags · строки 61–64

```
63 Возвращает (const Chaos::FJointConstraintHandle_External&)*this
```

<a id="sym-1416541"></a>

## Chaos::FJointConstraintPhysicsProxy::GetPhysicsThreadAPI

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/JointConstraintProxy.h, строка 67 · function

```
Chaos::FJointConstraintHandle_Internal * Chaos::FJointConstraintPhysicsProxy::GetPhysicsThreadAPI()
```

Границы Ctags · строки 67–70

```
69 Возвращает GetHandle() == nullptr ? nullptr : (Chaos::FJointConstraintHandle_Internal*)this
```

<a id="sym-1416542"></a>

## Chaos::FJointConstraintPhysicsProxy::GetPhysicsThreadAPI

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/JointConstraintProxy.h, строка 73 · function

```
const Chaos::FJointConstraintHandle_Internal * Chaos::FJointConstraintPhysicsProxy::GetPhysicsThreadAPI() const
```

AST · строки 73–76

```
75 Возвращает GetHandle() == nullptr ? nullptr : (const Chaos::FJointConstraintHandle_Internal*)this
```

<a id="sym-1416543"></a>

## Chaos::FJointConstraintPhysicsProxy::GetHandle

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/JointConstraintProxy.h, строка 83 · function

```
FPBDJointConstraintHandle * Chaos::FJointConstraintPhysicsProxy::GetHandle()
```

AST · строки 83–83

```
83 Возвращает Constraint_PT
```

<a id="sym-1416544"></a>

## Chaos::FJointConstraintPhysicsProxy::GetHandle

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/JointConstraintProxy.h, строка 84 · function

```
const FPBDJointConstraintHandle * Chaos::FJointConstraintPhysicsProxy::GetHandle() const
```

AST · строки 84–84

```
84 Возвращает Constraint_PT
```

<a id="sym-1416545"></a>

## Chaos::FJointConstraintPhysicsProxy::GetHandleUnsafe

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/JointConstraintProxy.h, строка 86 · function

```
void * Chaos::FJointConstraintPhysicsProxy::GetHandleUnsafe() const
```

AST · строки 86–86

```
86 Возвращает Constraint_PT
```

<a id="sym-1416546"></a>

## Chaos::FJointConstraintPhysicsProxy::SetHandle

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/JointConstraintProxy.h, строка 88 · function

```
void Chaos::FJointConstraintPhysicsProxy::SetHandle(FPBDJointConstraintHandle * InHandle)
```

Выполняет присваивание Constraint_PT из InHandle. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 88–88

```
88 Записывает в Constraint_PT значение InHandle
```

<a id="sym-1416547"></a>

## Chaos::FJointConstraintPhysicsProxy::GetConstraint

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/JointConstraintProxy.h, строка 90 · function

```
FJointConstraint * Chaos::FJointConstraintPhysicsProxy::GetConstraint()
```

AST · строки 90–90

```
90 Возвращает Constraint_GT
```

<a id="sym-1416548"></a>

## Chaos::FJointConstraintPhysicsProxy::GetConstraint

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/JointConstraintProxy.h, строка 91 · function

```
const FJointConstraint * Chaos::FJointConstraintPhysicsProxy::GetConstraint() const
```

AST · строки 91–91

```
91 Возвращает Constraint_GT
```

<a id="sym-1416549"></a>

## Chaos::FJointConstraintPhysicsProxy::BufferPhysicsResults

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/JointConstraintProxy.h, строка 98 · prototype

```
void Chaos::FJointConstraintPhysicsProxy::BufferPhysicsResults(FDirtyJointConstraintData & Buffer)
```

[Разбор связанной реализации](symbols-1402.md#sym-1401001)

<a id="sym-1416550"></a>

## Chaos::FJointConstraintPhysicsProxy::PullFromPhysicsState

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/JointConstraintProxy.h, строка 101 · prototype

```
bool Chaos::FJointConstraintPhysicsProxy::PullFromPhysicsState(const FDirtyJointConstraintData & Buffer,const int32 SolverSyncTimestamp)
```

[Разбор связанной реализации](symbols-1402.md#sym-1401002)

<a id="sym-1416551"></a>

## Chaos::TThreadedJointConstraintPhysicsProxyBase::VerifyContext

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/JointConstraintProxy.h, строка 125 · function

```
void Chaos::TThreadedJointConstraintPhysicsProxyBase::VerifyContext() const
```

AST · строки 125–144

```
127 Ветка препроцессора — #if PHYSICS_THREAD_CONTEXT
131   Если (bExternal)
134     Если (GetSolverBase() != nullptr)
136       Вызывает ensure(IsInGameThreadContext())
139   Иначе
141     Вызывает ensure(IsInPhysicsThreadContext())
```

<a id="sym-1416552"></a>

## Chaos::TThreadedJointConstraintPhysicsProxyBase::ReadRef

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/JointConstraintProxy.h, строка 147 · function

```
const auto & Chaos::TThreadedJointConstraintPhysicsProxyBase::ReadRef(const TLambda & Lambda) const
```

Границы Ctags · строки 147–147

```
147 Вызывает VerifyContext()
147 Возвращает bExternal ? Lambda(GetConstraint()) : Lambda(GetHandle())
```

<a id="sym-1416553"></a>

## Chaos::TThreadedJointConstraintPhysicsProxyBase::Write

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/JointConstraintProxy.h, строка 150 · function

```
void Chaos::TThreadedJointConstraintPhysicsProxyBase::Write(const TLambda & Lambda)
```

AST · строки 150–168

```
152 Вызывает VerifyContext()
153 Если (bExternal)
155   Вызывает Lambda(GetConstraint())
157 Иначе
160   Объявляет — FPhysicsSolverBase* SolverBase = GetSolverBase();
161   Если (FRewindData* RewindData = SolverBase->GetRewindData())
163     Вызывает RewindData->MarkDirtyJointFromPT(*GetHandle())
166   Вызывает Lambda(GetHandle())
```

<a id="sym-1416554"></a>

## FPerSolverFieldSystem::FieldParameterUpdateCallback

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/PerSolverFieldSystem.h, строка 33 · prototype

```
void FPerSolverFieldSystem::FieldParameterUpdateCallback(Chaos::FPBDRigidsSolver * InSolver,Chaos::FPBDPositionConstraints & PositionTarget,TMap<int32,int32> & TargetedParticles)
```

[Разбор связанной реализации](symbols-1402.md#sym-1401011)

Комментарий исходника

```
Services queued \c FFieldSystemCommand commands.

Supported fields:
EFieldPhysicsType::Field_DynamicState
EFieldPhysicsType::Field_ActivateDisabled
EFieldPhysicsType::Field_ExternalClusterStrain (clustering)
EFieldPhysicsType::Field_Kill
EFieldPhysicsType::Field_LinearVelocity
EFieldPhysicsType::Field_AngularVelociy
EFieldPhysicsType::Field_SleepingThreshold
EFieldPhysicsType::Field_DisableThreshold
EFieldPhysicsType::Field_InternalClusterStrain (clustering)
EFieldPhysicsType::Field_CollisionGroup
EFieldPhysicsType::Field_PositionStatic
EFieldPhysicsType::Field_PositionTarget
EFieldPhysicsType::Field_PositionAnimated
EFieldPhysicsType::Field_DynamicConstraint
```

<a id="sym-1416555"></a>

## FPerSolverFieldSystem::FieldForcesUpdateCallback

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/PerSolverFieldSystem.h, строка 45 · prototype

```
void FPerSolverFieldSystem::FieldForcesUpdateCallback(Chaos::FPBDRigidsSolver * RigidSolver)
```

[Разбор связанной реализации](symbols-1402.md#sym-1401013)

Комментарий исходника

```
Services queued \c FFieldSystemCommand commands.

Supported fields:
EFieldPhysicsType::Field_LinearForce
EFieldPhysicsType::Field_AngularTorque
```

<a id="sym-1416556"></a>

## FPerSolverFieldSystem::ComputeFieldRigidImpulse

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/PerSolverFieldSystem.h, строка 57 · prototype

```
void FPerSolverFieldSystem::ComputeFieldRigidImpulse(const Chaos::FReal SolverTime)
```

[Разбор связанной реализации](symbols-1402.md#sym-1401016)

Комментарий исходника

```
Compute field linear velocity/force and angular velocity/torque given a list of samples (positions + indices)

Supported fields:
FieldPhysicsType::Field_LinearVelocity
EFieldPhysicsType::Field_LinearForce
EFieldPhysicsType::Field_AngularVelocity
EFieldPhysicsType::Field_AngularrTorque
```

<a id="sym-1416557"></a>

## FPerSolverFieldSystem::ComputeFieldLinearImpulse

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/PerSolverFieldSystem.h, строка 66 · prototype

```
void FPerSolverFieldSystem::ComputeFieldLinearImpulse(const Chaos::FReal SolverTime)
```

[Разбор связанной реализации](symbols-1402.md#sym-1401018)

Комментарий исходника

```
Compute field linear velocity/force given a list of samples (positions + indices)

Supported fields:
EFieldPhysicsType::Field_LinearVelocity
EFieldPhysicsType::Field_LinearForce
```

<a id="sym-1416558"></a>

## FPerSolverFieldSystem::AddTransientCommand

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/PerSolverFieldSystem.h, строка 69 · prototype

```
void FPerSolverFieldSystem::AddTransientCommand(const FFieldSystemCommand & FieldCommand)
```

[Разбор связанной реализации](symbols-1402.md#sym-1401019)

Комментарий исходника

```
Add the transient field command
```

<a id="sym-1416559"></a>

## FPerSolverFieldSystem::AddPersistentCommand

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/PerSolverFieldSystem.h, строка 72 · prototype

```
void FPerSolverFieldSystem::AddPersistentCommand(const FFieldSystemCommand & FieldCommand)
```

[Разбор связанной реализации](symbols-1402.md#sym-1401020)

Комментарий исходника

```
Add the persistent field command
```

<a id="sym-1416560"></a>

## FPerSolverFieldSystem::RemoveTransientCommand

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/PerSolverFieldSystem.h, строка 75 · prototype

```
void FPerSolverFieldSystem::RemoveTransientCommand(const FFieldSystemCommand & FieldCommand)
```

[Разбор связанной реализации](symbols-1402.md#sym-1401021)

Комментарий исходника

```
Remove the transient field command
```

<a id="sym-1416561"></a>

## FPerSolverFieldSystem::RemovePersistentCommand

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/PerSolverFieldSystem.h, строка 78 · prototype

```
void FPerSolverFieldSystem::RemovePersistentCommand(const FFieldSystemCommand & FieldCommand)
```

[Разбор связанной реализации](symbols-1402.md#sym-1401022)

Комментарий исходника

```
Remove the persistent field command
```

<a id="sym-1416562"></a>

## FPerSolverFieldSystem::GetTransientCommands

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/PerSolverFieldSystem.h, строка 81 · function

```
TArray<FFieldSystemCommand> & FPerSolverFieldSystem::GetTransientCommands()
```

Границы Ctags · строки 81–81

```
81 Возвращает TransientCommands
```

<a id="sym-1416563"></a>

## FPerSolverFieldSystem::GetTransientCommands

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/PerSolverFieldSystem.h, строка 84 · function

```
const TArray<FFieldSystemCommand> & FPerSolverFieldSystem::GetTransientCommands() const
```

Границы Ctags · строки 84–84

```
84 Возвращает TransientCommands
```

<a id="sym-1416564"></a>

## FPerSolverFieldSystem::GetPersistentCommands

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/PerSolverFieldSystem.h, строка 87 · function

```
TArray<FFieldSystemCommand> & FPerSolverFieldSystem::GetPersistentCommands()
```

Границы Ctags · строки 87–87

```
87 Возвращает PersistentCommands
```

<a id="sym-1416565"></a>

## FPerSolverFieldSystem::GetPersistentCommands

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/PerSolverFieldSystem.h, строка 90 · function

```
const TArray<FFieldSystemCommand> & FPerSolverFieldSystem::GetPersistentCommands() const
```

Границы Ctags · строки 90–90

```
90 Возвращает PersistentCommands
```

<a id="sym-1416566"></a>

## FPerSolverFieldSystem::GetRelevantParticleHandles

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/PerSolverFieldSystem.h, строка 101 · prototype

```
void FPerSolverFieldSystem::GetRelevantParticleHandles(TArray<Chaos::FGeometryParticleHandle * > & ParticleHandles,const Chaos::FPBDRigidsSolver * RigidSolver,const EFieldResolutionType ResolutionType)
```

[Разбор связанной реализации](symbols-1402.md#sym-1401024)

<a id="sym-1416567"></a>

## FPerSolverFieldSystem::GetFilteredParticleHandles

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/PerSolverFieldSystem.h, строка 113 · prototype

```
void FPerSolverFieldSystem::GetFilteredParticleHandles(TArray<Chaos::FGeometryParticleHandle * > & ParticleHandles,const Chaos::FPBDRigidsSolver * RigidSolver,const EFieldFilterType FilterType,const EFieldObjectType ObjectType)
```

[Разбор связанной реализации](symbols-1402.md#sym-1401026)

<a id="sym-1416568"></a>

## FPerSolverFieldSystem::IsEmpty

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/PerSolverFieldSystem.h, строка 120 · function

```
bool FPerSolverFieldSystem::IsEmpty() const
```

AST · строки 120–120

```
120 Возвращает (TransientCommands.Num() == 0) && (PersistentCommands.Num() == 0)
```

<a id="sym-1416569"></a>

## FPerSolverFieldSystem::GetSamplePositions

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/PerSolverFieldSystem.h, строка 123 · function

```
const TArray<FVector> & FPerSolverFieldSystem::GetSamplePositions() const
```

Границы Ctags · строки 123–123

```
123 Возвращает ExecutionDatas.SamplePositions
```

<a id="sym-1416570"></a>

## FPerSolverFieldSystem::GetSamplePositions

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/PerSolverFieldSystem.h, строка 126 · function

```
TArray<FVector> & FPerSolverFieldSystem::GetSamplePositions()
```

Границы Ctags · строки 126–126

```
126 Возвращает ExecutionDatas.SamplePositions
```

<a id="sym-1416571"></a>

## FPerSolverFieldSystem::GetSampleIndices

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/PerSolverFieldSystem.h, строка 129 · function

```
const TArray<FFieldContextIndex> & FPerSolverFieldSystem::GetSampleIndices() const
```

Границы Ctags · строки 129–129

```
129 Возвращает ExecutionDatas.SampleIndices
```

<a id="sym-1416572"></a>

## FPerSolverFieldSystem::GetSampleIndices

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/PerSolverFieldSystem.h, строка 132 · function

```
TArray<FFieldContextIndex> & FPerSolverFieldSystem::GetSampleIndices()
```

Границы Ctags · строки 132–132

```
132 Возвращает ExecutionDatas.SampleIndices
```

<a id="sym-1416573"></a>

## FPerSolverFieldSystem::GetOutputResults

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/PerSolverFieldSystem.h, строка 135 · function

```
TArray<FVector> & FPerSolverFieldSystem::GetOutputResults(const EFieldCommandOutputType OutputType)
```

Границы Ctags · строки 135–135

```
135 Возвращает ExecutionDatas.FieldOutputs[(uint8)OutputType]
```

<a id="sym-1416574"></a>

## FPerSolverFieldSystem::GetOutputResults

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/PerSolverFieldSystem.h, строка 138 · function

```
const TArray<FVector> & FPerSolverFieldSystem::GetOutputResults(const EFieldCommandOutputType OutputType) const
```

Границы Ctags · строки 138–138

```
138 Возвращает ExecutionDatas.FieldOutputs[(uint8)OutputType]
```

<a id="sym-1416575"></a>

## FPerSolverFieldSystem::FieldForcesUpdateInternal

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/PerSolverFieldSystem.h, строка 143 · prototype

```
void FPerSolverFieldSystem::FieldForcesUpdateInternal(Chaos::FPBDRigidsSolver * RigidSolver,TArray<FFieldSystemCommand> & Commands,const bool IsTransient)
```

[Разбор связанной реализации](symbols-1402.md#sym-1401012)

Комментарий исходника

```
Forces update callback implementation
```

<a id="sym-1416576"></a>

## FPerSolverFieldSystem::FieldParameterUpdateInternal

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/PerSolverFieldSystem.h, строка 149 · prototype

```
void FPerSolverFieldSystem::FieldParameterUpdateInternal(Chaos::FPBDRigidsSolver * RigidSolver,Chaos::FPBDPositionConstraints & PositionTarget,TMap<int32,int32> & PositionTargetedParticles,TArray<FFieldSystemCommand> & Commands,const bool IsTransient)
```

[Разбор связанной реализации](symbols-1402.md#sym-1401010)

Комментарий исходника

```
Parameter update callback implementation
```

<a id="sym-1416577"></a>

## Chaos::FInitialState::FInitialState

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 32 · function

```
Chaos::FInitialState::FInitialState()
```

AST · строки 32–36

```
33 Инициализирует — : Mass(0.f) , InvMass(0.f) , InertiaTensor(1.f)
36 Пустое тело функции.
```

<a id="sym-1416578"></a>

## Chaos::FInitialState::FInitialState

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 38 · function

```
Chaos::FInitialState::FInitialState(FReal MassIn,FReal InvMassIn,FVector InertiaTensorIn)
```

AST · строки 38–42

```
39 Инициализирует — : Mass(MassIn) , InvMass(InvMassIn) , InertiaTensor(InertiaTensorIn)
42 Пустое тело функции.
```

<a id="sym-1416579"></a>

## Chaos::FInitialState::GetMass

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 44 · function

```
FReal Chaos::FInitialState::GetMass() const
```

AST · строки 44–44

```
44 Возвращает Mass
```

<a id="sym-1416580"></a>

## Chaos::FInitialState::GetInverseMass

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 45 · function

```
FReal Chaos::FInitialState::GetInverseMass() const
```

AST · строки 45–45

```
45 Возвращает InvMass
```

<a id="sym-1416581"></a>

## Chaos::FInitialState::GetInertiaTensor

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 46 · function

```
FVector Chaos::FInitialState::GetInertiaTensor() const
```

AST · строки 46–46

```
46 Возвращает InertiaTensor
```

<a id="sym-1416582"></a>

## Chaos::FSingleParticlePhysicsProxy::Create

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 63 · prototype

```
FSingleParticlePhysicsProxy * Chaos::FSingleParticlePhysicsProxy::Create(TUniquePtr<FGeometryParticle> && Particle,UObject * InOwner)
```

[Разбор связанной реализации](symbols-1417.md#sym-1416842)

<a id="sym-1416583"></a>

## Chaos::FSingleParticlePhysicsProxy::FSingleParticlePhysicsProxy

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 65 · prototype

```
Chaos::FSingleParticlePhysicsProxy::FSingleParticlePhysicsProxy()
```

Явное объявление · строки 65–65

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1416584"></a>

## Chaos::FSingleParticlePhysicsProxy::FSingleParticlePhysicsProxy

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 66 · prototype

```
Chaos::FSingleParticlePhysicsProxy::FSingleParticlePhysicsProxy(const FSingleParticlePhysicsProxy &)
```

Явное объявление · строки 66–66

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1416585"></a>

## Chaos::FSingleParticlePhysicsProxy::FSingleParticlePhysicsProxy

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 67 · prototype

```
Chaos::FSingleParticlePhysicsProxy::FSingleParticlePhysicsProxy(FSingleParticlePhysicsProxy &&)
```

Явное объявление · строки 67–67

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1416586"></a>

## Chaos::FSingleParticlePhysicsProxy::~FSingleParticlePhysicsProxy

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 68 · prototype

```
Chaos::FSingleParticlePhysicsProxy::~FSingleParticlePhysicsProxy()
```

[Разбор связанной реализации](symbols-1402.md#sym-1401028)

<a id="sym-1416587"></a>

## Chaos::FSingleParticlePhysicsProxy::GetInterpolationData

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 70 · function

```
FProxyInterpolationBase * Chaos::FSingleParticlePhysicsProxy::GetInterpolationData()
```

Возвращает результат InterpolationData.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–70

```
70 Возвращает InterpolationData.Get()
```

<a id="sym-1416588"></a>

## Chaos::FSingleParticlePhysicsProxy::GetInterpolationData

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 71 · function

```
const FProxyInterpolationBase * Chaos::FSingleParticlePhysicsProxy::GetInterpolationData() const
```

Возвращает результат InterpolationData.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–71

```
71 Возвращает InterpolationData.Get()
```

<a id="sym-1416589"></a>

## Chaos::FSingleParticlePhysicsProxy::ResetInterpolationData

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 73 · function

```
void Chaos::FSingleParticlePhysicsProxy::ResetInterpolationData()
```

Передаёт управление InterpolationData.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 73–76

```
75 Вызывает InterpolationData.Reset()
```

<a id="sym-1416590"></a>

## Chaos::FSingleParticlePhysicsProxy::GetGameThreadAPI

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 78 · function

```
FRigidBodyHandle_External & Chaos::FSingleParticlePhysicsProxy::GetGameThreadAPI()
```

Границы Ctags · строки 78–81

```
80 Возвращает (FRigidBodyHandle_External&)*this
```

<a id="sym-1416591"></a>

## Chaos::FSingleParticlePhysicsProxy::GetGameThreadAPI

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 83 · function

```
const FRigidBodyHandle_External & Chaos::FSingleParticlePhysicsProxy::GetGameThreadAPI() const
```

Границы Ctags · строки 83–86

```
85 Возвращает (const FRigidBodyHandle_External&)*this
```

<a id="sym-1416592"></a>

## Chaos::FSingleParticlePhysicsProxy::GetPhysicsThreadAPI

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 89 · function

```
FRigidBodyHandle_Internal * Chaos::FSingleParticlePhysicsProxy::GetPhysicsThreadAPI()
```

Границы Ctags · строки 89–92

```
91 Возвращает GetHandle_LowLevel() == nullptr ? nullptr : (FRigidBodyHandle_Internal*)this
```

<a id="sym-1416593"></a>

## Chaos::FSingleParticlePhysicsProxy::GetPhysicsThreadAPI

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 95 · function

```
const FRigidBodyHandle_Internal * Chaos::FSingleParticlePhysicsProxy::GetPhysicsThreadAPI() const
```

AST · строки 95–98

```
97 Возвращает GetHandle_LowLevel() == nullptr ? nullptr : (const FRigidBodyHandle_Internal*)this
```

<a id="sym-1416594"></a>

## Chaos::FSingleParticlePhysicsProxy::GetHandle_LowLevel

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 101 · function

```
FParticleHandle * Chaos::FSingleParticlePhysicsProxy::GetHandle_LowLevel()
```

AST · строки 101–104

```
103 Возвращает Handle
```

<a id="sym-1416595"></a>

## Chaos::FSingleParticlePhysicsProxy::GetHandle_LowLevel

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 107 · function

```
const FParticleHandle * Chaos::FSingleParticlePhysicsProxy::GetHandle_LowLevel() const
```

AST · строки 107–110

```
109 Возвращает Handle
```

<a id="sym-1416596"></a>

## Chaos::FSingleParticlePhysicsProxy::GetHandleUnsafe

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 112 · function

```
void * Chaos::FSingleParticlePhysicsProxy::GetHandleUnsafe() const
```

AST · строки 112–115

```
114 Возвращает Handle
```

<a id="sym-1416597"></a>

## Chaos::FSingleParticlePhysicsProxy::SetHandle

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 117 · function

```
void Chaos::FSingleParticlePhysicsProxy::SetHandle(FParticleHandle * InHandle)
```

Выполняет присваивание Handle из InHandle. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 117–120

```
119 Записывает в Handle значение InHandle
```

<a id="sym-1416598"></a>

## Chaos::FSingleParticlePhysicsProxy::PushToPhysicsState

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 124 · prototype

```
void Chaos::FSingleParticlePhysicsProxy::PushToPhysicsState(const FDirtyPropertiesManager & Manager,int32 DataIdx,const FDirtyProxy & Dirty,FShapeDirtyData * ShapesData,FReal ExternalDt)
```

Реализация для этой записи пока не установлена.

<a id="sym-1416599"></a>

## Chaos::FSingleParticlePhysicsProxy::ClearAccumulatedData

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 127 · prototype

```
void Chaos::FSingleParticlePhysicsProxy::ClearAccumulatedData()
```

[Разбор связанной реализации](symbols-1402.md#sym-1401031)

<a id="sym-1416600"></a>

## Chaos::FSingleParticlePhysicsProxy::BufferPhysicsResults

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 130 · prototype

```
void Chaos::FSingleParticlePhysicsProxy::BufferPhysicsResults(FDirtyRigidParticleData &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1416601"></a>

## Chaos::FSingleParticlePhysicsProxy::BufferPhysicsResults_External

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 133 · prototype

```
void Chaos::FSingleParticlePhysicsProxy::BufferPhysicsResults_External(FDirtyRigidParticleData &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1416602"></a>

## Chaos::FSingleParticlePhysicsProxy::PullFromPhysicsState

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 136 · prototype

```
bool Chaos::FSingleParticlePhysicsProxy::PullFromPhysicsState(const FDirtyRigidParticleData & PullData,int32 SolverSyncTimestamp,const FDirtyRigidParticleData * NextPullData=nullptr,const FRealSingle * Alpha=nullptr,const FDirtyRigidParticleReplicationErrorData * Error=nullptr,const Chaos::FReal AsyncFixedTimeStep=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1416603"></a>

## Chaos::FSingleParticlePhysicsProxy::IsDirty

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 139 · prototype

```
bool Chaos::FSingleParticlePhysicsProxy::IsDirty()
```

[Разбор связанной реализации](symbols-1402.md#sym-1401039)

<a id="sym-1416604"></a>

## Chaos::FSingleParticlePhysicsProxy::GetWakeEvent

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 143 · prototype

```
EWakeEventEntry Chaos::FSingleParticlePhysicsProxy::GetWakeEvent() const
```

[Разбор связанной реализации](symbols-1402.md#sym-1401040)

<a id="sym-1416605"></a>

## Chaos::FSingleParticlePhysicsProxy::ClearEvents

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 146 · prototype

```
void Chaos::FSingleParticlePhysicsProxy::ClearEvents()
```

[Разбор связанной реализации](symbols-1402.md#sym-1401041)

<a id="sym-1416606"></a>

## Chaos::FSingleParticlePhysicsProxy::GetParticle_LowLevel

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 149 · function

```
PARTICLE_TYPE * Chaos::FSingleParticlePhysicsProxy::GetParticle_LowLevel()
```

Возвращает результат Particle.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 149–152

```
151 Возвращает Particle.Get()
```

<a id="sym-1416607"></a>

## Chaos::FSingleParticlePhysicsProxy::GetParticle_LowLevel

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 155 · function

```
const PARTICLE_TYPE * Chaos::FSingleParticlePhysicsProxy::GetParticle_LowLevel() const
```

Возвращает результат Particle.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 155–158

```
157 Возвращает Particle.Get()
```

<a id="sym-1416608"></a>

## Chaos::FSingleParticlePhysicsProxy::GetRigidParticleUnsafe

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 160 · function

```
FPBDRigidParticle * Chaos::FSingleParticlePhysicsProxy::GetRigidParticleUnsafe()
```

AST · строки 160–163

```
162 Возвращает static_cast<FPBDRigidParticle*>(GetParticle_LowLevel())
```

<a id="sym-1416609"></a>

## Chaos::FSingleParticlePhysicsProxy::GetRigidParticleUnsafe

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 165 · function

```
const FPBDRigidParticle * Chaos::FSingleParticlePhysicsProxy::GetRigidParticleUnsafe() const
```

AST · строки 165–168

```
167 Возвращает static_cast<const FPBDRigidParticle*>(GetParticle_LowLevel())
```

<a id="sym-1416610"></a>

## Chaos::FSingleParticlePhysicsProxy::GetPhysicsObject

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 170 · function

```
FPhysicsObjectHandle Chaos::FSingleParticlePhysicsProxy::GetPhysicsObject()
```

Возвращает результат Reference.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 170–173

```
172 Возвращает Reference.Get()
```

<a id="sym-1416611"></a>

## Chaos::FSingleParticlePhysicsProxy::GetPhysicsObject

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 175 · function

```
const FPhysicsObjectHandle Chaos::FSingleParticlePhysicsProxy::GetPhysicsObject() const
```

Возвращает результат Reference.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 175–178

```
177 Возвращает Reference.Get()
```

<a id="sym-1416612"></a>

## Chaos::FSingleParticlePhysicsProxy::GetOrCreateErrorInterpolationData

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 182 · function

```
ErrorDataType * Chaos::FSingleParticlePhysicsProxy::GetOrCreateErrorInterpolationData()
```

AST · строки 182–194

```
184 Если (!InterpolationData.IsValid())
186   Записывает в InterpolationData значение MakeUnique<ErrorDataType>()
188 Иначе
188   Если (InterpolationData.Get()->GetInterpolationType() != ErrorDataType::InterpolationType)
190     Записывает в InterpolationData значение MakeUnique<ErrorDataType>(InterpolationData.Get()->GetPullDataInterpIdx_External(), InterpolationData.Get()->GetInterpChannel_External())
193 Возвращает static_cast<ErrorDataType*>(InterpolationData.Get())
```

<a id="sym-1416613"></a>

## Chaos::FSingleParticlePhysicsProxy::GetErrorInterpolationData

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 197 · function

```
const ErrorDataType * Chaos::FSingleParticlePhysicsProxy::GetErrorInterpolationData() const
```

AST · строки 197–200

```
199 Возвращает static_cast<ErrorDataType*>(InterpolationData.Get())
```

<a id="sym-1416614"></a>

## Chaos::FSingleParticlePhysicsProxy::FSingleParticlePhysicsProxy

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 213 · prototype

```
Chaos::FSingleParticlePhysicsProxy::FSingleParticlePhysicsProxy(TUniquePtr<PARTICLE_TYPE> && InParticle,FParticleHandle * InHandle,UObject * InOwner=nullptr)
```

[Разбор связанной реализации](symbols-1402.md#sym-1401027)

Комментарий исходника

```
use static Create
```

<a id="sym-1416615"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::TThreadedSingleParticlePhysicsProxyBase

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 220 · prototype

```
Chaos::TThreadedSingleParticlePhysicsProxyBase::TThreadedSingleParticlePhysicsProxyBase()
```

Явное объявление · строки 220–220

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1416616"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::GetProxy

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 223 · function

```
FSingleParticlePhysicsProxy * Chaos::TThreadedSingleParticlePhysicsProxyBase::GetProxy()
```

AST · строки 223–223

```
223 Возвращает static_cast<FSingleParticlePhysicsProxy*>(this)
```

<a id="sym-1416617"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::CanTreatAsKinematic

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 225 · function

```
bool Chaos::TThreadedSingleParticlePhysicsProxyBase::CanTreatAsKinematic() const
```

AST · строки 225–228

```
227 Возвращает Read([](auto* Particle) { return Particle->CastToKinematicParticle() != nullptr; })
```

<a id="sym-1416618"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::CanTreatAsKinematic::__anon9fe195250102

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 227 · function

```
Chaos::TThreadedSingleParticlePhysicsProxyBase::CanTreatAsKinematic::__anon9fe195250102(auto* Particle)
```

Лямбда AST · строки 227–227

```
227 Захват лямбды — []
227 Возвращает Particle->CastToKinematicParticle() != nullptr
```

<a id="sym-1416619"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::CanTreatAsRigid

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 230 · function

```
bool Chaos::TThreadedSingleParticlePhysicsProxyBase::CanTreatAsRigid() const
```

AST · строки 230–233

```
232 Возвращает Read([](auto* Particle) { return Particle->CastToRigidParticle() != nullptr; })
```

<a id="sym-1416620"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::CanTreatAsRigid::__anon9fe195250202

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 232 · function

```
Chaos::TThreadedSingleParticlePhysicsProxyBase::CanTreatAsRigid::__anon9fe195250202(auto* Particle)
```

Лямбда AST · строки 232–232

```
232 Захват лямбды — []
232 Возвращает Particle->CastToRigidParticle() != nullptr
```

<a id="sym-1416621"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::X

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 236 · function

```
const FVec3 & Chaos::TThreadedSingleParticlePhysicsProxyBase::X() const
```

Границы Ctags · строки 236–236

```
236 Возвращает ReadRef([](auto* Particle) -> const auto& { return Particle->GetX(); })
```

<a id="sym-1416622"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::X::__anon9fe195250302

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 236 · function

```
const auto & Chaos::TThreadedSingleParticlePhysicsProxyBase::X::__anon9fe195250302(auto* Particle)
```

Лямбда AST · строки 236–236

```
236 Захват лямбды — []
236 Возвращает Particle->GetX()
```

<a id="sym-1416623"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::GetX

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 237 · function

```
const FVec3 & Chaos::TThreadedSingleParticlePhysicsProxyBase::GetX() const
```

Границы Ctags · строки 237–237

```
237 Возвращает ReadRef([](auto* Particle) -> const auto& { return Particle->GetX(); })
```

<a id="sym-1416624"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::GetX::__anon9fe195250402

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 237 · function

```
const auto & Chaos::TThreadedSingleParticlePhysicsProxyBase::GetX::__anon9fe195250402(auto* Particle)
```

Лямбда AST · строки 237–237

```
237 Захват лямбды — []
237 Возвращает Particle->GetX()
```

<a id="sym-1416625"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::SetXBase

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 240 · function

```
void Chaos::TThreadedSingleParticlePhysicsProxyBase::SetXBase(const FVec3 & InX,bool bInvalidate=true)
```

AST · строки 240–251

```
240 Вызывает Write([&InX, bInvalidate, this](auto* Particle) { if (bInvalidate) { auto Dyn = Particle->CastToRigidParticle(); if (Dyn && Dyn->ObjectState() == EObjectStateType::Sleeping) { SetObjectStateHelper(*GetProxy(), *Dyn, EObjectStateType::Dynamic, true); } } Particle->SetX(InX, bInvalidate); })
```

<a id="sym-1416626"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::SetXBase::__anon9fe195250502

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 241 · function

```
Chaos::TThreadedSingleParticlePhysicsProxyBase::SetXBase::__anon9fe195250502(auto* Particle)
```

Лямбда AST · строки 241–251

```
240 Захват лямбды — [&InX, bInvalidate, this]
242 Если (bInvalidate)
244   Объявляет — auto Dyn = Particle->CastToRigidParticle();
245   Если (Dyn && Dyn->ObjectState() == EObjectStateType::Sleeping)
247     Вызывает SetObjectStateHelper(*GetProxy(), *Dyn, EObjectStateType::Dynamic, true)
250 Вызывает Particle->SetX(InX, bInvalidate)
```

<a id="sym-1416627"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::UniqueIdx

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 254 · function

```
FUniqueIdx Chaos::TThreadedSingleParticlePhysicsProxyBase::UniqueIdx() const
```

AST · строки 254–254

```
254 Возвращает Read([](auto* Particle) { return Particle->UniqueIdx(); })
```

<a id="sym-1416628"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::UniqueIdx::__anon9fe195250602

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 254 · function

```
Chaos::TThreadedSingleParticlePhysicsProxyBase::UniqueIdx::__anon9fe195250602(auto* Particle)
```

Лямбда AST · строки 254–254

```
254 Захват лямбды — []
254 Возвращает Particle->UniqueIdx()
```

<a id="sym-1416629"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::SetUniqueIdx

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 255 · function

```
void Chaos::TThreadedSingleParticlePhysicsProxyBase::SetUniqueIdx(const FUniqueIdx UniqueIdx,bool bInvalidate=true)
```

AST · строки 255–255

```
255 Вызывает Write([UniqueIdx, bInvalidate](auto* Particle) { Particle->SetUniqueIdx(UniqueIdx, bInvalidate); })
```

<a id="sym-1416630"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::SetUniqueIdx::__anon9fe195250702

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 255 · function

```
Chaos::TThreadedSingleParticlePhysicsProxyBase::SetUniqueIdx::__anon9fe195250702(auto* Particle)
```

Лямбда AST · строки 255–255

```
255 Захват лямбды — [UniqueIdx, bInvalidate]
255 Вызывает Particle->SetUniqueIdx(UniqueIdx, bInvalidate)
```

<a id="sym-1416631"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::R

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 257 · function

```
FRotation3 Chaos::TThreadedSingleParticlePhysicsProxyBase::R() const
```

AST · строки 257–257

```
257 Возвращает Read([](auto* Particle) -> const auto { return Particle->GetR(); })
```

<a id="sym-1416632"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::R::__anon9fe195250802

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 257 · function

```
const auto Chaos::TThreadedSingleParticlePhysicsProxyBase::R::__anon9fe195250802(auto* Particle)
```

Лямбда AST · строки 257–257

```
257 Захват лямбды — []
257 Возвращает Particle->GetR()
```

<a id="sym-1416633"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::GetR

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 258 · function

```
FRotation3 Chaos::TThreadedSingleParticlePhysicsProxyBase::GetR() const
```

AST · строки 258–258

```
258 Возвращает Read([](auto* Particle) -> const auto { return Particle->GetR(); })
```

<a id="sym-1416634"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::GetR::__anon9fe195250902

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 258 · function

```
const auto Chaos::TThreadedSingleParticlePhysicsProxyBase::GetR::__anon9fe195250902(auto* Particle)
```

Лямбда AST · строки 258–258

```
258 Захват лямбды — []
258 Возвращает Particle->GetR()
```

<a id="sym-1416635"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::SetRBase

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 261 · function

```
void Chaos::TThreadedSingleParticlePhysicsProxyBase::SetRBase(const FRotation3 & InR,bool bInvalidate=true)
```

AST · строки 261–272

```
261 Вызывает Write([&InR, bInvalidate, this](auto* Particle) { if (bInvalidate) { auto Dyn = Particle->CastToRigidParticle(); if (Dyn && Dyn->ObjectState() == EObjectStateType::Sleeping) { SetObjectStateHelper(*GetProxy(), *Dyn, EObjectStateType::Dynamic, true); } } Particle->SetR(InR, bInvalidate); })
```

<a id="sym-1416636"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::SetRBase::__anon9fe195250a02

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 262 · function

```
Chaos::TThreadedSingleParticlePhysicsProxyBase::SetRBase::__anon9fe195250a02(auto* Particle)
```

Лямбда AST · строки 262–272

```
261 Захват лямбды — [&InR, bInvalidate, this]
263 Если (bInvalidate)
265   Объявляет — auto Dyn = Particle->CastToRigidParticle();
266   Если (Dyn && Dyn->ObjectState() == EObjectStateType::Sleeping)
268     Вызывает SetObjectStateHelper(*GetProxy(), *Dyn, EObjectStateType::Dynamic, true)
271 Вызывает Particle->SetR(InR, bInvalidate)
```

<a id="sym-1416637"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::SharedGeometryLowLevel

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 276 · function

```
const TSharedPtr<FImplicitObject,ESPMode::ThreadSafe> & Chaos::TThreadedSingleParticlePhysicsProxyBase::SharedGeometryLowLevel() const
```

Границы Ctags · строки 276–281

```
278 Вызывает check(false)
279 Объявляет — static TSharedPtr<FImplicitObject, ESPMode::ThreadSafe> DummyPtr(nullptr);
280 Возвращает DummyPtr
```

<a id="sym-1416638"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::DebugName

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 285 · function

```
const TSharedPtr<FString,ESPMode::ThreadSafe> & Chaos::TThreadedSingleParticlePhysicsProxyBase::DebugName() const
```

Границы Ctags · строки 285–285

```
285 Возвращает ReadRef([](auto* Ptr) -> const auto& { return Ptr->DebugName(); })
```

<a id="sym-1416639"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::DebugName::__anon9fe195250b02

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 285 · function

```
const auto & Chaos::TThreadedSingleParticlePhysicsProxyBase::DebugName::__anon9fe195250b02(auto* Ptr)
```

Лямбда AST · строки 285–285

```
285 Захват лямбды — []
285 Возвращает Ptr->DebugName()
```

<a id="sym-1416640"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::SetDebugName

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 286 · function

```
void Chaos::TThreadedSingleParticlePhysicsProxyBase::SetDebugName(const TSharedPtr<FString,ESPMode::ThreadSafe> & InDebugName)
```

AST · строки 286–286

```
286 Вызывает Write([&InDebugName](auto* Ptr) { Ptr->SetDebugName(InDebugName); })
```

<a id="sym-1416641"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::SetDebugName::__anon9fe195250c02

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 286 · function

```
Chaos::TThreadedSingleParticlePhysicsProxyBase::SetDebugName::__anon9fe195250c02(auto* Ptr)
```

Лямбда AST · строки 286–286

```
286 Захват лямбды — [&InDebugName]
286 Вызывает Ptr->SetDebugName(InDebugName)
```

<a id="sym-1416642"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::GetGeometry

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 289 · function

```
const FImplicitObjectRef Chaos::TThreadedSingleParticlePhysicsProxyBase::GetGeometry() const
```

AST · строки 289–289

```
289 Возвращает Read([](auto* Ptr) { FImplicitObjectRef ImplicitRef = Ptr->GetGeometry(); return ImplicitRef; })
```

<a id="sym-1416643"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::GetGeometry::__anon9fe195250d02

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 289 · function

```
Chaos::TThreadedSingleParticlePhysicsProxyBase::GetGeometry::__anon9fe195250d02(auto* Ptr)
```

Лямбда AST · строки 289–289

```
289 Захват лямбды — []
289 Объявляет — FImplicitObjectRef ImplicitRef = Ptr->GetGeometry();
289 Возвращает ImplicitRef
```

<a id="sym-1416644"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::Geometry

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 292 · function

```
TSerializablePtr<FImplicitObject> Chaos::TThreadedSingleParticlePhysicsProxyBase::Geometry() const
```

AST · строки 292–292

```
292 Вызывает check(false)
292 Возвращает TSerializablePtr<FImplicitObject>()
```

<a id="sym-1416645"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::ShapesArray

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 294 · function

```
const FShapesArray & Chaos::TThreadedSingleParticlePhysicsProxyBase::ShapesArray() const
```

Границы Ctags · строки 294–294

```
294 Возвращает ReadRef([](auto* Ptr) -> const auto& { return Ptr->ShapesArray(); })
```

<a id="sym-1416646"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::ShapesArray::__anon9fe195250e02

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 294 · function

```
const auto & Chaos::TThreadedSingleParticlePhysicsProxyBase::ShapesArray::__anon9fe195250e02(auto* Ptr)
```

Лямбда AST · строки 294–294

```
294 Захват лямбды — []
294 Возвращает Ptr->ShapesArray()
```

<a id="sym-1416647"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::ObjectState

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 296 · function

```
EObjectStateType Chaos::TThreadedSingleParticlePhysicsProxyBase::ObjectState() const
```

AST · строки 296–296

```
296 Возвращает Read([](auto* Ptr) { return Ptr->ObjectState(); })
```

<a id="sym-1416648"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::ObjectState::__anon9fe195250f02

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 296 · function

```
Chaos::TThreadedSingleParticlePhysicsProxyBase::ObjectState::__anon9fe195250f02(auto* Ptr)
```

Лямбда AST · строки 296–296

```
296 Захват лямбды — []
296 Возвращает Ptr->ObjectState()
```

<a id="sym-1416649"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::ObjectType

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 298 · function

```
EParticleType Chaos::TThreadedSingleParticlePhysicsProxyBase::ObjectType() const
```

AST · строки 298–298

```
298 Возвращает Read([](auto* Ptr) { return Ptr->ObjectType(); })
```

<a id="sym-1416650"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::ObjectType::__anon9fe195251002

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 298 · function

```
Chaos::TThreadedSingleParticlePhysicsProxyBase::ObjectType::__anon9fe195251002(auto* Ptr)
```

Лямбда AST · строки 298–298

```
298 Захват лямбды — []
298 Возвращает Ptr->ObjectType()
```

<a id="sym-1416651"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::SpatialIdx

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 300 · function

```
FSpatialAccelerationIdx Chaos::TThreadedSingleParticlePhysicsProxyBase::SpatialIdx() const
```

AST · строки 300–300

```
300 Возвращает Read([](auto* Ptr) { return Ptr->SpatialIdx(); })
```

<a id="sym-1416652"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::SpatialIdx::__anon9fe195251102

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 300 · function

```
Chaos::TThreadedSingleParticlePhysicsProxyBase::SpatialIdx::__anon9fe195251102(auto* Ptr)
```

Лямбда AST · строки 300–300

```
300 Захват лямбды — []
300 Возвращает Ptr->SpatialIdx()
```

<a id="sym-1416653"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::SetSpatialIdx

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 301 · function

```
void Chaos::TThreadedSingleParticlePhysicsProxyBase::SetSpatialIdx(FSpatialAccelerationIdx Idx)
```

AST · строки 301–301

```
301 Вызывает Write([Idx](auto* Ptr) { Ptr->SetSpatialIdx(Idx); })
```

<a id="sym-1416654"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::SetSpatialIdx::__anon9fe195251202

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 301 · function

```
Chaos::TThreadedSingleParticlePhysicsProxyBase::SetSpatialIdx::__anon9fe195251202(auto* Ptr)
```

Лямбда AST · строки 301–301

```
301 Захват лямбды — [Idx]
301 Вызывает Ptr->SetSpatialIdx(Idx)
```

<a id="sym-1416655"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::V

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 304 · function

```
const FVec3 Chaos::TThreadedSingleParticlePhysicsProxyBase::V() const
```

AST · строки 304–315

```
306 Возвращает Read([](auto* Particle) { if (auto Kinematic = Particle->CastToKinematicParticle()) { return Kinematic->GetV(); } return FVec3(0); })
```

<a id="sym-1416656"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::V::__anon9fe195251302

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 307 · function

```
Chaos::TThreadedSingleParticlePhysicsProxyBase::V::__anon9fe195251302(auto* Particle)
```

Лямбда AST · строки 307–314

```
306 Захват лямбды — []
308 Если (auto Kinematic = Particle->CastToKinematicParticle())
310   Возвращает Kinematic->GetV()
313 Возвращает FVec3(0)
```

<a id="sym-1416657"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::GetV

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 316 · function

```
const FVec3 Chaos::TThreadedSingleParticlePhysicsProxyBase::GetV() const
```

Возвращает результат V без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 316–319

```
318 Возвращает V()
```

<a id="sym-1416658"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::SetVBase

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 322 · function

```
void Chaos::TThreadedSingleParticlePhysicsProxyBase::SetVBase(const FVec3 & InV,bool bInvalidate=true)
```

AST · строки 322–340

```
324 Вызывает Write([&InV, bInvalidate, this](auto* Particle) { if (auto Kinematic = Particle->CastToKinematicParticle()) { if (bInvalidate) { auto Dyn = Particle->CastToRigidParticle(); if (Dyn && Dyn->ObjectState() == EObjectStateType::Sleeping && !InV.IsNearlyZero()) { SetObjectStateHelper(*GetProxy(), *Dyn, EObjectStateType::Dynamic, true); } } Kinematic->SetV(InV, bInvalidate); } })
```

<a id="sym-1416659"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::SetVBase::__anon9fe195251402

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 325 · function

```
Chaos::TThreadedSingleParticlePhysicsProxyBase::SetVBase::__anon9fe195251402(auto* Particle)
```

Лямбда AST · строки 325–339

```
324 Захват лямбды — [&InV, bInvalidate, this]
326 Если (auto Kinematic = Particle->CastToKinematicParticle())
328   Если (bInvalidate)
330     Объявляет — auto Dyn = Particle->CastToRigidParticle();
331     Если (Dyn && Dyn->ObjectState() == EObjectStateType::Sleeping && !InV.IsNearlyZero())
333       Вызывает SetObjectStateHelper(*GetProxy(), *Dyn, EObjectStateType::Dynamic, true)
337   Вызывает Kinematic->SetV(InV, bInvalidate)
```

<a id="sym-1416660"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::W

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 343 · function

```
const FVec3 Chaos::TThreadedSingleParticlePhysicsProxyBase::W() const
```

AST · строки 343–354

```
345 Возвращает Read([](auto* Particle) { if (auto Kinematic = Particle->CastToKinematicParticle()) { return Kinematic->GetW(); } return FVec3(0); })
```

<a id="sym-1416661"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::W::__anon9fe195251502

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 346 · function

```
Chaos::TThreadedSingleParticlePhysicsProxyBase::W::__anon9fe195251502(auto* Particle)
```

Лямбда AST · строки 346–353

```
345 Захват лямбды — []
347 Если (auto Kinematic = Particle->CastToKinematicParticle())
349   Возвращает Kinematic->GetW()
352 Возвращает FVec3(0)
```

<a id="sym-1416662"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::GetW

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 356 · function

```
const FVec3 Chaos::TThreadedSingleParticlePhysicsProxyBase::GetW() const
```

Возвращает результат W без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 356–359

```
358 Возвращает W()
```

<a id="sym-1416663"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::SetWBase

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 362 · function

```
void Chaos::TThreadedSingleParticlePhysicsProxyBase::SetWBase(const FVec3 & InW,bool bInvalidate=true)
```

AST · строки 362–380

```
364 Вызывает Write([&InW, bInvalidate, this](auto* Particle) { if (auto Kinematic = Particle->CastToKinematicParticle()) { if (bInvalidate) { auto Dyn = Particle->CastToRigidParticle(); if (Dyn && Dyn->ObjectState() == EObjectStateType::Sleeping && !InW.IsNearlyZero()) { SetObjectStateHelper(*GetProxy(), *Dyn, EObjectStateType::Dynamic, true); } } Kinematic->SetW(InW, bInvalidate); } })
```

<a id="sym-1416664"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::SetWBase::__anon9fe195251602

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 365 · function

```
Chaos::TThreadedSingleParticlePhysicsProxyBase::SetWBase::__anon9fe195251602(auto* Particle)
```

Лямбда AST · строки 365–379

```
364 Захват лямбды — [&InW, bInvalidate, this]
366 Если (auto Kinematic = Particle->CastToKinematicParticle())
368   Если (bInvalidate)
370     Объявляет — auto Dyn = Particle->CastToRigidParticle();
371     Если (Dyn && Dyn->ObjectState() == EObjectStateType::Sleeping && !InW.IsNearlyZero())
373       Вызывает SetObjectStateHelper(*GetProxy(), *Dyn, EObjectStateType::Dynamic, true)
377   Вызывает Kinematic->SetW(InW, bInvalidate)
```

<a id="sym-1416665"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::SetKinematicTarget

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 383 · function

```
void Chaos::TThreadedSingleParticlePhysicsProxyBase::SetKinematicTarget(const FRigidTransform3 & InTargetTransform,bool bInvalidate=true)
```

AST · строки 383–386

```
385 Вызывает SetKinematicTarget(FKinematicTarget::MakePositionTarget(InTargetTransform), bInvalidate)
```

<a id="sym-1416666"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::SetKinematicTarget

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 388 · function

```
void Chaos::TThreadedSingleParticlePhysicsProxyBase::SetKinematicTarget(const FKinematicTarget & InKinematicTarget,bool bInvalidate=true)
```

AST · строки 388–397

```
390 Вызывает Write([&InKinematicTarget, bInvalidate](auto* Ptr) { if (auto Kinematic = Ptr->CastToKinematicParticle()) { Kinematic->SetKinematicTarget(InKinematicTarget, bInvalidate); } })
```

<a id="sym-1416667"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::SetKinematicTarget::__anon9fe195251702

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 391 · function

```
Chaos::TThreadedSingleParticlePhysicsProxyBase::SetKinematicTarget::__anon9fe195251702(auto* Ptr)
```

Лямбда AST · строки 391–396

```
390 Захват лямбды — [&InKinematicTarget, bInvalidate]
392 Если (auto Kinematic = Ptr->CastToKinematicParticle())
394   Вызывает Kinematic->SetKinematicTarget(InKinematicTarget, bInvalidate)
```

<a id="sym-1416668"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::GravityEnabled

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 401 · function

```
bool Chaos::TThreadedSingleParticlePhysicsProxyBase::GravityEnabled() const
```

AST · строки 401–412

```
403 Возвращает Read([](auto* Particle) { if (auto Rigid = Particle->CastToRigidParticle()) { return Rigid->GravityEnabled(); } return false; })
```

<a id="sym-1416669"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::GravityEnabled::__anon9fe195251802

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 404 · function

```
Chaos::TThreadedSingleParticlePhysicsProxyBase::GravityEnabled::__anon9fe195251802(auto* Particle)
```

Лямбда AST · строки 404–411

```
403 Захват лямбды — []
405 Если (auto Rigid = Particle->CastToRigidParticle())
407   Возвращает Rigid->GravityEnabled()
410 Возвращает false
```

<a id="sym-1416670"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::SetGravityEnabled

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 414 · function

```
void Chaos::TThreadedSingleParticlePhysicsProxyBase::SetGravityEnabled(const bool InGravityEnabled)
```

AST · строки 414–423

```
416 Вызывает Write([InGravityEnabled](auto* Particle) { if (auto Rigid = Particle->CastToRigidParticle()) { return Rigid->SetGravityEnabled(InGravityEnabled); } })
```

<a id="sym-1416671"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::SetGravityEnabled::__anon9fe195251902

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 417 · function

```
Chaos::TThreadedSingleParticlePhysicsProxyBase::SetGravityEnabled::__anon9fe195251902(auto* Particle)
```

Лямбда AST · строки 417–422

```
416 Захват лямбды — [InGravityEnabled]
418 Если (auto Rigid = Particle->CastToRigidParticle())
420   Возвращает Rigid->SetGravityEnabled(InGravityEnabled)
```

<a id="sym-1416672"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::GravityGroupIndex

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 425 · function

```
int32 Chaos::TThreadedSingleParticlePhysicsProxyBase::GravityGroupIndex() const
```

AST · строки 425–436

```
427 Возвращает Read([](auto* Particle) { if (auto Rigid = Particle->CastToRigidParticle()) { return Rigid->GravityGroupIndex(); } return -1; })
```

<a id="sym-1416673"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::GravityGroupIndex::__anon9fe195251a02

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 428 · function

```
Chaos::TThreadedSingleParticlePhysicsProxyBase::GravityGroupIndex::__anon9fe195251a02(auto* Particle)
```

Лямбда AST · строки 428–435

```
427 Захват лямбды — []
429 Если (auto Rigid = Particle->CastToRigidParticle())
431   Возвращает Rigid->GravityGroupIndex()
434 Возвращает -1
```

<a id="sym-1416674"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::SetGravityGroupIndex

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 438 · function

```
void Chaos::TThreadedSingleParticlePhysicsProxyBase::SetGravityGroupIndex(const uint32 InGravityGroupIndex)
```

AST · строки 438–447

```
440 Вызывает Write([InGravityGroupIndex](auto* Particle) { if (auto Rigid = Particle->CastToRigidParticle()) { return Rigid->SetGravityGroupIndex(InGravityGroupIndex); } })
```

<a id="sym-1416675"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::SetGravityGroupIndex::__anon9fe195251b02

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 441 · function

```
Chaos::TThreadedSingleParticlePhysicsProxyBase::SetGravityGroupIndex::__anon9fe195251b02(auto* Particle)
```

Лямбда AST · строки 441–446

```
440 Захват лямбды — [InGravityGroupIndex]
442 Если (auto Rigid = Particle->CastToRigidParticle())
444   Возвращает Rigid->SetGravityGroupIndex(InGravityGroupIndex)
```

<a id="sym-1416676"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::UpdateKinematicFromSimulation

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 449 · function

```
bool Chaos::TThreadedSingleParticlePhysicsProxyBase::UpdateKinematicFromSimulation() const
```

AST · строки 449–460

```
451 Возвращает Read([](auto* Particle) { if (auto Rigid = Particle->CastToRigidParticle()) { return Rigid->UpdateKinematicFromSimulation(); } return false; })
```

<a id="sym-1416677"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::UpdateKinematicFromSimulation::__anon9fe195251c02

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 452 · function

```
Chaos::TThreadedSingleParticlePhysicsProxyBase::UpdateKinematicFromSimulation::__anon9fe195251c02(auto* Particle)
```

Лямбда AST · строки 452–459

```
451 Захват лямбды — []
453 Если (auto Rigid = Particle->CastToRigidParticle())
455   Возвращает Rigid->UpdateKinematicFromSimulation()
458 Возвращает false
```

<a id="sym-1416678"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::SetUpdateKinematicFromSimulation

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 462 · function

```
void Chaos::TThreadedSingleParticlePhysicsProxyBase::SetUpdateKinematicFromSimulation(const bool InUpdateKinematicFromSimulation)
```

AST · строки 462–471

```
464 Вызывает Write([InUpdateKinematicFromSimulation](auto* Particle) { if (auto Rigid = Particle->CastToRigidParticle()) { return Rigid->SetUpdateKinematicFromSimulation(InUpdateKinematicFromSimulation); } })
```

<a id="sym-1416679"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::SetUpdateKinematicFromSimulation::__anon9fe195251d02

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 465 · function

```
Chaos::TThreadedSingleParticlePhysicsProxyBase::SetUpdateKinematicFromSimulation::__anon9fe195251d02(auto* Particle)
```

Лямбда AST · строки 465–470

```
464 Захват лямбды — [InUpdateKinematicFromSimulation]
466 Если (auto Rigid = Particle->CastToRigidParticle())
468   Возвращает Rigid->SetUpdateKinematicFromSimulation(InUpdateKinematicFromSimulation)
```

<a id="sym-1416680"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::GyroscopicTorqueEnabled

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 473 · function

```
bool Chaos::TThreadedSingleParticlePhysicsProxyBase::GyroscopicTorqueEnabled() const
```

AST · строки 473–484

```
475 Возвращает Read([](auto* Particle) { if (auto Rigid = Particle->CastToRigidParticle()) { return Rigid->GyroscopicTorqueEnabled(); } return false; })
```

<a id="sym-1416681"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::GyroscopicTorqueEnabled::__anon9fe195251e02

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 476 · function

```
Chaos::TThreadedSingleParticlePhysicsProxyBase::GyroscopicTorqueEnabled::__anon9fe195251e02(auto* Particle)
```

Лямбда AST · строки 476–483

```
475 Захват лямбды — []
477 Если (auto Rigid = Particle->CastToRigidParticle())
479   Возвращает Rigid->GyroscopicTorqueEnabled()
482 Возвращает false
```

<a id="sym-1416682"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::SetGyroscopicTorqueEnabled

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 486 · function

```
void Chaos::TThreadedSingleParticlePhysicsProxyBase::SetGyroscopicTorqueEnabled(const bool InGyroscopicTorqueEnabled)
```

AST · строки 486–495

```
488 Вызывает Write([InGyroscopicTorqueEnabled](auto* Particle) { if (auto Rigid = Particle->CastToRigidParticle()) { return Rigid->SetGyroscopicTorqueEnabled(InGyroscopicTorqueEnabled); } })
```

<a id="sym-1416683"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::SetGyroscopicTorqueEnabled::__anon9fe195251f02

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 489 · function

```
Chaos::TThreadedSingleParticlePhysicsProxyBase::SetGyroscopicTorqueEnabled::__anon9fe195251f02(auto* Particle)
```

Лямбда AST · строки 489–494

```
488 Захват лямбды — [InGyroscopicTorqueEnabled]
490 Если (auto Rigid = Particle->CastToRigidParticle())
492   Возвращает Rigid->SetGyroscopicTorqueEnabled(InGyroscopicTorqueEnabled)
```

<a id="sym-1416684"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::CCDEnabled

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 497 · function

```
bool Chaos::TThreadedSingleParticlePhysicsProxyBase::CCDEnabled() const
```

AST · строки 497–508

```
499 Возвращает Read([](auto* Particle) { if (auto Rigid = Particle->CastToRigidParticle()) { return Rigid->CCDEnabled(); } return false; })
```

<a id="sym-1416685"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::CCDEnabled::__anon9fe195252002

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 500 · function

```
Chaos::TThreadedSingleParticlePhysicsProxyBase::CCDEnabled::__anon9fe195252002(auto* Particle)
```

Лямбда AST · строки 500–507

```
499 Захват лямбды — []
501 Если (auto Rigid = Particle->CastToRigidParticle())
503   Возвращает Rigid->CCDEnabled()
506 Возвращает false
```

<a id="sym-1416686"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::SetCCDEnabled

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 510 · function

```
void Chaos::TThreadedSingleParticlePhysicsProxyBase::SetCCDEnabled(const bool InCCDEnabled)
```

AST · строки 510–519

```
512 Вызывает Write([InCCDEnabled](auto* Particle) { if (auto Rigid = Particle->CastToRigidParticle()) { return Rigid->SetCCDEnabled(InCCDEnabled); } })
```

<a id="sym-1416687"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::SetCCDEnabled::__anon9fe195252102

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 513 · function

```
Chaos::TThreadedSingleParticlePhysicsProxyBase::SetCCDEnabled::__anon9fe195252102(auto* Particle)
```

Лямбда AST · строки 513–518

```
512 Захват лямбды — [InCCDEnabled]
514 Если (auto Rigid = Particle->CastToRigidParticle())
516   Возвращает Rigid->SetCCDEnabled(InCCDEnabled)
```

<a id="sym-1416688"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::MACDEnabled

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 521 · function

```
bool Chaos::TThreadedSingleParticlePhysicsProxyBase::MACDEnabled() const
```

AST · строки 521–532

```
523 Возвращает Read([](auto* Particle) { if (auto Rigid = Particle->CastToRigidParticle()) { return Rigid->MACDEnabled(); } return false; })
```

<a id="sym-1416689"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::MACDEnabled::__anon9fe195252202

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 524 · function

```
Chaos::TThreadedSingleParticlePhysicsProxyBase::MACDEnabled::__anon9fe195252202(auto* Particle)
```

Лямбда AST · строки 524–531

```
523 Захват лямбды — []
525 Если (auto Rigid = Particle->CastToRigidParticle())
527   Возвращает Rigid->MACDEnabled()
530 Возвращает false
```

<a id="sym-1416690"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::SetMACDEnabled

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 534 · function

```
void Chaos::TThreadedSingleParticlePhysicsProxyBase::SetMACDEnabled(const bool InMACDEnabled)
```

AST · строки 534–543

```
536 Вызывает Write([InMACDEnabled](auto* Particle) { if (auto Rigid = Particle->CastToRigidParticle()) { return Rigid->SetMACDEnabled(InMACDEnabled); } })
```

<a id="sym-1416691"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::SetMACDEnabled::__anon9fe195252302

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 537 · function

```
Chaos::TThreadedSingleParticlePhysicsProxyBase::SetMACDEnabled::__anon9fe195252302(auto* Particle)
```

Лямбда AST · строки 537–542

```
536 Захват лямбды — [InMACDEnabled]
538 Если (auto Rigid = Particle->CastToRigidParticle())
540   Возвращает Rigid->SetMACDEnabled(InMACDEnabled)
```

<a id="sym-1416692"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::PartialIslandSleepAllowed

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 545 · function

```
bool Chaos::TThreadedSingleParticlePhysicsProxyBase::PartialIslandSleepAllowed() const
```

AST · строки 545–556

```
547 Возвращает Read([](auto* Particle) { if (auto Rigid = Particle->CastToRigidParticle()) { return Rigid->PartialIslandSleepAllowed(); } return false; })
```

<a id="sym-1416693"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::PartialIslandSleepAllowed::__anon9fe195252402

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 548 · function

```
Chaos::TThreadedSingleParticlePhysicsProxyBase::PartialIslandSleepAllowed::__anon9fe195252402(auto* Particle)
```

Лямбда AST · строки 548–555

```
547 Захват лямбды — []
549 Если (auto Rigid = Particle->CastToRigidParticle())
551   Возвращает Rigid->PartialIslandSleepAllowed()
554 Возвращает false
```

<a id="sym-1416694"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::SetPartialIslandSleepAllowed

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 558 · function

```
void Chaos::TThreadedSingleParticlePhysicsProxyBase::SetPartialIslandSleepAllowed(const bool InPartialIslandSleepAllowed)
```

AST · строки 558–567

```
560 Вызывает Write([InPartialIslandSleepAllowed](auto* Particle) { if (auto Rigid = Particle->CastToRigidParticle()) { return Rigid->SetPartialIslandSleepAllowed(InPartialIslandSleepAllowed); } })
```

<a id="sym-1416695"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::SetPartialIslandSleepAllowed::__anon9fe195252502

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 561 · function

```
Chaos::TThreadedSingleParticlePhysicsProxyBase::SetPartialIslandSleepAllowed::__anon9fe195252502(auto* Particle)
```

Лямбда AST · строки 561–566

```
560 Захват лямбды — [InPartialIslandSleepAllowed]
562 Если (auto Rigid = Particle->CastToRigidParticle())
564   Возвращает Rigid->SetPartialIslandSleepAllowed(InPartialIslandSleepAllowed)
```

<a id="sym-1416696"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::SetPositionSolverIterations

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 569 · function

```
void Chaos::TThreadedSingleParticlePhysicsProxyBase::SetPositionSolverIterations(const int32 PositionSolverIterationsIn)
```

AST · строки 569–578

```
571 Вызывает Write([PositionSolverIterationsIn](auto* Particle) { if (auto Rigid = Particle->CastToRigidParticle()) { return Rigid->SetPositionSolverIterations(PositionSolverIterationsIn); } })
```

<a id="sym-1416697"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::SetPositionSolverIterations::__anon9fe195252602

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 572 · function

```
Chaos::TThreadedSingleParticlePhysicsProxyBase::SetPositionSolverIterations::__anon9fe195252602(auto* Particle)
```

Лямбда AST · строки 572–577

```
571 Захват лямбды — [PositionSolverIterationsIn]
573 Если (auto Rigid = Particle->CastToRigidParticle())
575   Возвращает Rigid->SetPositionSolverIterations(PositionSolverIterationsIn)
```

<a id="sym-1416698"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::SetVelocitySolverIterations

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 580 · function

```
void Chaos::TThreadedSingleParticlePhysicsProxyBase::SetVelocitySolverIterations(const int32 VelocitySolverIterationsIn)
```

AST · строки 580–589

```
582 Вызывает Write([VelocitySolverIterationsIn](auto* Particle) { if (auto Rigid = Particle->CastToRigidParticle()) { return Rigid->SetVelocitySolverIterations(VelocitySolverIterationsIn); } })
```

<a id="sym-1416699"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::SetVelocitySolverIterations::__anon9fe195252702

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 583 · function

```
Chaos::TThreadedSingleParticlePhysicsProxyBase::SetVelocitySolverIterations::__anon9fe195252702(auto* Particle)
```

Лямбда AST · строки 583–588

```
582 Захват лямбды — [VelocitySolverIterationsIn]
584 Если (auto Rigid = Particle->CastToRigidParticle())
586   Возвращает Rigid->SetVelocitySolverIterations(VelocitySolverIterationsIn)
```

<a id="sym-1416700"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::SetProjectionSolverIterations

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 591 · function

```
void Chaos::TThreadedSingleParticlePhysicsProxyBase::SetProjectionSolverIterations(const int32 ProjectionSolverIterationsIn)
```

AST · строки 591–600

```
593 Вызывает Write([ProjectionSolverIterationsIn](auto* Particle) { if (auto Rigid = Particle->CastToRigidParticle()) { return Rigid->SetProjectionSolverIterations(ProjectionSolverIterationsIn); } })
```

<a id="sym-1416701"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::SetProjectionSolverIterations::__anon9fe195252802

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 594 · function

```
Chaos::TThreadedSingleParticlePhysicsProxyBase::SetProjectionSolverIterations::__anon9fe195252802(auto* Particle)
```

Лямбда AST · строки 594–599

```
593 Захват лямбды — [ProjectionSolverIterationsIn]
595 Если (auto Rigid = Particle->CastToRigidParticle())
597   Возвращает Rigid->SetProjectionSolverIterations(ProjectionSolverIterationsIn)
```

<a id="sym-1416702"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::OneWayInteraction

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 602 · function

```
bool Chaos::TThreadedSingleParticlePhysicsProxyBase::OneWayInteraction() const
```

AST · строки 602–613

```
604 Возвращает Read([](auto* Particle) { if (auto Rigid = Particle->CastToRigidParticle()) { return Rigid->OneWayInteraction(); } return false; })
```

<a id="sym-1416703"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::OneWayInteraction::__anon9fe195252902

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 605 · function

```
Chaos::TThreadedSingleParticlePhysicsProxyBase::OneWayInteraction::__anon9fe195252902(auto* Particle)
```

Лямбда AST · строки 605–612

```
604 Захват лямбды — []
606 Если (auto Rigid = Particle->CastToRigidParticle())
608   Возвращает Rigid->OneWayInteraction()
611 Возвращает false
```

<a id="sym-1416704"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::SetOneWayInteraction

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 615 · function

```
void Chaos::TThreadedSingleParticlePhysicsProxyBase::SetOneWayInteraction(const bool bInOneWayInteraction)
```

AST · строки 615–624

```
617 Вызывает Write([bInOneWayInteraction](auto* Particle) { if (auto Rigid = Particle->CastToRigidParticle()) { return Rigid->SetOneWayInteraction(bInOneWayInteraction); } })
```

<a id="sym-1416705"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::SetOneWayInteraction::__anon9fe195252a02

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 618 · function

```
Chaos::TThreadedSingleParticlePhysicsProxyBase::SetOneWayInteraction::__anon9fe195252a02(auto* Particle)
```

Лямбда AST · строки 618–623

```
617 Захват лямбды — [bInOneWayInteraction]
619 Если (auto Rigid = Particle->CastToRigidParticle())
621   Возвращает Rigid->SetOneWayInteraction(bInOneWayInteraction)
```

<a id="sym-1416706"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::InertiaConditioningEnabled

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 626 · function

```
bool Chaos::TThreadedSingleParticlePhysicsProxyBase::InertiaConditioningEnabled() const
```

AST · строки 626–637

```
628 Возвращает Read([](auto* Particle) { if (auto Rigid = Particle->CastToRigidParticle()) { return Rigid->InertiaConditioningEnabled(); } return false; })
```

<a id="sym-1416707"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::InertiaConditioningEnabled::__anon9fe195252b02

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 629 · function

```
Chaos::TThreadedSingleParticlePhysicsProxyBase::InertiaConditioningEnabled::__anon9fe195252b02(auto* Particle)
```

Лямбда AST · строки 629–636

```
628 Захват лямбды — []
630 Если (auto Rigid = Particle->CastToRigidParticle())
632   Возвращает Rigid->InertiaConditioningEnabled()
635 Возвращает false
```

<a id="sym-1416708"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::SetInertiaConditioningEnabled

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 639 · function

```
void Chaos::TThreadedSingleParticlePhysicsProxyBase::SetInertiaConditioningEnabled(const bool bInEnabled)
```

AST · строки 639–648

```
641 Вызывает Write([bInEnabled](auto* Particle) { if (auto Rigid = Particle->CastToRigidParticle()) { return Rigid->SetInertiaConditioningEnabled(bInEnabled); } })
```

<a id="sym-1416709"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::SetInertiaConditioningEnabled::__anon9fe195252c02

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 642 · function

```
Chaos::TThreadedSingleParticlePhysicsProxyBase::SetInertiaConditioningEnabled::__anon9fe195252c02(auto* Particle)
```

Лямбда AST · строки 642–647

```
641 Захват лямбды — [bInEnabled]
643 Если (auto Rigid = Particle->CastToRigidParticle())
645   Возвращает Rigid->SetInertiaConditioningEnabled(bInEnabled)
```

<a id="sym-1416710"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::ResimType

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 650 · function

```
EResimType Chaos::TThreadedSingleParticlePhysicsProxyBase::ResimType() const
```

AST · строки 650–661

```
652 Возвращает Read([](auto* Particle) { if (auto Rigid = Particle->CastToRigidParticle()) { return Rigid->ResimType(); } return EResimType::FrozenDuringResim; })
```

<a id="sym-1416711"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::ResimType::__anon9fe195252d02

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 653 · function

```
Chaos::TThreadedSingleParticlePhysicsProxyBase::ResimType::__anon9fe195252d02(auto* Particle)
```

Лямбда AST · строки 653–660

```
652 Захват лямбды — []
654 Если (auto Rigid = Particle->CastToRigidParticle())
656   Возвращает Rigid->ResimType()
659 Возвращает EResimType::FrozenDuringResim
```

<a id="sym-1416712"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::SetResimType

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 663 · function

```
void Chaos::TThreadedSingleParticlePhysicsProxyBase::SetResimType(EResimType ResimType)
```

AST · строки 663–672

```
665 Вызывает Write([ResimType](auto* Particle) { if (auto Rigid = Particle->CastToRigidParticle()) { return Rigid->SetResimType(ResimType); } })
```

<a id="sym-1416713"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::SetResimType::__anon9fe195252e02

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 666 · function

```
Chaos::TThreadedSingleParticlePhysicsProxyBase::SetResimType::__anon9fe195252e02(auto* Particle)
```

Лямбда AST · строки 666–671

```
665 Захват лямбды — [ResimType]
667 Если (auto Rigid = Particle->CastToRigidParticle())
669   Возвращает Rigid->SetResimType(ResimType)
```

<a id="sym-1416714"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::Acceleration

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 674 · function

```
const FVec3 Chaos::TThreadedSingleParticlePhysicsProxyBase::Acceleration() const
```

AST · строки 674–685

```
676 Возвращает Read([](auto* Particle) { if (auto Rigid = Particle->CastToRigidParticle()) { return Rigid->Acceleration(); } return FVec3(0); })
```

<a id="sym-1416715"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::Acceleration::__anon9fe195252f02

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 677 · function

```
Chaos::TThreadedSingleParticlePhysicsProxyBase::Acceleration::__anon9fe195252f02(auto* Particle)
```

Лямбда AST · строки 677–684

```
676 Захват лямбды — []
678 Если (auto Rigid = Particle->CastToRigidParticle())
680   Возвращает Rigid->Acceleration()
683 Возвращает FVec3(0)
```

<a id="sym-1416716"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::SetAcceleration

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 687 · function

```
void Chaos::TThreadedSingleParticlePhysicsProxyBase::SetAcceleration(const FVec3 & Acceleration,bool bInvalidate=true)
```

AST · строки 687–704

```
689 Вызывает Write([&Acceleration, bInvalidate, this](auto* Particle) { if (auto Rigid = Particle->CastToRigidParticle()) { if (Rigid->ObjectState() == EObjectStateType::Sleeping || Rigid->ObjectState() == EObjectStateType::Dynamic) { if (bInvalidate) { SetObjectStateHelper(*GetProxy(), *Rigid, EObjectStateType::Dynamic, true); } Rigid->SetAcceleration(Acceleration); } } })
```

<a id="sym-1416717"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::SetAcceleration::__anon9fe195253002

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 690 · function

```
Chaos::TThreadedSingleParticlePhysicsProxyBase::SetAcceleration::__anon9fe195253002(auto* Particle)
```

Лямбда AST · строки 690–703

```
689 Захват лямбды — [&Acceleration, bInvalidate, this]
691 Если (auto Rigid = Particle->CastToRigidParticle())
693   Если (Rigid->ObjectState() == EObjectStateType::Sleeping || Rigid->ObjectState() == EObjectStateType::Dynamic)
695     Если (bInvalidate)
697       Вызывает SetObjectStateHelper(*GetProxy(), *Rigid, EObjectStateType::Dynamic, true)
700     Вызывает Rigid->SetAcceleration(Acceleration)
```

<a id="sym-1416718"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::AddForce

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 706 · function

```
void Chaos::TThreadedSingleParticlePhysicsProxyBase::AddForce(const FVec3 & InForce,bool bInvalidate=true)
```

AST · строки 706–723

```
708 Вызывает Write([&InForce, bInvalidate, this](auto* Particle) { if (auto* Rigid = Particle->CastToRigidParticle()) { if (Rigid->ObjectState() == EObjectStateType::Sleeping || Rigid->ObjectState() == EObjectStateType::Dynamic) { if (bInvalidate) { SetObjectStateHelper(*GetProxy(), *Rigid, EObjectStateType::Dynamic, true); } Rigid->AddForce(InForce, bInvalidate); } } })
```

<a id="sym-1416719"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::AddForce::__anon9fe195253102

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 709 · function

```
Chaos::TThreadedSingleParticlePhysicsProxyBase::AddForce::__anon9fe195253102(auto* Particle)
```

Лямбда AST · строки 709–722

```
708 Захват лямбды — [&InForce, bInvalidate, this]
710 Если (auto* Rigid = Particle->CastToRigidParticle())
712   Если (Rigid->ObjectState() == EObjectStateType::Sleeping || Rigid->ObjectState() == EObjectStateType::Dynamic)
714     Если (bInvalidate)
716       Вызывает SetObjectStateHelper(*GetProxy(), *Rigid, EObjectStateType::Dynamic, true)
719     Вызывает Rigid->AddForce(InForce, bInvalidate)
```

<a id="sym-1416720"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::SetAngularAcceleration

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 725 · function

```
void Chaos::TThreadedSingleParticlePhysicsProxyBase::SetAngularAcceleration(const FVec3 & AngularAcceleration,bool bInvalidate=true)
```

AST · строки 725–742

```
727 Вызывает Write([&AngularAcceleration, bInvalidate, this](auto* Particle) { if (auto Rigid = Particle->CastToRigidParticle()) { if (Rigid->ObjectState() == EObjectStateType::Sleeping || Rigid->ObjectState() == EObjectStateType::Dynamic) { if (bInvalidate) { SetObjectStateHelper(*GetProxy(), *Rigid, EObjectStateType::Dynamic, true); } Rigid->SetAngularAcceleration(AngularAcceleration); } } })
```

<a id="sym-1416721"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::SetAngularAcceleration::__anon9fe195253202

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 728 · function

```
Chaos::TThreadedSingleParticlePhysicsProxyBase::SetAngularAcceleration::__anon9fe195253202(auto* Particle)
```

Лямбда AST · строки 728–741

```
727 Захват лямбды — [&AngularAcceleration, bInvalidate, this]
729 Если (auto Rigid = Particle->CastToRigidParticle())
731   Если (Rigid->ObjectState() == EObjectStateType::Sleeping || Rigid->ObjectState() == EObjectStateType::Dynamic)
733     Если (bInvalidate)
735       Вызывает SetObjectStateHelper(*GetProxy(), *Rigid, EObjectStateType::Dynamic, true)
738     Вызывает Rigid->SetAngularAcceleration(AngularAcceleration)
```

<a id="sym-1416722"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::AngularAcceleration

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 744 · function

```
const FVec3 Chaos::TThreadedSingleParticlePhysicsProxyBase::AngularAcceleration() const
```

AST · строки 744–755

```
746 Возвращает Read([](auto* Particle) { if (auto Rigid = Particle->CastToRigidParticle()) { return Rigid->AngularAcceleration(); } return FVec3(0); })
```

<a id="sym-1416723"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::AngularAcceleration::__anon9fe195253302

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 747 · function

```
Chaos::TThreadedSingleParticlePhysicsProxyBase::AngularAcceleration::__anon9fe195253302(auto* Particle)
```

Лямбда AST · строки 747–754

```
746 Захват лямбды — []
748 Если (auto Rigid = Particle->CastToRigidParticle())
750   Возвращает Rigid->AngularAcceleration()
753 Возвращает FVec3(0)
```

<a id="sym-1416724"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::AddTorque

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 757 · function

```
void Chaos::TThreadedSingleParticlePhysicsProxyBase::AddTorque(const FVec3 & InTorque,bool bInvalidate=true)
```

AST · строки 757–774

```
759 Вызывает Write([&InTorque, bInvalidate, this](auto* Particle) { if (auto* Rigid = Particle->CastToRigidParticle()) { if (Rigid->ObjectState() == EObjectStateType::Sleeping || Rigid->ObjectState() == EObjectStateType::Dynamic) { if (bInvalidate) { SetObjectStateHelper(*GetProxy(), *Rigid, EObjectStateType::Dynamic, true); } Rigid->AddTorque(InTorque, bInvalidate); } } })
```

<a id="sym-1416725"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::AddTorque::__anon9fe195253402

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 760 · function

```
Chaos::TThreadedSingleParticlePhysicsProxyBase::AddTorque::__anon9fe195253402(auto* Particle)
```

Лямбда AST · строки 760–773

```
759 Захват лямбды — [&InTorque, bInvalidate, this]
761 Если (auto* Rigid = Particle->CastToRigidParticle())
763   Если (Rigid->ObjectState() == EObjectStateType::Sleeping || Rigid->ObjectState() == EObjectStateType::Dynamic)
765     Если (bInvalidate)
767       Вызывает SetObjectStateHelper(*GetProxy(), *Rigid, EObjectStateType::Dynamic, true)
770     Вызывает Rigid->AddTorque(InTorque, bInvalidate)
```

<a id="sym-1416726"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::LinearImpulseVelocity

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 776 · function

```
const FVec3 Chaos::TThreadedSingleParticlePhysicsProxyBase::LinearImpulseVelocity() const
```

AST · строки 776–787

```
778 Возвращает Read([](auto* Particle) { if (auto Rigid = Particle->CastToRigidParticle()) { return Rigid->LinearImpulseVelocity(); } return FVec3(0); })
```

<a id="sym-1416727"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::LinearImpulseVelocity::__anon9fe195253502

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 779 · function

```
Chaos::TThreadedSingleParticlePhysicsProxyBase::LinearImpulseVelocity::__anon9fe195253502(auto* Particle)
```

Лямбда AST · строки 779–786

```
778 Захват лямбды — []
780 Если (auto Rigid = Particle->CastToRigidParticle())
782   Возвращает Rigid->LinearImpulseVelocity()
785 Возвращает FVec3(0)
```

<a id="sym-1416728"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::LinearImpulse

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 789 · function

```
const FVec3 Chaos::TThreadedSingleParticlePhysicsProxyBase::LinearImpulse() const
```

AST · строки 789–800

```
791 Возвращает Read([](auto* Particle) { if (auto Rigid = Particle->CastToRigidParticle()) { return Rigid->LinearImpulseVelocity() * Rigid->M(); } return FVec3(0); })
```

<a id="sym-1416729"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::LinearImpulse::__anon9fe195253602

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 792 · function

```
Chaos::TThreadedSingleParticlePhysicsProxyBase::LinearImpulse::__anon9fe195253602(auto* Particle)
```

Лямбда AST · строки 792–799

```
791 Захват лямбды — []
793 Если (auto Rigid = Particle->CastToRigidParticle())
795   Возвращает Rigid->LinearImpulseVelocity() * Rigid->M()
798 Возвращает FVec3(0)
```

<a id="sym-1416730"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::SetLinearImpulse

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 802 · function

```
void Chaos::TThreadedSingleParticlePhysicsProxyBase::SetLinearImpulse(const FVec3 & InLinearImpulse,bool bIsVelocity,bool bInvalidate=true)
```

AST · строки 802–826

```
804 Вызывает Write([&InLinearImpulse, bIsVelocity, bInvalidate, this](auto* Particle) { if (auto Rigid = Particle->CastToRigidParticle()) { if (Rigid->ObjectState() == EObjectStateType::Sleeping || Rigid->ObjectState() == EObjectStateType::Dynamic) { if (bInvalidate) { SetObjectStateHelper(*GetProxy(), *Rigid, EObjectStateType::Dynamic, true); } if (bIsVelocity) { Rigid->SetLinearImpulseVelocity(InLinearImpulse, bInvalidate); } else { Rigid->SetLinearImpulseVelocity(InLinearImpulse * Rigid->InvM(), bInvalidate); } } } })
```

<a id="sym-1416731"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::SetLinearImpulse::__anon9fe195253702

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 805 · function

```
Chaos::TThreadedSingleParticlePhysicsProxyBase::SetLinearImpulse::__anon9fe195253702(auto* Particle)
```

Лямбда AST · строки 805–825

```
804 Захват лямбды — [&InLinearImpulse, bIsVelocity, bInvalidate, this]
806 Если (auto Rigid = Particle->CastToRigidParticle())
808   Если (Rigid->ObjectState() == EObjectStateType::Sleeping || Rigid->ObjectState() == EObjectStateType::Dynamic)
810     Если (bInvalidate)
812       Вызывает SetObjectStateHelper(*GetProxy(), *Rigid, EObjectStateType::Dynamic, true)
815     Если (bIsVelocity)
817       Вызывает Rigid->SetLinearImpulseVelocity(InLinearImpulse, bInvalidate)
819     Иначе
821       Вызывает Rigid->SetLinearImpulseVelocity(InLinearImpulse * Rigid->InvM(), bInvalidate)
```

<a id="sym-1416732"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::AngularImpulseVelocity

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 828 · function

```
const FVec3 Chaos::TThreadedSingleParticlePhysicsProxyBase::AngularImpulseVelocity() const
```

AST · строки 828–839

```
830 Возвращает Read([](auto* Particle) { if (auto Rigid = Particle->CastToRigidParticle()) { return Rigid->AngularImpulseVelocity(); } return FVec3(0); })
```

<a id="sym-1416733"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::AngularImpulseVelocity::__anon9fe195253802

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 831 · function

```
Chaos::TThreadedSingleParticlePhysicsProxyBase::AngularImpulseVelocity::__anon9fe195253802(auto* Particle)
```

Лямбда AST · строки 831–838

```
830 Захват лямбды — []
832 Если (auto Rigid = Particle->CastToRigidParticle())
834   Возвращает Rigid->AngularImpulseVelocity()
837 Возвращает FVec3(0)
```

<a id="sym-1416734"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::AngularImpulse

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 841 · function

```
const FVec3 Chaos::TThreadedSingleParticlePhysicsProxyBase::AngularImpulse() const
```

AST · строки 841–853

```
843 Возвращает Read([](auto* Particle) { if (auto Rigid = Particle->CastToRigidParticle()) { const FMatrix33 WorldI = Utilities::ComputeWorldSpaceInertia(Rigid->GetR() * Rigid->RotationOfMass(), Rigid->I()); return WorldI * Rigid->AngularImpulseVelocity(); } return FVec3(0); })
```

<a id="sym-1416735"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::AngularImpulse::__anon9fe195253902

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 844 · function

```
Chaos::TThreadedSingleParticlePhysicsProxyBase::AngularImpulse::__anon9fe195253902(auto* Particle)
```

Лямбда AST · строки 844–852

```
843 Захват лямбды — []
845 Если (auto Rigid = Particle->CastToRigidParticle())
847   Объявляет — const FMatrix33 WorldI = Utilities::ComputeWorldSpaceInertia(Rigid->GetR() * Rigid->RotationOfMass(), Rigid->I());
848   Возвращает WorldI * Rigid->AngularImpulseVelocity()
851 Возвращает FVec3(0)
```

<a id="sym-1416736"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::SetAngularImpulse

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 855 · function

```
void Chaos::TThreadedSingleParticlePhysicsProxyBase::SetAngularImpulse(const FVec3 & InAngularImpulse,bool bIsVelocity,bool bInvalidate=true)
```

AST · строки 855–880

```
857 Вызывает Write([&InAngularImpulse, bIsVelocity, bInvalidate, this](auto* Particle) { if (auto Rigid = Particle->CastToRigidParticle()) { if (Rigid->ObjectState() == EObjectStateType::Sleeping || Rigid->ObjectState() == EObjectStateType::Dynamic) { if (bInvalidate) { SetObjectStateHelper(*GetProxy(), *Rigid, EObjectStateType::Dynamic, true); } if (bIsVelocity) { Rigid->SetAngularImpulseVelocity(InAngularImpulse, bInvalidate); } else { const FMatrix33 WorldInvI = Utilities::ComputeWorldSpaceInertia(Rigid->GetR() * Rigid->RotationOfMass(), Rigid->InvI()); Rigid->SetAngularImpulseVelocity(WorldInvI * InAngularImpulse, bInvalidate); } } } })
```

<a id="sym-1416737"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::SetAngularImpulse::__anon9fe195253a02

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 858 · function

```
Chaos::TThreadedSingleParticlePhysicsProxyBase::SetAngularImpulse::__anon9fe195253a02(auto* Particle)
```

Лямбда AST · строки 858–879

```
857 Захват лямбды — [&InAngularImpulse, bIsVelocity, bInvalidate, this]
859 Если (auto Rigid = Particle->CastToRigidParticle())
861   Если (Rigid->ObjectState() == EObjectStateType::Sleeping || Rigid->ObjectState() == EObjectStateType::Dynamic)
863     Если (bInvalidate)
865       Вызывает SetObjectStateHelper(*GetProxy(), *Rigid, EObjectStateType::Dynamic, true)
868     Если (bIsVelocity)
870       Вызывает Rigid->SetAngularImpulseVelocity(InAngularImpulse, bInvalidate)
872     Иначе
874       Объявляет — const FMatrix33 WorldInvI = Utilities::ComputeWorldSpaceInertia(Rigid->GetR() * Rigid->RotationOfMass(), Rigid->InvI());
875       Вызывает Rigid->SetAngularImpulseVelocity(WorldInvI * InAngularImpulse, bInvalidate)
```

<a id="sym-1416738"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::I

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 882 · function

```
const Chaos::TVec3<FRealSingle> Chaos::TThreadedSingleParticlePhysicsProxyBase::I() const
```

AST · строки 882–893

```
884 Возвращает Read([](auto* Particle) { if (auto Rigid = Particle->CastToRigidParticle()) { return Rigid->I(); } return Chaos::TVec3<FRealSingle>(0, 0, 0); })
```

<a id="sym-1416739"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::I::__anon9fe195253b02

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 885 · function

```
Chaos::TThreadedSingleParticlePhysicsProxyBase::I::__anon9fe195253b02(auto* Particle)
```

Лямбда AST · строки 885–892

```
884 Захват лямбды — []
886 Если (auto Rigid = Particle->CastToRigidParticle())
888   Возвращает Rigid->I()
891 Возвращает Chaos::TVec3<FRealSingle>(0, 0, 0)
```

<a id="sym-1416740"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::SetI

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 895 · function

```
void Chaos::TThreadedSingleParticlePhysicsProxyBase::SetI(const Chaos::TVec3<FRealSingle> & InI)
```

AST · строки 895–904

```
897 Вызывает Write([&InI](auto* Particle) { if (auto Rigid = Particle->CastToRigidParticle()) { Rigid->SetI(InI); } })
```

<a id="sym-1416741"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::SetI::__anon9fe195253c02

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 898 · function

```
Chaos::TThreadedSingleParticlePhysicsProxyBase::SetI::__anon9fe195253c02(auto* Particle)
```

Лямбда AST · строки 898–903

```
897 Захват лямбды — [&InI]
899 Если (auto Rigid = Particle->CastToRigidParticle())
901   Вызывает Rigid->SetI(InI)
```

<a id="sym-1416742"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::InvI

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 906 · function

```
const Chaos::TVec3<FRealSingle> Chaos::TThreadedSingleParticlePhysicsProxyBase::InvI() const
```

AST · строки 906–917

```
908 Возвращает Read([](auto* Particle) { if (auto Rigid = Particle->CastToRigidParticle()) { return Rigid->InvI(); } return Chaos::TVec3<FRealSingle>(0, 0, 0); })
```

<a id="sym-1416743"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::InvI::__anon9fe195253d02

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 909 · function

```
Chaos::TThreadedSingleParticlePhysicsProxyBase::InvI::__anon9fe195253d02(auto* Particle)
```

Лямбда AST · строки 909–916

```
908 Захват лямбды — []
910 Если (auto Rigid = Particle->CastToRigidParticle())
912   Возвращает Rigid->InvI()
915 Возвращает Chaos::TVec3<FRealSingle>(0, 0, 0)
```

<a id="sym-1416744"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::SetInvI

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 919 · function

```
void Chaos::TThreadedSingleParticlePhysicsProxyBase::SetInvI(const Chaos::TVec3<FRealSingle> & InInvI)
```

AST · строки 919–928

```
921 Вызывает Write([&InInvI](auto* Particle) { if (auto Rigid = Particle->CastToRigidParticle()) { Rigid->SetInvI(InInvI); } })
```

<a id="sym-1416745"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::SetInvI::__anon9fe195253e02

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 922 · function

```
Chaos::TThreadedSingleParticlePhysicsProxyBase::SetInvI::__anon9fe195253e02(auto* Particle)
```

Лямбда AST · строки 922–927

```
921 Захват лямбды — [&InInvI]
923 Если (auto Rigid = Particle->CastToRigidParticle())
925   Вызывает Rigid->SetInvI(InInvI)
```

<a id="sym-1416746"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::M

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 930 · function

```
const FReal Chaos::TThreadedSingleParticlePhysicsProxyBase::M() const
```

AST · строки 930–941

```
932 Возвращает Read([](auto* Particle) -> FReal { if (auto Rigid = Particle->CastToRigidParticle()) { return Rigid->M(); } return 0; })
```

<a id="sym-1416747"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::M::__anon9fe195253f02

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 933 · function

```
FReal Chaos::TThreadedSingleParticlePhysicsProxyBase::M::__anon9fe195253f02(auto* Particle)
```

Лямбда AST · строки 933–940

```
932 Захват лямбды — []
934 Если (auto Rigid = Particle->CastToRigidParticle())
936   Возвращает Rigid->M()
939 Возвращает 0
```

<a id="sym-1416748"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::SetM

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 943 · function

```
void Chaos::TThreadedSingleParticlePhysicsProxyBase::SetM(const FReal InM)
```

AST · строки 943–952

```
945 Вызывает Write([&InM](auto* Particle) { if (auto Rigid = Particle->CastToRigidParticle()) { Rigid->SetM(InM); } })
```

<a id="sym-1416749"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::SetM::__anon9fe195254002

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 946 · function

```
Chaos::TThreadedSingleParticlePhysicsProxyBase::SetM::__anon9fe195254002(auto* Particle)
```

Лямбда AST · строки 946–951

```
945 Захват лямбды — [&InM]
947 Если (auto Rigid = Particle->CastToRigidParticle())
949   Вызывает Rigid->SetM(InM)
```

<a id="sym-1416750"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::InvM

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 954 · function

```
const FReal Chaos::TThreadedSingleParticlePhysicsProxyBase::InvM() const
```

AST · строки 954–965

```
956 Возвращает Read([](auto* Particle) -> FReal { if (auto Rigid = Particle->CastToRigidParticle()) { return Rigid->InvM(); } return 0; })
```

<a id="sym-1416751"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::InvM::__anon9fe195254102

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 957 · function

```
FReal Chaos::TThreadedSingleParticlePhysicsProxyBase::InvM::__anon9fe195254102(auto* Particle)
```

Лямбда AST · строки 957–964

```
956 Захват лямбды — []
958 Если (auto Rigid = Particle->CastToRigidParticle())
960   Возвращает Rigid->InvM()
963 Возвращает 0
```

<a id="sym-1416752"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::SetInvM

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 967 · function

```
void Chaos::TThreadedSingleParticlePhysicsProxyBase::SetInvM(const FReal InInvM)
```

AST · строки 967–976

```
969 Вызывает Write([&InInvM](auto* Particle) { if (auto Rigid = Particle->CastToRigidParticle()) { Rigid->SetInvM(InInvM); } })
```

<a id="sym-1416753"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::SetInvM::__anon9fe195254202

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 970 · function

```
Chaos::TThreadedSingleParticlePhysicsProxyBase::SetInvM::__anon9fe195254202(auto* Particle)
```

Лямбда AST · строки 970–975

```
969 Захват лямбды — [&InInvM]
971 Если (auto Rigid = Particle->CastToRigidParticle())
973   Вызывает Rigid->SetInvM(InInvM)
```

<a id="sym-1416754"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::CenterOfMass

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 978 · function

```
const FVec3 Chaos::TThreadedSingleParticlePhysicsProxyBase::CenterOfMass() const
```

AST · строки 978–989

```
980 Возвращает Read([](auto* Particle) { if (auto Rigid = Particle->CastToRigidParticle()) { return Rigid->CenterOfMass(); } return FVec3(0); })
```

<a id="sym-1416755"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::CenterOfMass::__anon9fe195254302

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 981 · function

```
Chaos::TThreadedSingleParticlePhysicsProxyBase::CenterOfMass::__anon9fe195254302(auto* Particle)
```

Лямбда AST · строки 981–988

```
980 Захват лямбды — []
982 Если (auto Rigid = Particle->CastToRigidParticle())
984   Возвращает Rigid->CenterOfMass()
987 Возвращает FVec3(0)
```

<a id="sym-1416756"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::SetCenterOfMass

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 991 · function

```
void Chaos::TThreadedSingleParticlePhysicsProxyBase::SetCenterOfMass(const FVec3 & InCenterOfMass,bool bInvalidate=true)
```

AST · строки 991–1000

```
993 Вызывает Write([&InCenterOfMass, bInvalidate](auto* Particle) { if (auto Rigid = Particle->CastToRigidParticle()) { Rigid->SetCenterOfMass(InCenterOfMass, bInvalidate); } })
```

<a id="sym-1416757"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::SetCenterOfMass::__anon9fe195254402

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 994 · function

```
Chaos::TThreadedSingleParticlePhysicsProxyBase::SetCenterOfMass::__anon9fe195254402(auto* Particle)
```

Лямбда AST · строки 994–999

```
993 Захват лямбды — [&InCenterOfMass, bInvalidate]
995 Если (auto Rigid = Particle->CastToRigidParticle())
997   Вызывает Rigid->SetCenterOfMass(InCenterOfMass, bInvalidate)
```

<a id="sym-1416758"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::RotationOfMass

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 1002 · function

```
const FRotation3 Chaos::TThreadedSingleParticlePhysicsProxyBase::RotationOfMass() const
```

AST · строки 1002–1013

```
1004 Возвращает Read([](auto* Particle) { if (auto Rigid = Particle->CastToRigidParticle()) { return Rigid->RotationOfMass(); } return FRotation3::FromIdentity(); })
```

<a id="sym-1416759"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::RotationOfMass::__anon9fe195254502

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 1005 · function

```
Chaos::TThreadedSingleParticlePhysicsProxyBase::RotationOfMass::__anon9fe195254502(auto* Particle)
```

Лямбда AST · строки 1005–1012

```
1004 Захват лямбды — []
1006 Если (auto Rigid = Particle->CastToRigidParticle())
1008   Возвращает Rigid->RotationOfMass()
1011 Возвращает FRotation3::FromIdentity()
```

<a id="sym-1416760"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::SetRotationOfMass

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 1015 · function

```
void Chaos::TThreadedSingleParticlePhysicsProxyBase::SetRotationOfMass(const FRotation3 & InRotationOfMass,bool bInvalidate=true)
```

AST · строки 1015–1024

```
1017 Вызывает Write([&InRotationOfMass, bInvalidate](auto* Particle) { if (auto Rigid = Particle->CastToRigidParticle()) { Rigid->SetRotationOfMass(InRotationOfMass, bInvalidate); } })
```

<a id="sym-1416761"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::SetRotationOfMass::__anon9fe195254602

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 1018 · function

```
Chaos::TThreadedSingleParticlePhysicsProxyBase::SetRotationOfMass::__anon9fe195254602(auto* Particle)
```

Лямбда AST · строки 1018–1023

```
1017 Захват лямбды — [&InRotationOfMass, bInvalidate]
1019 Если (auto Rigid = Particle->CastToRigidParticle())
1021   Вызывает Rigid->SetRotationOfMass(InRotationOfMass, bInvalidate)
```

<a id="sym-1416762"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::LinearEtherDrag

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 1026 · function

```
const FReal Chaos::TThreadedSingleParticlePhysicsProxyBase::LinearEtherDrag() const
```

AST · строки 1026–1037

```
1028 Возвращает Read([](auto* Particle) -> FReal { if (auto Rigid = Particle->CastToRigidParticle()) { return Rigid->LinearEtherDrag(); } return 0; })
```

<a id="sym-1416763"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::LinearEtherDrag::__anon9fe195254702

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 1029 · function

```
FReal Chaos::TThreadedSingleParticlePhysicsProxyBase::LinearEtherDrag::__anon9fe195254702(auto* Particle)
```

Лямбда AST · строки 1029–1036

```
1028 Захват лямбды — []
1030 Если (auto Rigid = Particle->CastToRigidParticle())
1032   Возвращает Rigid->LinearEtherDrag()
1035 Возвращает 0
```

<a id="sym-1416764"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::SetLinearEtherDrag

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 1039 · function

```
void Chaos::TThreadedSingleParticlePhysicsProxyBase::SetLinearEtherDrag(const FReal InLinearEtherDrag)
```

AST · строки 1039–1048

```
1041 Вызывает Write([&InLinearEtherDrag](auto* Particle) { if (auto Rigid = Particle->CastToRigidParticle()) { Rigid->SetLinearEtherDrag(InLinearEtherDrag); } })
```

<a id="sym-1416765"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::SetLinearEtherDrag::__anon9fe195254802

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 1042 · function

```
Chaos::TThreadedSingleParticlePhysicsProxyBase::SetLinearEtherDrag::__anon9fe195254802(auto* Particle)
```

Лямбда AST · строки 1042–1047

```
1041 Захват лямбды — [&InLinearEtherDrag]
1043 Если (auto Rigid = Particle->CastToRigidParticle())
1045   Вызывает Rigid->SetLinearEtherDrag(InLinearEtherDrag)
```

<a id="sym-1416766"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::AngularEtherDrag

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 1050 · function

```
const FReal Chaos::TThreadedSingleParticlePhysicsProxyBase::AngularEtherDrag() const
```

AST · строки 1050–1061

```
1052 Возвращает Read([](auto* Particle) -> FReal { if (auto Rigid = Particle->CastToRigidParticle()) { return Rigid->AngularEtherDrag(); } return 0; })
```

<a id="sym-1416767"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::AngularEtherDrag::__anon9fe195254902

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 1053 · function

```
FReal Chaos::TThreadedSingleParticlePhysicsProxyBase::AngularEtherDrag::__anon9fe195254902(auto* Particle)
```

Лямбда AST · строки 1053–1060

```
1052 Захват лямбды — []
1054 Если (auto Rigid = Particle->CastToRigidParticle())
1056   Возвращает Rigid->AngularEtherDrag()
1059 Возвращает 0
```

<a id="sym-1416768"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::SetAngularEtherDrag

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 1063 · function

```
void Chaos::TThreadedSingleParticlePhysicsProxyBase::SetAngularEtherDrag(const FReal InAngularEtherDrag)
```

AST · строки 1063–1072

```
1065 Вызывает Write([&InAngularEtherDrag](auto* Particle) { if (auto Rigid = Particle->CastToRigidParticle()) { Rigid->SetAngularEtherDrag(InAngularEtherDrag); } })
```

<a id="sym-1416769"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::SetAngularEtherDrag::__anon9fe195254a02

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 1066 · function

```
Chaos::TThreadedSingleParticlePhysicsProxyBase::SetAngularEtherDrag::__anon9fe195254a02(auto* Particle)
```

Лямбда AST · строки 1066–1071

```
1065 Захват лямбды — [&InAngularEtherDrag]
1067 Если (auto Rigid = Particle->CastToRigidParticle())
1069   Вызывает Rigid->SetAngularEtherDrag(InAngularEtherDrag)
```

<a id="sym-1416770"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::SetObjectStateBase

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 1075 · function

```
void Chaos::TThreadedSingleParticlePhysicsProxyBase::SetObjectStateBase(const EObjectStateType InState,bool bAllowEvents=false,bool bInvalidate=true)
```

AST · строки 1075–1084

```
1077 Вызывает Write([InState, bAllowEvents, bInvalidate, this](auto* Ptr) { if (auto Rigid = Ptr->CastToRigidParticle()) { SetObjectStateHelper(*this, *Rigid, InState, bAllowEvents, bInvalidate); } })
```

<a id="sym-1416771"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::SetObjectStateBase::__anon9fe195254b02

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 1078 · function

```
Chaos::TThreadedSingleParticlePhysicsProxyBase::SetObjectStateBase::__anon9fe195254b02(auto* Ptr)
```

Лямбда AST · строки 1078–1083

```
1077 Захват лямбды — [InState, bAllowEvents, bInvalidate, this]
1079 Если (auto Rigid = Ptr->CastToRigidParticle())
1081   Вызывает SetObjectStateHelper(*this, *Rigid, InState, bAllowEvents, bInvalidate)
```

<a id="sym-1416772"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::SetSleepType

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 1087 · function

```
void Chaos::TThreadedSingleParticlePhysicsProxyBase::SetSleepType(ESleepType InSleepType)
```

AST · строки 1087–1096

```
1089 Вызывает Write([InSleepType](auto* Particle) { if (auto Rigid = Particle->CastToRigidParticle()) { return Rigid->SetSleepType(InSleepType); } })
```

<a id="sym-1416773"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::SetSleepType::__anon9fe195254c02

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 1090 · function

```
Chaos::TThreadedSingleParticlePhysicsProxyBase::SetSleepType::__anon9fe195254c02(auto* Particle)
```

Лямбда AST · строки 1090–1095

```
1089 Захват лямбды — [InSleepType]
1091 Если (auto Rigid = Particle->CastToRigidParticle())
1093   Возвращает Rigid->SetSleepType(InSleepType)
```

<a id="sym-1416774"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::SleepType

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 1098 · function

```
ESleepType Chaos::TThreadedSingleParticlePhysicsProxyBase::SleepType() const
```

AST · строки 1098–1106

```
1100 Если (auto Rigid = Particle->CastToRigidParticle())
1102   Возвращает Rigid->SleepType()
1105 Возвращает ESleepType::MaterialSleep
```

<a id="sym-1416775"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::VerifyContext

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 1109 · function

```
void Chaos::TThreadedSingleParticlePhysicsProxyBase::VerifyContext() const
```

AST · строки 1109–1128

```
1111 Ветка препроцессора — #if PHYSICS_THREAD_CONTEXT
1115   Если (bExternal)
1118     Если (GetSolverBase() != nullptr)
1120       Вызывает EnsureIsInGameThreadContext()
1123   Иначе
1125     Вызывает EnsureIsInPhysicsThreadContext()
```

<a id="sym-1416776"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::Read

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 1133 · function

```
auto Chaos::TThreadedSingleParticlePhysicsProxyBase::Read(const TLambda & Lambda) const
```

AST · строки 1133–1133

```
1133 Вызывает VerifyContext()
1133 Возвращает bExternal ? Lambda(GetParticle_LowLevel()) : Lambda(GetHandle_LowLevel())
```

<a id="sym-1416777"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::ReadRef

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 1136 · function

```
const auto & Chaos::TThreadedSingleParticlePhysicsProxyBase::ReadRef(const TLambda & Lambda) const
```

Границы Ctags · строки 1136–1136

```
1136 Вызывает VerifyContext()
1136 Возвращает bExternal ? Lambda(GetParticle_LowLevel()) : Lambda(GetHandle_LowLevel())
```

<a id="sym-1416778"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::ReadRef

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 1139 · function

```
auto & Chaos::TThreadedSingleParticlePhysicsProxyBase::ReadRef(const TLambda & Lambda)
```

Границы Ctags · строки 1139–1139

```
1139 Вызывает VerifyContext()
1139 Возвращает bExternal ? Lambda(GetParticle_LowLevel()) : Lambda(GetHandle_LowLevel())
```

<a id="sym-1416779"></a>

## Chaos::TThreadedSingleParticlePhysicsProxyBase::Write

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 1142 · function

```
void Chaos::TThreadedSingleParticlePhysicsProxyBase::Write(const TLambda & Lambda)
```

AST · строки 1142–1160

```
1144 Вызывает VerifyContext()
1145 Если (bExternal)
1147   Вызывает Lambda(GetParticle_LowLevel())
1149 Иначе
1152   Объявляет — FPhysicsSolverBase* SolverBase = GetSolverBase();
1153   Если (FRewindData* RewindData = SolverBase->GetRewindData())
1155     Вызывает RewindData->MarkDirtyFromPT(*GetHandle_LowLevel())
1158   Вызывает Lambda(GetHandle_LowLevel())
```

<a id="sym-1416780"></a>

## Chaos::FRigidBodyHandle_External::FRigidBodyHandle_External

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 1169 · prototype

```
Chaos::FRigidBodyHandle_External::FRigidBodyHandle_External()
```

Явное объявление · строки 1169–1169

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1416781"></a>

## Chaos::FRigidBodyHandle_External::SetIgnoreAnalyticCollisions

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 1175 · function

```
void Chaos::FRigidBodyHandle_External::SetIgnoreAnalyticCollisions(bool bIgnoreAnalyticCollisions)
```

AST · строки 1175–1175

```
1175 Вызывает VerifyContext()
1175 Вызывает GetParticle_LowLevel()->SetIgnoreAnalyticCollisions(bIgnoreAnalyticCollisions)
```

<a id="sym-1416782"></a>

## Chaos::FRigidBodyHandle_External::UpdateShapeBounds

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 1176 · function

```
void Chaos::FRigidBodyHandle_External::UpdateShapeBounds()
```

AST · строки 1176–1176

```
1176 Вызывает VerifyContext()
1176 Вызывает GetParticle_LowLevel()->UpdateShapeBounds()
```

<a id="sym-1416783"></a>

## Chaos::FRigidBodyHandle_External::UpdateShapeBounds

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 1178 · function

```
void Chaos::FRigidBodyHandle_External::UpdateShapeBounds(const FTransform & Transform)
```

AST · строки 1178–1178

```
1178 Вызывает VerifyContext()
1178 Вызывает GetParticle_LowLevel()->UpdateShapeBounds(Transform)
```

<a id="sym-1416784"></a>

## Chaos::FRigidBodyHandle_External::SetShapeCollisionTraceType

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 1180 · function

```
void Chaos::FRigidBodyHandle_External::SetShapeCollisionTraceType(int32 InShapeIndex,EChaosCollisionTraceFlag TraceType)
```

AST · строки 1180–1180

```
1180 Вызывает VerifyContext()
1180 Вызывает GetParticle_LowLevel()->SetShapeCollisionTraceType(InShapeIndex, TraceType)
```

<a id="sym-1416785"></a>

## Chaos::FRigidBodyHandle_External::SetShapeSimCollisionEnabled

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 1182 · function

```
void Chaos::FRigidBodyHandle_External::SetShapeSimCollisionEnabled(int32 InShapeIndex,bool bInEnabled)
```

AST · строки 1182–1182

```
1182 Вызывает VerifyContext()
1182 Вызывает GetParticle_LowLevel()->SetShapeSimCollisionEnabled(InShapeIndex, bInEnabled)
```

<a id="sym-1416786"></a>

## Chaos::FRigidBodyHandle_External::SetShapeQueryCollisionEnabled

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 1183 · function

```
void Chaos::FRigidBodyHandle_External::SetShapeQueryCollisionEnabled(int32 InShapeIndex,bool bInEnabled)
```

AST · строки 1183–1183

```
1183 Вызывает VerifyContext()
1183 Вызывает GetParticle_LowLevel()->SetShapeQueryCollisionEnabled(InShapeIndex, bInEnabled)
```

<a id="sym-1416787"></a>

## Chaos::FRigidBodyHandle_External::SetShapeSimData

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 1185 · function

```
void Chaos::FRigidBodyHandle_External::SetShapeSimData(int32 InShapeIndex,const FCollisionFilterData & SimData)
```

AST с фрагментами · строки 1185–1191

```
1187 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS VerifyContext();
1189 Вызывает GetParticle_LowLevel()->SetShapeSimData(InShapeIndex, SimData)
1190 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1416788"></a>

## Chaos::FRigidBodyHandle_External::SetShapeFilterData

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 1192 · prototype

```
void Chaos::FRigidBodyHandle_External::SetShapeFilterData(int32 InShapeIndex,const Filter::FShapeFilterData & FilterData)
```

[Разбор связанной реализации](symbols-1402.md#sym-1401042)

<a id="sym-1416789"></a>

## Chaos::FRigidBodyHandle_External::SetShapeFilterInstanceData

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 1193 · prototype

```
void Chaos::FRigidBodyHandle_External::SetShapeFilterInstanceData(int32 InShapeIndex,const Filter::FInstanceData & InstanceData)
```

[Разбор связанной реализации](symbols-1402.md#sym-1401043)

<a id="sym-1416790"></a>

## Chaos::FRigidBodyHandle_External::SetParticleID

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 1195 · function

```
void Chaos::FRigidBodyHandle_External::SetParticleID(const FParticleID & ParticleID)
```

AST · строки 1195–1199

```
1197 Вызывает VerifyContext()
1198 Вызывает GetParticle_LowLevel()->SetParticleID(ParticleID)
```

<a id="sym-1416791"></a>

## Chaos::FRigidBodyHandle_External::SetX

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 1201 · function

```
void Chaos::FRigidBodyHandle_External::SetX(const FVec3 & InX,bool bInvalidate=true)
```

AST · строки 1201–1207

```
1203 Вызывает VerifyContext()
1204 Вызывает SetXBase(InX, bInvalidate)
1205 Объявляет — FSingleParticleProxyTimestamp& SyncTS = GetSyncTimestampAs<FSingleParticleProxyTimestamp>();
1206 Вызывает SyncTS.OverWriteX.Set(GetSolverSyncTimestamp_External(), InX)
```

<a id="sym-1416792"></a>

## Chaos::FRigidBodyHandle_External::SetR

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 1209 · function

```
void Chaos::FRigidBodyHandle_External::SetR(const FRotation3 & InR,bool bInvalidate=true)
```

AST · строки 1209–1215

```
1211 Вызывает VerifyContext()
1212 Вызывает SetRBase(InR, bInvalidate)
1213 Объявляет — FSingleParticleProxyTimestamp& SyncTS = GetSyncTimestampAs<FSingleParticleProxyTimestamp>();
1214 Вызывает SyncTS.OverWriteR.Set(GetSolverSyncTimestamp_External(), InR)
```

<a id="sym-1416793"></a>

## Chaos::FRigidBodyHandle_External::SetV

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 1217 · function

```
void Chaos::FRigidBodyHandle_External::SetV(const FVec3 & InV,bool bInvalidate=true)
```

AST · строки 1217–1229

```
1219 Вызывает VerifyContext()
1220 Вызывает SetVBase(InV, bInvalidate)
1221 Если (InV == FVec3(0))
1225   Вызывает SetX(X(), bInvalidate)
1227 Объявляет — FSingleParticleProxyTimestamp& SyncTS = GetSyncTimestampAs<FSingleParticleProxyTimestamp>();
1228 Вызывает SyncTS.OverWriteV.Set(GetSolverSyncTimestamp_External(), InV)
```

<a id="sym-1416794"></a>

## Chaos::FRigidBodyHandle_External::SetW

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 1231 · function

```
void Chaos::FRigidBodyHandle_External::SetW(const FVec3 & InW,bool bInvalidate=true)
```

AST · строки 1231–1244

```
1233 Вызывает VerifyContext()
1234 Вызывает SetWBase(InW, bInvalidate)
1236 Если (InW == FVec3(0))
1240   Вызывает SetR(R(), bInvalidate)
1242 Объявляет — FSingleParticleProxyTimestamp& SyncTS = GetSyncTimestampAs<FSingleParticleProxyTimestamp>();
1243 Вызывает SyncTS.OverWriteW.Set(GetSolverSyncTimestamp_External(), InW)
```

<a id="sym-1416795"></a>

## Chaos::FRigidBodyHandle_External::SetObjectState

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 1246 · function

```
void Chaos::FRigidBodyHandle_External::SetObjectState(const EObjectStateType InState,bool bAllowEvents=false,bool bInvalidate=true)
```

AST · строки 1246–1270

```
1248 Вызывает VerifyContext()
1249 Если (auto Rigid = GetParticle_LowLevel()->CastToRigidParticle())
1251   Объявляет — FSingleParticleProxyTimestamp& SyncTS = GetSyncTimestampAs<FSingleParticleProxyTimestamp>();
1252   Записывает в SyncTS.ObjectStateTimestamp значение GetSolverSyncTimestamp_External()
1253   Если (InState != EObjectStateType::Dynamic && Rigid->ObjectState() == EObjectStateType::Dynamic)
1257     Вызывает SetV(FVec3(0), bInvalidate)
1258     Вызывает SetW(FVec3(0), bInvalidate)
1261   Если (InState == EObjectStateType::Kinematic && Rigid->ObjectState() != EObjectStateType::Kinematic)
1265     Вызывает SetKinematicTarget(Chaos::FKinematicTarget(), bInvalidate)
1269 Вызывает SetObjectStateBase(InState, bAllowEvents, bInvalidate)
```

<a id="sym-1416796"></a>

## Chaos::FRigidBodyHandle_External::Island

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 1272 · function

```
int32 Chaos::FRigidBodyHandle_External::Island() const
```

AST · строки 1272–1281

```
1274 Вызывает VerifyContext()
1275 Если (const TPBDRigidParticle<FReal, 3>* Rigid = GetParticle_LowLevel()->CastToRigidParticle())
1277   Возвращает Rigid->Island()
1280 Возвращает INDEX_NONE
```

<a id="sym-1416797"></a>

## Chaos::FRigidBodyHandle_External::SetIsland

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 1283 · function

```
void Chaos::FRigidBodyHandle_External::SetIsland(const int32 InIsland)
```

AST · строки 1283–1290

```
1285 Вызывает VerifyContext()
1286 Если (TPBDRigidParticle<FReal, 3>* Rigid = GetParticle_LowLevel()->CastToRigidParticle())
1288   Вызывает Rigid->SetIsland(InIsland)
```

<a id="sym-1416798"></a>

## Chaos::FRigidBodyHandle_External::ClearEvents

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 1292 · function

```
void Chaos::FRigidBodyHandle_External::ClearEvents()
```

AST · строки 1292–1299

```
1294 Вызывает VerifyContext()
1295 Если (TPBDRigidParticle<FReal, 3>* Rigid = GetParticle_LowLevel()->CastToRigidParticle())
1297   Вызывает Rigid->ClearEvents()
```

<a id="sym-1416799"></a>

## Chaos::FRigidBodyHandle_External::GetWakeEvent

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 1301 · function

```
EWakeEventEntry Chaos::FRigidBodyHandle_External::GetWakeEvent()
```

AST · строки 1301–1310

```
1303 Вызывает VerifyContext()
1304 Если (TPBDRigidParticle<FReal, 3>* Rigid = GetParticle_LowLevel()->CastToRigidParticle())
1306   Возвращает Rigid->GetWakeEvent()
1309 Возвращает EWakeEventEntry::None
```

<a id="sym-1416800"></a>

## Chaos::FRigidBodyHandle_External::ClearForces

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 1312 · function

```
void Chaos::FRigidBodyHandle_External::ClearForces(bool bInvalidate=true)
```

AST · строки 1312–1320

```
1314 Вызывает VerifyContext()
1315 Если (TPBDRigidParticle<FReal, 3>*Rigid = GetParticle_LowLevel()->CastToRigidParticle())
1318   Вызывает Rigid->ClearForces(bInvalidate)
```

<a id="sym-1416801"></a>

## Chaos::FRigidBodyHandle_External::ClearTorques

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 1322 · function

```
void Chaos::FRigidBodyHandle_External::ClearTorques(bool bInvalidate=true)
```

AST · строки 1322–1329

```
1324 Вызывает VerifyContext()
1325 Если (TPBDRigidParticle<FReal, 3>*Rigid = GetParticle_LowLevel()->CastToRigidParticle())
1327   Вызывает Rigid->ClearTorques(bInvalidate)
```

<a id="sym-1416802"></a>

## Chaos::FRigidBodyHandle_External::UserData

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 1331 · function

```
void * Chaos::FRigidBodyHandle_External::UserData() const
```

AST · строки 1331–1331

```
1331 Вызывает VerifyContext()
1331 Возвращает GetParticle_LowLevel()->UserData()
```

<a id="sym-1416803"></a>

## Chaos::FRigidBodyHandle_External::SetUserData

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 1332 · function

```
void Chaos::FRigidBodyHandle_External::SetUserData(void * InUserData)
```

AST · строки 1332–1332

```
1332 Вызывает VerifyContext()
1332 Вызывает GetParticle_LowLevel()->SetUserData(InUserData)
```

<a id="sym-1416804"></a>

## Chaos::FRigidBodyHandle_External::SetGeometry

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 1334 · function

```
void Chaos::FRigidBodyHandle_External::SetGeometry(const Chaos::FImplicitObjectPtr & ImplicitGeometryPtr)
```

AST · строки 1334–1338

```
1336 Вызывает VerifyContext()
1337 Вызывает GetParticle_LowLevel()->SetGeometry(ImplicitGeometryPtr)
```

<a id="sym-1416805"></a>

## Chaos::FRigidBodyHandle_External::MarkNonFrequentDataDirty

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 1340 · function

```
void Chaos::FRigidBodyHandle_External::MarkNonFrequentDataDirty()
```

AST · строки 1340–1359

```
1342 Вызывает VerifyContext()
1344 Объявляет — FGeometryParticle* GTParticle = GetParticle_LowLevel();
1345 Если (GTParticle)
1348   Вызывает GTParticle->ForceDirty(EChaosPropertyFlags::NonFrequentData)
1351   Если (IPhysicsProxyBase* Proxy = GetProxy())
1353     Если (FPhysicsSolverBase* SolverBase = Proxy->GetSolverBase())
1355       Вызывает SolverBase->AddDirtyProxy(Proxy)
```

<a id="sym-1416806"></a>

## Chaos::FRigidBodyHandle_External::SetGeometry

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 1362 · function

```
void Chaos::FRigidBodyHandle_External::SetGeometry(TUniquePtr<FImplicitObject> && UniqueGeometry)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 1362–1365

```
1364 Вызывает check(false)
```

<a id="sym-1416807"></a>

## Chaos::FRigidBodyHandle_External::SetGeometry

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 1368 · function

```
void Chaos::FRigidBodyHandle_External::SetGeometry(TSharedPtr<const FImplicitObject,ESPMode::ThreadSafe> SharedGeometry)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 1368–1371

```
1370 Вызывает check(false)
```

<a id="sym-1416808"></a>

## Chaos::FRigidBodyHandle_External::RemoveShape

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 1373 · function

```
void Chaos::FRigidBodyHandle_External::RemoveShape(FPerShapeData * InShape,bool bWakeTouching)
```

AST · строки 1373–1373

```
1373 Вызывает VerifyContext()
1373 Вызывает GetParticle_LowLevel()->RemoveShape(InShape, bWakeTouching)
```

<a id="sym-1416809"></a>

## Chaos::FRigidBodyHandle_External::MergeShapesArray

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 1375 · function

```
void Chaos::FRigidBodyHandle_External::MergeShapesArray(FShapesArray && OtherShapesArray)
```

AST · строки 1375–1375

```
1375 Вызывает VerifyContext()
1375 Вызывает GetParticle_LowLevel()->MergeShapesArray(MoveTemp(OtherShapesArray))
```

<a id="sym-1416810"></a>

## Chaos::FRigidBodyHandle_External::MergeGeometry

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 1377 · function

```
void Chaos::FRigidBodyHandle_External::MergeGeometry(TArray<Chaos::FImplicitObjectPtr> && Objects)
```

AST · строки 1377–1377

```
1377 Вызывает VerifyContext()
1377 Вызывает GetParticle_LowLevel()->MergeGeometry(MoveTemp(Objects))
```

<a id="sym-1416811"></a>

## Chaos::FRigidBodyHandle_External::MergeGeometry

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 1380 · function

```
void Chaos::FRigidBodyHandle_External::MergeGeometry(TArray<TUniquePtr<FImplicitObject>> && Objects)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 1380–1380

```
1380 Вызывает check(false)
```

<a id="sym-1416812"></a>

## Chaos::FRigidBodyHandle_External::IsKinematicTargetDirty

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 1382 · function

```
bool Chaos::FRigidBodyHandle_External::IsKinematicTargetDirty() const
```

AST · строки 1382–1390

```
1384 Вызывает VerifyContext()
1385 Если (auto Kinematic = GetParticle_LowLevel()->CastToKinematicParticle())
1387   Возвращает Kinematic->IsKinematicTargetDirty()
1389 Возвращает false
```

<a id="sym-1416813"></a>

## Chaos::FRigidBodyHandle_External::ClearKinematicTarget

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 1392 · function

```
void Chaos::FRigidBodyHandle_External::ClearKinematicTarget()
```

AST · строки 1392–1399

```
1394 Вызывает VerifyContext()
1395 Если (auto Kinematic = GetParticle_LowLevel()->CastToKinematicParticle())
1397   Возвращает Kinematic->ClearKinematicTarget()
```

<a id="sym-1416814"></a>

## Chaos::FRigidBodyHandle_External::SetSmoothEdgeCollisionsEnabled

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 1401 · function

```
void Chaos::FRigidBodyHandle_External::SetSmoothEdgeCollisionsEnabled(bool bEnabled)
```

AST · строки 1401–1415

```
1403 Вызывает VerifyContext()
1404 Если (TPBDRigidParticle<FReal, 3>*Rigid = GetParticle_LowLevel()->CastToRigidParticle())
1406   Если (bEnabled)
1408     Вызывает Rigid->AddCollisionConstraintFlag(ECollisionConstraintFlags::CCF_SmoothEdgeCollisions)
1410   Иначе
1412     Вызывает Rigid->RemoveCollisionConstraintFlag(ECollisionConstraintFlags::CCF_SmoothEdgeCollisions)
```

<a id="sym-1416815"></a>

## Chaos::FRigidBodyHandle_External::SetCCDEnabled

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 1417 · function

```
void Chaos::FRigidBodyHandle_External::SetCCDEnabled(bool bEnabled)
```

AST · строки 1417–1424

```
1419 Вызывает VerifyContext()
1420 Если (TPBDRigidParticle<FReal, 3>* Rigid = GetParticle_LowLevel()->CastToRigidParticle())
1422   Вызывает Rigid->SetCCDEnabled(bEnabled)
```

<a id="sym-1416816"></a>

## Chaos::FRigidBodyHandle_External::CCDEnabled

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 1426 · function

```
bool Chaos::FRigidBodyHandle_External::CCDEnabled() const
```

AST · строки 1426–1435

```
1428 Вызывает VerifyContext()
1429 Если (const TPBDRigidParticle<FReal, 3>* Rigid = GetParticle_LowLevel()->CastToRigidParticle())
1431   Возвращает Rigid->CCDEnabled()
1434 Возвращает false
```

<a id="sym-1416817"></a>

## Chaos::FRigidBodyHandle_External::SetMACDEnabled

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 1437 · function

```
void Chaos::FRigidBodyHandle_External::SetMACDEnabled(bool bEnabled)
```

AST · строки 1437–1444

```
1439 Вызывает VerifyContext()
1440 Если (TPBDRigidParticle<FReal, 3>*Rigid = GetParticle_LowLevel()->CastToRigidParticle())
1442   Вызывает Rigid->SetMACDEnabled(bEnabled)
```

<a id="sym-1416818"></a>

## Chaos::FRigidBodyHandle_External::MACDEnabled

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 1446 · function

```
bool Chaos::FRigidBodyHandle_External::MACDEnabled() const
```

AST · строки 1446–1455

```
1448 Вызывает VerifyContext()
1449 Если (const TPBDRigidParticle<FReal, 3>*Rigid = GetParticle_LowLevel()->CastToRigidParticle())
1451   Возвращает Rigid->MACDEnabled()
1454 Возвращает false
```

<a id="sym-1416819"></a>

## Chaos::FRigidBodyHandle_External::SetPartialIslandSleepAllowed

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 1457 · function

```
void Chaos::FRigidBodyHandle_External::SetPartialIslandSleepAllowed(bool bEnabled)
```

AST · строки 1457–1464

```
1459 Вызывает VerifyContext()
1460 Если (TPBDRigidParticle<FReal, 3>*Rigid = GetParticle_LowLevel()->CastToRigidParticle())
1462   Вызывает Rigid->SetPartialIslandSleepAllowed(bEnabled)
```

<a id="sym-1416820"></a>

## Chaos::FRigidBodyHandle_External::PartialIslandSleepAllowed

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 1466 · function

```
bool Chaos::FRigidBodyHandle_External::PartialIslandSleepAllowed() const
```

AST · строки 1466–1475

```
1468 Вызывает VerifyContext()
1469 Если (const TPBDRigidParticle<FReal, 3>*Rigid = GetParticle_LowLevel()->CastToRigidParticle())
1471   Возвращает Rigid->PartialIslandSleepAllowed()
1474 Возвращает false
```

<a id="sym-1416821"></a>

## Chaos::FRigidBodyHandle_External::IterationSettings

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 1477 · function

```
Private::FIterationSettings Chaos::FRigidBodyHandle_External::IterationSettings() const
```

AST · строки 1477–1486

```
1479 Вызывает VerifyContext()
1480 Если (const TPBDRigidParticle<FReal, 3>*Rigid = GetParticle_LowLevel()->CastToRigidParticle())
1482   Возвращает Rigid->IterationSettings()
1485 Возвращает Private::FIterationSettings(0, 0, 0)
```

<a id="sym-1416822"></a>

## Chaos::FRigidBodyHandle_External::SetPositionSolverIterationCount

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 1488 · function

```
void Chaos::FRigidBodyHandle_External::SetPositionSolverIterationCount(int32 PositionSolverIterationCountIn)
```

AST · строки 1488–1495

```
1490 Вызывает VerifyContext()
1491 Если (TPBDRigidParticle<FReal, 3>* Rigid = GetParticle_LowLevel()->CastToRigidParticle())
1493   Вызывает Rigid->SetPositionSolverIterations(PositionSolverIterationCountIn)
```

<a id="sym-1416823"></a>

## Chaos::FRigidBodyHandle_External::SetVelocitySolverIterationCount

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 1498 · function

```
void Chaos::FRigidBodyHandle_External::SetVelocitySolverIterationCount(int32 VelocitySolverIterationCountIn)
```

AST · строки 1498–1505

```
1500 Вызывает VerifyContext()
1501 Если (TPBDRigidParticle<FReal, 3>* Rigid = GetParticle_LowLevel()->CastToRigidParticle())
1503   Вызывает Rigid->SetVelocitySolverIterations(VelocitySolverIterationCountIn)
```

<a id="sym-1416824"></a>

## Chaos::FRigidBodyHandle_External::SetProjectionSolverIterationCount

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 1508 · function

```
void Chaos::FRigidBodyHandle_External::SetProjectionSolverIterationCount(int32 ProjectionSolverIterationCountIn)
```

AST · строки 1508–1515

```
1510 Вызывает VerifyContext()
1511 Если (TPBDRigidParticle<FReal, 3>* Rigid = GetParticle_LowLevel()->CastToRigidParticle())
1513   Вызывает Rigid->SetProjectionSolverIterations(ProjectionSolverIterationCountIn)
```

<a id="sym-1416825"></a>

## Chaos::FRigidBodyHandle_External::SetMaxLinearSpeedSq

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 1517 · function

```
void Chaos::FRigidBodyHandle_External::SetMaxLinearSpeedSq(FReal InNewSpeed)
```

AST · строки 1517–1524

```
1519 Вызывает VerifyContext()
1520 Если (TPBDRigidParticle<FReal, 3>* Rigid = GetParticle_LowLevel()->CastToRigidParticle())
1522   Вызывает Rigid->SetMaxLinearSpeedSq(InNewSpeed)
```

<a id="sym-1416826"></a>

## Chaos::FRigidBodyHandle_External::GetMaxLinearSpeedSq

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 1526 · function

```
FReal Chaos::FRigidBodyHandle_External::GetMaxLinearSpeedSq()
```

AST · строки 1526–1535

```
1528 Вызывает VerifyContext()
1529 Если (const TPBDRigidParticle<FReal, 3>* Rigid = GetParticle_LowLevel()->CastToRigidParticle())
1531   Возвращает Rigid->MaxLinearSpeedSq()
1534 Возвращает TNumericLimits<FReal>::Max()
```

<a id="sym-1416827"></a>

## Chaos::FRigidBodyHandle_External::SetMaxAngularSpeedSq

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 1537 · function

```
void Chaos::FRigidBodyHandle_External::SetMaxAngularSpeedSq(FReal InNewSpeed)
```

AST · строки 1537–1544

```
1539 Вызывает VerifyContext()
1540 Если (TPBDRigidParticle<FReal, 3>* Rigid = GetParticle_LowLevel()->CastToRigidParticle())
1542   Вызывает Rigid->SetMaxAngularSpeedSq(InNewSpeed)
```

<a id="sym-1416828"></a>

## Chaos::FRigidBodyHandle_External::GetMaxAngularSpeedSq

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 1546 · function

```
FReal Chaos::FRigidBodyHandle_External::GetMaxAngularSpeedSq()
```

AST · строки 1546–1555

```
1548 Вызывает VerifyContext()
1549 Если (const TPBDRigidParticle<FReal, 3>* Rigid = GetParticle_LowLevel()->CastToRigidParticle())
1551   Возвращает Rigid->MaxAngularSpeedSq()
1554 Возвращает TNumericLimits<FReal>::Max()
```

<a id="sym-1416829"></a>

## Chaos::FRigidBodyHandle_External::GetInitialOverlapDepenetrationVelocity

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 1557 · function

```
FRealSingle Chaos::FRigidBodyHandle_External::GetInitialOverlapDepenetrationVelocity()
```

AST · строки 1557–1566

```
1559 Вызывает VerifyContext()
1560 Если (const TPBDRigidParticle<FReal, 3>* Rigid = GetParticle_LowLevel()->CastToRigidParticle())
1562   Возвращает Rigid->InitialOverlapDepenetrationVelocity()
1565 Возвращает 0
```

<a id="sym-1416830"></a>

## Chaos::FRigidBodyHandle_External::SetInitialOverlapDepenetrationVelocity

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 1568 · function

```
void Chaos::FRigidBodyHandle_External::SetInitialOverlapDepenetrationVelocity(FRealSingle InNewSpeed)
```

AST · строки 1568–1575

```
1570 Вызывает VerifyContext()
1571 Если (TPBDRigidParticle<FReal, 3>* Rigid = GetParticle_LowLevel()->CastToRigidParticle())
1573   Вызывает Rigid->SetInitialOverlapDepenetrationVelocity(InNewSpeed)
```

<a id="sym-1416831"></a>

## Chaos::FRigidBodyHandle_External::SetSleepThresholdMultiplier

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 1577 · function

```
void Chaos::FRigidBodyHandle_External::SetSleepThresholdMultiplier(FRealSingle Multiplier)
```

AST · строки 1577–1584

```
1579 Вызывает VerifyContext()
1580 Если (TPBDRigidParticle<FReal, 3>* Rigid = GetParticle_LowLevel()->CastToRigidParticle())
1582   Вызывает Rigid->SetSleepThresholdMultiplier(Multiplier)
```

<a id="sym-1416832"></a>

## Chaos::FRigidBodyHandle_External::SetDisabled

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 1586 · function

```
void Chaos::FRigidBodyHandle_External::SetDisabled(bool bDisable)
```

AST · строки 1586–1593

```
1588 Вызывает VerifyContext()
1589 Если (auto Rigid = GetParticle_LowLevel()->CastToRigidParticle())
1591   Вызывает Rigid->SetDisabled(bDisable)
```

<a id="sym-1416833"></a>

## Chaos::FRigidBodyHandle_External::Disabled

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 1595 · function

```
bool Chaos::FRigidBodyHandle_External::Disabled() const
```

AST · строки 1595–1604

```
1597 Вызывает VerifyContext()
1598 Если (auto Rigid = GetParticle_LowLevel()->CastToRigidParticle())
1600   Возвращает Rigid->Disabled()
1603 Возвращает false
```

<a id="sym-1416834"></a>

## Chaos::FRigidBodyHandle_Internal::FRigidBodyHandle_Internal

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 1612 · prototype

```
Chaos::FRigidBodyHandle_Internal::FRigidBodyHandle_Internal()
```

Явное объявление · строки 1612–1612

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1416835"></a>

## Chaos::FRigidBodyHandle_Internal::PreV

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 1617 · function

```
const FVec3 Chaos::FRigidBodyHandle_Internal::PreV() const
```

AST · строки 1617–1625

```
1619 Вызывает VerifyContext()
1620 Если (auto Rigid = GetHandle_LowLevel()->CastToRigidParticle())
1622   Возвращает Rigid->GetPreV()
1624 Возвращает FVec3(0)
```

<a id="sym-1416836"></a>

## Chaos::FRigidBodyHandle_Internal::PreW

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 1627 · function

```
const FVec3 Chaos::FRigidBodyHandle_Internal::PreW() const
```

AST · строки 1627–1635

```
1629 Вызывает VerifyContext()
1630 Если (auto Rigid = GetHandle_LowLevel()->CastToRigidParticle())
1632   Возвращает Rigid->GetPreW()
1634 Возвращает FVec3(0)
```

<a id="sym-1416837"></a>

## Chaos::FRigidBodyHandle_Internal::SetX

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 1637 · function

```
void Chaos::FRigidBodyHandle_Internal::SetX(const FVec3 & InX,bool bInvalidate=true)
```

AST · строки 1637–1645

```
1639 Вызывает VerifyContext()
1640 Вызывает SetXBase(InX, bInvalidate)
1641 Если (auto Rigid = GetHandle_LowLevel()->CastToRigidParticle())
1643   Вызывает Rigid->SetP(InX)
```

<a id="sym-1416838"></a>

## Chaos::FRigidBodyHandle_Internal::SetR

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 1647 · function

```
void Chaos::FRigidBodyHandle_Internal::SetR(const FRotation3 & InR,bool bInvalidate=true)
```

AST · строки 1647–1655

```
1649 Вызывает VerifyContext()
1650 Вызывает SetRBase(InR, bInvalidate)
1651 Если (auto Rigid = GetHandle_LowLevel()->CastToRigidParticle())
1653   Вызывает Rigid->SetQ(InR)
```

<a id="sym-1416839"></a>

## Chaos::FRigidBodyHandle_Internal::SetV

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 1657 · function

```
void Chaos::FRigidBodyHandle_Internal::SetV(const FVec3 & InV,bool bInvalidate=true)
```

AST · строки 1657–1661

```
1659 Вызывает VerifyContext()
1660 Вызывает SetVBase(InV, bInvalidate)
```

<a id="sym-1416840"></a>

## Chaos::FRigidBodyHandle_Internal::SetW

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 1663 · function

```
void Chaos::FRigidBodyHandle_Internal::SetW(const FVec3 & InW,bool bInvalidate=true)
```

AST · строки 1663–1667

```
1665 Вызывает VerifyContext()
1666 Вызывает SetWBase(InW, bInvalidate)
```

<a id="sym-1416841"></a>

## Chaos::FRigidBodyHandle_Internal::SetObjectState

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 1669 · function

```
void Chaos::FRigidBodyHandle_Internal::SetObjectState(const EObjectStateType InState,bool bAllowEvents=false,bool bInvalidate=true)
```

AST · строки 1669–1673

```
1671 Вызывает VerifyContext()
1672 Вызывает SetObjectStateBase(InState, bAllowEvents, bInvalidate)
```

<a id="sym-1416842"></a>

## Chaos::FSingleParticlePhysicsProxy::Create

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SingleParticlePhysicsProxy.h, строка 1678 · function

```
FSingleParticlePhysicsProxy * Chaos::FSingleParticlePhysicsProxy::Create(TUniquePtr<FGeometryParticle> && Particle,UObject * InOwner=nullptr)
```

AST · строки 1678–1683

```
1680 Вызывает ensure(Particle->GetProxy() == nullptr)
1681 Объявляет — auto Proxy = new FSingleParticlePhysicsProxy(MoveTemp(Particle), nullptr, InOwner);
1682 Возвращает Proxy
```

<a id="sym-1416843"></a>

## FSkeletalMeshPhysicsProxyParams::FSkeletalMeshPhysicsProxyParams

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SkeletalMeshPhysicsProxy.h, строка 20 · function

```
FSkeletalMeshPhysicsProxyParams::FSkeletalMeshPhysicsProxyParams()
```

AST · строки 20–46

```
21 Инициализирует — : Name("") , InitialTransform(FTransform::Identity) , InitialLinearVelocity(FVector::ZeroVector) , InitialAngularVelocity(FVector::ZeroVector) , ObjectType(EObjectStateTypeEnum::Chaos_Object_Kinematic) , CollisionType(ECollisionTypeEnum::Chaos_Volumetric) , ParticlesPerUnitArea(0.1f) , MinNumParticles(0) , MaxNumParticles(50) , MinRes(5) , MaxRes(10) , CollisionGroup(0) #if 0 , bEnableClustering(false) , ClusterGroupIndex(0) , MaxClusterLevel(100) , DamageThreshold(250.f) #endif , Density(2.4f) , MinMass(0.001f) , MaxMass(1.e6f) , bSimulating(false)
46 Пустое тело функции.
```

<a id="sym-1416844"></a>

## FSkeletalMeshPhysicsProxyOutputs::Reset

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SkeletalMeshPhysicsProxy.h, строка 108 · function

```
void FSkeletalMeshPhysicsProxyOutputs::Reset()
```

AST · строки 108–112

```
109 Записывает в Transforms значение TArray<FTransform>()
110 Записывает в LinearVelocities значение TArray<FVector>()
111 Записывает в AngularVelocities значение TArray<FVector>()
```

<a id="sym-1416845"></a>

## FSkeletalMeshPhysicsProxy::FSkeletalMeshPhysicsProxy

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SkeletalMeshPhysicsProxy.h, строка 126 · prototype

```
FSkeletalMeshPhysicsProxy::FSkeletalMeshPhysicsProxy()
```

Явное объявление · строки 126–126

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1416846"></a>

## FSkeletalMeshPhysicsProxy::FSkeletalMeshPhysicsProxy

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SkeletalMeshPhysicsProxy.h, строка 127 · prototype

```
FSkeletalMeshPhysicsProxy::FSkeletalMeshPhysicsProxy(UObject * InOwner,const FInitFunc & InitFunc)
```

[Разбор связанной реализации](symbols-1402.md#sym-1401044)

<a id="sym-1416847"></a>

## FSkeletalMeshPhysicsProxy::~FSkeletalMeshPhysicsProxy

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SkeletalMeshPhysicsProxy.h, строка 128 · prototype

```
FSkeletalMeshPhysicsProxy::~FSkeletalMeshPhysicsProxy()
```

[Разбор связанной реализации](symbols-1402.md#sym-1401045)

<a id="sym-1416848"></a>

## FSkeletalMeshPhysicsProxy::Initialize

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SkeletalMeshPhysicsProxy.h, строка 131 · prototype

```
void FSkeletalMeshPhysicsProxy::Initialize()
```

[Разбор связанной реализации](symbols-1402.md#sym-1401046)

Комментарий исходника

```
Solver Object interface
```

<a id="sym-1416849"></a>

## FSkeletalMeshPhysicsProxy::IsSimulating

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SkeletalMeshPhysicsProxy.h, строка 132 · prototype

```
bool FSkeletalMeshPhysicsProxy::IsSimulating() const
```

[Разбор связанной реализации](symbols-1402.md#sym-1401048)

<a id="sym-1416850"></a>

## FSkeletalMeshPhysicsProxy::UpdateKinematicBodiesCallback

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SkeletalMeshPhysicsProxy.h, строка 133 · prototype

```
void FSkeletalMeshPhysicsProxy::UpdateKinematicBodiesCallback(const FParticlesType & Particles,const float Dt,const float Time,FKinematicProxy & Proxy)
```

[Разбор связанной реализации](symbols-1402.md#sym-1401049)

<a id="sym-1416851"></a>

## FSkeletalMeshPhysicsProxy::StartFrameCallback

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SkeletalMeshPhysicsProxy.h, строка 134 · prototype

```
void FSkeletalMeshPhysicsProxy::StartFrameCallback(const float InDt,const float InTime)
```

[Разбор связанной реализации](symbols-1402.md#sym-1401050)

<a id="sym-1416852"></a>

## FSkeletalMeshPhysicsProxy::EndFrameCallback

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SkeletalMeshPhysicsProxy.h, строка 135 · prototype

```
void FSkeletalMeshPhysicsProxy::EndFrameCallback(const float InDt)
```

[Разбор связанной реализации](symbols-1402.md#sym-1401051)

<a id="sym-1416853"></a>

## FSkeletalMeshPhysicsProxy::CreateRigidBodyCallback

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SkeletalMeshPhysicsProxy.h, строка 136 · prototype

```
void FSkeletalMeshPhysicsProxy::CreateRigidBodyCallback(FParticlesType & InOutParticles)
```

[Разбор связанной реализации](symbols-1402.md#sym-1401052)

<a id="sym-1416854"></a>

## FSkeletalMeshPhysicsProxy::ParameterUpdateCallback

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SkeletalMeshPhysicsProxy.h, строка 137 · prototype

```
void FSkeletalMeshPhysicsProxy::ParameterUpdateCallback(FParticlesType & InParticles,const float InTime)
```

[Разбор связанной реализации](symbols-1402.md#sym-1401053)

<a id="sym-1416855"></a>

## FSkeletalMeshPhysicsProxy::DisableCollisionsCallback

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SkeletalMeshPhysicsProxy.h, строка 138 · prototype

```
void FSkeletalMeshPhysicsProxy::DisableCollisionsCallback(TSet<TTuple<int32,int32>> & InPairs)
```

[Разбор связанной реализации](symbols-1402.md#sym-1401054)

<a id="sym-1416856"></a>

## FSkeletalMeshPhysicsProxy::AddForceCallback

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SkeletalMeshPhysicsProxy.h, строка 139 · prototype

```
void FSkeletalMeshPhysicsProxy::AddForceCallback(FParticlesType & InParticles,const float InDt,const int32 InIndex)
```

[Разбор связанной реализации](symbols-1402.md#sym-1401055)

<a id="sym-1416857"></a>

## FSkeletalMeshPhysicsProxy::BindParticleCallbackMapping

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SkeletalMeshPhysicsProxy.h, строка 141 · prototype

```
void FSkeletalMeshPhysicsProxy::BindParticleCallbackMapping(Chaos::TArrayCollectionArray<PhysicsProxyWrapper> & PhysicsProxyReverseMap,Chaos::TArrayCollectionArray<int32> & ParticleIDReverseMap)
```

[Разбор связанной реализации](symbols-1402.md#sym-1401056)

<a id="sym-1416858"></a>

## FSkeletalMeshPhysicsProxy::BufferCommand

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SkeletalMeshPhysicsProxy.h, строка 143 · function

```
void FSkeletalMeshPhysicsProxy::BufferCommand(Chaos::FPhysicsSolver * InSolver,const FFieldSystemCommand & InCommmand)
```

AST · строки 143–143

```
143 Пустое тело функции.
```

<a id="sym-1416859"></a>

## FSkeletalMeshPhysicsProxy::NewData

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SkeletalMeshPhysicsProxy.h, строка 145 · function

```
FSkeletalMeshPhysicsProxyOutputs * FSkeletalMeshPhysicsProxy::NewData()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 145–145

```
145 Возвращает nullptr
```

<a id="sym-1416860"></a>

## FSkeletalMeshPhysicsProxy::SyncBeforeDestroy

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SkeletalMeshPhysicsProxy.h, строка 146 · prototype

```
void FSkeletalMeshPhysicsProxy::SyncBeforeDestroy()
```

[Разбор связанной реализации](symbols-1402.md#sym-1401057)

<a id="sym-1416861"></a>

## FSkeletalMeshPhysicsProxy::OnRemoveFromScene

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SkeletalMeshPhysicsProxy.h, строка 147 · prototype

```
void FSkeletalMeshPhysicsProxy::OnRemoveFromScene()
```

[Разбор связанной реализации](symbols-1402.md#sym-1401058)

<a id="sym-1416862"></a>

## FSkeletalMeshPhysicsProxy::PushToPhysicsState

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SkeletalMeshPhysicsProxy.h, строка 148 · function

```
void FSkeletalMeshPhysicsProxy::PushToPhysicsState(const Chaos::FParticleData *)
```

Границы Ctags · строки 148–148

```
148 Пустое тело функции.
```

<a id="sym-1416863"></a>

## FSkeletalMeshPhysicsProxy::ClearAccumulatedData

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SkeletalMeshPhysicsProxy.h, строка 149 · function

```
void FSkeletalMeshPhysicsProxy::ClearAccumulatedData()
```

AST · строки 149–149

```
149 Пустое тело функции.
```

<a id="sym-1416864"></a>

## FSkeletalMeshPhysicsProxy::BufferPhysicsResults

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SkeletalMeshPhysicsProxy.h, строка 150 · prototype

```
void FSkeletalMeshPhysicsProxy::BufferPhysicsResults()
```

[Разбор связанной реализации](symbols-1402.md#sym-1401059)

<a id="sym-1416865"></a>

## FSkeletalMeshPhysicsProxy::FlipBuffer

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SkeletalMeshPhysicsProxy.h, строка 151 · prototype

```
void FSkeletalMeshPhysicsProxy::FlipBuffer()
```

[Разбор связанной реализации](symbols-1402.md#sym-1401060)

<a id="sym-1416866"></a>

## FSkeletalMeshPhysicsProxy::PullFromPhysicsState

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SkeletalMeshPhysicsProxy.h, строка 152 · prototype

```
bool FSkeletalMeshPhysicsProxy::PullFromPhysicsState(const int32 SolverSyncTimestamp)
```

[Разбор связанной реализации](symbols-1402.md#sym-1401061)

<a id="sym-1416867"></a>

## FSkeletalMeshPhysicsProxy::IsDirty

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SkeletalMeshPhysicsProxy.h, строка 153 · function

```
bool FSkeletalMeshPhysicsProxy::IsDirty()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 153–153

```
153 Возвращает false
```

<a id="sym-1416868"></a>

## FSkeletalMeshPhysicsProxy::ConcreteType

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SkeletalMeshPhysicsProxy.h, строка 154 · function

```
EPhysicsProxyType FSkeletalMeshPhysicsProxy::ConcreteType()
```

AST · строки 154–154

```
154 Возвращает EPhysicsProxyType::SkeletalMeshType
```

<a id="sym-1416869"></a>

## FSkeletalMeshPhysicsProxy::Reset

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SkeletalMeshPhysicsProxy.h, строка 160 · prototype

```
void FSkeletalMeshPhysicsProxy::Reset()
```

[Разбор связанной реализации](symbols-1402.md#sym-1401047)

<a id="sym-1416870"></a>

## FSkeletalMeshPhysicsProxy::CaptureInputs

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SkeletalMeshPhysicsProxy.h, строка 166 · prototype

```
void FSkeletalMeshPhysicsProxy::CaptureInputs(const float Dt,const FInputFunc & InputFunc)
```

[Разбор связанной реализации](symbols-1402.md#sym-1401062)

Комментарий исходника

```
Capture the current animation pose for use by the physics.
Called by game thread via the owning component's tick.
```

<a id="sym-1416871"></a>

## FSkeletalMeshPhysicsProxy::GetOutputs

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SkeletalMeshPhysicsProxy.h, строка 170 · function

```
const FSkeletalMeshPhysicsProxyOutputs * FSkeletalMeshPhysicsProxy::GetOutputs() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 170–170

```
170 Возвращает nullptr
```

<a id="sym-1416872"></a>

## FSkeletalMeshPhysicsProxy::GetBoneHierarchy

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SkeletalMeshPhysicsProxy.h, строка 172 · function

```
const FBoneHierarchy & FSkeletalMeshPhysicsProxy::GetBoneHierarchy() const
```

Границы Ctags · строки 172–172

```
172 Возвращает Parameters.BoneHierarchy
```

<a id="sym-1416873"></a>

## FStubSkeletalMeshData::Reset

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/StaticMeshPhysicsProxy.h, строка 24 · function

```
void FStubSkeletalMeshData::Reset()
```

Границы Ctags · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-1416874"></a>

## FStaticMeshPhysicsProxy::FShapeParams::FShapeParams

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/StaticMeshPhysicsProxy.h, строка 38 · function

```
FStaticMeshPhysicsProxy::FShapeParams::FShapeParams()
```

AST · строки 38–41

```
40 Вызывает FMemory::Memset(this, 0, sizeof(FShapeParams))
```

<a id="sym-1416875"></a>

## FStaticMeshPhysicsProxy::Params::Params

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/StaticMeshPhysicsProxy.h, строка 46 · function

```
FStaticMeshPhysicsProxy::Params::Params()
```

AST · строки 46–58

```
47 Инициализирует — : Name("") , InitialTransform(FTransform::Identity) , InitialLinearVelocity(FVector::ZeroVector) , InitialAngularVelocity(FVector::ZeroVector) , ObjectType(EObjectStateTypeEnum::Chaos_Object_Dynamic) , ShapeType(EImplicitTypeEnum::Chaos_Max) , bSimulating(false) , TargetTransform(nullptr) , Mass(0.0f) , MinRes(5) , MaxRes(10)
58 Пустое тело функции.
```

<a id="sym-1416876"></a>

## FStaticMeshPhysicsProxy::FStaticMeshPhysicsProxy

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/StaticMeshPhysicsProxy.h, строка 81 · prototype

```
FStaticMeshPhysicsProxy::FStaticMeshPhysicsProxy()
```

Явное объявление · строки 81–81

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1416877"></a>

## FStaticMeshPhysicsProxy::FStaticMeshPhysicsProxy

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/StaticMeshPhysicsProxy.h, строка 82 · prototype

```
FStaticMeshPhysicsProxy::FStaticMeshPhysicsProxy(UObject * InOwner,FCallbackInitFunc InInitFunc,FSyncDynamicFunc InSyncFunc)
```

[Разбор связанной реализации](symbols-1402.md#sym-1401067)

<a id="sym-1416878"></a>

## FStaticMeshPhysicsProxy::Initialize

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/StaticMeshPhysicsProxy.h, строка 84 · prototype

```
void FStaticMeshPhysicsProxy::Initialize()
```

[Разбор связанной реализации](symbols-1402.md#sym-1401068)

<a id="sym-1416879"></a>

## FStaticMeshPhysicsProxy::Reset

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/StaticMeshPhysicsProxy.h, строка 85 · prototype

```
void FStaticMeshPhysicsProxy::Reset()
```

[Разбор связанной реализации](symbols-1402.md#sym-1401069)

<a id="sym-1416880"></a>

## FStaticMeshPhysicsProxy::BufferKinematicUpdate

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/StaticMeshPhysicsProxy.h, строка 88 · prototype

```
void FStaticMeshPhysicsProxy::BufferKinematicUpdate(const FPhysicsProxyKinematicUpdate & InParamUpdate)
```

[Разбор связанной реализации](symbols-1402.md#sym-1401070)

Комментарий исходника

```
Stores latest update, to be applied at next opportunity (via UpdateKinematicBodiesCallback).
```

<a id="sym-1416881"></a>

## FStaticMeshPhysicsProxy::IsSimulating

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/StaticMeshPhysicsProxy.h, строка 91 · prototype

```
bool FStaticMeshPhysicsProxy::IsSimulating() const
```

[Разбор связанной реализации](symbols-1402.md#sym-1401071)

Комментарий исходника

```
Solver Object interface
```

<a id="sym-1416882"></a>

## FStaticMeshPhysicsProxy::UpdateKinematicBodiesCallback

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/StaticMeshPhysicsProxy.h, строка 92 · prototype

```
void FStaticMeshPhysicsProxy::UpdateKinematicBodiesCallback(const FParticlesType & Particles,const float Dt,const float Time,FKinematicProxy & Proxy)
```

[Разбор связанной реализации](symbols-1402.md#sym-1401072)

<a id="sym-1416883"></a>

## FStaticMeshPhysicsProxy::StartFrameCallback

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/StaticMeshPhysicsProxy.h, строка 93 · prototype

```
void FStaticMeshPhysicsProxy::StartFrameCallback(const float InDt,const float InTime)
```

[Разбор связанной реализации](symbols-1402.md#sym-1401073)

<a id="sym-1416884"></a>

## FStaticMeshPhysicsProxy::EndFrameCallback

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/StaticMeshPhysicsProxy.h, строка 94 · prototype

```
void FStaticMeshPhysicsProxy::EndFrameCallback(const float InDt)
```

[Разбор связанной реализации](symbols-1402.md#sym-1401074)

<a id="sym-1416885"></a>

## FStaticMeshPhysicsProxy::BindParticleCallbackMapping

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/StaticMeshPhysicsProxy.h, строка 95 · prototype

```
void FStaticMeshPhysicsProxy::BindParticleCallbackMapping(Chaos::TArrayCollectionArray<PhysicsProxyWrapper> & PhysicsProxyReverseMap,Chaos::TArrayCollectionArray<int32> & ParticleIDReverseMap)
```

[Разбор связанной реализации](symbols-1402.md#sym-1401075)

<a id="sym-1416886"></a>

## FStaticMeshPhysicsProxy::CreateRigidBodyCallback

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/StaticMeshPhysicsProxy.h, строка 96 · prototype

```
void FStaticMeshPhysicsProxy::CreateRigidBodyCallback(FParticlesType & InOutParticles)
```

[Разбор связанной реализации](symbols-1402.md#sym-1401076)

<a id="sym-1416887"></a>

## FStaticMeshPhysicsProxy::ParameterUpdateCallback

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/StaticMeshPhysicsProxy.h, строка 97 · prototype

```
void FStaticMeshPhysicsProxy::ParameterUpdateCallback(FParticlesType & InParticles,const float InTime)
```

[Разбор связанной реализации](symbols-1402.md#sym-1401077)

<a id="sym-1416888"></a>

## FStaticMeshPhysicsProxy::DisableCollisionsCallback

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/StaticMeshPhysicsProxy.h, строка 98 · prototype

```
void FStaticMeshPhysicsProxy::DisableCollisionsCallback(TSet<TTuple<int32,int32>> & InPairs)
```

[Разбор связанной реализации](symbols-1402.md#sym-1401078)

<a id="sym-1416889"></a>

## FStaticMeshPhysicsProxy::AddForceCallback

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/StaticMeshPhysicsProxy.h, строка 99 · prototype

```
void FStaticMeshPhysicsProxy::AddForceCallback(FParticlesType & InParticles,const float InDt,const int32 InIndex)
```

[Разбор связанной реализации](symbols-1402.md#sym-1401079)

<a id="sym-1416890"></a>

## FStaticMeshPhysicsProxy::BufferCommand

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/StaticMeshPhysicsProxy.h, строка 100 · function

```
void FStaticMeshPhysicsProxy::BufferCommand(Chaos::FPhysicsSolver * InSolver,const FFieldSystemCommand & InCommand)
```

Границы Ctags · строки 100–100

```
100 Пустое тело функции.
```

<a id="sym-1416891"></a>

## FStaticMeshPhysicsProxy::SyncBeforeDestroy

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/StaticMeshPhysicsProxy.h, строка 102 · function

```
void FStaticMeshPhysicsProxy::SyncBeforeDestroy()
```

Границы Ctags · строки 102–102

```
102 Пустое тело функции.
```

<a id="sym-1416892"></a>

## FStaticMeshPhysicsProxy::OnRemoveFromScene

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/StaticMeshPhysicsProxy.h, строка 103 · prototype

```
void FStaticMeshPhysicsProxy::OnRemoveFromScene()
```

[Разбор связанной реализации](symbols-1402.md#sym-1401080)

<a id="sym-1416893"></a>

## FStaticMeshPhysicsProxy::PushToPhysicsState

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/StaticMeshPhysicsProxy.h, строка 104 · function

```
void FStaticMeshPhysicsProxy::PushToPhysicsState(const Chaos::FParticleData *)
```

Границы Ctags · строки 104–104

```
104 Пустое тело функции.
```

<a id="sym-1416894"></a>

## FStaticMeshPhysicsProxy::ClearAccumulatedData

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/StaticMeshPhysicsProxy.h, строка 105 · function

```
void FStaticMeshPhysicsProxy::ClearAccumulatedData()
```

AST · строки 105–105

```
105 Пустое тело функции.
```

<a id="sym-1416895"></a>

## FStaticMeshPhysicsProxy::BufferPhysicsResults

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/StaticMeshPhysicsProxy.h, строка 106 · prototype

```
void FStaticMeshPhysicsProxy::BufferPhysicsResults()
```

[Разбор связанной реализации](symbols-1402.md#sym-1401081)

<a id="sym-1416896"></a>

## FStaticMeshPhysicsProxy::FlipBuffer

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/StaticMeshPhysicsProxy.h, строка 107 · prototype

```
void FStaticMeshPhysicsProxy::FlipBuffer()
```

[Разбор связанной реализации](symbols-1402.md#sym-1401082)

<a id="sym-1416897"></a>

## FStaticMeshPhysicsProxy::PullFromPhysicsState

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/StaticMeshPhysicsProxy.h, строка 108 · prototype

```
bool FStaticMeshPhysicsProxy::PullFromPhysicsState(const int32 SolverSyncTimestamp)
```

[Разбор связанной реализации](symbols-1402.md#sym-1401083)

<a id="sym-1416898"></a>

## FStaticMeshPhysicsProxy::IsDirty

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/StaticMeshPhysicsProxy.h, строка 109 · function

```
bool FStaticMeshPhysicsProxy::IsDirty()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 109–109

```
109 Возвращает false
```

<a id="sym-1416899"></a>

## FStaticMeshPhysicsProxy::NewData

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/StaticMeshPhysicsProxy.h, строка 110 · function

```
FStubSkeletalMeshData * FStaticMeshPhysicsProxy::NewData()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 110–110

```
110 Возвращает nullptr
```

<a id="sym-1416900"></a>

## FStaticMeshPhysicsProxy::ConcreteType

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/StaticMeshPhysicsProxy.h, строка 111 · function

```
EPhysicsProxyType FStaticMeshPhysicsProxy::ConcreteType()
```

AST · строки 111–111

```
111 Возвращает EPhysicsProxyType::StaticMeshType
```

<a id="sym-1416901"></a>

## Chaos::FSuspensionConstraintPhysicsProxy::FSuspensionConstraintPhysicsProxy

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SuspensionConstraintProxy.h, строка 26 · prototype

```
Chaos::FSuspensionConstraintPhysicsProxy::FSuspensionConstraintPhysicsProxy()
```

Явное объявление · строки 26–26

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1416902"></a>

## Chaos::FSuspensionConstraintPhysicsProxy::FSuspensionConstraintPhysicsProxy

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SuspensionConstraintProxy.h, строка 27 · prototype

```
Chaos::FSuspensionConstraintPhysicsProxy::FSuspensionConstraintPhysicsProxy(FSuspensionConstraint * InConstraint,FPBDSuspensionConstraintHandle * InHandle,UObject * InOwner=nullptr)
```

[Разбор связанной реализации](symbols-1402.md#sym-1401084)

<a id="sym-1416903"></a>

## Chaos::FSuspensionConstraintPhysicsProxy::IsInitialized

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SuspensionConstraintProxy.h, строка 29 · function

```
bool Chaos::FSuspensionConstraintPhysicsProxy::IsInitialized() const
```

AST · строки 29–29

```
29 Возвращает bInitialized
```

<a id="sym-1416904"></a>

## Chaos::FSuspensionConstraintPhysicsProxy::SetInitialized

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SuspensionConstraintProxy.h, строка 30 · function

```
void Chaos::FSuspensionConstraintPhysicsProxy::SetInitialized()
```

Выполняет присваивание bInitialized из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 30–30

```
30 Записывает в bInitialized значение true
```

<a id="sym-1416905"></a>

## Chaos::FSuspensionConstraintPhysicsProxy::GetParticleHandleFromProxy

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SuspensionConstraintProxy.h, строка 32 · prototype

```
FGeometryParticleHandle * Chaos::FSuspensionConstraintPhysicsProxy::GetParticleHandleFromProxy(IPhysicsProxyBase * ProxyBase)
```

Реализация для этой записи пока не установлена.

<a id="sym-1416906"></a>

## Chaos::FSuspensionConstraintPhysicsProxy::InitializeOnPhysicsThread

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SuspensionConstraintProxy.h, строка 38 · prototype

```
void Chaos::FSuspensionConstraintPhysicsProxy::InitializeOnPhysicsThread(FPBDRigidsSolver * InSolver,FDirtyPropertiesManager & Manager,int32 DataIdx,FDirtyChaosProperties & RemoteData)
```

[Разбор связанной реализации](symbols-1402.md#sym-1401086)

<a id="sym-1416907"></a>

## Chaos::FSuspensionConstraintPhysicsProxy::PushStateOnGameThread

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SuspensionConstraintProxy.h, строка 41 · prototype

```
void Chaos::FSuspensionConstraintPhysicsProxy::PushStateOnGameThread(FDirtyPropertiesManager & Manager,int32 DataIdx,FDirtyChaosProperties & RemoteData)
```

[Разбор связанной реализации](symbols-1402.md#sym-1401087)

Комментарий исходника

```
Merge to perform a remote sync
```

<a id="sym-1416908"></a>

## Chaos::FSuspensionConstraintPhysicsProxy::PushStateOnPhysicsThread

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SuspensionConstraintProxy.h, строка 43 · prototype

```
void Chaos::FSuspensionConstraintPhysicsProxy::PushStateOnPhysicsThread(FPBDRigidsSolver * InSolver,const FDirtyPropertiesManager & Manager,int32 DataIdx,const FDirtyChaosProperties & RemoteData)
```

[Разбор связанной реализации](symbols-1402.md#sym-1401088)

<a id="sym-1416909"></a>

## Chaos::FSuspensionConstraintPhysicsProxy::DestroyOnGameThread

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SuspensionConstraintProxy.h, строка 46 · prototype

```
void Chaos::FSuspensionConstraintPhysicsProxy::DestroyOnGameThread()
```

[Разбор связанной реализации](symbols-1402.md#sym-1401089)

<a id="sym-1416910"></a>

## Chaos::FSuspensionConstraintPhysicsProxy::DestroyOnPhysicsThread

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SuspensionConstraintProxy.h, строка 47 · prototype

```
void Chaos::FSuspensionConstraintPhysicsProxy::DestroyOnPhysicsThread(FPBDRigidsSolver * InSolver)
```

[Разбор связанной реализации](symbols-1402.md#sym-1401090)

<a id="sym-1416911"></a>

## Chaos::FSuspensionConstraintPhysicsProxy::UpdateTargetOnPhysicsThread

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SuspensionConstraintProxy.h, строка 49 · prototype

```
void Chaos::FSuspensionConstraintPhysicsProxy::UpdateTargetOnPhysicsThread(FPBDRigidsSolver * InSolver,const FVector & TargetPos,const IPhysicsProxyBase * GroundProxy,const FVector & Normal,bool Enabled)
```

[Разбор связанной реализации](symbols-1402.md#sym-1401091)

<a id="sym-1416912"></a>

## Chaos::FSuspensionConstraintPhysicsProxy::GetHandle

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SuspensionConstraintProxy.h, строка 56 · function

```
FPBDSuspensionConstraintHandle * Chaos::FSuspensionConstraintPhysicsProxy::GetHandle()
```

AST · строки 56–59

```
58 Возвращает Constraint_PT
```

<a id="sym-1416913"></a>

## Chaos::FSuspensionConstraintPhysicsProxy::GetHandle

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SuspensionConstraintProxy.h, строка 61 · function

```
const FPBDSuspensionConstraintHandle * Chaos::FSuspensionConstraintPhysicsProxy::GetHandle() const
```

AST · строки 61–64

```
63 Возвращает Constraint_PT
```

<a id="sym-1416914"></a>

## Chaos::FSuspensionConstraintPhysicsProxy::GetHandleUnsafe

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SuspensionConstraintProxy.h, строка 66 · function

```
void * Chaos::FSuspensionConstraintPhysicsProxy::GetHandleUnsafe() const
```

AST · строки 66–69

```
68 Возвращает Constraint_PT
```

<a id="sym-1416915"></a>

## Chaos::FSuspensionConstraintPhysicsProxy::SetHandle

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SuspensionConstraintProxy.h, строка 71 · function

```
void Chaos::FSuspensionConstraintPhysicsProxy::SetHandle(FPBDSuspensionConstraintHandle * InHandle)
```

Выполняет присваивание Constraint_PT из InHandle. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 71–74

```
73 Записывает в Constraint_PT значение InHandle
```

<a id="sym-1416916"></a>

## Chaos::FSuspensionConstraintPhysicsProxy::GetConstraint

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SuspensionConstraintProxy.h, строка 76 · function

```
FSuspensionConstraint * Chaos::FSuspensionConstraintPhysicsProxy::GetConstraint()
```

AST · строки 76–79

```
78 Возвращает Constraint_GT
```

<a id="sym-1416917"></a>

## Chaos::FSuspensionConstraintPhysicsProxy::GetConstraint

Source/Runtime/Experimental/Chaos/Public/PhysicsProxy/SuspensionConstraintProxy.h, строка 81 · function

```
const FSuspensionConstraint * Chaos::FSuspensionConstraintPhysicsProxy::GetConstraint() const
```

AST · строки 81–84

```
83 Возвращает Constraint_GT
```

<a id="sym-1416918"></a>

## Chaos::FBaseRewindHistory::~FBaseRewindHistory

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 49 · prototype

```
Chaos::FBaseRewindHistory::~FBaseRewindHistory()
```

Явное объявление · строки 49–49

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1416919"></a>

## Chaos::FBaseRewindHistory::CreateNew

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 52 · prototype

```
TUniquePtr<FBaseRewindHistory> Chaos::FBaseRewindHistory::CreateNew() const
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1416920"></a>

## Chaos::FBaseRewindHistory::Clone

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 55 · prototype

```
TUniquePtr<FBaseRewindHistory> Chaos::FBaseRewindHistory::Clone() const
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1416921"></a>

## Chaos::FBaseRewindHistory::Initialize

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 58 · function

```
void Chaos::FBaseRewindHistory::Initialize()
```

AST · строки 58–58

```
58 Пустое тело функции.
```

<a id="sym-1416922"></a>

## Chaos::FBaseRewindHistory::SetPackageMap

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 61 · function

```
void Chaos::FBaseRewindHistory::SetPackageMap(class UPackageMap * InPackageMap)
```

AST · строки 61–61

```
61 Пустое тело функции.
```

<a id="sym-1416923"></a>

## Chaos::FBaseRewindHistory::HasValidData

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 64 · function

```
bool Chaos::FBaseRewindHistory::HasValidData(const int32 ValidFrame) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 64–64

```
64 Возвращает false
```

<a id="sym-1416924"></a>

## Chaos::FBaseRewindHistory::CountValidData

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 71 · function

```
int32 Chaos::FBaseRewindHistory::CountValidData(const uint32 StartFrame,const uint32 EndFrame,const bool bIncludeUnimportant=true,const bool bIncludeImportant=false)
```

AST · строки 71–71

```
71 Возвращает 0
```

<a id="sym-1416925"></a>

## Chaos::FBaseRewindHistory::CountAlteredData

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 74 · function

```
int32 Chaos::FBaseRewindHistory::CountAlteredData(const bool bIncludeUnimportant=true,const bool bIncludeImportant=false)
```

AST · строки 74–74

```
74 Возвращает 0
```

<a id="sym-1416926"></a>

## Chaos::FBaseRewindHistory::SetImportant

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 78 · function

```
void Chaos::FBaseRewindHistory::SetImportant(const bool bImportant,const int32 Frame=INDEX_NONE)
```

AST · строки 78–78

```
78 Пустое тело функции.
```

<a id="sym-1416927"></a>

## Chaos::FBaseRewindHistory::ExtractData

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 81 · function

```
bool Chaos::FBaseRewindHistory::ExtractData(const int32 ExtractFrame,const bool bResetSolver,void * HistoryData,const bool bExactFrame=false)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 81–81

```
81 Возвращает true
```

<a id="sym-1416928"></a>

## Chaos::FBaseRewindHistory::ApplyDataRange

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 84 · function

```
void Chaos::FBaseRewindHistory::ApplyDataRange(const int32 FromFrame,const int32 ToFrame,void * ActorComponent,const bool bOnlyImportant=false)
```

AST · строки 84–84

```
84 Пустое тело функции.
```

<a id="sym-1416929"></a>

## Chaos::FBaseRewindHistory::MergeData

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 87 · function

```
void Chaos::FBaseRewindHistory::MergeData(const int32 FromFrame,void * ToData)
```

AST · строки 87–87

```
87 Пустое тело функции.
```

<a id="sym-1416930"></a>

## Chaos::FBaseRewindHistory::RecordData

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 90 · function

```
bool Chaos::FBaseRewindHistory::RecordData(const int32 RecordFrame,const void * HistoryData)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 90–90

```
90 Возвращает true
```

<a id="sym-1416931"></a>

## Chaos::FBaseRewindHistory::RecordDataGrowingOrdered

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 93 · function

```
bool Chaos::FBaseRewindHistory::RecordDataGrowingOrdered(const void * HistoryData)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 93–93

```
93 Возвращает true
```

<a id="sym-1416932"></a>

## Chaos::FBaseRewindHistory::SetRecordDataIncremental

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 96 · function

```
void Chaos::FBaseRewindHistory::SetRecordDataIncremental(const bool bInIncremental)
```

AST · строки 96–96

```
96 Пустое тело функции.
```

<a id="sym-1416933"></a>

## Chaos::FBaseRewindHistory::CopyAllData

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 101 · function

```
bool Chaos::FBaseRewindHistory::CopyAllData(Chaos::FBaseRewindHistory & OutHistory,bool bIncludeUnimportant=true,bool bIncludeImportant=false)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 101–101

```
101 Возвращает false
```

<a id="sym-1416934"></a>

## Chaos::FBaseRewindHistory::CopyAlteredData

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 106 · function

```
bool Chaos::FBaseRewindHistory::CopyAlteredData(Chaos::FBaseRewindHistory & OutHistory,bool bIncludeUnimportant=true,bool bIncludeImportant=false)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 106–106

```
106 Возвращает false
```

<a id="sym-1416935"></a>

## Chaos::FBaseRewindHistory::CopyData

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 113 · function

```
bool Chaos::FBaseRewindHistory::CopyData(Chaos::FBaseRewindHistory & OutHistory,const uint32 StartFrame,const uint32 EndFrame,bool bIncludeUnimportant=true,bool bIncludeImportant=false)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 113–113

```
113 Возвращает false
```

<a id="sym-1416936"></a>

## Chaos::FBaseRewindHistory::CopyAllDataGrowingOrdered

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 116 · function

```
bool Chaos::FBaseRewindHistory::CopyAllDataGrowingOrdered(Chaos::FBaseRewindHistory & OutHistory)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 116–116

```
116 Возвращает false
```

<a id="sym-1416937"></a>

## Chaos::FBaseRewindHistory::CopyFramesWithOffset

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 121 · prototype

```
TUniquePtr<FBaseRewindHistory> Chaos::FBaseRewindHistory::CopyFramesWithOffset(const uint32 StartFrame,const uint32 EndFrame,const int32 FrameOffset)
```

Явное объявление · строки 121–121

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1416938"></a>

## Chaos::FBaseRewindHistory::ReceiveNewData

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 126 · function

```
int32 Chaos::FBaseRewindHistory::ReceiveNewData(FBaseRewindHistory & NewData,const int32 FrameOffset,const bool CompareDataForRewind=false,const bool bImportant=false,int32 TryInjectAtFrame=INDEX_NONE)
```

AST · строки 126–126

```
126 Возвращает INDEX_NONE
```

<a id="sym-1416939"></a>

## Chaos::FBaseRewindHistory::ReceiveNewData

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 129 · function

```
int32 Chaos::FBaseRewindHistory::ReceiveNewData(FBaseRewindHistory & NewData,const int32 FrameOffset,const bool CompareDataForRewind=false,const bool bImportant=false)
```

Возвращает результат ReceiveNewData с аргументами NewData, FrameOffset, CompareDataForRewind, bImportant, INDEX_NONE. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–132

```
131 Возвращает ReceiveNewData(NewData, FrameOffset, CompareDataForRewind, bImportant, INDEX_NONE)
```

<a id="sym-1416940"></a>

## Chaos::FBaseRewindHistory::NetSerialize

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 136 · function

```
void Chaos::FBaseRewindHistory::NetSerialize(FArchive & Ar,UPackageMap * PackageMap)
```

AST · строки 136–136

```
136 Вызывает NetSerialize(Ar, PackageMap, [](void* Data, const int32 DataIndex){})
```

<a id="sym-1416941"></a>

## Chaos::FBaseRewindHistory::NetSerialize::__anon4cdb38f90102

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 136 · function

```
Chaos::FBaseRewindHistory::NetSerialize::__anon4cdb38f90102(void* Data, const int32 DataIndex)
```

Лямбда AST · строки 136–136

```
136 Захват лямбды — []
136 Пустое тело функции.
```

<a id="sym-1416942"></a>

## Chaos::FBaseRewindHistory::NetSerialize

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 139 · function

```
void Chaos::FBaseRewindHistory::NetSerialize(FArchive & Ar,UPackageMap * PackageMap,TUniqueFunction<void (void * Data,const int32 DataIndex)> DataSetupFunction)
```

AST · строки 139–139

```
139 Пустое тело функции.
```

<a id="sym-1416943"></a>

## Chaos::FBaseRewindHistory::ValidateDataInHistory

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 142 · function

```
void Chaos::FBaseRewindHistory::ValidateDataInHistory(const void * ActorComponent)
```

AST · строки 142–142

```
142 Пустое тело функции.
```

<a id="sym-1416944"></a>

## Chaos::FBaseRewindHistory::DebugData

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 145 · function

```
void Chaos::FBaseRewindHistory::DebugData(const FString & DebugText)
```

AST · строки 145–145

```
145 Пустое тело функции.
```

<a id="sym-1416945"></a>

## Chaos::FBaseRewindHistory::DebugData

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 148 · function

```
void Chaos::FBaseRewindHistory::DebugData(const Chaos::FBaseRewindHistory & NewData,TArray<int32> & LocalFrames,TArray<int32> & ServerFrames,TArray<int32> & InputFrames)
```

AST · строки 148–148

```
148 Пустое тело функции.
```

<a id="sym-1416946"></a>

## Chaos::FBaseRewindHistory::RewindStates

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 152 · function

```
bool Chaos::FBaseRewindHistory::RewindStates(const int32 RewindFrame,const bool bResetSolver)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 152–152

```
152 Возвращает false
```

<a id="sym-1416947"></a>

## Chaos::FBaseRewindHistory::ApplyInputs

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 156 · function

```
bool Chaos::FBaseRewindHistory::ApplyInputs(const int32 ApplyFrame,const bool bResetSolver)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 156–156

```
156 Возвращает false
```

<a id="sym-1416948"></a>

## Chaos::FBaseRewindHistory::GetLatestFrame

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 159 · function

```
const int32 Chaos::FBaseRewindHistory::GetLatestFrame() const
```

AST · строки 159–159

```
159 Возвращает INDEX_NONE
```

<a id="sym-1416949"></a>

## Chaos::FBaseRewindHistory::GetEarliestFrame

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 162 · function

```
const int32 Chaos::FBaseRewindHistory::GetEarliestFrame() const
```

AST · строки 162–162

```
162 Возвращает INT_MAX
```

<a id="sym-1416950"></a>

## Chaos::FBaseRewindHistory::GetHistorySize

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 165 · function

```
const int32 Chaos::FBaseRewindHistory::GetHistorySize() const
```

AST · строки 165–165

```
165 Возвращает 0
```

<a id="sym-1416951"></a>

## Chaos::FBaseRewindHistory::HasDataInHistory

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 168 · function

```
const bool Chaos::FBaseRewindHistory::HasDataInHistory() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 168–168

```
168 Возвращает false
```

<a id="sym-1416952"></a>

## Chaos::FBaseRewindHistory::ResizeDataHistory

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 171 · function

```
void Chaos::FBaseRewindHistory::ResizeDataHistory(const int32 FrameCount,const EAllowShrinking AllowShrinking=EAllowShrinking::Default)
```

AST · строки 171–171

```
171 Пустое тело функции.
```

<a id="sym-1416953"></a>

## Chaos::FBaseRewindHistory::ResetFast

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 174 · function

```
void Chaos::FBaseRewindHistory::ResetFast()
```

AST · строки 174–174

```
174 Пустое тело функции.
```

<a id="sym-1416954"></a>

## Chaos::TDataRewindHistory::TDataRewindHistory

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 181 · function

```
Chaos::TDataRewindHistory::TDataRewindHistory(const int32 FrameCount,const bool bIsHistoryLocal)
```

Передаёт управление DataHistory.SetNum с аргументами NumFrames. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 181–185

```
184 Вызывает DataHistory.SetNum(NumFrames)
```

<a id="sym-1416955"></a>

## Chaos::TDataRewindHistory::TDataRewindHistory

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 187 · function

```
Chaos::TDataRewindHistory::TDataRewindHistory(const int32 FrameCount)
```

Передаёт управление DataHistory.SetNum с аргументами NumFrames. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 187–191

```
190 Вызывает DataHistory.SetNum(NumFrames)
```

<a id="sym-1416956"></a>

## Chaos::TDataRewindHistory::~TDataRewindHistory

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 192 · prototype

```
Chaos::TDataRewindHistory::~TDataRewindHistory()
```

Явное объявление · строки 192–192

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1416957"></a>

## Chaos::TDataRewindHistory::Initialize

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 195 · function

```
void Chaos::TDataRewindHistory::Initialize()
```

AST · строки 195–203

```
197 Записывает в LatestFrame значение INDEX_NONE
199 Цикл — for (int32 FrameIndex = 0; FrameIndex < NumFrames; ++FrameIndex)
201   Записывает в LatestFrame значение FMath::Max(LatestFrame, DataHistory[FrameIndex].LocalFrame)
```

<a id="sym-1416958"></a>

## Chaos::TDataRewindHistory::ClosestData

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 208 · function

```
int32 Chaos::TDataRewindHistory::ClosestData(const int32 DataFrame,const bool bMinData)
```

AST · строки 208–223

```
210 Объявляет — int32 ClosestIndex = INDEX_NONE;
211 Цикл — for (int32 FrameIndex = 0; FrameIndex < NumFrames; ++FrameIndex)
213   Объявляет — const int32 ValidFrame = bMinData ? FMath::Max(0, DataFrame - FrameIndex) : DataFrame + FrameIndex;
214   Объявляет — const int32 ValidIndex = GetFrameIndex(ValidFrame);
216   Если (DataHistory[ValidIndex].LocalFrame == ValidFrame)
218     Записывает в ClosestIndex значение ValidIndex
219     Выходит из ближайшего цикла или switch — break;
222 Возвращает ClosestIndex
```

<a id="sym-1416959"></a>

## Chaos::TDataRewindHistory::HasValidData

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 228 · function

```
bool Chaos::TDataRewindHistory::HasValidData(const int32 ValidFrame) const
```

AST · строки 228–232

```
230 Объявляет — const int32 ValidIndex = GetFrameIndex(ValidFrame);
231 Возвращает ValidFrame == DataHistory[ValidIndex].LocalFrame
```

<a id="sym-1416960"></a>

## Chaos::TDataRewindHistory::ExtractData

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 235 · function

```
bool Chaos::TDataRewindHistory::ExtractData(const int32 ExtractFrame,const bool bResetSolver,void * HistoryData,const bool bExactFrame=false)
```

AST с фрагментами · строки 235–310

```
238 Если (ExtractFrame - NumFrames > GetLatestFrame())
240   Возвращает false
243 Объявляет — const int32 ExtractIndex = GetFrameIndex(ExtractFrame);
244 Если (ExtractFrame == DataHistory[ExtractIndex].LocalFrame)
246   Записывает в CurrentFrame значение ExtractFrame
247   Записывает в CurrentIndex значение ExtractIndex
248   Записывает в *static_cast<DataType*>(HistoryData) значение DataHistory[CurrentIndex]
249   Возвращает true
251 Иначе
251   Если (!bExactFrame)
253     Ветка препроцессора — #if DEBUG_NETWORK_PHYSICS
254       Если (bResetSolver)
256         Вызывает UE_LOGF(LogChaos, Warning, "		Unable to extract data at frame %d while rewinding the simulation", ExtractFrame)
259     Объявляет — const int32 MinFrameIndex = ClosestData(ExtractFrame, true);
260     Объявляет — const int32 MaxFrameIndex = ClosestData(ExtractFrame, false);
262     Если (MinFrameIndex != INDEX_NONE && MaxFrameIndex != INDEX_NONE && (MinFrameIndex != MaxFrameIndex) && (DataHistory[MinFrameIndex].LocalFrame != DataHistory[MaxFrameIndex].LocalFrame))
267       Объявляет — DataType& ExtractedData = *static_cast<DataType*>(HistoryData);
268       Записывает в ExtractedData значение DataHistory[MinFrameIndex]
270       Объявляет — const int32 DeltaFrame = FMath::Abs(ExtractFrame - DataHistory[MinFrameIndex].LocalFrame);
272       Записывает в ExtractedData.LocalFrame значение ExtractFrame
273       Обновляет ExtractedData.ServerFrame операцией += с DeltaFrame
274       Записывает в ExtractedData.bDataAltered значение true
276       Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS ExtractedData.DoInterpolateData(DataHistory[MinFrameIndex], DataHistory[MaxFrameIndex]);
278       Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
280       Ветка препроцессора — #if DEBUG_NETWORK_PHYSICS
281         Вызывает UE_LOGF(LogChaos, Log, "		Interpolating data between frame %d and %d - > [%d]", DataHistory[MinFrameIndex].LocalFrame, DataHistory[MaxFrameIndex].LocalFrame, ExtractedData.LocalFrame)
283       Возвращает true
285     Иначе
285       Если (MinFrameIndex != INDEX_NONE)
287         Объявляет — DataType& ExtractedData = *static_cast<DataType*>(HistoryData);
288         Записывает в ExtractedData значение DataHistory[MinFrameIndex]
290         Объявляет — const int32 DeltaFrame = FMath::Abs(ExtractFrame - DataHistory[MinFrameIndex].LocalFrame);
292         Записывает в ExtractedData.LocalFrame значение ExtractFrame
293         Обновляет ExtractedData.ServerFrame операцией += с DeltaFrame
294         Записывает в ExtractedData.bDataAltered значение true
296         Ветка препроцессора — #if DEBUG_NETWORK_PHYSICS
297           Вызывает UE_LOGF(LogChaos, Log, "		Setting data to frame %d", DataHistory[MinFrameIndex].LocalFrame)
299         Возвращает true
301       Иначе
303         Ветка препроцессора — #if DEBUG_NETWORK_PHYSICS
304           Вызывает UE_LOGF(LogChaos, Log, "		Failed to find data bounds : Min = %d | Max = %d", MinFrameIndex, MaxFrameIndex)
306         Возвращает false
309 Возвращает false
```

<a id="sym-1416961"></a>

## Chaos::TDataRewindHistory::MergeData

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 312 · function

```
void Chaos::TDataRewindHistory::MergeData(int32 FromFrame,void * ToData)
```

AST с фрагментами · строки 312–382

```
314 Если (!ToData)
316   Завершает вызов без значения
319 Объявляет — DataType& MergeToData = *static_cast<DataType*>(ToData);
321 Объявляет — const int32 ToFrame = MergeToData.LocalFrame;
322 Объявляет — const int32 ToServerFrame = MergeToData.ServerFrame;
327 Объявляет — const DataType TargetData = MergeToData;
328 Объявляет — DataType AccumulatedOlder;
329 Объявляет — bool bSeeded = false;
331 Цикл — for (; FromFrame < ToFrame; FromFrame++)
333   Объявляет — const int32 FromIndex = GetFrameIndex(FromFrame);
338   Если (FromFrame != DataHistory[FromIndex].LocalFrame)
340     Объявляет — const int32 MinFrameIndex = ClosestData(FromFrame, true);
341     Если (MinFrameIndex != INDEX_NONE)
343       Объявляет — DataType& NewData = DataHistory[FromIndex];
344       Объявляет — const int32 DeltaFrame = ToFrame - FromFrame;
345       Записывает в NewData.LocalFrame значение FromFrame
346       Записывает в NewData.ServerFrame значение ToServerFrame - DeltaFrame
347       Записывает в NewData.bDataAltered значение true
349       Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS NewData.DoInterpolateData(DataHistory[MinFrameIndex], TargetData);
351       Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
355   Если (FromFrame == DataHistory[FromIndex].LocalFrame)
357     Если (!bSeeded)
360       Записывает в AccumulatedOlder значение DataHistory[FromIndex]
361       Записывает в bSeeded значение true
363     Иначе
367       Объявляет — DataType NewerFrameCopy = DataHistory[FromIndex];
368       Вызывает NewerFrameCopy.MergeData(AccumulatedOlder)
369       Записывает в AccumulatedOlder значение NewerFrameCopy
377 Если (bSeeded)
379   Вызывает MergeToData.MergeData(AccumulatedOlder)
380   Записывает в MergeToData.bDataAltered значение true
```

<a id="sym-1416962"></a>

## Chaos::TDataRewindHistory::LoadData

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 385 · function

```
bool Chaos::TDataRewindHistory::LoadData(const int32 LoadFrame)
```

AST · строки 385–391

```
387 Объявляет — const int32 LoadIndex = GetFrameIndex(LoadFrame);
388 Записывает в CurrentFrame значение LoadFrame
389 Записывает в CurrentIndex значение LoadIndex
390 Возвращает true
```

<a id="sym-1416963"></a>

## Chaos::TDataRewindHistory::EvalData

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 394 · function

```
bool Chaos::TDataRewindHistory::EvalData(const int32 EvalFrame)
```

AST · строки 394–404

```
396 Объявляет — const int32 EvalIndex = GetFrameIndex(EvalFrame);
397 Если (EvalFrame == DataHistory[EvalIndex].LocalFrame)
399   Записывает в CurrentFrame значение EvalFrame
400   Записывает в CurrentIndex значение EvalIndex
401   Возвращает true
403 Возвращает false
```

<a id="sym-1416964"></a>

## Chaos::TDataRewindHistory::RecordData

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 406 · function

```
bool Chaos::TDataRewindHistory::RecordData(const int32 RecordFrame,const void * HistoryData)
```

AST · строки 406–422

```
408 Вызывает LoadData(RecordFrame)
410 Объявляет — const DataType* HistoryDataCast = static_cast<const DataType*>(HistoryData);
413 Если (bIncremental && DataHistory[CurrentIndex].LocalFrame >= HistoryDataCast->LocalFrame)
415   Возвращает false
418 Записывает в DataHistory[CurrentIndex] значение *HistoryDataCast
420 Записывает в LatestFrame значение FMath::Max(LatestFrame, DataHistory[CurrentIndex].LocalFrame)
421 Возвращает true
```

<a id="sym-1416965"></a>

## Chaos::TDataRewindHistory::RecordDataGrowingOrdered

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 424 · function

```
bool Chaos::TDataRewindHistory::RecordDataGrowingOrdered(const void * HistoryData)
```

AST · строки 424–457

```
426 Объявляет — const DataType* HistoryDataCast = static_cast<const DataType*>(HistoryData);
428 Объявляет — int32 InsertAtIdx = 0;
429 Объявляет — int32 StoredFrame = 0;
431 Если (NumFrames > 0)
433   Цикл — for (int32 Idx = CurrentIndex; Idx >= 0; Idx--)
435     Записывает в StoredFrame значение DataHistory[Idx].LocalFrame
436     Если (StoredFrame == HistoryDataCast->LocalFrame)
439       Возвращает false
441     Иначе
441       Если (StoredFrame < HistoryDataCast->LocalFrame)
444         Записывает в InsertAtIdx значение Idx + 1
445         Выходит из ближайшего цикла или switch — break;
450 Вызывает DataHistory.Insert(*HistoryDataCast, InsertAtIdx)
452 Операция — NumFrames++
453 Записывает в CurrentIndex значение NumFrames - 1
454 Записывает в LatestFrame значение FMath::Max(LatestFrame, HistoryDataCast->LocalFrame)
456 Возвращает true
```

<a id="sym-1416966"></a>

## Chaos::TDataRewindHistory::SetRecordDataIncremental

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 459 · function

```
void Chaos::TDataRewindHistory::SetRecordDataIncremental(const bool bInIncremental)
```

Выполняет присваивание bIncremental из bInIncremental. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 459–462

```
461 Записывает в bIncremental значение bInIncremental
```

<a id="sym-1416967"></a>

## Chaos::TDataRewindHistory::CopyAllDataGrowingOrdered

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 464 · function

```
bool Chaos::TDataRewindHistory::CopyAllDataGrowingOrdered(Chaos::FBaseRewindHistory & OutHistory)
```

AST · строки 464–474

```
466 Объявляет — TDataRewindHistory& OutDataHistory = static_cast<TDataRewindHistory&>(OutHistory);
467 Объявляет — bool bHasCopiedData = false;
469 Цикл — for (int32 CopyIndex = 0; CopyIndex < NumFrames; ++CopyIndex)
471   Обновляет bHasCopiedData операцией |= с OutDataHistory.RecordDataGrowingOrdered(&DataHistory[CopyIndex])
473 Возвращает bHasCopiedData
```

<a id="sym-1416968"></a>

## Chaos::TDataRewindHistory::GetCurrentData

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 477 · function

```
DataType & Chaos::TDataRewindHistory::GetCurrentData()
```

Возвращает результат индексирования DataHistory значением CurrentIndex. Проверка допустимости индекса внутри оператора [] зависит от типа DataHistory.

Границы Ctags · строки 477–477

```
477 Возвращает DataHistory[CurrentIndex]
```

<a id="sym-1416969"></a>

## Chaos::TDataRewindHistory::GetCurrentData

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 479 · function

```
const DataType & Chaos::TDataRewindHistory::GetCurrentData() const
```

Возвращает результат индексирования DataHistory значением CurrentIndex. Проверка допустимости индекса внутри оператора [] зависит от типа DataHistory.

Границы Ctags · строки 479–479

```
479 Возвращает DataHistory[CurrentIndex]
```

<a id="sym-1416970"></a>

## Chaos::TDataRewindHistory::GetAndLoadEarliestData

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 482 · function

```
DataType & Chaos::TDataRewindHistory::GetAndLoadEarliestData()
```

Границы Ctags · строки 482–497

```
484 Объявляет — int32 EarliestFrame = INT_MAX;
485 Цикл — for (int32 FrameIndex = 0; FrameIndex < NumFrames; ++FrameIndex)
487   Объявляет — DataType& Data = DataHistory[FrameIndex];
488   Если (Data.LocalFrame > INDEX_NONE && Data.LocalFrame < EarliestFrame)
490     Записывает в CurrentIndex значение FrameIndex
491     Записывает в CurrentFrame значение Data.LocalFrame
492     Записывает в EarliestFrame значение CurrentFrame
496 Возвращает GetCurrentData()
```

<a id="sym-1416971"></a>

## Chaos::TDataRewindHistory::GetAndLoadNextIncrementalData

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 500 · function

```
DataType * Chaos::TDataRewindHistory::GetAndLoadNextIncrementalData()
```

AST · строки 500–515

```
502 Если (NumFrames > 0)
504   Объявляет — const int32 NextIndex = GetFrameIndex(CurrentIndex + 1);
505   Если (DataHistory[NextIndex].LocalFrame > CurrentFrame)
507     Записывает в CurrentIndex значение NextIndex
508     Записывает в CurrentFrame значение DataHistory[NextIndex].LocalFrame
510     Возвращает &DataHistory[NextIndex]
514 Возвращает nullptr
```

<a id="sym-1416972"></a>

## Chaos::TDataRewindHistory::GetAndLoadNextData

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 518 · function

```
DataType * Chaos::TDataRewindHistory::GetAndLoadNextData()
```

AST · строки 518–530

```
520 Если (NumFrames > 0)
522   Объявляет — const int32 NextIndex = GetFrameIndex(CurrentIndex + 1);
523   Записывает в CurrentIndex значение NextIndex
524   Записывает в CurrentFrame значение DataHistory[NextIndex].LocalFrame
526   Возвращает &DataHistory[NextIndex]
529 Возвращает nullptr
```

<a id="sym-1416973"></a>

## Chaos::TDataRewindHistory::NumValidData

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 533 · function

```
uint32 Chaos::TDataRewindHistory::NumValidData(const uint32 StartFrame,const uint32 EndFrame) const
```

AST · строки 533–545

```
535 Объявляет — uint32 NumData = 0;
536 Цикл — for (uint32 ValidFrame = StartFrame; ValidFrame < EndFrame; ++ValidFrame)
538   Объявляет — const int32 ValidIndex = GetFrameIndex(ValidFrame);
539   Если (ValidFrame == DataHistory[ValidIndex].LocalFrame)
541     Операция — ++NumData
544 Возвращает NumData
```

<a id="sym-1416974"></a>

## Chaos::TDataRewindHistory::GetDataHistory

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 547 · function

```
TArray<DataType> & Chaos::TDataRewindHistory::GetDataHistory()
```

Границы Ctags · строки 547–547

```
547 Возвращает DataHistory
```

<a id="sym-1416975"></a>

## Chaos::TDataRewindHistory::GetDataHistoryConst

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 548 · function

```
const TArray<DataType> & Chaos::TDataRewindHistory::GetDataHistoryConst() const
```

Границы Ctags · строки 548–548

```
548 Возвращает DataHistory
```

<a id="sym-1416976"></a>

## Chaos::TDataRewindHistory::GetLatestFrame

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 551 · function

```
const int32 Chaos::TDataRewindHistory::GetLatestFrame() const
```

AST · строки 551–554

```
553 Возвращает LatestFrame
```

<a id="sym-1416977"></a>

## Chaos::TDataRewindHistory::GetEarliestFrame

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 557 · function

```
const int32 Chaos::TDataRewindHistory::GetEarliestFrame() const
```

AST · строки 557–570

```
559 Объявляет — int32 EarliestFrame = INT_MAX;
561 Цикл — for (int32 FrameIndex = 0; FrameIndex < NumFrames; ++FrameIndex)
563   Если (DataHistory[FrameIndex].LocalFrame > INDEX_NONE)
565     Записывает в EarliestFrame значение FMath::Min(EarliestFrame, DataHistory[FrameIndex].LocalFrame)
569 Возвращает EarliestFrame
```

<a id="sym-1416978"></a>

## Chaos::TDataRewindHistory::GetHistorySize

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 573 · function

```
const int32 Chaos::TDataRewindHistory::GetHistorySize() const
```

AST · строки 573–576

```
575 Возвращает NumFrames
```

<a id="sym-1416979"></a>

## Chaos::TDataRewindHistory::HasDataInHistory

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 578 · function

```
const bool Chaos::TDataRewindHistory::HasDataInHistory() const
```

Результат определяет оператор > для левого операнда LatestFrame и правого операнда INDEX_NONE.

AST · строки 578–581

```
580 Возвращает LatestFrame > INDEX_NONE
```

<a id="sym-1416980"></a>

## Chaos::TDataRewindHistory::ResizeDataHistory

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 584 · function

```
void Chaos::TDataRewindHistory::ResizeDataHistory(const int32 FrameCount,const EAllowShrinking AllowShrinking=EAllowShrinking::Default)
```

AST · строки 584–592

```
586 Если (NumFrames != FrameCount)
588   Записывает в NumFrames значение FrameCount
589   Вызывает DataHistory.SetNum(NumFrames, AllowShrinking)
590   Записывает в CurrentIndex значение GetFrameIndex(CurrentFrame)
```

<a id="sym-1416981"></a>

## Chaos::TDataRewindHistory::GetFrameIndex

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 595 · function

```
const uint32 Chaos::TDataRewindHistory::GetFrameIndex(const int32 Frame) const
```

AST · строки 595–609

```
597 Если (NumFrames <= 0)
599   Возвращает 0u
602 Объявляет — int32 Idx = Frame % NumFrames;
603 Если (Idx < 0)
605   Записывает в Idx значение Idx + NumFrames
608 Возвращает static_cast<uint32>(Idx)
```

<a id="sym-1416982"></a>

## Chaos::TDataRewindHistory::ResetFast

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 611 · function

```
void Chaos::TDataRewindHistory::ResetFast()
```

AST · строки 611–616

```
613 Записывает в LatestFrame значение INDEX_NONE
614 Записывает в CurrentFrame значение 0
615 Записывает в CurrentIndex значение 0
```

<a id="sym-1416983"></a>

## Chaos::FFrameAndPhase::operator <

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 665 · function

```
bool Chaos::FFrameAndPhase::operator <(const FFrameAndPhase & Other) const
```

AST · строки 665–668

```
667 Возвращает Frame < Other.Frame || (Frame == Other.Frame && Phase < Other.Phase)
```

<a id="sym-1416984"></a>

## Chaos::FFrameAndPhase::operator <=

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 670 · function

```
bool Chaos::FFrameAndPhase::operator <=(const FFrameAndPhase & Other) const
```

AST · строки 670–673

```
672 Возвращает Frame < Other.Frame || (Frame == Other.Frame && Phase <= Other.Phase)
```

<a id="sym-1416985"></a>

## Chaos::FFrameAndPhase::operator ==

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 675 · function

```
bool Chaos::FFrameAndPhase::operator ==(const FFrameAndPhase & Other) const
```

AST · строки 675–678

```
677 Возвращает Frame == Other.Frame && Phase == Other.Phase
```

<a id="sym-1416986"></a>

## Chaos::NoEntryInSync::Helper

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 684 · function

```
bool Chaos::NoEntryInSync::Helper(const THandle & Handle)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 684–688

```
687 Возвращает true
```

<a id="sym-1416987"></a>

## Chaos::NoEntryInSync::Helper

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 694 · function

```
bool Chaos::NoEntryInSync::Helper(const THandle & Handle)
```

AST · строки 694–700

```
697 Объявляет — T HeadVal;
698 Вызывает HeadVal.CopyFrom(Handle)
699 Возвращает HeadVal == T::ZeroValue()
```

<a id="sym-1416988"></a>

## Chaos::CopyDataFromObject

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 710 · function

```
void Chaos::CopyDataFromObject(TData & Data,const TObj & Obj)
```

Передаёт управление Data.CopyFrom с аргументами Obj. Сам вызов записан как отдельная инструкция.

AST · строки 710–713

```
712 Вызывает Data.CopyFrom(Obj)
```

<a id="sym-1416989"></a>

## Chaos::CopyDataFromObject

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 715 · function

```
void Chaos::CopyDataFromObject(FPBDJointSettings & Data,const FPBDJointConstraintHandle & Joint)
```

AST · строки 715–718

```
717 Записывает в Data значение Joint.GetSettings()
```

<a id="sym-1416990"></a>

## Chaos::TParticlePropertyBuffer::TParticlePropertyBuffer

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 724 · function

```
Chaos::TParticlePropertyBuffer::TParticlePropertyBuffer(int32 InCapacity)
```

AST · строки 724–729

```
725 Инициализирует — : Next(0) , NumValid(0) , Capacity(InCapacity)
728 Пустое тело функции.
```

<a id="sym-1416991"></a>

## Chaos::TParticlePropertyBuffer::TParticlePropertyBuffer

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 731 · function

```
Chaos::TParticlePropertyBuffer::TParticlePropertyBuffer(TParticlePropertyBuffer<T,PropName> && Other)
```

AST · строки 731–739

```
732 Инициализирует — : Next(Other.Next) , NumValid(Other.NumValid) , Capacity(Other.Capacity) , Buffer(MoveTemp(Other.Buffer))
737 Записывает в Other.NumValid значение 0
738 Записывает в Other.Next значение 0
```

<a id="sym-1416992"></a>

## Chaos::TParticlePropertyBuffer::TParticlePropertyBuffer

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 741 · prototype

```
Chaos::TParticlePropertyBuffer::TParticlePropertyBuffer(const TParticlePropertyBuffer<T,PropName> & Other)
```

Явное объявление · строки 741–741

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1416993"></a>

## Chaos::TParticlePropertyBuffer::~TParticlePropertyBuffer

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 743 · function

```
Chaos::TParticlePropertyBuffer::~TParticlePropertyBuffer()
```

AST · строки 743–747

```
746 Вызывает ensure(Buffer.Num() == 0)
```

<a id="sym-1416994"></a>

## Chaos::TParticlePropertyBuffer::WriteAccessMonotonic

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 750 · function

```
T & Chaos::TParticlePropertyBuffer::WriteAccessMonotonic(const FFrameAndPhase FrameAndPhase,FDirtyPropertiesPool & Manager)
```

Границы Ctags · строки 750–753

```
752 Возвращает *WriteAccessImp<true>(FrameAndPhase, Manager)
```

<a id="sym-1416995"></a>

## Chaos::TParticlePropertyBuffer::WriteAccessNonDecreasing

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 757 · function

```
T * Chaos::TParticlePropertyBuffer::WriteAccessNonDecreasing(const FFrameAndPhase FrameAndPhase,FDirtyPropertiesPool & Manager)
```

AST · строки 757–760

```
759 Возвращает WriteAccessImp<false>(FrameAndPhase, Manager)
```

<a id="sym-1416996"></a>

## Chaos::TParticlePropertyBuffer::Read

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 763 · function

```
const T * Chaos::TParticlePropertyBuffer::Read(const FFrameAndPhase FrameAndPhase,const FDirtyPropertiesPool & Manager) const
```

AST · строки 763–767

```
765 Объявляет — const int32 Idx = FindIdx(FrameAndPhase);
766 Возвращает Idx != INDEX_NONE ? &GetPool(Manager).GetElement(Buffer[Idx].Ref) : nullptr
```

<a id="sym-1416997"></a>

## Chaos::TParticlePropertyBuffer::GetHeadFrameAndPhase

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 770 · function

```
const bool Chaos::TParticlePropertyBuffer::GetHeadFrameAndPhase(FFrameAndPhase & OutFrameAndPhase) const
```

AST · строки 770–779

```
772 Если (NumValid)
774   Объявляет — const int32 Prev = Next == 0 ? Buffer.Num() - 1 : Next - 1;
775   Записывает в OutFrameAndPhase значение Buffer[Prev].FrameAndPhase
776   Возвращает true
778 Возвращает false
```

<a id="sym-1416998"></a>

## Chaos::TParticlePropertyBuffer::Release

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 782 · function

```
void Chaos::TParticlePropertyBuffer::Release(FDirtyPropertiesPool & Manager)
```

AST · строки 782–792

```
784 Объявляет — TPropertyPool<T>& Pool = GetPool(Manager);
785 Перебор — for(FPropertyInterval& Interval : Buffer)
787   Вызывает Pool.RemoveElement(Interval.Ref)
790 Вызывает Buffer.Empty()
791 Записывает в NumValid значение 0
```

<a id="sym-1416999"></a>

## Chaos::TParticlePropertyBuffer::Reset

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 794 · function

```
void Chaos::TParticlePropertyBuffer::Reset()
```

Выполняет присваивание NumValid из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 794–797

```
796 Записывает в NumValid значение 0
```

<a id="sym-1417000"></a>

## Chaos::TParticlePropertyBuffer::IsEmpty

Source/Runtime/Experimental/Chaos/Public/RewindData.h, строка 799 · function

```
bool Chaos::TParticlePropertyBuffer::IsEmpty() const
```

Результат определяет оператор == для левого операнда NumValid и правого операнда 0.

AST · строки 799–802

```
801 Возвращает NumValid == 0
```

