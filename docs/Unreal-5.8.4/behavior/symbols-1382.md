# Записи 1381001–1382000

[По модулям](README.md) · [Предыдущий том](symbols-1381.md) · [Следующий том](symbols-1383.md)

<a id="sym-1381001"></a>

## ChaosInterface::CreateGeometry

Source/Runtime/Engine/Public/Physics/Experimental/ChaosInterfaceUtils.h, строка 24 · prototype

```
void ChaosInterface::CreateGeometry(const FGeometryAddParams & InParams,TArray<TUniquePtr<Chaos::FImplicitObject>> & OutGeoms,Chaos::FShapesArray & OutShapes)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344664)

<a id="sym-1381002"></a>

## ChaosInterface::CalculateMassPropertiesFromShapeCollection

Source/Runtime/Engine/Public/Physics/Experimental/ChaosInterfaceUtils.h, строка 31 · prototype

```
void ChaosInterface::CalculateMassPropertiesFromShapeCollection(Chaos::FMassProperties & OutProperties,const TArray<FPhysicsShapeHandle> & InShapes,float InDensityKGPerCM)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344667)

Комментарий исходника

```
Generate the mass properties for a set of shapes in the space of the shapes' owner. 
Rotation will be built into the inertia matrix (it may not be diagonal) and RotationOfMass will be identity.
```

<a id="sym-1381003"></a>

## ChaosInterface::CalculateMassPropertiesFromShapeCollection

Source/Runtime/Engine/Public/Physics/Experimental/ChaosInterfaceUtils.h, строка 32 · prototype

```
void ChaosInterface::CalculateMassPropertiesFromShapeCollection(Chaos::FMassProperties & OutProperties,const Chaos::FShapesArray & InShapes,const TArray<bool> & bContributesToMass,float InDensityKGPerCM)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344669)

<a id="sym-1381004"></a>

## ChaosInterface::FScopedSceneReadLock::FScopedSceneReadLock

Source/Runtime/Engine/Public/Physics/Experimental/ChaosInterfaceWrapper.h, строка 33 · prototype

```
ChaosInterface::FScopedSceneReadLock::FScopedSceneReadLock(FPhysScene_Chaos & SceneIn)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344676)

<a id="sym-1381005"></a>

## ChaosInterface::FScopedSceneReadLock::~FScopedSceneReadLock

Source/Runtime/Engine/Public/Physics/Experimental/ChaosInterfaceWrapper.h, строка 34 · prototype

```
ChaosInterface::FScopedSceneReadLock::~FScopedSceneReadLock()
```

[Разбор связанной реализации](symbols-1345.md#sym-1344677)

<a id="sym-1381006"></a>

## ChaosInterface::MakeQueryFilterData

Source/Runtime/Engine/Public/Physics/Experimental/ChaosInterfaceWrapper.h, строка 41 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FQueryFilterData ChaosInterface::MakeQueryFilterData(const FCollisionFilterData & FilterData,EQueryFlags QueryFlags,const FCollisionQueryParams & Params)
```

AST · строки 41–44

```
43 Возвращает FChaosQueryFilterData(U2CFilterData(FilterData), U2CQueryFlags(QueryFlags))
```

<a id="sym-1381007"></a>

## ChaosInterface::GetUserData

Source/Runtime/Engine/Public/Physics/Experimental/ChaosInterfaceWrapper.h, строка 47 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS FBodyInstance * ChaosInterface::GetUserData(const Chaos::FGeometryParticle & Actor)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344671)

<a id="sym-1381008"></a>

## ChaosInterface::GetUserData

Source/Runtime/Engine/Public/Physics/Experimental/ChaosInterfaceWrapper.h, строка 48 · prototype

```
UPhysicalMaterial * ChaosInterface::GetUserData(const Chaos::FChaosPhysicsMaterial & Material)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344672)

<a id="sym-1381009"></a>

## ChaosInterface::GetPrimitiveComponentFromUserData

Source/Runtime/Engine/Public/Physics/Experimental/ChaosInterfaceWrapper.h, строка 49 · prototype

```
UPrimitiveComponent * ChaosInterface::GetPrimitiveComponentFromUserData(const Chaos::FGeometryParticle & Actor)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344673)

<a id="sym-1381010"></a>

## ChaosInterface::GetPhysicsObjectFromUserData

Source/Runtime/Engine/Public/Physics/Experimental/ChaosInterfaceWrapper.h, строка 50 · prototype

```
Chaos::FPhysicsObject * ChaosInterface::GetPhysicsObjectFromUserData(const Chaos::FGeometryParticle & Actor)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344674)

<a id="sym-1381011"></a>

## ChaosInterface::HasValidUserData

Source/Runtime/Engine/Public/Physics/Experimental/ChaosInterfaceWrapper.h, строка 51 · prototype

```
bool ChaosInterface::HasValidUserData(const Chaos::FGeometryParticle & Actor)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344675)

<a id="sym-1381012"></a>

## Chaos::Private::LowLevelRaycast

Source/Runtime/Engine/Public/Physics/Experimental/ChaosInterfaceWrapper.h, строка 58 · prototype

```
UE_INTERNAL void Chaos::Private::LowLevelRaycast(const TContainer & Container,const FVector & Start,const FVector & Dir,float DeltaMag,FPhysicsHitCallback<THit> & HitBuffer,EHitFlags OutputFlags,const ChaosInterface::FSceneQueryCommonParams & CommonParams)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 295](symbols-1320.md#sym-1319500)

<a id="sym-1381013"></a>

## Chaos::Private::LowLevelSweep

Source/Runtime/Engine/Public/Physics/Experimental/ChaosInterfaceWrapper.h, строка 61 · prototype

```
UE_INTERNAL void Chaos::Private::LowLevelSweep(const TContainer & Container,const FPhysicsGeometry & Geom,const FTransform & StartTM,const FVector & Dir,float DeltaMag,FPhysicsHitCallback<THit> & HitBuffer,EHitFlags OutputFlags,const ChaosInterface::FSceneQueryCommonParams & CommonParams)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 302](symbols-1320.md#sym-1319501)

<a id="sym-1381014"></a>

## Chaos::Private::LowLevelOverlap

Source/Runtime/Engine/Public/Physics/Experimental/ChaosInterfaceWrapper.h, строка 64 · prototype

```
UE_INTERNAL void Chaos::Private::LowLevelOverlap(const TContainer & Container,const FPhysicsGeometry & Geom,const FTransform & GeomPose,FPhysicsHitCallback<THit> & HitBuffer,const ChaosInterface::FSceneQueryCommonParams & CommonParams)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1149](symbols-1320.md#sym-1319546)

<a id="sym-1381015"></a>

## Chaos::Private::LowLevelRaycast

Source/Runtime/Engine/Public/Physics/Experimental/ChaosInterfaceWrapper.h, строка 105 · prototype

```
void Chaos::Private::LowLevelRaycast(const TContainer & Container,const FVector & Start,const FVector & Dir,float DeltaMag,FPhysicsHitCallback<THit> & HitBuffer,EHitFlags OutputFlags,FQueryFlags QueryFlags,const FCollisionFilterData & Filter,const ChaosInterface::FQueryFilterData & QueryFilterData,ICollisionQueryFilterCallbackBase * QueryCallback,const ChaosInterface::FQueryDebugParams & DebugParams={})
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 295](symbols-1320.md#sym-1319500)

<a id="sym-1381016"></a>

## Chaos::Private::LowLevelSweep

Source/Runtime/Engine/Public/Physics/Experimental/ChaosInterfaceWrapper.h, строка 109 · prototype

```
void Chaos::Private::LowLevelSweep(const TContainer & Container,const FPhysicsGeometry & Geom,const FTransform & StartTM,const FVector & Dir,float DeltaMag,FPhysicsHitCallback<THit> & HitBuffer,EHitFlags OutputFlags,FQueryFlags QueryFlags,const FCollisionFilterData & Filter,const ChaosInterface::FQueryFilterData & QueryFilterData,ICollisionQueryFilterCallbackBase * QueryCallback,const ChaosInterface::FQueryDebugParams & DebugParams={})
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 302](symbols-1320.md#sym-1319501)

<a id="sym-1381017"></a>

## Chaos::Private::LowLevelOverlap

Source/Runtime/Engine/Public/Physics/Experimental/ChaosInterfaceWrapper.h, строка 113 · prototype

```
void Chaos::Private::LowLevelOverlap(const TContainer & Container,const FPhysicsGeometry & Geom,const FTransform & GeomPose,FPhysicsHitCallback<THit> & HitBuffer,FQueryFlags QueryFlags,const FCollisionFilterData & Filter,const ChaosInterface::FQueryFilterData & QueryFilterData,ICollisionQueryFilterCallbackBase * QueryCallback,const ChaosInterface::FQueryDebugParams & DebugParams={})
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1149](symbols-1320.md#sym-1319546)

<a id="sym-1381018"></a>

## FScopedSceneLock_Chaos::FScopedSceneLock_Chaos

Source/Runtime/Engine/Public/Physics/Experimental/ChaosScopedSceneLock.h, строка 37 · prototype

```
FScopedSceneLock_Chaos::FScopedSceneLock_Chaos(const FPhysicsActorHandle & InActorHandle,EPhysicsInterfaceScopedLockType InLockType)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344679)

<a id="sym-1381019"></a>

## FScopedSceneLock_Chaos::FScopedSceneLock_Chaos

Source/Runtime/Engine/Public/Physics/Experimental/ChaosScopedSceneLock.h, строка 38 · prototype

```
FScopedSceneLock_Chaos::FScopedSceneLock_Chaos(const FPhysicsActorHandle & InActorHandleA,const FPhysicsActorHandle & InActorHandleB,EPhysicsInterfaceScopedLockType InLockType)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344680)

<a id="sym-1381020"></a>

## FScopedSceneLock_Chaos::FScopedSceneLock_Chaos

Source/Runtime/Engine/Public/Physics/Experimental/ChaosScopedSceneLock.h, строка 40 · prototype

```
FScopedSceneLock_Chaos::FScopedSceneLock_Chaos(FPhysicsActorHandle const * InActorHandle,EPhysicsInterfaceScopedLockType InLockType)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344681)

Комментарий исходника

```
TODO_CHAOSAPI: Deprecate pointer-to-handle API
```

<a id="sym-1381021"></a>

## FScopedSceneLock_Chaos::FScopedSceneLock_Chaos

Source/Runtime/Engine/Public/Physics/Experimental/ChaosScopedSceneLock.h, строка 41 · prototype

```
FScopedSceneLock_Chaos::FScopedSceneLock_Chaos(FPhysicsActorHandle const * InActorHandleA,FPhysicsActorHandle const * InActorHandleB,EPhysicsInterfaceScopedLockType InLockType)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344682)

<a id="sym-1381022"></a>

## FScopedSceneLock_Chaos::FScopedSceneLock_Chaos

Source/Runtime/Engine/Public/Physics/Experimental/ChaosScopedSceneLock.h, строка 42 · prototype

```
FScopedSceneLock_Chaos::FScopedSceneLock_Chaos(FPhysicsConstraintHandle const * InConstraintHandle,EPhysicsInterfaceScopedLockType InLockType)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344683)

<a id="sym-1381023"></a>

## FScopedSceneLock_Chaos::FScopedSceneLock_Chaos

Source/Runtime/Engine/Public/Physics/Experimental/ChaosScopedSceneLock.h, строка 43 · prototype

```
FScopedSceneLock_Chaos::FScopedSceneLock_Chaos(USkeletalMeshComponent * InSkelMeshComp,EPhysicsInterfaceScopedLockType InLockType)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344684)

<a id="sym-1381024"></a>

## FScopedSceneLock_Chaos::FScopedSceneLock_Chaos

Source/Runtime/Engine/Public/Physics/Experimental/ChaosScopedSceneLock.h, строка 44 · prototype

```
FScopedSceneLock_Chaos::FScopedSceneLock_Chaos(Chaos::FPhysicsObjectHandle InObjectA,Chaos::FPhysicsObjectHandle InObjectB,EPhysicsInterfaceScopedLockType InLockType)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344685)

<a id="sym-1381025"></a>

## FScopedSceneLock_Chaos::FScopedSceneLock_Chaos

Source/Runtime/Engine/Public/Physics/Experimental/ChaosScopedSceneLock.h, строка 45 · prototype

```
FScopedSceneLock_Chaos::FScopedSceneLock_Chaos(FChaosScene * InScene,EPhysicsInterfaceScopedLockType InLockType)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344686)

<a id="sym-1381026"></a>

## FScopedSceneLock_Chaos::~FScopedSceneLock_Chaos

Source/Runtime/Engine/Public/Physics/Experimental/ChaosScopedSceneLock.h, строка 46 · prototype

```
FScopedSceneLock_Chaos::~FScopedSceneLock_Chaos()
```

[Разбор связанной реализации](symbols-1345.md#sym-1344689)

<a id="sym-1381027"></a>

## FScopedSceneLock_Chaos::FScopedSceneLock_Chaos

Source/Runtime/Engine/Public/Physics/Experimental/ChaosScopedSceneLock.h, строка 48 · prototype

```
FScopedSceneLock_Chaos::FScopedSceneLock_Chaos(FScopedSceneLock_Chaos & Other)
```

Явное объявление · строки 48–48

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1381028"></a>

## FScopedSceneLock_Chaos::operator =

Source/Runtime/Engine/Public/Physics/Experimental/ChaosScopedSceneLock.h, строка 49 · prototype

```
FScopedSceneLock_Chaos & FScopedSceneLock_Chaos::operator =(FScopedSceneLock_Chaos & Other)
```

Явное объявление · строки 49–49

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1381029"></a>

## FScopedSceneLock_Chaos::FScopedSceneLock_Chaos

Source/Runtime/Engine/Public/Physics/Experimental/ChaosScopedSceneLock.h, строка 51 · prototype

```
FScopedSceneLock_Chaos::FScopedSceneLock_Chaos(FScopedSceneLock_Chaos && Other)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344687)

<a id="sym-1381030"></a>

## FScopedSceneLock_Chaos::operator =

Source/Runtime/Engine/Public/Physics/Experimental/ChaosScopedSceneLock.h, строка 52 · prototype

```
FScopedSceneLock_Chaos & FScopedSceneLock_Chaos::operator =(FScopedSceneLock_Chaos && Other)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344688)

<a id="sym-1381031"></a>

## FScopedSceneLock_Chaos::Release

Source/Runtime/Engine/Public/Physics/Experimental/ChaosScopedSceneLock.h, строка 54 · prototype

```
void FScopedSceneLock_Chaos::Release()
```

[Разбор связанной реализации](symbols-1345.md#sym-1344690)

<a id="sym-1381032"></a>

## FScopedSceneLock_Chaos::FScopedSceneLock_Chaos

Source/Runtime/Engine/Public/Physics/Experimental/ChaosScopedSceneLock.h, строка 58 · function

```
FScopedSceneLock_Chaos::FScopedSceneLock_Chaos(EPhysicsInterfaceScopedLockType InLockType)
```

AST · строки 58–60

```
58 Инициализирует — : Solver(nullptr), LockType(InLockType)
59 Пустое тело функции.
```

<a id="sym-1381033"></a>

## FScopedSceneLock_Chaos::LockSceneForConstraint

Source/Runtime/Engine/Public/Physics/Experimental/ChaosScopedSceneLock.h, строка 62 · prototype

```
void FScopedSceneLock_Chaos::LockSceneForConstraint(FPhysicsConstraintHandle const * InConstraintHandle)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344696)

<a id="sym-1381034"></a>

## FScopedSceneLock_Chaos::LockScene

Source/Runtime/Engine/Public/Physics/Experimental/ChaosScopedSceneLock.h, строка 64 · prototype

```
void FScopedSceneLock_Chaos::LockScene()
```

[Разбор связанной реализации](symbols-1345.md#sym-1344691)

<a id="sym-1381035"></a>

## FScopedSceneLock_Chaos::UnlockScene

Source/Runtime/Engine/Public/Physics/Experimental/ChaosScopedSceneLock.h, строка 65 · prototype

```
void FScopedSceneLock_Chaos::UnlockScene()
```

[Разбор связанной реализации](symbols-1345.md#sym-1344692)

<a id="sym-1381036"></a>

## FScopedSceneLock_Chaos::GetSceneForActor

Source/Runtime/Engine/Public/Physics/Experimental/ChaosScopedSceneLock.h, строка 67 · prototype

```
FChaosScene * FScopedSceneLock_Chaos::GetSceneForActor(const FPhysicsActorHandle & InActorHandle)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344693)

<a id="sym-1381037"></a>

## FScopedSceneLock_Chaos::GetSceneForActor

Source/Runtime/Engine/Public/Physics/Experimental/ChaosScopedSceneLock.h, строка 68 · prototype

```
FChaosScene * FScopedSceneLock_Chaos::GetSceneForActor(FPhysicsConstraintHandle const * InConstraintHandle)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344694)

<a id="sym-1381038"></a>

## FScopedSceneLock_Chaos::GetSolverLock

Source/Runtime/Engine/Public/Physics/Experimental/ChaosScopedSceneLock.h, строка 70 · prototype

```
Chaos::FPhysSceneLock * FScopedSceneLock_Chaos::GetSolverLock(Chaos::FPBDRigidsSolver * InSolver)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344695)

<a id="sym-1381039"></a>

## FScopedSceneLockWithContext_Chaos::FScopedSceneLockWithContext_Chaos

Source/Runtime/Engine/Public/Physics/Experimental/ChaosScopedSceneLock.h, строка 86 · prototype

```
FScopedSceneLockWithContext_Chaos::FScopedSceneLockWithContext_Chaos(const FPhysicsActorHandle & InActorHandle,EPhysicsInterfaceScopedLockType InLockType,EPhysicsInterfaceScopedThreadContext InThreadContext,EPhysicsInterfaceScopedTransactionMode InTransactionMode)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344697)

<a id="sym-1381040"></a>

## FScopedSceneLockWithContext_Chaos::FScopedSceneLockWithContext_Chaos

Source/Runtime/Engine/Public/Physics/Experimental/ChaosScopedSceneLock.h, строка 87 · prototype

```
FScopedSceneLockWithContext_Chaos::FScopedSceneLockWithContext_Chaos(FPhysicsConstraintHandle const * InConstraintHandle,EPhysicsInterfaceScopedLockType InLockType,EPhysicsInterfaceScopedThreadContext InThreadContext,EPhysicsInterfaceScopedTransactionMode InTransactionMode)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344698)

<a id="sym-1381041"></a>

## Chaos::Private::FDstmScopedWriteLockInvalidationIgnore::FDstmScopedWriteLockInvalidationIgnore

Source/Runtime/Engine/Public/Physics/Experimental/ChaosScopedSceneLock.h, строка 95 · prototype

```
Chaos::Private::FDstmScopedWriteLockInvalidationIgnore::FDstmScopedWriteLockInvalidationIgnore(bool bInvalidate)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344699)

<a id="sym-1381042"></a>

## Chaos::Private::FDstmScopedWriteLockInvalidationIgnore::~FDstmScopedWriteLockInvalidationIgnore

Source/Runtime/Engine/Public/Physics/Experimental/ChaosScopedSceneLock.h, строка 96 · prototype

```
Chaos::Private::FDstmScopedWriteLockInvalidationIgnore::~FDstmScopedWriteLockInvalidationIgnore()
```

[Разбор связанной реализации](symbols-1345.md#sym-1344700)

<a id="sym-1381043"></a>

## Chaos::Private::FDstmScopedWriteLockInvalidationIgnore::WriteLocksInvalidationAreIgnored

Source/Runtime/Engine/Public/Physics/Experimental/ChaosScopedSceneLock.h, строка 98 · prototype

```
bool Chaos::Private::FDstmScopedWriteLockInvalidationIgnore::WriteLocksInvalidationAreIgnored()
```

[Разбор связанной реализации](symbols-1345.md#sym-1344701)

<a id="sym-1381044"></a>

## FPhysInterface_Chaos::FPhysInterface_Chaos

Source/Runtime/Engine/Public/Physics/Experimental/PhysInterface_Chaos.h, строка 37 · prototype

```
FPhysInterface_Chaos::FPhysInterface_Chaos(const AWorldSettings * Settings=nullptr)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344708)

<a id="sym-1381045"></a>

## FPhysInterface_Chaos::~FPhysInterface_Chaos

Source/Runtime/Engine/Public/Physics/Experimental/PhysInterface_Chaos.h, строка 38 · prototype

```
FPhysInterface_Chaos::~FPhysInterface_Chaos()
```

[Разбор связанной реализации](symbols-1345.md#sym-1344709)

<a id="sym-1381046"></a>

## FPhysInterface_Chaos::GetInterfaceDescription

Source/Runtime/Engine/Public/Physics/Experimental/PhysInterface_Chaos.h, строка 41 · function

```
FString FPhysInterface_Chaos::GetInterfaceDescription()
```

Возвращает результат TEXT с аргументами "Chaos". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–41

```
41 Возвращает TEXT("Chaos")
```

<a id="sym-1381047"></a>

## FPhysInterface_Chaos::ShapeToOriginalBodyInstance

Source/Runtime/Engine/Public/Physics/Experimental/PhysInterface_Chaos.h, строка 43 · prototype

```
const FBodyInstance * FPhysInterface_Chaos::ShapeToOriginalBodyInstance(const FBodyInstance * InCurrentInstance,const Chaos::FPerShapeData * InShape)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344747)

<a id="sym-1381048"></a>

## FPhysInterface_Chaos::CreateMaterialMask

Source/Runtime/Engine/Public/Physics/Experimental/PhysInterface_Chaos.h, строка 46 · prototype

```
FPhysicsMaterialMaskHandle FPhysInterface_Chaos::CreateMaterialMask(const UPhysicalMaterialMask * InMaterialMask)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344710)

Комментарий исходника

```
Material mask functions
```

<a id="sym-1381049"></a>

## FPhysInterface_Chaos::UpdateMaterialMask

Source/Runtime/Engine/Public/Physics/Experimental/PhysInterface_Chaos.h, строка 47 · prototype

```
void FPhysInterface_Chaos::UpdateMaterialMask(FPhysicsMaterialMaskHandle & InHandle,const UPhysicalMaterialMask * InMaterialMask)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344711)

<a id="sym-1381050"></a>

## FPhysInterface_Chaos::GetCurrentSceneForComponent

Source/Runtime/Engine/Public/Physics/Experimental/PhysInterface_Chaos.h, строка 51 · prototype

```
FPhysScene * FPhysInterface_Chaos::GetCurrentSceneForComponent(USceneComponent * InComponent)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344712)

<a id="sym-1381051"></a>

## FPhysInterface_Chaos::FlushScene

Source/Runtime/Engine/Public/Physics/Experimental/PhysInterface_Chaos.h, строка 53 · prototype

```
void FPhysInterface_Chaos::FlushScene(FPhysScene * InScene)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344714)

<a id="sym-1381052"></a>

## FPhysInterface_Chaos::IsInScene

Source/Runtime/Engine/Public/Physics/Experimental/PhysInterface_Chaos.h, строка 54 · prototype

```
bool FPhysInterface_Chaos::IsInScene(const FPhysicsActorHandle & InActorReference)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344713)

<a id="sym-1381053"></a>

## FPhysInterface_Chaos::SetLinearMotionLimitType_AssumesLocked

Source/Runtime/Engine/Public/Physics/Experimental/PhysInterface_Chaos.h, строка 56 · prototype

```
void FPhysInterface_Chaos::SetLinearMotionLimitType_AssumesLocked(const FPhysicsConstraintHandle & InConstraintRef,PhysicsInterfaceTypes::ELimitAxis InAxis,ELinearConstraintMotion InMotion)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344716)

<a id="sym-1381054"></a>

## FPhysInterface_Chaos::SetAngularMotionLimitType_AssumesLocked

Source/Runtime/Engine/Public/Physics/Experimental/PhysInterface_Chaos.h, строка 57 · prototype

```
void FPhysInterface_Chaos::SetAngularMotionLimitType_AssumesLocked(const FPhysicsConstraintHandle & InConstraintRef,PhysicsInterfaceTypes::ELimitAxis InAxis,EAngularConstraintMotion InMotion)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344718)

<a id="sym-1381055"></a>

## FPhysInterface_Chaos::UpdateLinearLimitParams_AssumesLocked

Source/Runtime/Engine/Public/Physics/Experimental/PhysInterface_Chaos.h, строка 59 · prototype

```
void FPhysInterface_Chaos::UpdateLinearLimitParams_AssumesLocked(const FPhysicsConstraintHandle & InConstraintRef,float InLimit,float InAverageMass,const FLinearConstraint & InParams)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344719)

<a id="sym-1381056"></a>

## FPhysInterface_Chaos::UpdateConeLimitParams_AssumesLocked

Source/Runtime/Engine/Public/Physics/Experimental/PhysInterface_Chaos.h, строка 60 · prototype

```
void FPhysInterface_Chaos::UpdateConeLimitParams_AssumesLocked(const FPhysicsConstraintHandle & InConstraintRef,float InAverageMass,const FConeConstraint & InParams)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344720)

<a id="sym-1381057"></a>

## FPhysInterface_Chaos::UpdateTwistLimitParams_AssumesLocked

Source/Runtime/Engine/Public/Physics/Experimental/PhysInterface_Chaos.h, строка 61 · prototype

```
void FPhysInterface_Chaos::UpdateTwistLimitParams_AssumesLocked(const FPhysicsConstraintHandle & InConstraintRef,float InAverageMass,const FTwistConstraint & InParams)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344721)

<a id="sym-1381058"></a>

## FPhysInterface_Chaos::UpdateLinearDrive_AssumesLocked

Source/Runtime/Engine/Public/Physics/Experimental/PhysInterface_Chaos.h, строка 62 · prototype

```
void FPhysInterface_Chaos::UpdateLinearDrive_AssumesLocked(const FPhysicsConstraintHandle & InConstraintRef,const FLinearDriveConstraint & InDriveParams,bool InInitialize=false)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344722)

<a id="sym-1381059"></a>

## FPhysInterface_Chaos::UpdateAngularDrive_AssumesLocked

Source/Runtime/Engine/Public/Physics/Experimental/PhysInterface_Chaos.h, строка 63 · prototype

```
void FPhysInterface_Chaos::UpdateAngularDrive_AssumesLocked(const FPhysicsConstraintHandle & InConstraintRef,const FAngularDriveConstraint & InDriveParams,bool InInitialize=false)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344723)

<a id="sym-1381060"></a>

## FPhysInterface_Chaos::UpdateDriveTarget_AssumesLocked

Source/Runtime/Engine/Public/Physics/Experimental/PhysInterface_Chaos.h, строка 64 · prototype

```
void FPhysInterface_Chaos::UpdateDriveTarget_AssumesLocked(const FPhysicsConstraintHandle & InConstraintRef,const FLinearDriveConstraint & InLinDrive,const FAngularDriveConstraint & InAngDrive,bool InInitialize=false)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344724)

<a id="sym-1381061"></a>

## FPhysInterface_Chaos::ExecuteOnUnbrokenConstraintReadOnly

Source/Runtime/Engine/Public/Physics/Experimental/PhysInterface_Chaos.h, строка 67 · prototype

```
bool FPhysInterface_Chaos::ExecuteOnUnbrokenConstraintReadOnly(const FPhysicsConstraintHandle & InConstraintRef,TFunctionRef<void (const FPhysicsConstraintHandle &)> Func)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344725)

<a id="sym-1381062"></a>

## FPhysInterface_Chaos::ExecuteOnUnbrokenConstraintReadWrite

Source/Runtime/Engine/Public/Physics/Experimental/PhysInterface_Chaos.h, строка 68 · prototype

```
bool FPhysInterface_Chaos::ExecuteOnUnbrokenConstraintReadWrite(const FPhysicsConstraintHandle & InConstraintRef,TFunctionRef<void (const FPhysicsConstraintHandle &)> Func)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344726)

<a id="sym-1381063"></a>

## FPhysInterface_Chaos::ExecuteRead

Source/Runtime/Engine/Public/Physics/Experimental/PhysInterface_Chaos.h, строка 73 · prototype

```
bool FPhysInterface_Chaos::ExecuteRead(const FPhysicsActorHandle & InActorReference,TFunctionRef<void (const FPhysicsActorHandle & Actor)> InCallable)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344727)

Комментарий исходника

```
Interface needed for cmd
```

<a id="sym-1381064"></a>

## FPhysInterface_Chaos::ExecuteRead

Source/Runtime/Engine/Public/Physics/Experimental/PhysInterface_Chaos.h, строка 74 · prototype

```
bool FPhysInterface_Chaos::ExecuteRead(USkeletalMeshComponent * InMeshComponent,TFunctionRef<void ()> InCallable)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344728)

<a id="sym-1381065"></a>

## FPhysInterface_Chaos::ExecuteRead

Source/Runtime/Engine/Public/Physics/Experimental/PhysInterface_Chaos.h, строка 75 · prototype

```
bool FPhysInterface_Chaos::ExecuteRead(const FPhysicsActorHandle & InActorReferenceA,const FPhysicsActorHandle & InActorReferenceB,TFunctionRef<void (const FPhysicsActorHandle & ActorA,const FPhysicsActorHandle & ActorB)> InCallable)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344729)

<a id="sym-1381066"></a>

## FPhysInterface_Chaos::ExecuteRead

Source/Runtime/Engine/Public/Physics/Experimental/PhysInterface_Chaos.h, строка 76 · prototype

```
bool FPhysInterface_Chaos::ExecuteRead(const FPhysicsConstraintHandle & InConstraintRef,TFunctionRef<void (const FPhysicsConstraintHandle & Constraint)> InCallable)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344730)

<a id="sym-1381067"></a>

## FPhysInterface_Chaos::ExecuteRead

Source/Runtime/Engine/Public/Physics/Experimental/PhysInterface_Chaos.h, строка 77 · prototype

```
bool FPhysInterface_Chaos::ExecuteRead(FPhysScene * InScene,TFunctionRef<void ()> InCallable)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344731)

<a id="sym-1381068"></a>

## FPhysInterface_Chaos::ExecuteRead

Source/Runtime/Engine/Public/Physics/Experimental/PhysInterface_Chaos.h, строка 78 · prototype

```
bool FPhysInterface_Chaos::ExecuteRead(Chaos::FPhysicsObject * InObjectA,Chaos::FPhysicsObject * InObjectB,TFunctionRef<void (Chaos::FPhysicsObject * InObjectA,Chaos::FPhysicsObject * InObjectB)> InCallable)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344732)

<a id="sym-1381069"></a>

## FPhysInterface_Chaos::ExecuteWrite

Source/Runtime/Engine/Public/Physics/Experimental/PhysInterface_Chaos.h, строка 80 · prototype

```
bool FPhysInterface_Chaos::ExecuteWrite(const FPhysicsActorHandle & InActorReference,TFunctionRef<void (const FPhysicsActorHandle & Actor)> InCallable)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344733)

<a id="sym-1381070"></a>

## FPhysInterface_Chaos::ExecuteWrite

Source/Runtime/Engine/Public/Physics/Experimental/PhysInterface_Chaos.h, строка 82 · prototype

```
bool FPhysInterface_Chaos::ExecuteWrite(FPhysicsActorHandle & InActorReference,TFunctionRef<void (FPhysicsActorHandle & Actor)> InCallable)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344734)

Комментарий исходника

```
TODO_CHAOSAPI: Deprecate non-const ref API
```

<a id="sym-1381071"></a>

## FPhysInterface_Chaos::ExecuteWrite

Source/Runtime/Engine/Public/Physics/Experimental/PhysInterface_Chaos.h, строка 83 · prototype

```
bool FPhysInterface_Chaos::ExecuteWrite(USkeletalMeshComponent * InMeshComponent,TFunctionRef<void ()> InCallable)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344737)

<a id="sym-1381072"></a>

## FPhysInterface_Chaos::ExecuteWrite

Source/Runtime/Engine/Public/Physics/Experimental/PhysInterface_Chaos.h, строка 84 · prototype

```
bool FPhysInterface_Chaos::ExecuteWrite(const FPhysicsActorHandle & InActorReferenceA,const FPhysicsActorHandle & InActorReferenceB,TFunctionRef<void (const FPhysicsActorHandle & ActorA,const FPhysicsActorHandle & ActorB)> InCallable)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344735)

<a id="sym-1381073"></a>

## FPhysInterface_Chaos::ExecuteWrite

Source/Runtime/Engine/Public/Physics/Experimental/PhysInterface_Chaos.h, строка 85 · prototype

```
bool FPhysInterface_Chaos::ExecuteWrite(const FPhysicsConstraintHandle & InConstraintRef,TFunctionRef<void (const FPhysicsConstraintHandle & Constraint)> InCallable)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344736)

<a id="sym-1381074"></a>

## FPhysInterface_Chaos::ExecuteWrite

Source/Runtime/Engine/Public/Physics/Experimental/PhysInterface_Chaos.h, строка 86 · prototype

```
bool FPhysInterface_Chaos::ExecuteWrite(FPhysScene * InScene,TFunctionRef<void ()> InCallable)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344738)

<a id="sym-1381075"></a>

## FPhysInterface_Chaos::ExecuteWrite

Source/Runtime/Engine/Public/Physics/Experimental/PhysInterface_Chaos.h, строка 87 · prototype

```
bool FPhysInterface_Chaos::ExecuteWrite(FPhysScene * InScene,TFunctionRef<void (FPhysScene * Scene)> InCallable)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344739)

<a id="sym-1381076"></a>

## FPhysInterface_Chaos::ExecuteWrite

Source/Runtime/Engine/Public/Physics/Experimental/PhysInterface_Chaos.h, строка 88 · prototype

```
bool FPhysInterface_Chaos::ExecuteWrite(Chaos::FPhysicsObject * InObjectA,Chaos::FPhysicsObject * InObjectB,TFunctionRef<void (Chaos::FPhysicsObject * InObjectA,Chaos::FPhysicsObject * InObjectB)> InCallable)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344740)

<a id="sym-1381077"></a>

## FPhysInterface_Chaos::ExecuteShapeWrite

Source/Runtime/Engine/Public/Physics/Experimental/PhysInterface_Chaos.h, строка 90 · prototype

```
void FPhysInterface_Chaos::ExecuteShapeWrite(FBodyInstance * InInstance,FPhysicsShapeHandle & InShape,TFunctionRef<void (FPhysicsShapeHandle & InShape)> InCallable)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344741)

<a id="sym-1381078"></a>

## FPhysInterface_Chaos::ExecuteWrite

Source/Runtime/Engine/Public/Physics/Experimental/PhysInterface_Chaos.h, строка 92 · prototype

```
UE_INTERNAL bool FPhysInterface_Chaos::ExecuteWrite(FPhysicsActorHandle & InActorReference,TFunctionRef<void (FPhysicsActorHandle & Actor)> InCallable,EPhysicsInterfaceScopedThreadContext ThreadContext,EPhysicsInterfaceScopedTransactionMode TransactionMode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1381079"></a>

## FPhysInterface_Chaos::ExecuteRead

Source/Runtime/Engine/Public/Physics/Experimental/PhysInterface_Chaos.h, строка 93 · prototype

```
UE_INTERNAL bool FPhysInterface_Chaos::ExecuteRead(FPhysicsActorHandle & InActorReference,TFunctionRef<void (FPhysicsActorHandle & Actor)> InCallable,EPhysicsInterfaceScopedThreadContext ThreadContext)
```

Реализация для этой записи пока не установлена.

<a id="sym-1381080"></a>

## FPhysInterface_Chaos::ExecuteWrite

Source/Runtime/Engine/Public/Physics/Experimental/PhysInterface_Chaos.h, строка 94 · prototype

```
UE_INTERNAL bool FPhysInterface_Chaos::ExecuteWrite(const FPhysicsConstraintHandle & InConstraintRef,TFunctionRef<void (const FPhysicsConstraintHandle & Constraint)> InCallable,EPhysicsInterfaceScopedThreadContext ThreadContext,EPhysicsInterfaceScopedTransactionMode TransactionMode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1381081"></a>

## FPhysInterface_Chaos::ExecuteRead

Source/Runtime/Engine/Public/Physics/Experimental/PhysInterface_Chaos.h, строка 95 · prototype

```
UE_INTERNAL bool FPhysInterface_Chaos::ExecuteRead(const FPhysicsConstraintHandle & InConstraintRef,TFunctionRef<void (const FPhysicsConstraintHandle & Constraint)> InCallable,EPhysicsInterfaceScopedThreadContext ThreadContext)
```

Реализация для этой записи пока не установлена.

<a id="sym-1381082"></a>

## FPhysInterface_Chaos::ExecPhysCommands

Source/Runtime/Engine/Public/Physics/Experimental/PhysInterface_Chaos.h, строка 99 · prototype

```
bool FPhysInterface_Chaos::ExecPhysCommands(const TCHAR * Cmd,FOutputDevice * Ar,UWorld * InWorld)
```

Реализация для этой записи пока не установлена.

<a id="sym-1381083"></a>

## FPhysInterface_Chaos::CalculateMassPropertiesFromShapeCollection

Source/Runtime/Engine/Public/Physics/Experimental/PhysInterface_Chaos.h, строка 101 · prototype

```
void FPhysInterface_Chaos::CalculateMassPropertiesFromShapeCollection(Chaos::FMassProperties & OutProperties,const TArray<FPhysicsShapeHandle> & InShapes,float InDensityKGPerCM)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344766)

<a id="sym-1381084"></a>

## FPhysInterface_Chaos::CreateShape

Source/Runtime/Engine/Public/Physics/Experimental/PhysInterface_Chaos.h, строка 104 · prototype

```
FPhysicsShapeHandle FPhysInterface_Chaos::CreateShape(physx::PxGeometry * InGeom,bool bSimulation=true,bool bQuery=true,UPhysicalMaterial * InSimpleMaterial=nullptr,TArray<UPhysicalMaterial * > * InComplexMaterials=nullptr)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344746)

Комментарий исходника

```
Shape interface functions
```

<a id="sym-1381085"></a>

## FPhysInterface_Chaos::AddGeometry

Source/Runtime/Engine/Public/Physics/Experimental/PhysInterface_Chaos.h, строка 106 · prototype

```
void FPhysInterface_Chaos::AddGeometry(const FPhysicsActorHandle & InActor,const FGeometryAddParams & InParams,TArray<FPhysicsShapeHandle> * OutOptShapes=nullptr)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344748)

<a id="sym-1381086"></a>

## FPhysInterface_Chaos::CreateGeometry

Source/Runtime/Engine/Public/Physics/Experimental/PhysInterface_Chaos.h, строка 107 · prototype

```
void FPhysInterface_Chaos::CreateGeometry(const FGeometryAddParams & InParams,TArray<Chaos::FImplicitObjectPtr> & OutGeoms,Chaos::FShapesArray & OutShapes,TArray<FPhysicsShapeHandle> * OutOptShapes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1381087"></a>

## FPhysInterface_Chaos::CreateGeometry

Source/Runtime/Engine/Public/Physics/Experimental/PhysInterface_Chaos.h, строка 110 · function

```
void FPhysInterface_Chaos::CreateGeometry(const FGeometryAddParams & InParams,TArray<TUniquePtr<Chaos::FImplicitObject>> & OutGeoms,Chaos::FShapesArray & OutShapes,TArray<FPhysicsShapeHandle> * OutOptShapes)
```

AST · строки 110–110

```
110 Пустое тело функции.
```

<a id="sym-1381088"></a>

## FPhysInterface_Chaos::LineTrace_Geom

Source/Runtime/Engine/Public/Physics/Experimental/PhysInterface_Chaos.h, строка 113 · prototype

```
bool FPhysInterface_Chaos::LineTrace_Geom(FHitResult & OutHit,const FBodyInstance * InInstance,const FVector & InStart,const FVector & InEnd,bool bTraceComplex,bool bExtractPhysMaterial=false)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344752)

Комментарий исходника

```
Trace functions for testing specific geometry (not against a world)
```

<a id="sym-1381089"></a>

## FPhysInterface_Chaos::Sweep_Geom

Source/Runtime/Engine/Public/Physics/Experimental/PhysInterface_Chaos.h, строка 114 · prototype

```
bool FPhysInterface_Chaos::Sweep_Geom(FHitResult & OutHit,const FBodyInstance * InInstance,const FVector & InStart,const FVector & InEnd,const FQuat & InShapeRotation,const FCollisionShape & InShape,bool bSweepComplex)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344754)

<a id="sym-1381090"></a>

## FPhysInterface_Chaos::Overlap_Geom

Source/Runtime/Engine/Public/Physics/Experimental/PhysInterface_Chaos.h, строка 115 · prototype

```
bool FPhysInterface_Chaos::Overlap_Geom(const FBodyInstance * InBodyInstance,const FPhysicsGeometryCollection & InGeometry,const FTransform & InShapeTransform,FMTDResult * OutOptResult=nullptr,bool bTraceComplex=false)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344760)

<a id="sym-1381091"></a>

## FPhysInterface_Chaos::Overlap_Geom

Source/Runtime/Engine/Public/Physics/Experimental/PhysInterface_Chaos.h, строка 116 · prototype

```
bool FPhysInterface_Chaos::Overlap_Geom(const FBodyInstance * InBodyInstance,const FCollisionShape & InCollisionShape,const FQuat & InShapeRotation,const FTransform & InShapeTransform,FMTDResult * OutOptResult=nullptr,bool bTraceComplex=false)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344761)

<a id="sym-1381092"></a>

## FPhysInterface_Chaos::GetSquaredDistanceToBody

Source/Runtime/Engine/Public/Physics/Experimental/PhysInterface_Chaos.h, строка 117 · prototype

```
bool FPhysInterface_Chaos::GetSquaredDistanceToBody(const FBodyInstance * InInstance,const FVector & InPoint,float & OutDistanceSquared,FVector * OutOptPointOnBody=nullptr)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344762)

<a id="sym-1381093"></a>

## FPhysInterface_Chaos::SetMaterials

Source/Runtime/Engine/Public/Physics/Experimental/PhysInterface_Chaos.h, строка 119 · prototype

```
void FPhysInterface_Chaos::SetMaterials(const FPhysicsShapeHandle & InShape,const TArrayView<UPhysicalMaterial * > InMaterials)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344749)

<a id="sym-1381094"></a>

## FPhysInterface_Chaos::SetMaterials

Source/Runtime/Engine/Public/Physics/Experimental/PhysInterface_Chaos.h, строка 120 · prototype

```
void FPhysInterface_Chaos::SetMaterials(const FPhysicsShapeHandle & InShape,const TArrayView<UPhysicalMaterial * > InMaterials,const TArrayView<FPhysicalMaterialMaskParams> & InMaterialMasks)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344750)

<a id="sym-1381095"></a>

## GetGeometryType

Source/Runtime/Engine/Public/Physics/Experimental/PhysInterface_Chaos.h, строка 141 · prototype

```
ECollisionShapeType GetGeometryType(const Chaos::FPerShapeData & Shape)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344705)

Комментарий исходника

```
FORCEINLINE ECollisionShapeType GetType(const Chaos::FImplicitObject& Geom)
{
if (Geom.GetType() == Chaos::ImplicitObjectType::Box)
{
return ECollisionShapeType::Box;
}
if (Geom.GetType() == Chaos::ImplicitObjectType::Sphere)
{
return ECollisionShapeType::Sphere;
}
if (Geom.GetType() == Chaos::ImplicitObjectType::Plane)
{
return ECollisionShapeType::Plane;
}
return ECollisionShapeType::None;
}
```

<a id="sym-1381096"></a>

## DrawOverlappingTris

Source/Runtime/Engine/Public/Physics/Experimental/PhysInterface_Chaos.h, строка 155 · function

```
void DrawOverlappingTris(const UWorld * World,const ChaosInterface::FLocationHit & Hit,const Chaos::FImplicitObject & Geom,const FTransform & QueryTM)
```

AST · строки 155–158

```
156 Пустое тело функции.
```

<a id="sym-1381097"></a>

## ComputeZeroDistanceImpactNormalAndPenetration

Source/Runtime/Engine/Public/Physics/Experimental/PhysInterface_Chaos.h, строка 160 · function

```
void ComputeZeroDistanceImpactNormalAndPenetration(const UWorld * World,const ChaosInterface::FLocationHit & Hit,const Chaos::FImplicitObject & Geom,const FTransform & QueryTM,FHitResult & OutResult)
```

AST · строки 160–163

```
161 Пустое тело функции.
```

<a id="sym-1381098"></a>

## DrawOverlappingTris

Source/Runtime/Engine/Public/Physics/Experimental/PhysInterface_Chaos.h, строка 165 · function

```
void DrawOverlappingTris(const UWorld * World,const ChaosInterface::FPTLocationHit & Hit,const Chaos::FImplicitObject & Geom,const FTransform & QueryTM)
```

AST · строки 165–168

```
166 Пустое тело функции.
```

<a id="sym-1381099"></a>

## ComputeZeroDistanceImpactNormalAndPenetration

Source/Runtime/Engine/Public/Physics/Experimental/PhysInterface_Chaos.h, строка 170 · function

```
void ComputeZeroDistanceImpactNormalAndPenetration(const UWorld * World,const ChaosInterface::FPTLocationHit & Hit,const Chaos::FImplicitObject & Geom,const FTransform & QueryTM,FHitResult & OutResult)
```

AST · строки 170–173

```
171 Пустое тело функции.
```

<a id="sym-1381100"></a>

## GetMaterialFromInternalFaceIndex

Source/Runtime/Engine/Public/Physics/Experimental/PhysInterface_Chaos.h, строка 175 · prototype

```
Chaos::FChaosPhysicsMaterial * GetMaterialFromInternalFaceIndex(const FPhysicsShape & Shape,const FPhysicsActor & Actor,uint32 InternalFaceIndex)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344706)

<a id="sym-1381101"></a>

## GetMaterialFromInternalFaceIndexAndHitLocation

Source/Runtime/Engine/Public/Physics/Experimental/PhysInterface_Chaos.h, строка 177 · prototype

```
Chaos::FChaosPhysicsMaterial * GetMaterialFromInternalFaceIndexAndHitLocation(const FPhysicsShape & Shape,const FPhysicsActor & Actor,uint32 InternalFaceIndex,const FVector & HitLocation)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344707)

<a id="sym-1381102"></a>

## GetTriangleMeshExternalFaceIndex

Source/Runtime/Engine/Public/Physics/Experimental/PhysInterface_Chaos.h, строка 179 · prototype

```
uint32 GetTriangleMeshExternalFaceIndex(const FPhysicsShape & Shape,uint32 InternalFaceIndex)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344765)

<a id="sym-1381103"></a>

## GetShapes

Source/Runtime/Engine/Public/Physics/Experimental/PhysInterface_Chaos.h, строка 181 · function

```
void GetShapes(const FPhysActorDummy & RigidActor,FPhysTypeDummy ** ShapesBuffer,uint32 NumShapes)
```

AST · строки 181–184

```
182 Пустое тело функции.
```

<a id="sym-1381104"></a>

## SetShape

Source/Runtime/Engine/Public/Physics/Experimental/PhysInterface_Chaos.h, строка 186 · function

```
void SetShape(FPhysTypeDummy & Hit,FPhysTypeDummy * Shape)
```

AST · строки 186–189

```
187 Пустое тело функции.
```

<a id="sym-1381105"></a>

## FPhysScene_AsyncPhysicsStateJobQueue::FPhysScene_AsyncPhysicsStateJobQueue

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_AsyncPhysicsStateJobQueue.h, строка 15 · prototype

```
FPhysScene_AsyncPhysicsStateJobQueue::FPhysScene_AsyncPhysicsStateJobQueue(FPhysScene * InPhysScene)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344769)

<a id="sym-1381106"></a>

## FPhysScene_AsyncPhysicsStateJobQueue::~FPhysScene_AsyncPhysicsStateJobQueue

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_AsyncPhysicsStateJobQueue.h, строка 16 · prototype

```
FPhysScene_AsyncPhysicsStateJobQueue::~FPhysScene_AsyncPhysicsStateJobQueue()
```

[Разбор связанной реализации](symbols-1345.md#sym-1344770)

<a id="sym-1381107"></a>

## FPhysScene_AsyncPhysicsStateJobQueue::FJob::FJob

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_AsyncPhysicsStateJobQueue.h, строка 26 · function

```
FPhysScene_AsyncPhysicsStateJobQueue::FJob::FJob(IAsyncPhysicsStateProcessor * InProcessor,EJobType InType)
```

AST · строки 26–29

```
27 Инициализирует — : Processor(InProcessor) , Type(InType)
29 Пустое тело функции.
```

<a id="sym-1381108"></a>

## FPhysScene_AsyncPhysicsStateJobQueue::FJob::IsValid

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_AsyncPhysicsStateJobQueue.h, строка 31 · function

```
bool FPhysScene_AsyncPhysicsStateJobQueue::FJob::IsValid() const
```

AST · строки 31–35

```
34 Возвращает (Processor != nullptr)
```

<a id="sym-1381109"></a>

## FPhysScene_AsyncPhysicsStateJobQueue::FJob::Execute

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_AsyncPhysicsStateJobQueue.h, строка 37 · prototype

```
bool FPhysScene_AsyncPhysicsStateJobQueue::FJob::Execute(UE::FTimeout & Timeout) const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344787)

<a id="sym-1381110"></a>

## FPhysScene_AsyncPhysicsStateJobQueue::FJob::OnPreExecute_GameThread

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_AsyncPhysicsStateJobQueue.h, строка 38 · prototype

```
void FPhysScene_AsyncPhysicsStateJobQueue::FJob::OnPreExecute_GameThread() const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344785)

<a id="sym-1381111"></a>

## FPhysScene_AsyncPhysicsStateJobQueue::FJob::OnPostExecute_GameThread

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_AsyncPhysicsStateJobQueue.h, строка 39 · prototype

```
void FPhysScene_AsyncPhysicsStateJobQueue::FJob::OnPostExecute_GameThread() const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344788)

<a id="sym-1381112"></a>

## FPhysScene_AsyncPhysicsStateJobQueue::FJob::operator ==

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_AsyncPhysicsStateJobQueue.h, строка 41 · function

```
bool FPhysScene_AsyncPhysicsStateJobQueue::FJob::operator ==(const FJob & Other) const
```

AST · строки 41–44

```
43 Возвращает (Processor == Other.Processor) && (Type == Other.Type)
```

<a id="sym-1381113"></a>

## FPhysScene_AsyncPhysicsStateJobQueue::GetTypeHash

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_AsyncPhysicsStateJobQueue.h, строка 46 · function

```
uint32 FPhysScene_AsyncPhysicsStateJobQueue::GetTypeHash(const FJob & InJob)
```

Возвращает результат GetTypeHash с аргументами TPair<IAsyncPhysicsStateProcessor*, EJobType>{InJob.Processor, InJob.Type}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–49

```
48 Возвращает GetTypeHash(TPair<IAsyncPhysicsStateProcessor*, EJobType>{InJob.Processor, InJob.Type})
```

<a id="sym-1381114"></a>

## FPhysScene_AsyncPhysicsStateJobQueue::FScopedDeferAsyncPhysicsStateJobs::FScopedDeferAsyncPhysicsStateJobs

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_AsyncPhysicsStateJobQueue.h, строка 61 · prototype

```
FPhysScene_AsyncPhysicsStateJobQueue::FScopedDeferAsyncPhysicsStateJobs::FScopedDeferAsyncPhysicsStateJobs(FPhysScene * InPhysScene)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344767)

<a id="sym-1381115"></a>

## FPhysScene_AsyncPhysicsStateJobQueue::FScopedDeferAsyncPhysicsStateJobs::~FScopedDeferAsyncPhysicsStateJobs

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_AsyncPhysicsStateJobQueue.h, строка 62 · prototype

```
FPhysScene_AsyncPhysicsStateJobQueue::FScopedDeferAsyncPhysicsStateJobs::~FScopedDeferAsyncPhysicsStateJobs()
```

[Разбор связанной реализации](symbols-1345.md#sym-1344768)

<a id="sym-1381116"></a>

## FPhysScene_AsyncPhysicsStateJobQueue::FScopedDeferAsyncPhysicsStateJobs::FScopedDeferAsyncPhysicsStateJobs

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_AsyncPhysicsStateJobQueue.h, строка 64 · prototype

```
FPhysScene_AsyncPhysicsStateJobQueue::FScopedDeferAsyncPhysicsStateJobs::FScopedDeferAsyncPhysicsStateJobs(const FScopedDeferAsyncPhysicsStateJobs &)
```

Явное объявление · строки 64–64

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1381117"></a>

## FPhysScene_AsyncPhysicsStateJobQueue::FScopedDeferAsyncPhysicsStateJobs::operator =

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_AsyncPhysicsStateJobQueue.h, строка 65 · prototype

```
FScopedDeferAsyncPhysicsStateJobs & FPhysScene_AsyncPhysicsStateJobQueue::FScopedDeferAsyncPhysicsStateJobs::operator =(const FScopedDeferAsyncPhysicsStateJobs &)
```

Явное объявление · строки 65–65

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1381118"></a>

## FPhysScene_AsyncPhysicsStateJobQueue::Tick

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_AsyncPhysicsStateJobQueue.h, строка 71 · prototype

```
void FPhysScene_AsyncPhysicsStateJobQueue::Tick(bool bWaitForCompletion=false)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344782)

<a id="sym-1381119"></a>

## FPhysScene_AsyncPhysicsStateJobQueue::AddJob

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_AsyncPhysicsStateJobQueue.h, строка 72 · prototype

```
void FPhysScene_AsyncPhysicsStateJobQueue::AddJob(const FJob & Job)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344771)

<a id="sym-1381120"></a>

## FPhysScene_AsyncPhysicsStateJobQueue::RemoveJob

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_AsyncPhysicsStateJobQueue.h, строка 73 · prototype

```
void FPhysScene_AsyncPhysicsStateJobQueue::RemoveJob(const FJob & Job)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344772)

<a id="sym-1381121"></a>

## FPhysScene_AsyncPhysicsStateJobQueue::IsCompleted

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_AsyncPhysicsStateJobQueue.h, строка 74 · prototype

```
bool FPhysScene_AsyncPhysicsStateJobQueue::IsCompleted() const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344777)

<a id="sym-1381122"></a>

## FPhysScene_AsyncPhysicsStateJobQueue::AddReferencedObjects

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_AsyncPhysicsStateJobQueue.h, строка 77 · prototype

```
void FPhysScene_AsyncPhysicsStateJobQueue::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344774)

Комментарий исходника

```
~ Begin FGCObject interface
```

<a id="sym-1381123"></a>

## FPhysScene_AsyncPhysicsStateJobQueue::GetReferencerName

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_AsyncPhysicsStateJobQueue.h, строка 78 · function

```
FString FPhysScene_AsyncPhysicsStateJobQueue::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FPhysScene_AsyncPhysicsStateJobQueue". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–78

```
78 Возвращает TEXT("FPhysScene_AsyncPhysicsStateJobQueue")
```

<a id="sym-1381124"></a>

## FPhysScene_AsyncPhysicsStateJobQueue::BeginDeferringNewJobs

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_AsyncPhysicsStateJobQueue.h, строка 83 · prototype

```
void FPhysScene_AsyncPhysicsStateJobQueue::BeginDeferringNewJobs()
```

[Разбор связанной реализации](symbols-1345.md#sym-1344775)

<a id="sym-1381125"></a>

## FPhysScene_AsyncPhysicsStateJobQueue::EndDeferringNewJobs

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_AsyncPhysicsStateJobQueue.h, строка 84 · prototype

```
void FPhysScene_AsyncPhysicsStateJobQueue::EndDeferringNewJobs()
```

[Разбор связанной реализации](symbols-1345.md#sym-1344776)

<a id="sym-1381126"></a>

## FPhysScene_AsyncPhysicsStateJobQueue::LaunchAsyncJobTask

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_AsyncPhysicsStateJobQueue.h, строка 86 · prototype

```
void FPhysScene_AsyncPhysicsStateJobQueue::LaunchAsyncJobTask()
```

[Разбор связанной реализации](symbols-1345.md#sym-1344779)

<a id="sym-1381127"></a>

## FPhysScene_AsyncPhysicsStateJobQueue::ExecuteJobsAsync

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_AsyncPhysicsStateJobQueue.h, строка 87 · prototype

```
void FPhysScene_AsyncPhysicsStateJobQueue::ExecuteJobsAsync(double TimeBudgetSeconds)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344781)

<a id="sym-1381128"></a>

## FPhysScene_AsyncPhysicsStateJobQueue::OnUpdateLevelStreamingDone

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_AsyncPhysicsStateJobQueue.h, строка 88 · prototype

```
void FPhysScene_AsyncPhysicsStateJobQueue::OnUpdateLevelStreamingDone()
```

[Разбор связанной реализации](symbols-1345.md#sym-1344778)

<a id="sym-1381129"></a>

## FPhysScene_AsyncPhysicsStateJobQueue::AddRootObject

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_AsyncPhysicsStateJobQueue.h, строка 90 · prototype

```
void FPhysScene_AsyncPhysicsStateJobQueue::AddRootObject(UObject * Obj)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344783)

<a id="sym-1381130"></a>

## FPhysScene_AsyncPhysicsStateJobQueue::RemoveRootObject

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_AsyncPhysicsStateJobQueue.h, строка 91 · prototype

```
void FPhysScene_AsyncPhysicsStateJobQueue::RemoveRootObject(UObject * Obj)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344784)

<a id="sym-1381131"></a>

## FConstraintBrokenDelegateWrapper::FConstraintBrokenDelegateWrapper

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 85 · prototype

```
FConstraintBrokenDelegateWrapper::FConstraintBrokenDelegateWrapper(FConstraintInstanceBase * ConstraintInstance)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344932)

<a id="sym-1381132"></a>

## FConstraintBrokenDelegateWrapper::DispatchOnBroken

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 87 · prototype

```
void FConstraintBrokenDelegateWrapper::DispatchOnBroken()
```

[Разбор связанной реализации](symbols-1345.md#sym-1344933)

<a id="sym-1381133"></a>

## FConstraintViolatedDelegateWrapper::FConstraintViolatedDelegateWrapper

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 95 · prototype

```
FConstraintViolatedDelegateWrapper::FConstraintViolatedDelegateWrapper(FConstraintInstanceBase * ConstraintInstance)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344934)

<a id="sym-1381134"></a>

## FConstraintViolatedDelegateWrapper::DispatchOnViolated

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 97 · prototype

```
void FConstraintViolatedDelegateWrapper::DispatchOnViolated(float LinearViolation,float AngularViolation)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344935)

<a id="sym-1381135"></a>

## FPlasticDeformationDelegateWrapper::FPlasticDeformationDelegateWrapper

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 105 · prototype

```
FPlasticDeformationDelegateWrapper::FPlasticDeformationDelegateWrapper(FConstraintInstanceBase * ConstraintInstance)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344936)

<a id="sym-1381136"></a>

## FPlasticDeformationDelegateWrapper::DispatchPlasticDeformation

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 107 · prototype

```
void FPlasticDeformationDelegateWrapper::DispatchPlasticDeformation()
```

[Разбор связанной реализации](symbols-1345.md#sym-1344937)

<a id="sym-1381137"></a>

## FPhysScene_Chaos::FPhysScene_Chaos

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 122 · prototype

```
FPhysScene_Chaos::FPhysScene_Chaos(AActor * InSolverActor=nullptr,const FName & DebugName=NAME_None)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344813)

<a id="sym-1381138"></a>

## FPhysScene_Chaos::~FPhysScene_Chaos

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 128 · prototype

```
FPhysScene_Chaos::~FPhysScene_Chaos()
```

[Разбор связанной реализации](symbols-1345.md#sym-1344814)

<a id="sym-1381139"></a>

## FPhysScene_Chaos::GetSolverActor

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 131 · prototype

```
AActor * FPhysScene_Chaos::GetSolverActor() const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344816)

Комментарий исходника

```
Returns the actor that owns this solver.
```

<a id="sym-1381140"></a>

## FPhysScene_Chaos::RegisterForCollisionEvents

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 133 · prototype

```
void FPhysScene_Chaos::RegisterForCollisionEvents(UPrimitiveComponent * Component)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344817)

<a id="sym-1381141"></a>

## FPhysScene_Chaos::UnRegisterForCollisionEvents

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 134 · prototype

```
void FPhysScene_Chaos::UnRegisterForCollisionEvents(UPrimitiveComponent * Component)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344818)

<a id="sym-1381142"></a>

## FPhysScene_Chaos::RegisterForGlobalCollisionEvents

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 136 · prototype

```
void FPhysScene_Chaos::RegisterForGlobalCollisionEvents(UPrimitiveComponent * Component)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344819)

<a id="sym-1381143"></a>

## FPhysScene_Chaos::UnRegisterForGlobalCollisionEvents

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 137 · prototype

```
void FPhysScene_Chaos::UnRegisterForGlobalCollisionEvents(UPrimitiveComponent * Component)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344820)

<a id="sym-1381144"></a>

## FPhysScene_Chaos::RegisterForGlobalRemovalEvents

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 139 · prototype

```
void FPhysScene_Chaos::RegisterForGlobalRemovalEvents(UPrimitiveComponent * Component)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344821)

<a id="sym-1381145"></a>

## FPhysScene_Chaos::UnRegisterForGlobalRemovalEvents

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 140 · prototype

```
void FPhysScene_Chaos::UnRegisterForGlobalRemovalEvents(UPrimitiveComponent * Component)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344822)

<a id="sym-1381146"></a>

## FPhysScene_Chaos::RegisterAsyncPhysicsTickComponent

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 142 · prototype

```
void FPhysScene_Chaos::RegisterAsyncPhysicsTickComponent(UActorComponent * Component)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344940)

<a id="sym-1381147"></a>

## FPhysScene_Chaos::UnregisterAsyncPhysicsTickComponent

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 143 · prototype

```
void FPhysScene_Chaos::UnregisterAsyncPhysicsTickComponent(UActorComponent * Component)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344941)

<a id="sym-1381148"></a>

## FPhysScene_Chaos::RegisterAsyncPhysicsTickActor

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 145 · prototype

```
void FPhysScene_Chaos::RegisterAsyncPhysicsTickActor(AActor * Actor)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344942)

<a id="sym-1381149"></a>

## FPhysScene_Chaos::UnregisterAsyncPhysicsTickActor

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 146 · prototype

```
void FPhysScene_Chaos::UnregisterAsyncPhysicsTickActor(AActor * Actor)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344943)

<a id="sym-1381150"></a>

## FPhysScene_Chaos::EnqueueAsyncPhysicsCommand

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 148 · prototype

```
void FPhysScene_Chaos::EnqueueAsyncPhysicsCommand(int32 PhysicsStep,UObject * OwningObject,const TFunction<void ()> & Command,const bool bEnableResim=false)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344944)

<a id="sym-1381151"></a>

## FPhysScene_Chaos::AddObject

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 154 · prototype

```
void FPhysScene_Chaos::AddObject(UPrimitiveComponent * Component,FSkeletalMeshPhysicsProxy * InObject)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344824)

Комментарий исходника

```
Called during creation of the physics state for gamethread objects to pass off an object to the physics thread
```

<a id="sym-1381152"></a>

## FPhysScene_Chaos::AddObject

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 155 · prototype

```
void FPhysScene_Chaos::AddObject(UPrimitiveComponent * Component,FStaticMeshPhysicsProxy * InObject)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344825)

<a id="sym-1381153"></a>

## FPhysScene_Chaos::AddObject

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 156 · prototype

```
void FPhysScene_Chaos::AddObject(UPrimitiveComponent * Component,Chaos::FSingleParticlePhysicsProxy * InObject)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344826)

<a id="sym-1381154"></a>

## FPhysScene_Chaos::AddObject

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 157 · prototype

```
void FPhysScene_Chaos::AddObject(UPrimitiveComponent * Component,FGeometryCollectionPhysicsProxy * InObject)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344827)

<a id="sym-1381155"></a>

## FPhysScene_Chaos::AddObject

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 158 · prototype

```
void FPhysScene_Chaos::AddObject(UPrimitiveComponent * Component,Chaos::FClusterUnionPhysicsProxy * InObject)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344828)

<a id="sym-1381156"></a>

## FPhysScene_Chaos::AddToComponentMaps

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 160 · prototype

```
void FPhysScene_Chaos::AddToComponentMaps(UPrimitiveComponent * Component,IPhysicsProxyBase * InObject)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344862)

<a id="sym-1381157"></a>

## FPhysScene_Chaos::RemoveFromComponentMaps

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 161 · prototype

```
void FPhysScene_Chaos::RemoveFromComponentMaps(IPhysicsProxyBase * InObject)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344869)

<a id="sym-1381158"></a>

## FPhysScene_Chaos::RemoveObject

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 167 · prototype

```
void FPhysScene_Chaos::RemoveObject(FSkeletalMeshPhysicsProxy * InObject)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344831)

Комментарий исходника

```
Called during physics state destruction for the game thread to remove objects from the simulation
#BG TODO - Doesn't actually remove from the evolution at the moment
```

<a id="sym-1381159"></a>

## FPhysScene_Chaos::RemoveObject

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 168 · prototype

```
void FPhysScene_Chaos::RemoveObject(FStaticMeshPhysicsProxy * InObject)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344832)

<a id="sym-1381160"></a>

## FPhysScene_Chaos::RemoveObject

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 169 · prototype

```
void FPhysScene_Chaos::RemoveObject(Chaos::FSingleParticlePhysicsProxy * InObject)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344833)

<a id="sym-1381161"></a>

## FPhysScene_Chaos::RemoveObject

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 170 · prototype

```
void FPhysScene_Chaos::RemoveObject(FGeometryCollectionPhysicsProxy * InObject)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344834)

<a id="sym-1381162"></a>

## FPhysScene_Chaos::RemoveObject

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 171 · prototype

```
void FPhysScene_Chaos::RemoveObject(Chaos::FClusterUnionPhysicsProxy * InObject)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344835)

<a id="sym-1381163"></a>

## FPhysScene_Chaos::PushPendingSerializedStateForObject

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 173 · prototype

```
void FPhysScene_Chaos::PushPendingSerializedStateForObject(UObject * InComponent,Chaos::FSerializedDataBufferPtr && InState)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344836)

<a id="sym-1381164"></a>

## FPhysScene_Chaos::PopPendingSerializedStateForObject

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 174 · prototype

```
Chaos::FSerializedDataBufferPtr FPhysScene_Chaos::PopPendingSerializedStateForObject(UObject * InComponent)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344837)

<a id="sym-1381165"></a>

## FPhysScene_Chaos::IsComponentMigrated

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 176 · prototype

```
bool FPhysScene_Chaos::IsComponentMigrated(UPrimitiveComponent * PrimComp) const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344838)

<a id="sym-1381166"></a>

## FPhysScene_Chaos::ResetComponentOwnerMigratedSet

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 177 · prototype

```
void FPhysScene_Chaos::ResetComponentOwnerMigratedSet()
```

[Разбор связанной реализации](symbols-1345.md#sym-1344839)

<a id="sym-1381167"></a>

## FPhysScene_Chaos::AddToComponentOwnerMigratedSet

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 178 · prototype

```
void FPhysScene_Chaos::AddToComponentOwnerMigratedSet(const FRemoteObjectId CompOwnerId)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344840)

<a id="sym-1381168"></a>

## FPhysScene_Chaos::RemoveFromComponentOwnerMigratedSet

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 179 · prototype

```
void FPhysScene_Chaos::RemoveFromComponentOwnerMigratedSet(const FRemoteObjectId CompOwnerId)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344841)

<a id="sym-1381169"></a>

## FPhysScene_Chaos::GetPhysicsReplication

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 181 · prototype

```
IPhysicsReplication * FPhysScene_Chaos::GetPhysicsReplication()
```

[Разбор связанной реализации](symbols-1345.md#sym-1344842)

<a id="sym-1381170"></a>

## FPhysScene_Chaos::GetPhysicsReplication

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 183 · prototype

```
const IPhysicsReplication * FPhysScene_Chaos::GetPhysicsReplication() const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344843)

<a id="sym-1381171"></a>

## FPhysScene_Chaos::CreatePhysicsReplication

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 185 · prototype

```
IPhysicsReplication * FPhysScene_Chaos::CreatePhysicsReplication()
```

[Разбор связанной реализации](symbols-1345.md#sym-1344844)

<a id="sym-1381172"></a>

## FPhysScene_Chaos::GetPhysicsReplicationLOD

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 187 · prototype

```
IPhysicsReplicationLOD * FPhysScene_Chaos::GetPhysicsReplicationLOD()
```

[Разбор связанной реализации](symbols-1345.md#sym-1344845)

<a id="sym-1381173"></a>

## FPhysScene_Chaos::CreatePhysicsReplicationLOD

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 189 · prototype

```
IPhysicsReplicationLOD * FPhysScene_Chaos::CreatePhysicsReplicationLOD()
```

[Разбор связанной реализации](symbols-1345.md#sym-1344846)

<a id="sym-1381174"></a>

## FPhysScene_Chaos::AddReferencedObjects

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 191 · prototype

```
void FPhysScene_Chaos::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344847)

<a id="sym-1381175"></a>

## FPhysScene_Chaos::GetOwningComponent

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 194 · function

```
OwnerType * FPhysScene_Chaos::GetOwningComponent(const IPhysicsProxyBase * PhysicsProxy) const
```

AST · строки 194–199

```
196 Вызывает UE_CHAOS_ASYNC_INITBODY_READSCOPELOCK(PhysicsProxyComponentMapsLock)
197 Объявляет — const TWeakObjectPtr<UPrimitiveComponent>* ComponentWeak = PhysicsProxyToComponentMap.Find(PhysicsProxy);
198 Возвращает (ComponentWeak != nullptr && ComponentWeak->IsValid()) ? Cast<OwnerType>(ComponentWeak->Get()) : nullptr
```

<a id="sym-1381176"></a>

## FPhysScene_Chaos::GetOwningComponent

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 202 · prototype

```
UPrimitiveComponent * FPhysScene_Chaos::GetOwningComponent(const IPhysicsProxyBase * PhysicsProxy) const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344848)

<a id="sym-1381177"></a>

## FPhysScene_Chaos::GetOwnedPhysicsProxies

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 205 · function

```
const TArray<IPhysicsProxyBase * > * FPhysScene_Chaos::GetOwnedPhysicsProxies(UPrimitiveComponent * Comp) const
```

AST · строки 205–209

```
207 Вызывает UE_CHAOS_ASYNC_INITBODY_READSCOPELOCK(PhysicsProxyComponentMapsLock)
208 Возвращает ComponentToPhysicsProxyMap.Find(Comp)
```

<a id="sym-1381178"></a>

## FPhysScene_Chaos::GetBodyInstanceFromProxy

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 212 · prototype

```
FBodyInstance * FPhysScene_Chaos::GetBodyInstanceFromProxy(const IPhysicsProxyBase * PhysicsProxy) const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344849)

Комментарий исходника

```
Given a physics proxy, returns its associated body instance if any
```

<a id="sym-1381179"></a>

## FPhysScene_Chaos::GetBodyInstanceFromProxyAndShape

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 213 · prototype

```
const FBodyInstance * FPhysScene_Chaos::GetBodyInstanceFromProxyAndShape(IPhysicsProxyBase * InProxy,int32 InShapeIndex) const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344850)

<a id="sym-1381180"></a>

## FPhysScene_Chaos::OnWorldEndPlay

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 218 · prototype

```
void FPhysScene_Chaos::OnWorldEndPlay()
```

[Разбор связанной реализации](symbols-1345.md#sym-1344871)

Комментарий исходника

```
Callback when a world ends, to mark updated packages dirty. This can't be done in final
sync as the editor will ignore packages being dirtied in PIE. Also used to clean up any other references
```

<a id="sym-1381181"></a>

## FPhysScene_Chaos::OnWorldBeginPlay

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 219 · prototype

```
void FPhysScene_Chaos::OnWorldBeginPlay()
```

[Разбор связанной реализации](symbols-1345.md#sym-1344870)

<a id="sym-1381182"></a>

## FPhysScene_Chaos::AddAggregateToScene

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 221 · prototype

```
void FPhysScene_Chaos::AddAggregateToScene(const FPhysicsAggregateHandle & InAggregate)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344872)

<a id="sym-1381183"></a>

## FPhysScene_Chaos::SetOwningWorld

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 223 · prototype

```
void FPhysScene_Chaos::SetOwningWorld(UWorld * InOwningWorld)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344873)

<a id="sym-1381184"></a>

## FPhysScene_Chaos::GetOwningWorld

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 225 · prototype

```
UWorld * FPhysScene_Chaos::GetOwningWorld()
```

[Разбор связанной реализации](symbols-1345.md#sym-1344874)

<a id="sym-1381185"></a>

## FPhysScene_Chaos::GetOwningWorld

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 226 · prototype

```
const UWorld * FPhysScene_Chaos::GetOwningWorld() const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344875)

<a id="sym-1381186"></a>

## FPhysScene_Chaos::ResimNFrames

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 228 · prototype

```
void FPhysScene_Chaos::ResimNFrames(int32 NumFrames)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344938)

<a id="sym-1381187"></a>

## FPhysScene_Chaos::RemoveBodyInstanceFromPendingLists_AssumesLocked

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 230 · prototype

```
void FPhysScene_Chaos::RemoveBodyInstanceFromPendingLists_AssumesLocked(FBodyInstance * BodyInstance,int32 SceneType)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344876)

<a id="sym-1381188"></a>

## FPhysScene_Chaos::AddCustomPhysics_AssumesLocked

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 231 · prototype

```
void FPhysScene_Chaos::AddCustomPhysics_AssumesLocked(FBodyInstance * BodyInstance,FCalculateCustomPhysics & CalculateCustomPhysics)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344877)

<a id="sym-1381189"></a>

## FPhysScene_Chaos::AddForce_AssumesLocked

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 232 · prototype

```
void FPhysScene_Chaos::AddForce_AssumesLocked(FBodyInstance * BodyInstance,const FVector & Force,bool bAllowSubstepping,bool bAccelChange)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344878)

<a id="sym-1381190"></a>

## FPhysScene_Chaos::AddForceAtPosition_AssumesLocked

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 233 · prototype

```
void FPhysScene_Chaos::AddForceAtPosition_AssumesLocked(FBodyInstance * BodyInstance,const FVector & Force,const FVector & Position,bool bAllowSubstepping,bool bIsLocalForce=false)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344879)

<a id="sym-1381191"></a>

## FPhysScene_Chaos::AddRadialForceToBody_AssumesLocked

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 234 · prototype

```
void FPhysScene_Chaos::AddRadialForceToBody_AssumesLocked(FBodyInstance * BodyInstance,const FVector & Origin,const float Radius,const float Strength,const uint8 Falloff,bool bAccelChange,bool bAllowSubstepping)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344880)

<a id="sym-1381192"></a>

## FPhysScene_Chaos::ClearForces_AssumesLocked

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 235 · prototype

```
void FPhysScene_Chaos::ClearForces_AssumesLocked(FBodyInstance * BodyInstance,bool bAllowSubstepping)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344881)

<a id="sym-1381193"></a>

## FPhysScene_Chaos::AddTorque_AssumesLocked

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 236 · prototype

```
void FPhysScene_Chaos::AddTorque_AssumesLocked(FBodyInstance * BodyInstance,const FVector & Torque,bool bAllowSubstepping,bool bAccelChange)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344882)

<a id="sym-1381194"></a>

## FPhysScene_Chaos::ClearTorques_AssumesLocked

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 237 · prototype

```
void FPhysScene_Chaos::ClearTorques_AssumesLocked(FBodyInstance * BodyInstance,bool bAllowSubstepping)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344883)

<a id="sym-1381195"></a>

## FPhysScene_Chaos::SetKinematicTarget_AssumesLocked

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 238 · prototype

```
void FPhysScene_Chaos::SetKinematicTarget_AssumesLocked(FBodyInstance * BodyInstance,const FTransform & TargetTM,bool bAllowSubstepping)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344884)

<a id="sym-1381196"></a>

## FPhysScene_Chaos::GetKinematicTarget_AssumesLocked

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 239 · prototype

```
bool FPhysScene_Chaos::GetKinematicTarget_AssumesLocked(const FBodyInstance * BodyInstance,FTransform & OutTM) const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344885)

<a id="sym-1381197"></a>

## FPhysScene_Chaos::MarkForPreSimKinematicUpdate

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 241 · prototype

```
bool FPhysScene_Chaos::MarkForPreSimKinematicUpdate(USkeletalMeshComponent * InSkelComp,ETeleportType InTeleport,bool bNeedsSkinning)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344886)

<a id="sym-1381198"></a>

## FPhysScene_Chaos::ClearPreSimKinematicUpdate

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 242 · prototype

```
void FPhysScene_Chaos::ClearPreSimKinematicUpdate(USkeletalMeshComponent * InSkelComp)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344887)

<a id="sym-1381199"></a>

## FPhysScene_Chaos::AddPendingOnConstraintBreak

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 244 · prototype

```
void FPhysScene_Chaos::AddPendingOnConstraintBreak(FConstraintInstance * ConstraintInstance,int32 SceneType)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344905)

<a id="sym-1381200"></a>

## FPhysScene_Chaos::AddPendingSleepingEvent

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 245 · prototype

```
void FPhysScene_Chaos::AddPendingSleepingEvent(FBodyInstance * BI,ESleepEvent SleepEventType,int32 SceneType)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344906)

<a id="sym-1381201"></a>

## FPhysScene_Chaos::DirtyElementCount

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 247 · prototype

```
int32 FPhysScene_Chaos::DirtyElementCount(Chaos::ISpatialAccelerationCollection<Chaos::FAccelerationStructureHandle,Chaos::FReal,3> & Collection)
```

Реализация для этой записи пока не установлена.

<a id="sym-1381202"></a>

## FPhysScene_Chaos::GetPendingCollisionNotifies

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 249 · prototype

```
TArray<FCollisionNotifyInfo> & FPhysScene_Chaos::GetPendingCollisionNotifies(int32 SceneType)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344907)

<a id="sym-1381203"></a>

## FPhysScene_Chaos::SupportsOriginShifting

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 251 · prototype

```
bool FPhysScene_Chaos::SupportsOriginShifting()
```

[Разбор связанной реализации](symbols-1345.md#sym-1344908)

<a id="sym-1381204"></a>

## FPhysScene_Chaos::ApplyWorldOffset

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 252 · prototype

```
void FPhysScene_Chaos::ApplyWorldOffset(FVector InOffset)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344909)

<a id="sym-1381205"></a>

## FPhysScene_Chaos::OnStartFrame

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 253 · prototype

```
float FPhysScene_Chaos::OnStartFrame(float InDeltaTime)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344910)

<a id="sym-1381206"></a>

## FPhysScene_Chaos::HandleExecCommands

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 255 · prototype

```
bool FPhysScene_Chaos::HandleExecCommands(const TCHAR * Cmd,FOutputDevice * Ar)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344911)

<a id="sym-1381207"></a>

## FPhysScene_Chaos::ListAwakeRigidBodies

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 256 · prototype

```
void FPhysScene_Chaos::ListAwakeRigidBodies(bool bIncludeKinematic)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344912)

<a id="sym-1381208"></a>

## FPhysScene_Chaos::GetNumAwakeBodies

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 257 · prototype

```
int32 FPhysScene_Chaos::GetNumAwakeBodies() const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344913)

<a id="sym-1381209"></a>

## FPhysScene_Chaos::StartAsync

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 261 · prototype

```
void FPhysScene_Chaos::StartAsync()
```

[Разбор связанной реализации](symbols-1345.md#sym-1344914)

<a id="sym-1381210"></a>

## FPhysScene_Chaos::HasAsyncScene

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 262 · prototype

```
bool FPhysScene_Chaos::HasAsyncScene() const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344915)

<a id="sym-1381211"></a>

## FPhysScene_Chaos::SetPhysXTreeRebuildRate

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 263 · prototype

```
void FPhysScene_Chaos::SetPhysXTreeRebuildRate(int32 RebuildRate)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344916)

<a id="sym-1381212"></a>

## FPhysScene_Chaos::EnsureCollisionTreeIsBuilt

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 264 · prototype

```
void FPhysScene_Chaos::EnsureCollisionTreeIsBuilt(UWorld * World)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344917)

<a id="sym-1381213"></a>

## FPhysScene_Chaos::KillVisualDebugger

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 265 · prototype

```
void FPhysScene_Chaos::KillVisualDebugger()
```

[Разбор связанной реализации](symbols-1345.md#sym-1344918)

<a id="sym-1381214"></a>

## FPhysScene_Chaos::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 267 · prototype

```
FPhysScene_Chaos::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnPhysScenePreTick,FPhysScene_Chaos *,float)
```

Явное объявление · строки 267–267

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPhysScenePreTick,FPhysScene_Chaos *,float). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1381215"></a>

## FPhysScene_Chaos::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 269 · prototype

```
FPhysScene_Chaos::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnPhysSceneStep,FPhysScene_Chaos *,float)
```

Явное объявление · строки 269–269

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPhysSceneStep,FPhysScene_Chaos *,float). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1381216"></a>

## FPhysScene_Chaos::ExecPxVis

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 272 · prototype

```
bool FPhysScene_Chaos::ExecPxVis(uint32 SceneType,const TCHAR * Cmd,FOutputDevice * Ar)
```

Реализация для этой записи пока не установлена.

<a id="sym-1381217"></a>

## FPhysScene_Chaos::ExecApexVis

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 273 · prototype

```
bool FPhysScene_Chaos::ExecApexVis(uint32 SceneType,const TCHAR * Cmd,FOutputDevice * Ar)
```

Реализация для этой записи пока не установлена.

<a id="sym-1381218"></a>

## FPhysScene_Chaos::DeferPhysicsStateCreation

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 277 · prototype

```
void FPhysScene_Chaos::DeferPhysicsStateCreation(UPrimitiveComponent * Component)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344891)

<a id="sym-1381219"></a>

## FPhysScene_Chaos::RemoveDeferredPhysicsStateCreation

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 278 · prototype

```
void FPhysScene_Chaos::RemoveDeferredPhysicsStateCreation(UPrimitiveComponent * Component)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344892)

<a id="sym-1381220"></a>

## FPhysScene_Chaos::ProcessDeferredCreatePhysicsState

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 279 · prototype

```
void FPhysScene_Chaos::ProcessDeferredCreatePhysicsState()
```

[Разбор связанной реализации](symbols-1345.md#sym-1344893)

<a id="sym-1381221"></a>

## FPhysScene_Chaos::SupportsAsyncPhysicsStateCreation

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 281 · prototype

```
bool FPhysScene_Chaos::SupportsAsyncPhysicsStateCreation()
```

[Разбор связанной реализации](symbols-1345.md#sym-1344895)

<a id="sym-1381222"></a>

## FPhysScene_Chaos::SupportsAsyncPhysicsStateDestruction

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 282 · prototype

```
bool FPhysScene_Chaos::SupportsAsyncPhysicsStateDestruction()
```

[Разбор связанной реализации](symbols-1345.md#sym-1344896)

<a id="sym-1381223"></a>

## FPhysScene_Chaos::GetOrCreateAsyncPhysicsStateJobQueue

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 283 · prototype

```
FPhysScene_AsyncPhysicsStateJobQueue & FPhysScene_Chaos::GetOrCreateAsyncPhysicsStateJobQueue()
```

[Разбор связанной реализации](symbols-1345.md#sym-1344897)

<a id="sym-1381224"></a>

## FPhysScene_Chaos::PushAsyncCreatePhysicsStateJob

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 284 · prototype

```
bool FPhysScene_Chaos::PushAsyncCreatePhysicsStateJob(IAsyncPhysicsStateProcessor * Processor)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344898)

<a id="sym-1381225"></a>

## FPhysScene_Chaos::PushAsyncDestroyPhysicsStateJob

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 285 · prototype

```
bool FPhysScene_Chaos::PushAsyncDestroyPhysicsStateJob(IAsyncPhysicsStateProcessor * Processor)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344899)

<a id="sym-1381226"></a>

## FPhysScene_Chaos::RemoveAsyncPhysicsStateJobs

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 286 · prototype

```
void FPhysScene_Chaos::RemoveAsyncPhysicsStateJobs(IAsyncPhysicsStateProcessor * Processor)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344900)

<a id="sym-1381227"></a>

## FPhysScene_Chaos::ProcessAsyncPhysicsStateJobs

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 287 · prototype

```
void FPhysScene_Chaos::ProcessAsyncPhysicsStateJobs(bool bWaitForCompletion=false)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344901)

<a id="sym-1381228"></a>

## FPhysScene_Chaos::HasAsyncPhysicsStateJobs

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 288 · prototype

```
bool FPhysScene_Chaos::HasAsyncPhysicsStateJobs() const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344902)

<a id="sym-1381229"></a>

## FPhysScene_Chaos::GetChaosEventRelay

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 290 · function

```
UChaosEventRelay * FPhysScene_Chaos::GetChaosEventRelay() const
```

Возвращает результат ChaosEventRelay.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 290–290

```
290 Возвращает ChaosEventRelay.Get()
```

<a id="sym-1381230"></a>

## FPhysScene_Chaos::GetStateFromReplicationCache

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 293 · prototype

```
const FRigidBodyState * FPhysScene_Chaos::GetStateFromReplicationCache(UPrimitiveComponent * RootComponent,int & ServerFrame)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344864)

Комментарий исходника

```
Get cached state for replication, if no state is cached RegisterForReplicationCache() is called
```

<a id="sym-1381231"></a>

## FPhysScene_Chaos::GetStateFromReplicationCache

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 296 · prototype

```
const FRigidBodyState * FPhysScene_Chaos::GetStateFromReplicationCache(Chaos::FPhysicsObjectHandle PhysicsObject,int & ServerFrame)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344865)

Комментарий исходника

```
Get cached state for replication, if no state is cached RegisterForReplicationCache() is called
```

<a id="sym-1381232"></a>

## FPhysScene_Chaos::RegisterForReplicationCache

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 299 · prototype

```
void FPhysScene_Chaos::RegisterForReplicationCache(UPrimitiveComponent * RootComponent)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344866)

Комментарий исходника

```
Register a component for physics replication state caching, the component will deregister automatically if cache is not accessed within timelimit set by CVar: np2.ReplicationCache.LingerForNSeconds
```

<a id="sym-1381233"></a>

## FPhysScene_Chaos::PopulateReplicationCache

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 302 · function

```
void FPhysScene_Chaos::PopulateReplicationCache(const int32 PhysicsStep)
```

AST · строки 302–302

```
302 Пустое тело функции.
```

<a id="sym-1381234"></a>

## FPhysScene_Chaos::GetPhysicsReplicationCache

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 305 · function

```
FPhysicsReplicationCache * FPhysScene_Chaos::GetPhysicsReplicationCache()
```

AST · строки 305–311

```
308 Вызывает CreatePhysicsReplicationCache()
310 Возвращает PhysicsReplicationCache.Get()
```

<a id="sym-1381235"></a>

## FPhysScene_Chaos::GetPhysicsReplicationQuantization

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 315 · function

```
FPhysicsReplicationQuantization * FPhysScene_Chaos::GetPhysicsReplicationQuantization()
```

AST · строки 315–319

```
317 Вызывает CreatePhysicsReplicationQuantization()
318 Возвращает PhysicsReplicationQuantization.Get()
```

<a id="sym-1381236"></a>

## FPhysScene_Chaos::CreatePhysicsReplicationQuantization

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 322 · prototype

```
void FPhysScene_Chaos::CreatePhysicsReplicationQuantization()
```

[Разбор связанной реализации](symbols-1345.md#sym-1344867)

Комментарий исходника

```
Create the quantization manager if one doesn't exist.
```

<a id="sym-1381237"></a>

## FPhysScene_Chaos::CreatePhysicsReplicationCache

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 329 · prototype

```
void FPhysScene_Chaos::CreatePhysicsReplicationCache()
```

[Разбор связанной реализации](symbols-1345.md#sym-1344868)

Комментарий исходника

```
Create the replication cache if one doesn't exist.
 @note The quantization manager is created first to keep its PostSolve sim
 callback registered ahead of the cache's. Sim callback execution order follows
 registration order. Reordering this can cause the cache to record pre snap
 state and break the rewind cache's bit equality with the wire grid.
```

<a id="sym-1381238"></a>

## FPhysScene_Chaos::FReplicationCacheData::FReplicationCacheData

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 335 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FPhysScene_Chaos::FReplicationCacheData::FReplicationCacheData()
```

Явное объявление · строки 335–335

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1381239"></a>

## FPhysScene_Chaos::FReplicationCacheData::FReplicationCacheData

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 336 · prototype

```
FPhysScene_Chaos::FReplicationCacheData::FReplicationCacheData(UPrimitiveComponent * InRootComponent,Chaos::FReal InAccessTime)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344863)

<a id="sym-1381240"></a>

## FPhysScene_Chaos::FReplicationCacheData::~FReplicationCacheData

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 337 · prototype

```
FPhysScene_Chaos::FReplicationCacheData::~FReplicationCacheData()
```

Явное объявление · строки 337–337

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1381241"></a>

## FPhysScene_Chaos::FReplicationCacheData::FReplicationCacheData

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 338 · prototype

```
FPhysScene_Chaos::FReplicationCacheData::FReplicationCacheData(const FReplicationCacheData &)
```

Явное объявление · строки 338–338

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1381242"></a>

## FPhysScene_Chaos::FReplicationCacheData::FReplicationCacheData

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 339 · prototype

```
FPhysScene_Chaos::FReplicationCacheData::FReplicationCacheData(FReplicationCacheData &&)
```

Явное объявление · строки 339–339

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1381243"></a>

## FPhysScene_Chaos::FReplicationCacheData::operator =

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 340 · prototype

```
FReplicationCacheData & FPhysScene_Chaos::FReplicationCacheData::operator =(const FReplicationCacheData &)
```

Явное объявление · строки 340–340

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1381244"></a>

## FPhysScene_Chaos::FReplicationCacheData::operator =

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 341 · prototype

```
FReplicationCacheData & FPhysScene_Chaos::FReplicationCacheData::operator =(FReplicationCacheData &&)
```

Явное объявление · строки 341–341

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1381245"></a>

## FPhysScene_Chaos::FReplicationCacheData::GetRootComponent

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 345 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS PRAGMA_DISABLE_DEPRECATION_WARNINGS UPrimitiveComponent * FPhysScene_Chaos::FReplicationCacheData::GetRootComponent()
```

Возвращает результат RootComponent.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 345–345

```
345 Возвращает RootComponent.Get()
```

<a id="sym-1381246"></a>

## FPhysScene_Chaos::FReplicationCacheData::GetState

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 346 · function

```
FRigidBodyState & FPhysScene_Chaos::FReplicationCacheData::GetState()
```

Границы Ctags · строки 346–346

```
346 Возвращает State
```

<a id="sym-1381247"></a>

## FPhysScene_Chaos::FReplicationCacheData::SetAccessTime

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 347 · function

```
void FPhysScene_Chaos::FReplicationCacheData::SetAccessTime(Chaos::FReal Time)
```

Выполняет присваивание AccessTime из Time. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 347–347

```
347 Записывает в AccessTime значение Time
```

<a id="sym-1381248"></a>

## FPhysScene_Chaos::FReplicationCacheData::GetAccessTime

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 348 · function

```
Chaos::FReal FPhysScene_Chaos::FReplicationCacheData::GetAccessTime()
```

AST · строки 348–348

```
348 Возвращает AccessTime
```

<a id="sym-1381249"></a>

## FPhysScene_Chaos::FReplicationCacheData::SetIsCached

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 349 · function

```
void FPhysScene_Chaos::FReplicationCacheData::SetIsCached(bool InIsCached)
```

Выполняет присваивание bValidStateCached из InIsCached. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 349–349

```
349 Записывает в bValidStateCached значение InIsCached
```

<a id="sym-1381250"></a>

## FPhysScene_Chaos::FReplicationCacheData::IsCached

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 350 · function

```
bool FPhysScene_Chaos::FReplicationCacheData::IsCached()
```

AST · строки 350–350

```
350 Возвращает bValidStateCached
```

<a id="sym-1381251"></a>

## FPhysScene_Chaos::FPrimitiveComponentReplicationCache::FPrimitiveComponentReplicationCache

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 366 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FPhysScene_Chaos::FPrimitiveComponentReplicationCache::FPrimitiveComponentReplicationCache()
```

Явное объявление · строки 366–366

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1381252"></a>

## FPhysScene_Chaos::FPrimitiveComponentReplicationCache::~FPrimitiveComponentReplicationCache

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 367 · prototype

```
FPhysScene_Chaos::FPrimitiveComponentReplicationCache::~FPrimitiveComponentReplicationCache()
```

Явное объявление · строки 367–367

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1381253"></a>

## FPhysScene_Chaos::FPrimitiveComponentReplicationCache::FPrimitiveComponentReplicationCache

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 368 · prototype

```
FPhysScene_Chaos::FPrimitiveComponentReplicationCache::FPrimitiveComponentReplicationCache(const FPrimitiveComponentReplicationCache &)
```

Явное объявление · строки 368–368

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1381254"></a>

## FPhysScene_Chaos::FPrimitiveComponentReplicationCache::FPrimitiveComponentReplicationCache

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 369 · prototype

```
FPhysScene_Chaos::FPrimitiveComponentReplicationCache::FPrimitiveComponentReplicationCache(FPrimitiveComponentReplicationCache &&)
```

Явное объявление · строки 369–369

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1381255"></a>

## FPhysScene_Chaos::FPrimitiveComponentReplicationCache::operator =

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 370 · prototype

```
FPrimitiveComponentReplicationCache & FPhysScene_Chaos::FPrimitiveComponentReplicationCache::operator =(const FPrimitiveComponentReplicationCache &)
```

Явное объявление · строки 370–370

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1381256"></a>

## FPhysScene_Chaos::FPrimitiveComponentReplicationCache::operator =

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 371 · prototype

```
FPrimitiveComponentReplicationCache & FPhysScene_Chaos::FPrimitiveComponentReplicationCache::operator =(FPrimitiveComponentReplicationCache &&)
```

Явное объявление · строки 371–371

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1381257"></a>

## FPhysScene_Chaos::FPrimitiveComponentReplicationCache::Reset

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 377 · function

```
void FPhysScene_Chaos::FPrimitiveComponentReplicationCache::Reset()
```

AST · строки 377–381

```
379 Записывает в ServerFrame значение 0
380 Вызывает Map.Reset()
```

<a id="sym-1381258"></a>

## FPhysScene_Chaos::operator ==

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 405 · function

```
bool FPhysScene_Chaos::operator ==(const FUniqueContactPairKey & Lhs,const FUniqueContactPairKey & Rhs)
```

AST · строки 405–408

```
407 Возвращает Lhs.Body0 == Rhs.Body0 && Lhs.Body1 == Rhs.Body1
```

<a id="sym-1381259"></a>

## FPhysScene_Chaos::GetTypeHash

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 410 · function

```
uint32 FPhysScene_Chaos::GetTypeHash(FUniqueContactPairKey const & P)
```

AST · строки 410–413

```
412 Возвращает (uint32)((PTRINT)P.Body0 ^ ((PTRINT)P.Body1 << 18))
```

<a id="sym-1381260"></a>

## FPhysScene_Chaos::GetPendingCollisionForContactPair

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 416 · prototype

```
FCollisionNotifyInfo & FPhysScene_Chaos::GetPendingCollisionForContactPair(const void * P0,const void * P1,Chaos::FReal SolverTime,bool & bNewEntry)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344851)

<a id="sym-1381261"></a>

## FPhysScene_Chaos::HandleEachCollisionEvent

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 424 · prototype

```
void FPhysScene_Chaos::HandleEachCollisionEvent(const TArray<int32> & CollisionIndices,IPhysicsProxyBase * PhysicsProxy0,UPrimitiveComponent * const Comp0,Chaos::FCollisionDataArray const & CollisionData,Chaos::FReal MinDeltaVelocityThreshold)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344852)

Комментарий исходника

```
Chaos Event Handlers
```

<a id="sym-1381262"></a>

## FPhysScene_Chaos::HandleGlobalCollisionEvent

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 425 · prototype

```
void FPhysScene_Chaos::HandleGlobalCollisionEvent(Chaos::FCollisionDataArray const & CollisionData)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344855)

<a id="sym-1381263"></a>

## FPhysScene_Chaos::HandleCollisionEvents

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 426 · prototype

```
void FPhysScene_Chaos::HandleCollisionEvents(const Chaos::FCollisionEventData & CollisionData)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344853)

<a id="sym-1381264"></a>

## FPhysScene_Chaos::DispatchPendingCollisionNotifies

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 427 · prototype

```
void FPhysScene_Chaos::DispatchPendingCollisionNotifies()
```

[Разбор связанной реализации](symbols-1345.md#sym-1344854)

<a id="sym-1381265"></a>

## FPhysScene_Chaos::HandleBreakingEvents

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 429 · prototype

```
void FPhysScene_Chaos::HandleBreakingEvents(const Chaos::FBreakingEventData & Event)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344856)

<a id="sym-1381266"></a>

## FPhysScene_Chaos::HandleRemovalEvents

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 430 · prototype

```
void FPhysScene_Chaos::HandleRemovalEvents(const Chaos::FRemovalEventData & Event)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344857)

<a id="sym-1381267"></a>

## FPhysScene_Chaos::HandleCrumblingEvents

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 431 · prototype

```
void FPhysScene_Chaos::HandleCrumblingEvents(const Chaos::FCrumblingEventData & Event)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344858)

<a id="sym-1381268"></a>

## FPhysScene_Chaos::HandleTrailingEvents

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 432 · prototype

```
void FPhysScene_Chaos::HandleTrailingEvents(const Chaos::FTrailingEventData & Event)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344859)

<a id="sym-1381269"></a>

## FPhysScene_Chaos::OnUpdateWorldPause

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 442 · prototype

```
void FPhysScene_Chaos::OnUpdateWorldPause()
```

[Разбор связанной реализации](symbols-1345.md#sym-1344860)

Комментарий исходника

```
Callback that checks the status of the world settings for this scene before pausing/unpausing its solver.
```

<a id="sym-1381270"></a>

## FPhysScene_Chaos::IsOwningWorldEditor

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 447 · prototype

```
bool FPhysScene_Chaos::IsOwningWorldEditor() const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344815)

<a id="sym-1381271"></a>

## FPhysScene_Chaos::OnSyncBodies

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 450 · prototype

```
void FPhysScene_Chaos::OnSyncBodies(Chaos::FPhysicsSolverBase * Solver)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344922)

<a id="sym-1381272"></a>

## FPhysScene_Chaos::EnableAsyncPhysicsTickCallback

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 452 · prototype

```
void FPhysScene_Chaos::EnableAsyncPhysicsTickCallback()
```

[Разбор связанной реализации](symbols-1345.md#sym-1344939)

<a id="sym-1381273"></a>

## FPhysScene_Chaos::AddSpringConstraint

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 473 · prototype

```
FPhysicsConstraintHandle FPhysScene_Chaos::AddSpringConstraint(const TArray<TPair<FPhysicsActorHandle,FPhysicsActorHandle>> & Constraint)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344930)

<a id="sym-1381274"></a>

## FPhysScene_Chaos::RemoveSpringConstraint

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 474 · prototype

```
void FPhysScene_Chaos::RemoveSpringConstraint(const FPhysicsConstraintHandle & Constraint)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344931)

<a id="sym-1381275"></a>

## FPhysScene_Chaos::UpdateKinematicsOnDeferredSkelMeshes

Source/Runtime/Engine/Public/Physics/Experimental/PhysScene_Chaos.h, строка 489 · prototype

```
void FPhysScene_Chaos::UpdateKinematicsOnDeferredSkelMeshes()
```

[Разбор связанной реализации](symbols-1345.md#sym-1344903)

Комментарий исходника

```
Process kinematic updates on any deferred skeletal meshes
```

<a id="sym-1381276"></a>

## UPhysicsThreadLibrary::AddForce

Source/Runtime/Engine/Public/Physics/Experimental/PhysicsThreadLibrary.h, строка 32 · function

```
void UPhysicsThreadLibrary::AddForce(FBodyInstanceAsyncPhysicsTickHandle Handle,FVector Force,bool bAccelChange=false)
```

AST · строки 32–45

```
34 Если (Handle)
36   Если (bAccelChange)
38     Вызывает Handle->AddForce(Force * Handle->M())
40   Иначе
42     Вызывает Handle->AddForce(Force)
```

<a id="sym-1381277"></a>

## FPhysicsUserData_Chaos::FPhysicsUserData_Chaos

Source/Runtime/Engine/Public/Physics/Experimental/PhysicsUserData_Chaos.h, строка 29 · function

```
FPhysicsUserData_Chaos::FPhysicsUserData_Chaos()
```

AST · строки 29–29

```
29 Инициализирует — : Type(EType::Invalid), Payload(nullptr)
29 Пустое тело функции.
```

<a id="sym-1381278"></a>

## FPhysicsUserData_Chaos::FPhysicsUserData_Chaos

Source/Runtime/Engine/Public/Physics/Experimental/PhysicsUserData_Chaos.h, строка 30 · function

```
FPhysicsUserData_Chaos::FPhysicsUserData_Chaos(FBodyInstance * InPayload)
```

AST · строки 30–30

```
30 Инициализирует — : Type(EType::BodyInstance), Payload(InPayload)
30 Пустое тело функции.
```

<a id="sym-1381279"></a>

## FPhysicsUserData_Chaos::FPhysicsUserData_Chaos

Source/Runtime/Engine/Public/Physics/Experimental/PhysicsUserData_Chaos.h, строка 31 · function

```
FPhysicsUserData_Chaos::FPhysicsUserData_Chaos(UPhysicalMaterial * InPayload)
```

AST · строки 31–31

```
31 Инициализирует — : Type(EType::PhysicalMaterial), Payload(InPayload)
31 Пустое тело функции.
```

<a id="sym-1381280"></a>

## FPhysicsUserData_Chaos::FPhysicsUserData_Chaos

Source/Runtime/Engine/Public/Physics/Experimental/PhysicsUserData_Chaos.h, строка 32 · function

```
FPhysicsUserData_Chaos::FPhysicsUserData_Chaos(FPhysScene * InPayload)
```

AST · строки 32–32

```
32 Инициализирует — : Type(EType::PhysScene), Payload(InPayload)
32 Пустое тело функции.
```

<a id="sym-1381281"></a>

## FPhysicsUserData_Chaos::FPhysicsUserData_Chaos

Source/Runtime/Engine/Public/Physics/Experimental/PhysicsUserData_Chaos.h, строка 33 · function

```
FPhysicsUserData_Chaos::FPhysicsUserData_Chaos(FConstraintInstanceBase * InPayload)
```

AST · строки 33–33

```
33 Инициализирует — : Type(EType::ConstraintInstanceBase), Payload(InPayload)
33 Пустое тело функции.
```

<a id="sym-1381282"></a>

## FPhysicsUserData_Chaos::Get

Source/Runtime/Engine/Public/Physics/Experimental/PhysicsUserData_Chaos.h, строка 35 · prototype

```
T * FPhysicsUserData_Chaos::Get(void * UserData)
```

[Разбор связанной реализации](symbols-1382.md#sym-1381284)

<a id="sym-1381283"></a>

## FPhysicsUserData_Chaos::Set

Source/Runtime/Engine/Public/Physics/Experimental/PhysicsUserData_Chaos.h, строка 36 · prototype

```
void FPhysicsUserData_Chaos::Set(void * UserData,T * InPayload)
```

Реализация для этой записи пока не установлена.

<a id="sym-1381284"></a>

## FPhysicsUserData_Chaos::Get

Source/Runtime/Engine/Public/Physics/Experimental/PhysicsUserData_Chaos.h, строка 52 · function

```
T * FPhysicsUserData_Chaos::Get(void * UserData)
```

AST · строки 52–56

```
54 Объявляет — FPhysicsUserData_Chaos* ChaosUserData = (FPhysicsUserData_Chaos*)UserData;
55 Возвращает UserData && ChaosUserData->Type == TType ? (T*)(ChaosUserData->Payload) : nullptr
```

<a id="sym-1381285"></a>

## FPhysicsUserData_Chaos::Get

Source/Runtime/Engine/Public/Physics/Experimental/PhysicsUserData_Chaos.h, строка 59 · function

```
FBodyInstance * FPhysicsUserData_Chaos::Get(void * UserData)
```

AST · строки 59–62

```
61 Возвращает Get<FBodyInstance, EType::BodyInstance>(UserData)
```

<a id="sym-1381286"></a>

## FPhysicsUserData_Chaos::Get

Source/Runtime/Engine/Public/Physics/Experimental/PhysicsUserData_Chaos.h, строка 64 · function

```
UPhysicalMaterial * FPhysicsUserData_Chaos::Get(void * UserData)
```

AST · строки 64–67

```
66 Возвращает Get<UPhysicalMaterial, EType::PhysicalMaterial>(UserData)
```

<a id="sym-1381287"></a>

## FPhysicsUserData_Chaos::Get

Source/Runtime/Engine/Public/Physics/Experimental/PhysicsUserData_Chaos.h, строка 69 · function

```
FPhysScene * FPhysicsUserData_Chaos::Get(void * UserData)
```

AST · строки 69–72

```
71 Возвращает Get<FPhysScene, EType::PhysScene>(UserData)
```

<a id="sym-1381288"></a>

## FPhysicsUserData_Chaos::Get

Source/Runtime/Engine/Public/Physics/Experimental/PhysicsUserData_Chaos.h, строка 74 · function

```
FConstraintInstanceBase * FPhysicsUserData_Chaos::Get(void * UserData)
```

AST · строки 74–77

```
76 Возвращает Get<FConstraintInstanceBase, EType::ConstraintInstanceBase>(UserData)
```

<a id="sym-1381289"></a>

## FGenericPhysicsInterface::RaycastTest

Source/Runtime/Engine/Public/Physics/GenericPhysicsInterface.h, строка 28 · prototype

```
bool FGenericPhysicsInterface::RaycastTest(const UWorld * World,const FVector Start,const FVector End,ECollisionChannel TraceChannel,const FCollisionQueryParams & Params,const FCollisionResponseParams & ResponseParams,const FCollisionObjectQueryParams & ObjectParams=FCollisionObjectQueryParams::DefaultObjectQueryParam)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319531)

Комментарий исходника

```
Trace a ray against the world and return if a blocking hit is found
```

<a id="sym-1381290"></a>

## FGenericPhysicsInterface::RaycastSingle

Source/Runtime/Engine/Public/Physics/GenericPhysicsInterface.h, строка 31 · prototype

```
bool FGenericPhysicsInterface::RaycastSingle(const UWorld * World,struct FHitResult & OutHit,const FVector Start,const FVector End,ECollisionChannel TraceChannel,const FCollisionQueryParams & Params,const FCollisionResponseParams & ResponseParams,const FCollisionObjectQueryParams & ObjectParams=FCollisionObjectQueryParams::DefaultObjectQueryParam)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319533)

Комментарий исходника

```
Trace a ray against the world and return the first blocking hit
```

<a id="sym-1381291"></a>

## FGenericPhysicsInterface::RaycastMulti

Source/Runtime/Engine/Public/Physics/GenericPhysicsInterface.h, строка 38 · prototype

```
bool FGenericPhysicsInterface::RaycastMulti(const UWorld * World,TArray<struct FHitResult> & OutHits,const FVector & Start,const FVector & End,ECollisionChannel TraceChannel,const FCollisionQueryParams & Params,const FCollisionResponseParams & ResponseParams,const FCollisionObjectQueryParams & ObjectParams=FCollisionObjectQueryParams::DefaultObjectQueryParam)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319535)

Комментарий исходника

```
Trace a ray against the world and return touching hits and then first blocking hit
 Results are sorted, so a blocking hit (if found) will be the last element of the array
 Only the single closest blocking result will be generated, no tests will be done after that
```

<a id="sym-1381292"></a>

## FGenericPhysicsInterface::GeomSweepTest

Source/Runtime/Engine/Public/Physics/GenericPhysicsInterface.h, строка 41 · prototype

```
bool FGenericPhysicsInterface::GeomSweepTest(const UWorld * World,const FCollisionShape & CollisionShape,const FQuat & Rot,FVector Start,FVector End,ECollisionChannel TraceChannel,const FCollisionQueryParams & Params,const FCollisionResponseParams & ResponseParams,const FCollisionObjectQueryParams & ObjectParams=FCollisionObjectQueryParams::DefaultObjectQueryParam)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319537)

Комментарий исходника

```
Function used for sweeping a supplied shape against the world as a test
```

<a id="sym-1381293"></a>

## FGenericPhysicsInterface::GeomSweepSingle

Source/Runtime/Engine/Public/Physics/GenericPhysicsInterface.h, строка 45 · prototype

```
bool FGenericPhysicsInterface::GeomSweepSingle(const UWorld * World,const GeomWrapper & InGeom,const FQuat & Rot,FHitResult & OutHit,FVector Start,FVector End,ECollisionChannel TraceChannel,const FCollisionQueryParams & Params,const FCollisionResponseParams & ResponseParams,const FCollisionObjectQueryParams & ObjectParams=FCollisionObjectQueryParams::DefaultObjectQueryParam)
```

Комментарий исходника

```
Function for sweeping a supplied shape against the world
```

<a id="sym-1381294"></a>

## FGenericPhysicsInterface::GeomSweepMulti

Source/Runtime/Engine/Public/Physics/GenericPhysicsInterface.h, строка 49 · prototype

```
bool FGenericPhysicsInterface::GeomSweepMulti(const UWorld * World,const GeomWrapper & InGeom,const FQuat & InGeomRot,TArray<FHitResult> & OutHits,FVector Start,FVector End,ECollisionChannel TraceChannel,const FCollisionQueryParams & Params,const FCollisionResponseParams & ResponseParams,const FCollisionObjectQueryParams & ObjectParams=FCollisionObjectQueryParams::DefaultObjectQueryParam)
```

Комментарий исходника

```
Sweep a supplied shape against the world and do not stop until the first blocking hit
```

<a id="sym-1381295"></a>

## FGenericPhysicsInterface::GeomOverlapMulti

Source/Runtime/Engine/Public/Physics/GenericPhysicsInterface.h, строка 53 · prototype

```
bool FGenericPhysicsInterface::GeomOverlapMulti(const UWorld * World,const GeomWrapper & InGeom,const FVector & InPosition,const FQuat & InRotation,TArray<FOverlapResult> & OutOverlaps,ECollisionChannel TraceChannel,const FCollisionQueryParams & Params,const FCollisionResponseParams & ResponseParams,const FCollisionObjectQueryParams & ObjectParams)
```

Комментарий исходника

```
Find overlapping shapes with a given shape
```

<a id="sym-1381296"></a>

## FGenericPhysicsInterface::GeomOverlapBlockingTest

Source/Runtime/Engine/Public/Physics/GenericPhysicsInterface.h, строка 56 · prototype

```
bool FGenericPhysicsInterface::GeomOverlapBlockingTest(const UWorld * World,const FCollisionShape & CollisionShape,const FVector & Pos,const FQuat & Rot,ECollisionChannel TraceChannel,const FCollisionQueryParams & Params,const FCollisionResponseParams & ResponseParams,const FCollisionObjectQueryParams & ObjectParams=FCollisionObjectQueryParams::DefaultObjectQueryParam)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319553)

Комментарий исходника

```
Function for testing overlaps between a supplied PxGeometry and the world. Returns true if at least one overlapping shape is blocking
```

<a id="sym-1381297"></a>

## FGenericPhysicsInterface::GeomOverlapAnyTest

Source/Runtime/Engine/Public/Physics/GenericPhysicsInterface.h, строка 59 · prototype

```
bool FGenericPhysicsInterface::GeomOverlapAnyTest(const UWorld * World,const FCollisionShape & CollisionShape,const FVector & Pos,const FQuat & Rot,ECollisionChannel TraceChannel,const FCollisionQueryParams & Params,const FCollisionResponseParams & ResponseParams,const FCollisionObjectQueryParams & ObjectParams=FCollisionObjectQueryParams::DefaultObjectQueryParam)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319555)

Комментарий исходника

```
Function for testing overlaps between a supplied PxGeometry and the world. Returns true if anything is overlapping (blocking or touching)
```

<a id="sym-1381298"></a>

## FGenericRaycastPhysicsInterfaceUsingSpatialAcceleration::RaycastTest

Source/Runtime/Engine/Public/Physics/GenericPhysicsInterface.h, строка 65 · prototype

```
bool FGenericRaycastPhysicsInterfaceUsingSpatialAcceleration::RaycastTest(const TAccel & Accel,const UWorld * World,const FVector Start,const FVector End,ECollisionChannel TraceChannel,const FCollisionQueryParams & Params,const FCollisionResponseParams & ResponseParams,const FCollisionObjectQueryParams & ObjectParams=FCollisionObjectQueryParams::DefaultObjectQueryParam)
```

Реализация для этой записи пока не установлена.

<a id="sym-1381299"></a>

## FGenericRaycastPhysicsInterfaceUsingSpatialAcceleration::RaycastSingle

Source/Runtime/Engine/Public/Physics/GenericPhysicsInterface.h, строка 66 · prototype

```
bool FGenericRaycastPhysicsInterfaceUsingSpatialAcceleration::RaycastSingle(const TAccel & Accel,const UWorld * World,struct FHitResult & OutHit,const FVector Start,const FVector End,ECollisionChannel TraceChannel,const FCollisionQueryParams & Params,const FCollisionResponseParams & ResponseParams,const FCollisionObjectQueryParams & ObjectParams=FCollisionObjectQueryParams::DefaultObjectQueryParam)
```

Реализация для этой записи пока не установлена.

<a id="sym-1381300"></a>

## FGenericRaycastPhysicsInterfaceUsingSpatialAcceleration::RaycastMulti

Source/Runtime/Engine/Public/Physics/GenericPhysicsInterface.h, строка 67 · prototype

```
bool FGenericRaycastPhysicsInterfaceUsingSpatialAcceleration::RaycastMulti(const TAccel & Accel,const UWorld * World,TArray<struct FHitResult> & OutHits,const FVector & Start,const FVector & End,ECollisionChannel TraceChannel,const FCollisionQueryParams & Params,const FCollisionResponseParams & ResponseParams,const FCollisionObjectQueryParams & ObjectParams=FCollisionObjectQueryParams::DefaultObjectQueryParam)
```

Реализация для этой записи пока не установлена.

<a id="sym-1381301"></a>

## FGenericGeomPhysicsInterfaceUsingSpatialAcceleration::GeomSweepTest

Source/Runtime/Engine/Public/Physics/GenericPhysicsInterface.h, строка 73 · prototype

```
bool FGenericGeomPhysicsInterfaceUsingSpatialAcceleration::GeomSweepTest(const TAccel & Accel,const UWorld * World,const TGeom & InGeom,const FQuat & Rot,FVector Start,FVector End,ECollisionChannel TraceChannel,const FCollisionQueryParams & Params,const FCollisionResponseParams & ResponseParams,const FCollisionObjectQueryParams & ObjectParams=FCollisionObjectQueryParams::DefaultObjectQueryParam)
```

Реализация для этой записи пока не установлена.

<a id="sym-1381302"></a>

## FGenericGeomPhysicsInterfaceUsingSpatialAcceleration::GeomSweepSingle

Source/Runtime/Engine/Public/Physics/GenericPhysicsInterface.h, строка 74 · prototype

```
bool FGenericGeomPhysicsInterfaceUsingSpatialAcceleration::GeomSweepSingle(const TAccel & Accel,const UWorld * World,const TGeom & InGeom,const FQuat & Rot,FHitResult & OutHit,FVector Start,FVector End,ECollisionChannel TraceChannel,const FCollisionQueryParams & Params,const FCollisionResponseParams & ResponseParams,const FCollisionObjectQueryParams & ObjectParams=FCollisionObjectQueryParams::DefaultObjectQueryParam)
```

Реализация для этой записи пока не установлена.

<a id="sym-1381303"></a>

## FGenericGeomPhysicsInterfaceUsingSpatialAcceleration::GeomSweepMulti

Source/Runtime/Engine/Public/Physics/GenericPhysicsInterface.h, строка 75 · prototype

```
bool FGenericGeomPhysicsInterfaceUsingSpatialAcceleration::GeomSweepMulti(const TAccel & Accel,const UWorld * World,const TGeom & InGeom,const FQuat & InGeomRot,TArray<FHitResult> & OutHits,FVector Start,FVector End,ECollisionChannel TraceChannel,const FCollisionQueryParams & Params,const FCollisionResponseParams & ResponseParams,const FCollisionObjectQueryParams & ObjectParams=FCollisionObjectQueryParams::DefaultObjectQueryParam)
```

Реализация для этой записи пока не установлена.

<a id="sym-1381304"></a>

## FGenericGeomPhysicsInterfaceUsingSpatialAcceleration::GeomOverlapMulti

Source/Runtime/Engine/Public/Physics/GenericPhysicsInterface.h, строка 76 · prototype

```
bool FGenericGeomPhysicsInterfaceUsingSpatialAcceleration::GeomOverlapMulti(const TAccel & Accel,const UWorld * World,const TGeom & InGeom,const FVector & InPosition,const FQuat & InRotation,TArray<FOverlapResult> & OutOverlaps,ECollisionChannel TraceChannel,const FCollisionQueryParams & Params,const FCollisionResponseParams & ResponseParams,const FCollisionObjectQueryParams & ObjectParams)
```

Реализация для этой записи пока не установлена.

<a id="sym-1381305"></a>

## FGenericGeomPhysicsInterfaceUsingSpatialAcceleration::GeomOverlapBlockingTest

Source/Runtime/Engine/Public/Physics/GenericPhysicsInterface.h, строка 77 · prototype

```
bool FGenericGeomPhysicsInterfaceUsingSpatialAcceleration::GeomOverlapBlockingTest(const TAccel & Accel,const UWorld * World,const TGeom & InGeom,const FVector & Pos,const FQuat & Rot,ECollisionChannel TraceChannel,const FCollisionQueryParams & Params,const FCollisionResponseParams & ResponseParams,const FCollisionObjectQueryParams & ObjectParams=FCollisionObjectQueryParams::DefaultObjectQueryParam)
```

Реализация для этой записи пока не установлена.

<a id="sym-1381306"></a>

## FGenericGeomPhysicsInterfaceUsingSpatialAcceleration::GeomOverlapAnyTest

Source/Runtime/Engine/Public/Physics/GenericPhysicsInterface.h, строка 78 · prototype

```
bool FGenericGeomPhysicsInterfaceUsingSpatialAcceleration::GeomOverlapAnyTest(const TAccel & Accel,const UWorld * World,const TGeom & InGeom,const FVector & Pos,const FQuat & Rot,ECollisionChannel TraceChannel,const FCollisionQueryParams & Params,const FCollisionResponseParams & ResponseParams,const FCollisionObjectQueryParams & ObjectParams=FCollisionObjectQueryParams::DefaultObjectQueryParam)
```

Реализация для этой записи пока не установлена.

<a id="sym-1381307"></a>

## FGenericPhysicsInterface::GeomSweepSingle

Source/Runtime/Engine/Public/Physics/GenericPhysicsInterface.h, строка 82 · prototype

```
bool FGenericPhysicsInterface::GeomSweepSingle(const UWorld * World,const FCollisionShape & InGeom,const FQuat & Rot,FHitResult & OutHit,FVector Start,FVector End,ECollisionChannel TraceChannel,const FCollisionQueryParams & Params,const FCollisionResponseParams & ResponseParams,const FCollisionObjectQueryParams & ObjectParams)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319540)

<a id="sym-1381308"></a>

## FGenericPhysicsInterface::GeomSweepSingle

Source/Runtime/Engine/Public/Physics/GenericPhysicsInterface.h, строка 85 · prototype

```
bool FGenericPhysicsInterface::GeomSweepSingle(const UWorld * World,const FPhysicsGeometry & InGeom,const FQuat & Rot,FHitResult & OutHit,FVector Start,FVector End,ECollisionChannel TraceChannel,const FCollisionQueryParams & Params,const FCollisionResponseParams & ResponseParams,const FCollisionObjectQueryParams & ObjectParams)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319541)

<a id="sym-1381309"></a>

## FGenericPhysicsInterface::GeomSweepMulti

Source/Runtime/Engine/Public/Physics/GenericPhysicsInterface.h, строка 88 · prototype

```
bool FGenericPhysicsInterface::GeomSweepMulti(const UWorld * World,const FCollisionShape & InGeom,const FQuat & InGeomRot,TArray<FHitResult> & OutHits,FVector Start,FVector End,ECollisionChannel TraceChannel,const FCollisionQueryParams & Params,const FCollisionResponseParams & ResponseParams,const FCollisionObjectQueryParams & ObjectParams)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319543)

<a id="sym-1381310"></a>

## FGenericPhysicsInterface::GeomSweepMulti

Source/Runtime/Engine/Public/Physics/GenericPhysicsInterface.h, строка 91 · prototype

```
bool FGenericPhysicsInterface::GeomSweepMulti(const UWorld * World,const FPhysicsGeometry & InGeom,const FQuat & InGeomRot,TArray<FHitResult> & OutHits,FVector Start,FVector End,ECollisionChannel TraceChannel,const FCollisionQueryParams & Params,const FCollisionResponseParams & ResponseParams,const FCollisionObjectQueryParams & ObjectParams)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319544)

<a id="sym-1381311"></a>

## FGenericPhysicsInterface::GeomOverlapMulti

Source/Runtime/Engine/Public/Physics/GenericPhysicsInterface.h, строка 94 · prototype

```
bool FGenericPhysicsInterface::GeomOverlapMulti(const UWorld * World,const FCollisionShape & InGeom,const FVector & InPosition,const FQuat & InRotation,TArray<FOverlapResult> & OutOverlaps,ECollisionChannel TraceChannel,const FCollisionQueryParams & Params,const FCollisionResponseParams & ResponseParams,const FCollisionObjectQueryParams & ObjectParams)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319558)

<a id="sym-1381312"></a>

## FGenericPhysicsInterface::GeomOverlapMulti

Source/Runtime/Engine/Public/Physics/GenericPhysicsInterface.h, строка 97 · prototype

```
bool FGenericPhysicsInterface::GeomOverlapMulti(const UWorld * World,const FPhysicsGeometry & InGeom,const FVector & InPosition,const FQuat & InRotation,TArray<FOverlapResult> & OutOverlaps,ECollisionChannel TraceChannel,const FCollisionQueryParams & Params,const FCollisionResponseParams & ResponseParams,const FCollisionObjectQueryParams & ObjectParams)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319559)

<a id="sym-1381313"></a>

## FGenericPhysicsInterface::GeomSweepSingle

Source/Runtime/Engine/Public/Physics/GenericPhysicsInterface.h, строка 100 · prototype

```
bool FGenericPhysicsInterface::GeomSweepSingle(const UWorld * World,const FPhysicsGeometryCollection & InGeom,const FQuat & Rot,FHitResult & OutHit,FVector Start,FVector End,ECollisionChannel TraceChannel,const FCollisionQueryParams & Params,const FCollisionResponseParams & ResponseParams,const FCollisionObjectQueryParams & ObjectParams)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319539)

<a id="sym-1381314"></a>

## FGenericPhysicsInterface::GeomSweepMulti

Source/Runtime/Engine/Public/Physics/GenericPhysicsInterface.h, строка 103 · prototype

```
bool FGenericPhysicsInterface::GeomSweepMulti(const UWorld * World,const FPhysicsGeometryCollection & InGeom,const FQuat & InGeomRot,TArray<FHitResult> & OutHits,FVector Start,FVector End,ECollisionChannel TraceChannel,const FCollisionQueryParams & Params,const FCollisionResponseParams & ResponseParams,const FCollisionObjectQueryParams & ObjectParams)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319542)

<a id="sym-1381315"></a>

## FGenericPhysicsInterface::GeomOverlapMulti

Source/Runtime/Engine/Public/Physics/GenericPhysicsInterface.h, строка 106 · prototype

```
bool FGenericPhysicsInterface::GeomOverlapMulti(const UWorld * World,const FPhysicsGeometryCollection & InGeom,const FVector & InPosition,const FQuat & InRotation,TArray<FOverlapResult> & OutOverlaps,ECollisionChannel TraceChannel,const FCollisionQueryParams & Params,const FCollisionResponseParams & ResponseParams,const FCollisionObjectQueryParams & ObjectParams)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319557)

<a id="sym-1381316"></a>

## Chaos::Private::FGenericPhysicsInterface_Internal::SpherecastMulti

Source/Runtime/Engine/Public/Physics/GenericPhysicsInterface.h, строка 120 · prototype

```
bool Chaos::Private::FGenericPhysicsInterface_Internal::SpherecastMulti(const UWorld * World,float QueryRadius,TArray<FHitResult> & OutHits,FVector Start,FVector End,ECollisionChannel TraceChannel,const FCollisionQueryParams & Params,const FCollisionResponseParams & ResponseParams,const FCollisionObjectQueryParams & ObjectParams=FCollisionObjectQueryParams::DefaultObjectQueryParam)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319563)

Комментарий исходника

```
INTERNAL USE ONLY
 Physics thread sphere query:
 Trace a sphere against the world and return touching hits and then first blocking hit
 Results are sorted, so a blocking hit (if found) will be the last element of the array
 Only the single closest blocking result will be generated, no tests will be done after that.
 Falls back to a raycast is the query radius is less than or equal to zero.
```

<a id="sym-1381317"></a>

## Chaos::Private::FGenericPhysicsInterface_Internal::GeomSweepMulti

Source/Runtime/Engine/Public/Physics/GenericPhysicsInterface.h, строка 131 · prototype

```
UE_EXPERIMENTAL (5.6,"Physics Thread sweep trace, might have API changes")bool Chaos::Private::FGenericPhysicsInterface_Internal::GeomSweepMulti(const UWorld * World,const FCollisionShape & InGeom,const FQuat & InGeomRot,TArray<FHitResult> & OutHits,const FVector & Start,const FVector & End,ECollisionChannel TraceChannel,const FCollisionQueryParams & Params,const FCollisionResponseParams & ResponseParams,const FCollisionObjectQueryParams & ObjectParams=FCollisionObjectQueryParams::DefaultObjectQueryParam)
```

Реализация для этой записи пока не установлена.

<a id="sym-1381318"></a>

## Chaos::Private::FGenericPhysicsInterface_Internal::RaycastMulti

Source/Runtime/Engine/Public/Physics/GenericPhysicsInterface.h, строка 141 · prototype

```
UE_EXPERIMENTAL (5.6,"Physics Thread raycast, might have API changes")bool Chaos::Private::FGenericPhysicsInterface_Internal::RaycastMulti(const UWorld * World,TArray<FHitResult> & OutHits,const FVector & Start,const FVector & End,ECollisionChannel TraceChannel,const FCollisionQueryParams & Params,const FCollisionResponseParams & ResponseParams,const FCollisionObjectQueryParams & ObjectParams=FCollisionObjectQueryParams::DefaultObjectQueryParam)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1489](symbols-1320.md#sym-1319564)

<a id="sym-1381319"></a>

## Chaos::Private::FQueryInterface_Internal::Overlap

Source/Runtime/Engine/Public/Physics/GenericPhysicsInterface.h, строка 147 · prototype

```
bool Chaos::Private::FQueryInterface_Internal::Overlap(const EQueryInfo InfoType,const EThreadQueryContext ThreadContext,const UWorld * World,const FOverlapQueryData & OverlapData,const FCommonQueryData & CommonData,TArray<FOverlapResult> & OutOverlaps)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319568)

<a id="sym-1381320"></a>

## Chaos::Private::FQueryInterface_Internal::RaycastTest

Source/Runtime/Engine/Public/Physics/GenericPhysicsInterface.h, строка 149 · prototype

```
bool Chaos::Private::FQueryInterface_Internal::RaycastTest(const EThreadQueryContext ThreadContext,const UWorld * World,const FRayQueryData & RayData,const FCommonQueryData & CommonData,FHitResult & OutHits)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319570)

<a id="sym-1381321"></a>

## Chaos::Private::FQueryInterface_Internal::RaycastSingle

Source/Runtime/Engine/Public/Physics/GenericPhysicsInterface.h, строка 150 · prototype

```
bool Chaos::Private::FQueryInterface_Internal::RaycastSingle(const EThreadQueryContext ThreadContext,const UWorld * World,const FRayQueryData & RayData,const FCommonQueryData & CommonData,FHitResult & OutHits)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319571)

<a id="sym-1381322"></a>

## Chaos::Private::FQueryInterface_Internal::RaycastMulti

Source/Runtime/Engine/Public/Physics/GenericPhysicsInterface.h, строка 151 · prototype

```
bool Chaos::Private::FQueryInterface_Internal::RaycastMulti(const EThreadQueryContext ThreadContext,const UWorld * World,const FRayQueryData & RayData,const FCommonQueryData & CommonData,TArray<FHitResult> & OutHits)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319572)

<a id="sym-1381323"></a>

## Chaos::Private::FQueryInterface_Internal::SweepTest

Source/Runtime/Engine/Public/Physics/GenericPhysicsInterface.h, строка 153 · prototype

```
bool Chaos::Private::FQueryInterface_Internal::SweepTest(const EThreadQueryContext ThreadContext,const UWorld * World,const FSweepQueryData & SweepData,const FCommonQueryData & CommonData,FHitResult & OutHits)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319574)

<a id="sym-1381324"></a>

## Chaos::Private::FQueryInterface_Internal::SweepSingle

Source/Runtime/Engine/Public/Physics/GenericPhysicsInterface.h, строка 154 · prototype

```
bool Chaos::Private::FQueryInterface_Internal::SweepSingle(const EThreadQueryContext ThreadContext,const UWorld * World,const FSweepQueryData & SweepData,const FCommonQueryData & CommonData,FHitResult & OutHits)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319575)

<a id="sym-1381325"></a>

## Chaos::Private::FQueryInterface_Internal::SweepMulti

Source/Runtime/Engine/Public/Physics/GenericPhysicsInterface.h, строка 155 · prototype

```
bool Chaos::Private::FQueryInterface_Internal::SweepMulti(const EThreadQueryContext ThreadContext,const UWorld * World,const FSweepQueryData & SweepData,const FCommonQueryData & CommonData,TArray<FHitResult> & OutHits)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319576)

<a id="sym-1381326"></a>

## Chaos::Private::FScopedIgnoreQueryHandler::FScopedIgnoreQueryHandler

Source/Runtime/Engine/Public/Physics/GenericPhysicsInterface.h, строка 162 · prototype

```
Chaos::Private::FScopedIgnoreQueryHandler::FScopedIgnoreQueryHandler(bool bIgnore)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319577)

<a id="sym-1381327"></a>

## Chaos::Private::FScopedIgnoreQueryHandler::~FScopedIgnoreQueryHandler

Source/Runtime/Engine/Public/Physics/GenericPhysicsInterface.h, строка 163 · prototype

```
Chaos::Private::FScopedIgnoreQueryHandler::~FScopedIgnoreQueryHandler()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319578)

<a id="sym-1381328"></a>

## ImmediatePhysics::MakeStaticActorSetup

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsAdapters.h, строка 20 · prototype

```
FActorSetup ImmediatePhysics::MakeStaticActorSetup(const FBodyInstance * InBodyInstance,const FTransform & InTransform)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344957)

Комментарий исходника

```
Make an ActorSetup from a BodyInstance
```

<a id="sym-1381329"></a>

## ImmediatePhysics::MakeKinematicActorSetup

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsAdapters.h, строка 23 · prototype

```
FActorSetup ImmediatePhysics::MakeKinematicActorSetup(const FBodyInstance * InBodyInstance,const FTransform & InTransform)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344958)

Комментарий исходника

```
Make an ActorSetup from a BodyInstance
```

<a id="sym-1381330"></a>

## ImmediatePhysics::MakeDynamicActorSetup

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsAdapters.h, строка 26 · prototype

```
FActorSetup ImmediatePhysics::MakeDynamicActorSetup(const FBodyInstance * InBodyInstance,const FTransform & InTransform)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344959)

Комментарий исходника

```
Make an ActorSetup from a BodyInstance
```

<a id="sym-1381331"></a>

## ImmediatePhysics::MakeActorSetup

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsAdapters.h, строка 29 · prototype

```
FActorSetup ImmediatePhysics::MakeActorSetup(EActorType InActorType,const FBodyInstance * InBodyInstance,const FTransform & InTransform)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344960)

Комментарий исходника

```
Make an ActorSetup from a BodyInstance
```

<a id="sym-1381332"></a>

## ImmediatePhysics::MakeJointSetup

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsAdapters.h, строка 32 · prototype

```
FJointSetup ImmediatePhysics::MakeJointSetup(const FConstraintInstance * InConstraintInstance,FActorHandle * InActor1,FActorHandle * InActor2)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344968)

Комментарий исходника

```
Make a JointSetup from a ConstraintInstance
```

<a id="sym-1381333"></a>

## ImmediatePhysics::UpdateJointSettingsFromConstraintProfile

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsAdapters.h, строка 35 · prototype

```
void ImmediatePhysics::UpdateJointSettingsFromConstraintProfile(const FConstraintProfileProperties & Profile,Chaos::FPBDJointSettings & JointSettings)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344967)

Комментарий исходника

```
Transfers parameters from a constraint profile into the joint settings
```

<a id="sym-1381334"></a>

## ImmediatePhysics::UpdateJointSettingsFromLinearConstraint

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsAdapters.h, строка 38 · prototype

```
void ImmediatePhysics::UpdateJointSettingsFromLinearConstraint(const FLinearConstraint & Constraint,Chaos::FPBDJointSettings & JointSettings)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344964)

Комментарий исходника

```
Extracts parameters from a constraint constraint into the joint settings
```

<a id="sym-1381335"></a>

## ImmediatePhysics::UpdateJointSettingsFromConeConstraint

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsAdapters.h, строка 41 · prototype

```
void ImmediatePhysics::UpdateJointSettingsFromConeConstraint(const FConeConstraint & Constraint,Chaos::FPBDJointSettings & JointSettings)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344965)

Комментарий исходника

```
Extracts parameters from a cone constraint into the joint settings
```

<a id="sym-1381336"></a>

## ImmediatePhysics::UpdateJointSettingsFromTwistConstraint

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsAdapters.h, строка 44 · prototype

```
void ImmediatePhysics::UpdateJointSettingsFromTwistConstraint(const FTwistConstraint & Constraint,Chaos::FPBDJointSettings & JointSettings)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344966)

Комментарий исходника

```
Extracts parameters from a twist constraint into the joint settings
```

<a id="sym-1381337"></a>

## ImmediatePhysics::UpdateJointSettingsFromLinearDriveConstraint

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsAdapters.h, строка 47 · prototype

```
void ImmediatePhysics::UpdateJointSettingsFromLinearDriveConstraint(const FLinearDriveConstraint & Constraint,Chaos::FPBDJointSettings & JointSettings)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344969)

Комментарий исходника

```
Extracts parameters from a linear drive constraint into the joint settings
```

<a id="sym-1381338"></a>

## ImmediatePhysics::UpdateJointSettingsFromAngularDriveConstraint

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsAdapters.h, строка 50 · prototype

```
void ImmediatePhysics::UpdateJointSettingsFromAngularDriveConstraint(const FAngularDriveConstraint & Constraint,Chaos::FPBDJointSettings & JointSettings)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344970)

Комментарий исходника

```
Extracts parameters from an angular drive constraint into the joint settings
```

<a id="sym-1381339"></a>

## ImmediatePhysics_Chaos::FActorSetup::FActorSetup

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsActorHandle_Chaos.h, строка 16 · prototype

```
ImmediatePhysics_Chaos::FActorSetup::FActorSetup()
```

[Разбор связанной реализации](symbols-1345.md#sym-1344971)

<a id="sym-1381340"></a>

## ImmediatePhysics_Chaos::FActorSetup::FActorSetup

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsActorHandle_Chaos.h, строка 17 · prototype

```
ImmediatePhysics_Chaos::FActorSetup::FActorSetup(FActorSetup && R)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344972)

<a id="sym-1381341"></a>

## ImmediatePhysics_Chaos::FActorSetup::~FActorSetup

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsActorHandle_Chaos.h, строка 18 · prototype

```
ImmediatePhysics_Chaos::FActorSetup::~FActorSetup()
```

[Разбор связанной реализации](symbols-1345.md#sym-1344973)

<a id="sym-1381342"></a>

## ImmediatePhysics_Chaos::FActorHandle::~FActorHandle

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsActorHandle_Chaos.h, строка 48 · prototype

```
ImmediatePhysics_Chaos::FActorHandle::~FActorHandle()
```

[Разбор связанной реализации](symbols-1345.md#sym-1344976)

<a id="sym-1381343"></a>

## ImmediatePhysics_Chaos::FActorHandle::SetName

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsActorHandle_Chaos.h, строка 50 · function

```
void ImmediatePhysics_Chaos::FActorHandle::SetName(const FName & InName)
```

Выполняет присваивание Name из InName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 50–50

```
50 Записывает в Name значение InName
```

<a id="sym-1381344"></a>

## ImmediatePhysics_Chaos::FActorHandle::GetName

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsActorHandle_Chaos.h, строка 51 · function

```
const FName & ImmediatePhysics_Chaos::FActorHandle::GetName() const
```

Границы Ctags · строки 51–51

```
51 Возвращает Name
```

<a id="sym-1381345"></a>

## ImmediatePhysics_Chaos::FActorHandle::GetEnabled

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsActorHandle_Chaos.h, строка 53 · prototype

```
bool ImmediatePhysics_Chaos::FActorHandle::GetEnabled() const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344980)

<a id="sym-1381346"></a>

## ImmediatePhysics_Chaos::FActorHandle::SetEnabled

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsActorHandle_Chaos.h, строка 59 · prototype

```
void ImmediatePhysics_Chaos::FActorHandle::SetEnabled(bool bEnabled)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344981)

Комментарий исходника

```
Note that this will not update the colliding pairs in the simulation, so better to change the kinematic
state there.
```

<a id="sym-1381347"></a>

## ImmediatePhysics_Chaos::FActorHandle::GetHasCollision

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsActorHandle_Chaos.h, строка 61 · prototype

```
bool ImmediatePhysics_Chaos::FActorHandle::GetHasCollision() const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344982)

<a id="sym-1381348"></a>

## ImmediatePhysics_Chaos::FActorHandle::SetHasCollision

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsActorHandle_Chaos.h, строка 67 · prototype

```
void ImmediatePhysics_Chaos::FActorHandle::SetHasCollision(bool bHasCollision)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344983)

Комментарий исходника

```
Note that this will not update the colliding pairs in the simulation, so better to change the kinematic
state there.
```

<a id="sym-1381349"></a>

## ImmediatePhysics_Chaos::FActorHandle::InitWorldTransform

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsActorHandle_Chaos.h, строка 73 · prototype

```
void ImmediatePhysics_Chaos::FActorHandle::InitWorldTransform(const FTransform & WorldTM)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344984)

Комментарий исходника

```
Sets the world transform, zeroes velocity, etc. This also initialises the bounds, which may be
important since otherwise they would only get updated if the object actually moves.
```

<a id="sym-1381350"></a>

## ImmediatePhysics_Chaos::FActorHandle::SetWorldTransform

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsActorHandle_Chaos.h, строка 76 · prototype

```
void ImmediatePhysics_Chaos::FActorHandle::SetWorldTransform(const FTransform & WorldTM)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344985)

Комментарий исходника

```
Sets the world transform, maintains velocity etc.
```

<a id="sym-1381351"></a>

## ImmediatePhysics_Chaos::FActorHandle::SetIsKinematic

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsActorHandle_Chaos.h, строка 87 · prototype

```
bool ImmediatePhysics_Chaos::FActorHandle::SetIsKinematic(bool bKinematic)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344986)

Комментарий исходника

```
Normally used to modify a EParticleType::Rigid between kinematic and dynamic. Returns true if that 
was possible (even if nothing changed). Returns false if it fails - e.g. because there was no current 
ParticleHandle, or if the particle type was not EParticleType::Rigid (unless the current type was
EParticleType::Kinematic and bKinematic was true)

Note that this will not update the colliding pairs in the simulation, so better to change the kinematic
state there.
```

<a id="sym-1381352"></a>

## ImmediatePhysics_Chaos::FActorHandle::GetIsKinematic

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsActorHandle_Chaos.h, строка 90 · prototype

```
bool ImmediatePhysics_Chaos::FActorHandle::GetIsKinematic() const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344987)

Комментарий исходника

```
Is the actor kinematic
```

<a id="sym-1381353"></a>

## ImmediatePhysics_Chaos::FActorHandle::GetKinematicTarget

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsActorHandle_Chaos.h, строка 93 · prototype

```
const FKinematicTarget & ImmediatePhysics_Chaos::FActorHandle::GetKinematicTarget() const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344988)

Комментарий исходника

```
Gets the kinematic target (next transform) for the actor if one is set (check HasKinematicTarget() to see if a target is available)
```

<a id="sym-1381354"></a>

## ImmediatePhysics_Chaos::FActorHandle::SetKinematicTarget

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsActorHandle_Chaos.h, строка 96 · prototype

```
void ImmediatePhysics_Chaos::FActorHandle::SetKinematicTarget(const FTransform & WorldTM)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344990)

Комментарий исходника

```
Sets the kinematic target. This will affect velocities as expected
```

<a id="sym-1381355"></a>

## ImmediatePhysics_Chaos::FActorHandle::HasKinematicTarget

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsActorHandle_Chaos.h, строка 99 · prototype

```
bool ImmediatePhysics_Chaos::FActorHandle::HasKinematicTarget() const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344991)

Комментарий исходника

```
Does this actor have a kinematic target (next kinematic transform to be applied)
```

<a id="sym-1381356"></a>

## ImmediatePhysics_Chaos::FActorHandle::IsGravityEnabled

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsActorHandle_Chaos.h, строка 102 · prototype

```
bool ImmediatePhysics_Chaos::FActorHandle::IsGravityEnabled() const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344996)

Комментарий исходника

```
Returns true if the world gravity applies to this actor
```

<a id="sym-1381357"></a>

## ImmediatePhysics_Chaos::FActorHandle::GetUpdateKinematicFromSimulation

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsActorHandle_Chaos.h, строка 105 · prototype

```
bool ImmediatePhysics_Chaos::FActorHandle::GetUpdateKinematicFromSimulation() const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344995)

Комментарий исходника

```
Returns true if the output transform is set to the final body transform when it is kinematic. Will return false if the body is not a rigid.
```

<a id="sym-1381358"></a>

## ImmediatePhysics_Chaos::FActorHandle::SetUpdateKinematicFromSimulation

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsActorHandle_Chaos.h, строка 108 · prototype

```
void ImmediatePhysics_Chaos::FActorHandle::SetUpdateKinematicFromSimulation(bool bUpdateKinematicFromSimulation)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344994)

Комментарий исходника

```
Sets whether or not the output transform is set to the final body transform when it is kinematic.
```

<a id="sym-1381359"></a>

## ImmediatePhysics_Chaos::FActorHandle::CouldBeDynamic

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsActorHandle_Chaos.h, строка 111 · prototype

```
bool ImmediatePhysics_Chaos::FActorHandle::CouldBeDynamic() const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344993)

Комментарий исходника

```
Returns true the body is or could be dynamic (i.e. currently simulated, or a rigid body that is currently kinematic)
```

<a id="sym-1381360"></a>

## ImmediatePhysics_Chaos::FActorHandle::SetGravityEnabled

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsActorHandle_Chaos.h, строка 114 · prototype

```
void ImmediatePhysics_Chaos::FActorHandle::SetGravityEnabled(bool bEnable)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344997)

Комментарий исходника

```
Sets whether world gravity should apply to this actor, assuming it is dynamic
```

<a id="sym-1381361"></a>

## ImmediatePhysics_Chaos::FActorHandle::IsSimulated

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsActorHandle_Chaos.h, строка 117 · prototype

```
bool ImmediatePhysics_Chaos::FActorHandle::IsSimulated() const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344992)

Комментарий исходника

```
Whether the body is simulating
```

<a id="sym-1381362"></a>

## ImmediatePhysics_Chaos::FActorHandle::GetWorldTransform

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsActorHandle_Chaos.h, строка 120 · prototype

```
FTransform ImmediatePhysics_Chaos::FActorHandle::GetWorldTransform() const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344998)

Комментарий исходника

```
Get the world transform
```

<a id="sym-1381363"></a>

## ImmediatePhysics_Chaos::FActorHandle::SetLinearVelocity

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsActorHandle_Chaos.h, строка 123 · prototype

```
void ImmediatePhysics_Chaos::FActorHandle::SetLinearVelocity(const FVector & NewLinearVelocity)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344999)

Комментарий исходника

```
Set the linear velocity
```

<a id="sym-1381364"></a>

## ImmediatePhysics_Chaos::FActorHandle::GetLinearVelocity

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsActorHandle_Chaos.h, строка 126 · prototype

```
FVector ImmediatePhysics_Chaos::FActorHandle::GetLinearVelocity() const
```

[Разбор связанной реализации](symbols-1345.md#sym-1345000)

Комментарий исходника

```
Get the linear velocity
```

<a id="sym-1381365"></a>

## ImmediatePhysics_Chaos::FActorHandle::SetAngularVelocity

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsActorHandle_Chaos.h, строка 129 · prototype

```
void ImmediatePhysics_Chaos::FActorHandle::SetAngularVelocity(const FVector & NewAngularVelocity)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345001)

Комментарий исходника

```
Set the angular velocity
```

<a id="sym-1381366"></a>

## ImmediatePhysics_Chaos::FActorHandle::GetAngularVelocity

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsActorHandle_Chaos.h, строка 132 · prototype

```
FVector ImmediatePhysics_Chaos::FActorHandle::GetAngularVelocity() const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345002)

Комментарий исходника

```
Get the angular velocity
```

<a id="sym-1381367"></a>

## ImmediatePhysics_Chaos::FActorHandle::AddForce

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsActorHandle_Chaos.h, строка 135 · prototype

```
void ImmediatePhysics_Chaos::FActorHandle::AddForce(const FVector & Force)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345003)

Комментарий исходника

```
Adds a force at the centre of mass
```

<a id="sym-1381368"></a>

## ImmediatePhysics_Chaos::FActorHandle::AddForce

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsActorHandle_Chaos.h, строка 138 · prototype

```
void ImmediatePhysics_Chaos::FActorHandle::AddForce(const FVector & Linear,EForceType ForceType)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345005)

Комментарий исходника

```
Adds a "linear push" at the centre of mass, which can be a force, acceleration, impulse or velocity change
```

<a id="sym-1381369"></a>

## ImmediatePhysics_Chaos::FActorHandle::AddForceAtLocation

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsActorHandle_Chaos.h, строка 141 · prototype

```
void ImmediatePhysics_Chaos::FActorHandle::AddForceAtLocation(const FVector & Linear,const FVector & Location,EForceType ForceType)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345007)

Комментарий исходника

```
Adds a "linear push" at the specified world location, which can be a force, acceleration, impulse or velocity change
```

<a id="sym-1381370"></a>

## ImmediatePhysics_Chaos::FActorHandle::AddImpulseAtLocation

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsActorHandle_Chaos.h, строка 144 · prototype

```
void ImmediatePhysics_Chaos::FActorHandle::AddImpulseAtLocation(FVector Impulse,FVector Location)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345010)

Комментарий исходника

```
Adds a linear impulse at the specified world location
```

<a id="sym-1381371"></a>

## ImmediatePhysics_Chaos::FActorHandle::AddTorque

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsActorHandle_Chaos.h, строка 147 · prototype

```
void ImmediatePhysics_Chaos::FActorHandle::AddTorque(const FVector & Torque)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345004)

Комментарий исходника

```
Adds a torque to the body
```

<a id="sym-1381372"></a>

## ImmediatePhysics_Chaos::FActorHandle::AddTorque

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsActorHandle_Chaos.h, строка 150 · prototype

```
void ImmediatePhysics_Chaos::FActorHandle::AddTorque(const FVector & Angular,EForceType ForceType)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345008)

Комментарий исходника

```
Adds a "rotation push" to the body, which can be an angular force, acceleration, impulse or velocity change
```

<a id="sym-1381373"></a>

## ImmediatePhysics_Chaos::FActorHandle::AddRadialForce

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsActorHandle_Chaos.h, строка 153 · prototype

```
void ImmediatePhysics_Chaos::FActorHandle::AddRadialForce(const FVector & Origin,FReal Strength,FReal Radius,ERadialImpulseFalloff Falloff,EForceType ForceType)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345009)

Комментарий исходника

```
Adds a "linear push" (depending on the ForceType) to the centre of mass of the body that is directed away from, and decays with distance from (up to Radius), Origin
```

<a id="sym-1381374"></a>

## ImmediatePhysics_Chaos::FActorHandle::SetLinearDamping

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsActorHandle_Chaos.h, строка 156 · prototype

```
void ImmediatePhysics_Chaos::FActorHandle::SetLinearDamping(FReal NewLinearDamping)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345011)

Комментарий исходника

```
Set the linear damping
```

<a id="sym-1381375"></a>

## ImmediatePhysics_Chaos::FActorHandle::GetLinearDamping

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsActorHandle_Chaos.h, строка 159 · prototype

```
FReal ImmediatePhysics_Chaos::FActorHandle::GetLinearDamping() const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345012)

Комментарий исходника

```
Get the linear damping
```

<a id="sym-1381376"></a>

## ImmediatePhysics_Chaos::FActorHandle::SetAngularDamping

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsActorHandle_Chaos.h, строка 162 · prototype

```
void ImmediatePhysics_Chaos::FActorHandle::SetAngularDamping(FReal NewAngularDamping)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345013)

Комментарий исходника

```
Set the angular damping
```

<a id="sym-1381377"></a>

## ImmediatePhysics_Chaos::FActorHandle::GetAngularDamping

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsActorHandle_Chaos.h, строка 165 · prototype

```
FReal ImmediatePhysics_Chaos::FActorHandle::GetAngularDamping() const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345014)

Комментарий исходника

```
Get the angular damping
```

<a id="sym-1381378"></a>

## ImmediatePhysics_Chaos::FActorHandle::SetMaxLinearVelocitySquared

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsActorHandle_Chaos.h, строка 168 · prototype

```
void ImmediatePhysics_Chaos::FActorHandle::SetMaxLinearVelocitySquared(FReal NewMaxLinearVelocitySquared)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345015)

Комментарий исходника

```
Set the max linear velocity squared
```

<a id="sym-1381379"></a>

## ImmediatePhysics_Chaos::FActorHandle::GetMaxLinearVelocitySquared

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsActorHandle_Chaos.h, строка 171 · prototype

```
FReal ImmediatePhysics_Chaos::FActorHandle::GetMaxLinearVelocitySquared() const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345016)

Комментарий исходника

```
Get the max linear velocity squared
```

<a id="sym-1381380"></a>

## ImmediatePhysics_Chaos::FActorHandle::SetMaxAngularVelocitySquared

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsActorHandle_Chaos.h, строка 174 · prototype

```
void ImmediatePhysics_Chaos::FActorHandle::SetMaxAngularVelocitySquared(FReal NewMaxAngularVelocitySquared)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345017)

Комментарий исходника

```
Set the max angular velocity squared
```

<a id="sym-1381381"></a>

## ImmediatePhysics_Chaos::FActorHandle::GetMaxAngularVelocitySquared

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsActorHandle_Chaos.h, строка 177 · prototype

```
FReal ImmediatePhysics_Chaos::FActorHandle::GetMaxAngularVelocitySquared() const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345018)

Комментарий исходника

```
Get the max angular velocity squared
```

<a id="sym-1381382"></a>

## ImmediatePhysics_Chaos::FActorHandle::SetInverseMass

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsActorHandle_Chaos.h, строка 180 · prototype

```
void ImmediatePhysics_Chaos::FActorHandle::SetInverseMass(FReal NewInverseMass)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345019)

Комментарий исходника

```
Set the inverse mass. 0 indicates kinematic object
```

<a id="sym-1381383"></a>

## ImmediatePhysics_Chaos::FActorHandle::GetInverseMass

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsActorHandle_Chaos.h, строка 183 · prototype

```
FReal ImmediatePhysics_Chaos::FActorHandle::GetInverseMass() const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345020)

Комментарий исходника

```
Get the inverse mass.
```

<a id="sym-1381384"></a>

## ImmediatePhysics_Chaos::FActorHandle::GetMass

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsActorHandle_Chaos.h, строка 184 · prototype

```
FReal ImmediatePhysics_Chaos::FActorHandle::GetMass() const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345021)

<a id="sym-1381385"></a>

## ImmediatePhysics_Chaos::FActorHandle::SetInverseInertia

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsActorHandle_Chaos.h, строка 187 · prototype

```
void ImmediatePhysics_Chaos::FActorHandle::SetInverseInertia(const FVector & NewInverseInertia)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345022)

Комментарий исходника

```
Set the inverse inertia. Mass-space inverse inertia diagonal vector
```

<a id="sym-1381386"></a>

## ImmediatePhysics_Chaos::FActorHandle::GetInverseInertia

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsActorHandle_Chaos.h, строка 190 · prototype

```
FVector ImmediatePhysics_Chaos::FActorHandle::GetInverseInertia() const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345023)

Комментарий исходника

```
Get the inverse inertia. Mass-space inverse inertia diagonal vector
```

<a id="sym-1381387"></a>

## ImmediatePhysics_Chaos::FActorHandle::GetInertia

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsActorHandle_Chaos.h, строка 191 · prototype

```
FVector ImmediatePhysics_Chaos::FActorHandle::GetInertia() const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345024)

<a id="sym-1381388"></a>

## ImmediatePhysics_Chaos::FActorHandle::SetMaxDepenetrationVelocity

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsActorHandle_Chaos.h, строка 194 · prototype

```
void ImmediatePhysics_Chaos::FActorHandle::SetMaxDepenetrationVelocity(FReal NewMaxDepenetrationVelocity)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345025)

Комментарий исходника

```
Set the max depenetration velocity
```

<a id="sym-1381389"></a>

## ImmediatePhysics_Chaos::FActorHandle::GetMaxDepenetrationVelocity

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsActorHandle_Chaos.h, строка 197 · prototype

```
FReal ImmediatePhysics_Chaos::FActorHandle::GetMaxDepenetrationVelocity() const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345026)

Комментарий исходника

```
Get the max depenetration velocity
```

<a id="sym-1381390"></a>

## ImmediatePhysics_Chaos::FActorHandle::SetMaxContactImpulse

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsActorHandle_Chaos.h, строка 200 · prototype

```
void ImmediatePhysics_Chaos::FActorHandle::SetMaxContactImpulse(FReal NewMaxContactImpulse)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345027)

Комментарий исходника

```
Set the max contact impulse
```

<a id="sym-1381391"></a>

## ImmediatePhysics_Chaos::FActorHandle::GetMaxContactImpulse

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsActorHandle_Chaos.h, строка 203 · prototype

```
FReal ImmediatePhysics_Chaos::FActorHandle::GetMaxContactImpulse() const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345028)

Комментарий исходника

```
Get the max contact impulse
```

<a id="sym-1381392"></a>

## ImmediatePhysics_Chaos::FActorHandle::GetLocalCoMTransform

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsActorHandle_Chaos.h, строка 206 · prototype

```
FTransform ImmediatePhysics_Chaos::FActorHandle::GetLocalCoMTransform() const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345029)

Комментарий исходника

```
Get the actor-space centre of mass offset
```

<a id="sym-1381393"></a>

## ImmediatePhysics_Chaos::FActorHandle::GetLocalCoMLocation

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsActorHandle_Chaos.h, строка 209 · prototype

```
FVector ImmediatePhysics_Chaos::FActorHandle::GetLocalCoMLocation() const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345030)

Комментарий исходника

```
Get the actor-space centre of mass offset (location only)
```

<a id="sym-1381394"></a>

## ImmediatePhysics_Chaos::FActorHandle::SetCCDEnabled

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsActorHandle_Chaos.h, строка 212 · prototype

```
void ImmediatePhysics_Chaos::FActorHandle::SetCCDEnabled(bool bEnable)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345031)

Комментарий исходника

```
Enable/disable CCD
```

<a id="sym-1381395"></a>

## ImmediatePhysics_Chaos::FActorHandle::GetCCDEnabled

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsActorHandle_Chaos.h, строка 215 · prototype

```
bool ImmediatePhysics_Chaos::FActorHandle::GetCCDEnabled() const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345032)

Комментарий исходника

```
returns whether CCD is enabled for the particle
```

<a id="sym-1381396"></a>

## ImmediatePhysics_Chaos::FActorHandle::GetParticle

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsActorHandle_Chaos.h, строка 217 · prototype

```
Chaos::FGeometryParticleHandle * ImmediatePhysics_Chaos::FActorHandle::GetParticle()
```

[Разбор связанной реализации](symbols-1345.md#sym-1344978)

<a id="sym-1381397"></a>

## ImmediatePhysics_Chaos::FActorHandle::GetParticle

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsActorHandle_Chaos.h, строка 218 · prototype

```
const Chaos::FGeometryParticleHandle * ImmediatePhysics_Chaos::FActorHandle::GetParticle() const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344979)

<a id="sym-1381398"></a>

## ImmediatePhysics_Chaos::FActorHandle::GetLevel

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsActorHandle_Chaos.h, строка 220 · prototype

```
int32 ImmediatePhysics_Chaos::FActorHandle::GetLevel() const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345033)

<a id="sym-1381399"></a>

## ImmediatePhysics_Chaos::FActorHandle::SetLevel

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsActorHandle_Chaos.h, строка 221 · prototype

```
void ImmediatePhysics_Chaos::FActorHandle::SetLevel(int32 InLevel)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345034)

<a id="sym-1381400"></a>

## ImmediatePhysics_Chaos::FActorHandle::GetKinematicTarget

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsActorHandle_Chaos.h, строка 224 · prototype

```
FKinematicTarget & ImmediatePhysics_Chaos::FActorHandle::GetKinematicTarget()
```

[Разбор связанной реализации](symbols-1345.md#sym-1344989)

<a id="sym-1381401"></a>

## ImmediatePhysics_Chaos::FActorHandle::CreateParticleHandle

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsActorHandle_Chaos.h, строка 226 · prototype

```
void ImmediatePhysics_Chaos::FActorHandle::CreateParticleHandle(FActorSetup && ActorSetup)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344974)

<a id="sym-1381402"></a>

## ImmediatePhysics_Chaos::FActorHandle::FActorHandle

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsActorHandle_Chaos.h, строка 232 · prototype

```
ImmediatePhysics_Chaos::FActorHandle::FActorHandle(Chaos::FPBDRigidsSOAs & InParticles,Chaos::TArrayCollectionArray<Chaos::FVec3> & InParticlePrevXs,Chaos::TArrayCollectionArray<Chaos::FRotation3> & InParticlePrevRs,FActorSetup && ActorSetup)
```

[Разбор связанной реализации](symbols-1345.md#sym-1344975)

<a id="sym-1381403"></a>

## ImmediatePhysics_Chaos::FActorHandle::Handle

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsActorHandle_Chaos.h, строка 239 · prototype

```
Chaos::FGenericParticleHandle ImmediatePhysics_Chaos::FActorHandle::Handle() const
```

[Разбор связанной реализации](symbols-1345.md#sym-1344977)

<a id="sym-1381404"></a>

## ImmediatePhysics_Chaos::FJointSetup::FJointSetup

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsJointHandle_Chaos.h, строка 18 · function

```
ImmediatePhysics_Chaos::FJointSetup::FJointSetup()
```

AST · строки 18–23

```
19 Инициализирует — : ConstraintSettings() , Actor1(nullptr) , Actor2(nullptr)
22 Пустое тело функции.
```

<a id="sym-1381405"></a>

## ImmediatePhysics_Chaos::FJointSetup::FJointSetup

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsJointHandle_Chaos.h, строка 25 · function

```
ImmediatePhysics_Chaos::FJointSetup::FJointSetup(const Chaos::FPBDJointSettings & InConstraintSettings,FActorHandle * InActor1,FActorHandle * InActor2)
```

AST · строки 25–30

```
26 Инициализирует — : ConstraintSettings(InConstraintSettings) , Actor1(InActor1) , Actor2(InActor2)
29 Пустое тело функции.
```

<a id="sym-1381406"></a>

## ImmediatePhysics_Chaos::FJointHandle::FJointHandle

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsJointHandle_Chaos.h, строка 47 · prototype

```
ImmediatePhysics_Chaos::FJointHandle::FJointHandle(FChaosConstraintContainer * InConstraints,FConstraintInstance * ConstraintInstance,FActorHandle * InActor1,FActorHandle * InActor2)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345036)

<a id="sym-1381407"></a>

## ImmediatePhysics_Chaos::FJointHandle::FJointHandle

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsJointHandle_Chaos.h, строка 50 · prototype

```
ImmediatePhysics_Chaos::FJointHandle::FJointHandle(FChaosConstraintContainer * InConstraints,const Chaos::FPBDJointSettings & ConstraintSettings,FActorHandle * InActor1,FActorHandle * InActor2)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345037)

<a id="sym-1381408"></a>

## ImmediatePhysics_Chaos::FJointHandle::FJointHandle

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsJointHandle_Chaos.h, строка 52 · prototype

```
ImmediatePhysics_Chaos::FJointHandle::FJointHandle(FChaosConstraintContainer * InConstraints,const FJointSetup & JointSetup)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345038)

<a id="sym-1381409"></a>

## ImmediatePhysics_Chaos::FJointHandle::~FJointHandle

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsJointHandle_Chaos.h, строка 53 · prototype

```
ImmediatePhysics_Chaos::FJointHandle::~FJointHandle()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345040)

<a id="sym-1381410"></a>

## ImmediatePhysics_Chaos::FJointHandle::GetConstraint

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsJointHandle_Chaos.h, строка 55 · prototype

```
FChaosConstraintHandle * ImmediatePhysics_Chaos::FJointHandle::GetConstraint()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345041)

<a id="sym-1381411"></a>

## ImmediatePhysics_Chaos::FJointHandle::GetConstraint

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsJointHandle_Chaos.h, строка 56 · prototype

```
const FChaosConstraintHandle * ImmediatePhysics_Chaos::FJointHandle::GetConstraint() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1381412"></a>

## ImmediatePhysics_Chaos::FJointHandle::GetActorHandles

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsJointHandle_Chaos.h, строка 58 · prototype

```
const Chaos::TVec2<FActorHandle * > & ImmediatePhysics_Chaos::FJointHandle::GetActorHandles()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345043)

<a id="sym-1381413"></a>

## ImmediatePhysics_Chaos::FJointHandle::GetActorHandles

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsJointHandle_Chaos.h, строка 59 · prototype

```
const Chaos::TVec2<const FActorHandle * > & ImmediatePhysics_Chaos::FJointHandle::GetActorHandles() const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345044)

<a id="sym-1381414"></a>

## ImmediatePhysics_Chaos::FJointHandle::SetSoftLinearSettings

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsJointHandle_Chaos.h, строка 61 · prototype

```
void ImmediatePhysics_Chaos::FJointHandle::SetSoftLinearSettings(bool bLinearSoft,FReal LinearStiffness,FReal LinearDamping)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345045)

<a id="sym-1381415"></a>

## ImmediatePhysics_Chaos::FJointHandle::CreateJoint

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsJointHandle_Chaos.h, строка 64 · prototype

```
void ImmediatePhysics_Chaos::FJointHandle::CreateJoint(FChaosConstraintContainer * InConstraints,const Chaos::FPBDJointSettings & ConstraintSettings,FActorHandle * const Actor1,FActorHandle * const Actor2)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 27](symbols-1346.md#sym-1345036) · [строка 34](symbols-1346.md#sym-1345037) · [строка 41](symbols-1346.md#sym-1345038)

<a id="sym-1381416"></a>

## ImmediatePhysics_Chaos::FJointHandle::SetActorInertiaConditioningDirty

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsJointHandle_Chaos.h, строка 65 · prototype

```
void ImmediatePhysics_Chaos::FJointHandle::SetActorInertiaConditioningDirty()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345046)

<a id="sym-1381417"></a>

## ImmediatePhysics_Chaos::UpdateJointSettingsFromConstraintProfile

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsJointHandle_Chaos.h, строка 79 · prototype

```
void ImmediatePhysics_Chaos::UpdateJointSettingsFromConstraintProfile(const FConstraintProfileProperties & Profile,Chaos::FPBDJointSettings & JointSettings)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345035)

<a id="sym-1381418"></a>

## ImmediatePhysics_Chaos::FSimulation::FSimulation

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsSimulation_Chaos.h, строка 29 · prototype

```
ImmediatePhysics_Chaos::FSimulation::FSimulation()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345052)

<a id="sym-1381419"></a>

## ImmediatePhysics_Chaos::FSimulation::~FSimulation

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsSimulation_Chaos.h, строка 30 · prototype

```
ImmediatePhysics_Chaos::FSimulation::~FSimulation()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345053)

<a id="sym-1381420"></a>

## ImmediatePhysics_Chaos::FSimulation::NumActors

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsSimulation_Chaos.h, строка 32 · prototype

```
int32 ImmediatePhysics_Chaos::FSimulation::NumActors() const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345054)

<a id="sym-1381421"></a>

## ImmediatePhysics_Chaos::FSimulation::GetActorHandle

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsSimulation_Chaos.h, строка 34 · prototype

```
FActorHandle * ImmediatePhysics_Chaos::FSimulation::GetActorHandle(int32 ActorHandleIndex)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345055)

<a id="sym-1381422"></a>

## ImmediatePhysics_Chaos::FSimulation::GetActorHandle

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsSimulation_Chaos.h, строка 35 · prototype

```
const FActorHandle * ImmediatePhysics_Chaos::FSimulation::GetActorHandle(int32 ActorHandleIndex) const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345056)

<a id="sym-1381423"></a>

## ImmediatePhysics_Chaos::FSimulation::CreateStaticActor

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsSimulation_Chaos.h, строка 38 · prototype

```
FActorHandle * ImmediatePhysics_Chaos::FSimulation::CreateStaticActor(FBodyInstance * BodyInstance)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345057)

<a id="sym-1381424"></a>

## ImmediatePhysics_Chaos::FSimulation::CreateKinematicActor

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsSimulation_Chaos.h, строка 41 · prototype

```
FActorHandle * ImmediatePhysics_Chaos::FSimulation::CreateKinematicActor(FBodyInstance * BodyInstance,const FTransform & Transform)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345058)

<a id="sym-1381425"></a>

## ImmediatePhysics_Chaos::FSimulation::CreateDynamicActor

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsSimulation_Chaos.h, строка 44 · prototype

```
FActorHandle * ImmediatePhysics_Chaos::FSimulation::CreateDynamicActor(FBodyInstance * BodyInstance,const FTransform & Transform)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345059)

<a id="sym-1381426"></a>

## ImmediatePhysics_Chaos::FSimulation::CreateActor

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsSimulation_Chaos.h, строка 47 · prototype

```
FActorHandle * ImmediatePhysics_Chaos::FSimulation::CreateActor(EActorType ActorType,FBodyInstance * BodyInstance,const FTransform & Transform)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345060)

<a id="sym-1381427"></a>

## ImmediatePhysics_Chaos::FSimulation::CreateActor

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsSimulation_Chaos.h, строка 49 · prototype

```
FActorHandle * ImmediatePhysics_Chaos::FSimulation::CreateActor(FActorSetup && ActorSetup)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345061)

<a id="sym-1381428"></a>

## ImmediatePhysics_Chaos::FSimulation::DestroyActor

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsSimulation_Chaos.h, строка 51 · prototype

```
void ImmediatePhysics_Chaos::FSimulation::DestroyActor(FActorHandle * ActorHandle)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345062)

<a id="sym-1381429"></a>

## ImmediatePhysics_Chaos::FSimulation::DestroyActorCollisions

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsSimulation_Chaos.h, строка 53 · prototype

```
void ImmediatePhysics_Chaos::FSimulation::DestroyActorCollisions(FActorHandle * ActorHandle)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345063)

<a id="sym-1381430"></a>

## ImmediatePhysics_Chaos::FSimulation::SetIsKinematic

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsSimulation_Chaos.h, строка 55 · prototype

```
void ImmediatePhysics_Chaos::FSimulation::SetIsKinematic(FActorHandle * ActorHandle,bool bKinematic)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345064)

<a id="sym-1381431"></a>

## ImmediatePhysics_Chaos::FSimulation::SetEnabled

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsSimulation_Chaos.h, строка 57 · prototype

```
void ImmediatePhysics_Chaos::FSimulation::SetEnabled(FActorHandle * ActorHandle,bool bEnable)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345065)

<a id="sym-1381432"></a>

## ImmediatePhysics_Chaos::FSimulation::SetHasCollision

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsSimulation_Chaos.h, строка 59 · prototype

```
void ImmediatePhysics_Chaos::FSimulation::SetHasCollision(FActorHandle * ActorHandle,bool bHasCollision)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345066)

<a id="sym-1381433"></a>

## ImmediatePhysics_Chaos::FSimulation::CreateJoint

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsSimulation_Chaos.h, строка 63 · prototype

```
FJointHandle * ImmediatePhysics_Chaos::FSimulation::CreateJoint(FConstraintInstance * ConstraintInstance,FActorHandle * Body1,FActorHandle * Body2)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345067)

Комментарий исходника

```
Create a physical joint and add it to the simulation
```

<a id="sym-1381434"></a>

## ImmediatePhysics_Chaos::FSimulation::CreateJoint

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsSimulation_Chaos.h, строка 66 · prototype

```
FJointHandle * ImmediatePhysics_Chaos::FSimulation::CreateJoint(const FJointSetup & JointSetup)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345068)

Комментарий исходника

```
Create a physical joint and add it to the simulation
```

<a id="sym-1381435"></a>

## ImmediatePhysics_Chaos::FSimulation::DestroyJoint

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsSimulation_Chaos.h, строка 68 · prototype

```
void ImmediatePhysics_Chaos::FSimulation::DestroyJoint(FJointHandle * JointHandle)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345069)

<a id="sym-1381436"></a>

## ImmediatePhysics_Chaos::FSimulation::SetNumActiveBodies

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsSimulation_Chaos.h, строка 71 · prototype

```
void ImmediatePhysics_Chaos::FSimulation::SetNumActiveBodies(int32 NumActiveBodies,TArray<int32> ActiveBodyIndices)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345070)

Комментарий исходника

```
Sets the number of active bodies. This number is reset any time a new simulated body is created
```

<a id="sym-1381437"></a>

## ImmediatePhysics_Chaos::FSimulation::SetIgnoreCollisionPairTable

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsSimulation_Chaos.h, строка 81 · prototype

```
void ImmediatePhysics_Chaos::FSimulation::SetIgnoreCollisionPairTable(const TArray<FIgnorePair> & InIgnoreCollisionPairTable)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345074)

Комментарий исходника

```
Set pair of bodies to ignore collision for
```

<a id="sym-1381438"></a>

## ImmediatePhysics_Chaos::FSimulation::SetIgnoreCollisionActors

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsSimulation_Chaos.h, строка 84 · prototype

```
void ImmediatePhysics_Chaos::FSimulation::SetIgnoreCollisionActors(const TArray<FActorHandle * > & InIgnoreCollisionActors)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345075)

Комментарий исходника

```
Set bodies that require no collision
```

<a id="sym-1381439"></a>

## ImmediatePhysics_Chaos::FSimulation::AddToCollidingPairs

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsSimulation_Chaos.h, строка 87 · prototype

```
void ImmediatePhysics_Chaos::FSimulation::AddToCollidingPairs(FActorHandle * ActorHandle)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345071)

Комментарий исходника

```
Set up potential collisions between the actor and all other dynamic actors
```

<a id="sym-1381440"></a>

## ImmediatePhysics_Chaos::FSimulation::SetRewindVelocities

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsSimulation_Chaos.h, строка 93 · prototype

```
void ImmediatePhysics_Chaos::FSimulation::SetRewindVelocities(bool bRewindVelocities)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345089)

Комментарий исходника

```
Sets whether velocities should be rewound when simulating - this may happen when the requested 
step size is smaller than the fixed simulation step.
```

<a id="sym-1381441"></a>

## ImmediatePhysics_Chaos::FSimulation::Simulate

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsSimulation_Chaos.h, строка 99 · prototype

```
void ImmediatePhysics_Chaos::FSimulation::Simulate(FReal DeltaTime,FReal MaxStepTime,int32 MaxSubSteps,const FVector & InGravity,Chaos::FPBDJointSolverSettings * JointSolverSettings=nullptr,Chaos::FPBDCollisionSolverSettings * CollisionSolverSettings=nullptr,Chaos::FCollisionDetectorSettings * CollisionDetectorSettings=nullptr)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345090)

Комментарий исходника

```
Advance the simulation by DeltaTime. If settings are passed in they will be used, 
otherwise they will be taken from CVars
```

<a id="sym-1381442"></a>

## ImmediatePhysics_Chaos::FSimulation::Simulate_AssumesLocked

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsSimulation_Chaos.h, строка 105 · function

```
void ImmediatePhysics_Chaos::FSimulation::Simulate_AssumesLocked(FReal DeltaTime,FReal MaxStepTime,int32 MaxSubSteps,const FVector & InGravity,Chaos::FPBDJointSolverSettings * JointSolverSettings=nullptr,Chaos::FPBDCollisionSolverSettings * CollisionSolverSettings=nullptr,Chaos::FCollisionDetectorSettings * CollisionDetectorSettings=nullptr)
```

Передаёт управление Simulate с аргументами DeltaTime, MaxStepTime, MaxSubSteps, InGravity, JointSolverSettings, CollisionSolverSettings, CollisionDetectorSettings. Сам вызов записан как отдельная инструкция.

AST · строки 105–111

```
110 Вызывает Simulate(DeltaTime, MaxStepTime, MaxSubSteps, InGravity, JointSolverSettings, CollisionSolverSettings, CollisionDetectorSettings)
```

<a id="sym-1381443"></a>

## ImmediatePhysics_Chaos::FSimulation::InitSimulationSpace

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsSimulation_Chaos.h, строка 113 · prototype

```
void ImmediatePhysics_Chaos::FSimulation::InitSimulationSpace(const FTransform & Transform)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345078)

<a id="sym-1381444"></a>

## ImmediatePhysics_Chaos::FSimulation::UpdateSimulationSpace

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsSimulation_Chaos.h, строка 116 · prototype

```
void ImmediatePhysics_Chaos::FSimulation::UpdateSimulationSpace(const FTransform & Transform,const FVector & LinearVel,const FVector & AngularVel,const FVector & LinearAcc,const FVector & AngularAcc)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345079)

<a id="sym-1381445"></a>

## ImmediatePhysics_Chaos::FSimulation::SetSimulationSpaceSettings

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsSimulation_Chaos.h, строка 123 · prototype

```
void ImmediatePhysics_Chaos::FSimulation::SetSimulationSpaceSettings(const bool bEnabled,const FReal DampingAlpha,const FVector & ExternalLinearEtherDrag)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345080)

<a id="sym-1381446"></a>

## ImmediatePhysics_Chaos::FSimulation::GetSimulationSpaceSettings

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsSimulation_Chaos.h, строка 128 · prototype

```
const Chaos::FSimulationSpaceSettings & ImmediatePhysics_Chaos::FSimulation::GetSimulationSpaceSettings() const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345082)

<a id="sym-1381447"></a>

## ImmediatePhysics_Chaos::FSimulation::SetSimulationSpaceSettings

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsSimulation_Chaos.h, строка 130 · prototype

```
void ImmediatePhysics_Chaos::FSimulation::SetSimulationSpaceSettings(const Chaos::FSimulationSpaceSettings & SimulationSpaceSettings)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345081)

<a id="sym-1381448"></a>

## ImmediatePhysics_Chaos::FSimulation::GetCollisionSolverSettings

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsSimulation_Chaos.h, строка 133 · prototype

```
const Chaos::FPBDCollisionSolverSettings & ImmediatePhysics_Chaos::FSimulation::GetCollisionSolverSettings() const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345096)

<a id="sym-1381449"></a>

## ImmediatePhysics_Chaos::FSimulation::GetCollisionDetectorSettings

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsSimulation_Chaos.h, строка 135 · prototype

```
const Chaos::FCollisionDetectorSettings & ImmediatePhysics_Chaos::FSimulation::GetCollisionDetectorSettings() const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345097)

<a id="sym-1381450"></a>

## ImmediatePhysics_Chaos::FSimulation::SetCollisionDetectorSettings

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsSimulation_Chaos.h, строка 137 · prototype

```
void ImmediatePhysics_Chaos::FSimulation::SetCollisionDetectorSettings(const Chaos::FCollisionDetectorSettings & Settings)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345098)

<a id="sym-1381451"></a>

## ImmediatePhysics_Chaos::FSimulation::SetSolverSettings

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsSimulation_Chaos.h, строка 140 · prototype

```
void ImmediatePhysics_Chaos::FSimulation::SetSolverSettings(const FReal FixedDt,const FReal CullDistance,const FReal MaxDepenetrationVelocity,const int32 UseLinearJointSolver,const int32 PositionIts,const int32 VelocityIts,const int32 ProjectionIts,const int32 bUseManifolds)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345083)

Комментарий исходника

```
Set settings. Invalid (negative) values will leave that value unchanged from defaults
```

<a id="sym-1381452"></a>

## ImmediatePhysics_Chaos::FSimulation::SetMaxNumRollingAverageStepTimes

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsSimulation_Chaos.h, строка 153 · prototype

```
UE_INTERNAL void ImmediatePhysics_Chaos::FSimulation::SetMaxNumRollingAverageStepTimes(const int32 MaxNumRollingAverageStepTimes)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 951](symbols-1346.md#sym-1345090)

<a id="sym-1381453"></a>

## ImmediatePhysics_Chaos::FSimulation::SetUseMinStepTime

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsSimulation_Chaos.h, строка 157 · prototype

```
UE_INTERNAL void ImmediatePhysics_Chaos::FSimulation::SetUseMinStepTime(bool bUse)
```

Реализация для этой записи пока не установлена.

<a id="sym-1381454"></a>

## ImmediatePhysics_Chaos::FSimulation::SetUseFixedStepTolerance

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsSimulation_Chaos.h, строка 161 · prototype

```
UE_INTERNAL void ImmediatePhysics_Chaos::FSimulation::SetUseFixedStepTolerance(bool bUse)
```

Реализация для этой записи пока не установлена.

<a id="sym-1381455"></a>

## ImmediatePhysics_Chaos::FSimulation::DebugDraw

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsSimulation_Chaos.h, строка 164 · prototype

```
void ImmediatePhysics_Chaos::FSimulation::DebugDraw()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345087)

Комментарий исходника

```
Explicit debug draw path if the use case needs it to happen at a point outside of the simulation *
```

<a id="sym-1381456"></a>

## ImmediatePhysics_Chaos::FSimulation::FCollisionData::GetCollisionAccumulatedImpulse

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsSimulation_Chaos.h, строка 172 · prototype

```
Chaos::FVec3 ImmediatePhysics_Chaos::FSimulation::FCollisionData::GetCollisionAccumulatedImpulse() const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345099)

Комментарий исходника

```
The overall accumulated impulse applied due to this collision/contact. Only valid if
called after the solve has completed.
```

<a id="sym-1381457"></a>

## ImmediatePhysics_Chaos::FSimulation::FCollisionData::GetNumManifoldPoints

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsSimulation_Chaos.h, строка 174 · prototype

```
int ImmediatePhysics_Chaos::FSimulation::FCollisionData::GetNumManifoldPoints() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1381458"></a>

## ImmediatePhysics_Chaos::FSimulation::FCollisionData::GetManifoldPointData

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsSimulation_Chaos.h, строка 178 · prototype

```
const void ImmediatePhysics_Chaos::FSimulation::FCollisionData::GetManifoldPointData(const int32 ManifoldPointIndex,FRealSingle & Depth,Chaos::FVec3 & PlaneNormal,Chaos::FVec3 & PointLocation,Chaos::FVec3 & PlaneLocation) const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345101)

Комментарий исходника

```
The contact represents a point attached to one particle, and the plane attached to
the other. These will be calculated and returned relative to where the particles are now.
```

<a id="sym-1381459"></a>

## ImmediatePhysics_Chaos::FSimulation::FCollisionData::FCollisionData

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsSimulation_Chaos.h, строка 188 · function

```
ImmediatePhysics_Chaos::FSimulation::FCollisionData::FCollisionData(const Chaos::FPBDCollisionConstraint & InCollisionConstraint)
```

AST · строки 188–189

```
189 Инициализирует — : Collision(InCollisionConstraint)
189 Пустое тело функции.
```

<a id="sym-1381460"></a>

## ImmediatePhysics_Chaos::FSimulation::VisitCollisions

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsSimulation_Chaos.h, строка 195 · prototype

```
void ImmediatePhysics_Chaos::FSimulation::VisitCollisions(TFunction<void (const FCollisionData &)> Visitor,Chaos::ECollisionVisitorFlags VisitorFlags) const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345102)

Комментарий исходника

```
Access to collisions detected during the previous solve.
```

<a id="sym-1381461"></a>

## ImmediatePhysics_Chaos::FSimulation::RemoveFromCollidingPairs

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsSimulation_Chaos.h, строка 199 · prototype

```
void ImmediatePhysics_Chaos::FSimulation::RemoveFromCollidingPairs(FActorHandle * ActorHandle)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345072)

<a id="sym-1381462"></a>

## ImmediatePhysics_Chaos::FSimulation::UpdateInertiaConditioning

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsSimulation_Chaos.h, строка 200 · prototype

```
void ImmediatePhysics_Chaos::FSimulation::UpdateInertiaConditioning(const FVector & Gravity)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345091)

<a id="sym-1381463"></a>

## ImmediatePhysics_Chaos::FSimulation::PackCollidingPairs

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsSimulation_Chaos.h, строка 201 · prototype

```
void ImmediatePhysics_Chaos::FSimulation::PackCollidingPairs()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345073)

<a id="sym-1381464"></a>

## ImmediatePhysics_Chaos::FSimulation::UpdateActivePotentiallyCollidingPairs

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsSimulation_Chaos.h, строка 202 · prototype

```
void ImmediatePhysics_Chaos::FSimulation::UpdateActivePotentiallyCollidingPairs()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345076)

<a id="sym-1381465"></a>

## ImmediatePhysics_Chaos::FSimulation::EnableDisableJoints

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsSimulation_Chaos.h, строка 203 · prototype

```
void ImmediatePhysics_Chaos::FSimulation::EnableDisableJoints()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345077)

<a id="sym-1381466"></a>

## ImmediatePhysics_Chaos::FSimulation::UpdateStepTime

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsSimulation_Chaos.h, строка 204 · prototype

```
FReal ImmediatePhysics_Chaos::FSimulation::UpdateStepTime(const FReal DeltaTime,const FReal MaxStepTime)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345088)

<a id="sym-1381467"></a>

## ImmediatePhysics_Chaos::FSimulation::UpdateStatCounters

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsSimulation_Chaos.h, строка 206 · prototype

```
void ImmediatePhysics_Chaos::FSimulation::UpdateStatCounters()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345092)

<a id="sym-1381468"></a>

## ImmediatePhysics_Chaos::FSimulation::DebugDrawStaticParticles

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsSimulation_Chaos.h, строка 207 · prototype

```
void ImmediatePhysics_Chaos::FSimulation::DebugDrawStaticParticles()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345093)

<a id="sym-1381469"></a>

## ImmediatePhysics_Chaos::FSimulation::DebugDrawKinematicParticles

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsSimulation_Chaos.h, строка 208 · prototype

```
void ImmediatePhysics_Chaos::FSimulation::DebugDrawKinematicParticles()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345094)

<a id="sym-1381470"></a>

## ImmediatePhysics_Chaos::FSimulation::DebugDrawDynamicParticles

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsSimulation_Chaos.h, строка 209 · prototype

```
void ImmediatePhysics_Chaos::FSimulation::DebugDrawDynamicParticles()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345095)

<a id="sym-1381471"></a>

## ImmediatePhysics_Chaos::FSimulation::DebugDrawConstraints

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsSimulation_Chaos.h, строка 210 · prototype

```
void ImmediatePhysics_Chaos::FSimulation::DebugDrawConstraints()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345104)

<a id="sym-1381472"></a>

## ImmediatePhysics_Chaos::FSimulation::DebugDrawSimulationSpace

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsSimulation_Chaos.h, строка 211 · prototype

```
void ImmediatePhysics_Chaos::FSimulation::DebugDrawSimulationSpace()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345105)

<a id="sym-1381473"></a>

## ImmediatePhysics_Chaos::FSimulation::SetDebugName

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsSimulation_Chaos.h, строка 218 · function

```
void ImmediatePhysics_Chaos::FSimulation::SetDebugName(const FName & Name)
```

Выполняет присваивание DebugName из Name. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 218–221

```
220 Записывает в DebugName значение Name
```

<a id="sym-1381474"></a>

## ImmediatePhysics_Chaos::FSimulation::GetDebugName

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsSimulation_Chaos.h, строка 223 · function

```
const FName & ImmediatePhysics_Chaos::FSimulation::GetDebugName() const
```

Границы Ctags · строки 223–226

```
225 Возвращает DebugName
```

<a id="sym-1381475"></a>

## ImmediatePhysics_Chaos::FSimulation::GetCVDFrameNumber

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsSimulation_Chaos.h, строка 239 · function

```
int32 ImmediatePhysics_Chaos::FSimulation::GetCVDFrameNumber() const
```

AST · строки 239–239

```
239 Возвращает INDEX_NONE
```

<a id="sym-1381476"></a>

## ImmediatePhysics_Chaos::FSimulation::GetChaosVDContextData

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsSimulation_Chaos.h, строка 241 · function

```
FChaosVDContext & ImmediatePhysics_Chaos::FSimulation::GetChaosVDContextData()
```

Границы Ctags · строки 241–244

```
243 Возвращает CVDContextData
```

<a id="sym-1381477"></a>

## ImmediatePhysics_Chaos::FSimulation::SetDebugDrawScene

Source/Runtime/Engine/Public/Physics/ImmediatePhysics/ImmediatePhysicsChaos/ImmediatePhysicsSimulation_Chaos.h, строка 249 · prototype

```
void ImmediatePhysics_Chaos::FSimulation::SetDebugDrawScene(const FString & SceneName,const ChaosDD::Private::FChaosDDScenePtr & InScene)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345106)

<a id="sym-1381478"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 29 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnPreProcessInputsInternal,const int32)
```

Явное объявление · строки 29–29

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPreProcessInputsInternal,const int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1381479"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 30 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnPostProcessInputsInternal,const int32)
```

Явное объявление · строки 30–30

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPostProcessInputsInternal,const int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1381480"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 31 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnInjectInputsExternal,const int32,const int32)
```

Явное объявление · строки 31–31

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnInjectInputsExternal,const int32,const int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1381481"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 32 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FAddResimulationRequestInternal,const int32)
```

Явное объявление · строки 32–32

```
Объявляет многоадресный делегат. Аргументы объявления — (FAddResimulationRequestInternal,const int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1381482"></a>

## UE::Net::CreateAndRegisterNetworkPhysicsRewindDataProxyReplicationFragment

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 49 · prototype

```
FReplicationFragment * UE::Net::CreateAndRegisterNetworkPhysicsRewindDataProxyReplicationFragment(UObject * Owner,const FReplicationStateDescriptor * Descriptor,FFragmentRegistrationContext & Context)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345107)

<a id="sym-1381483"></a>

## UE::Net::FNetworkPhysicsRewindDataProxyReplicationFragment::FNetworkPhysicsRewindDataProxyReplicationFragment

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 56 · prototype

```
UE::Net::FNetworkPhysicsRewindDataProxyReplicationFragment::FNetworkPhysicsRewindDataProxyReplicationFragment(EReplicationFragmentTraits InTraits,UObject * InOwner,const FReplicationStateDescriptor * InDescriptor)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345108)

<a id="sym-1381484"></a>

## UE::Net::FNetworkPhysicsRewindDataProxyReplicationFragment::Register

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 58 · prototype

```
void UE::Net::FNetworkPhysicsRewindDataProxyReplicationFragment::Register(FFragmentRegistrationContext & Context)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345109)

<a id="sym-1381485"></a>

## UE::Net::FNetworkPhysicsRewindDataProxyReplicationFragment::PollReplicatedState

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 62 · prototype

```
bool UE::Net::FNetworkPhysicsRewindDataProxyReplicationFragment::PollReplicatedState(EReplicationFragmentPollFlags PollOption)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345111)

Комментарий исходника

```
Set replicated property as dirty if needed
```

<a id="sym-1381486"></a>

## UE::Net::FNetworkPhysicsRewindDataProxyReplicationFragment::ApplyReplicatedState

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 64 · prototype

```
void UE::Net::FNetworkPhysicsRewindDataProxyReplicationFragment::ApplyReplicatedState(FReplicationStateApplyContext & Context) const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345110)

Комментарий исходника

```
On receive, assign Owner to the target struct and then call Dequantize
```

<a id="sym-1381487"></a>

## UE::Net::FNetworkPhysicsRewindDataProxyReplicationFragment::CallRepNotifies

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 66 · prototype

```
void UE::Net::FNetworkPhysicsRewindDataProxyReplicationFragment::CallRepNotifies(FReplicationStateApplyContext & Context)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345112)

Комментарий исходника

```
Manually call OnRep_ functions
```

<a id="sym-1381488"></a>

## UE::Net::FNetworkPhysicsRewindDataProxyReplicationFragment::CollectOwner

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 67 · prototype

```
void UE::Net::FNetworkPhysicsRewindDataProxyReplicationFragment::CollectOwner(FReplicationStateOwnerCollector * Owners) const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345113)

<a id="sym-1381489"></a>

## UE::NetworkPhysicsUtils::GetUpcomingServerFrame_External

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 80 · prototype

```
int32 UE::NetworkPhysicsUtils::GetUpcomingServerFrame_External(UWorld * World)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345268)

Комментарий исходника

```
Returns the index of the frame about to be simulated, in the server timeline
```

<a id="sym-1381490"></a>

## UE::NetworkPhysicsUtils::GetNetworkPhysicsTickOffset_External

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 83 · prototype

```
const int32 UE::NetworkPhysicsUtils::GetNetworkPhysicsTickOffset_External(const UWorld * World)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345269)

Комментарий исходника

```
Returns the network physics frame offset on the game thread
```

<a id="sym-1381491"></a>

## UE::NetworkPhysicsUtils::GetNetworkPhysicsTickOffset_Internal

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 86 · prototype

```
const int32 UE::NetworkPhysicsUtils::GetNetworkPhysicsTickOffset_Internal(const Chaos::FPhysicsSolverBase * Solver)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345270)

Комментарий исходника

```
Returns the network physics frame offset on the physics thread
```

<a id="sym-1381492"></a>

## UE::NetworkPhysicsUtils::GetOwnerFromUObject_External

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 89 · prototype

```
const UObject * UE::NetworkPhysicsUtils::GetOwnerFromUObject_External(const UObject * SourceObject)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345271)

Комментарий исходника

```
Returns the owning UObject of a UObject
```

<a id="sym-1381493"></a>

## UE::NetworkPhysicsUtils::GetNetworkStableHash_External

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 92 · prototype

```
const uint32 UE::NetworkPhysicsUtils::GetNetworkStableHash_External(const UObject * InSourceObject)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345272)

Комментарий исходника

```
Returns a network stable hash for a UObject, requires it to be either replicated or baked in the level, else returns 0
```

<a id="sym-1381494"></a>

## TNetRewindHistory::TNetRewindHistory

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 101 · function

```
TNetRewindHistory::TNetRewindHistory(const int32 FrameCount,const bool bIsHistoryLocal)
```

AST · строки 101–104

```
101 Инициализирует — : Super(FrameCount, bIsHistoryLocal)
103 Пустое тело функции.
```

<a id="sym-1381495"></a>

## TNetRewindHistory::TNetRewindHistory

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 106 · function

```
TNetRewindHistory::TNetRewindHistory(const int32 FrameCount)
```

AST · строки 106–109

```
106 Инициализирует — : Super(FrameCount)
108 Пустое тело функции.
```

<a id="sym-1381496"></a>

## TNetRewindHistory::~TNetRewindHistory

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 111 · prototype

```
TNetRewindHistory::~TNetRewindHistory()
```

Явное объявление · строки 111–111

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1381497"></a>

## TNetRewindHistory::CreateNew

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 113 · function

```
TUniquePtr<Chaos::FBaseRewindHistory> TNetRewindHistory::CreateNew() const
```

AST · строки 113–118

```
115 Объявляет — TUniquePtr<TNetRewindHistory> Copy = MakeUnique<TNetRewindHistory>(0, Super::bIsLocalHistory);
117 Возвращает Copy
```

<a id="sym-1381498"></a>

## TNetRewindHistory::Clone

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 120 · function

```
TUniquePtr<Chaos::FBaseRewindHistory> TNetRewindHistory::Clone() const
```

AST · строки 120–123

```
122 Возвращает MakeUnique<TNetRewindHistory>(*this)
```

<a id="sym-1381499"></a>

## TNetRewindHistory::ValidateDataInHistory

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 125 · function

```
void TNetRewindHistory::ValidateDataInHistory(const void * ActorComponent)
```

AST · строки 125–136

```
127 Если (bLegacyData)
129   Объявляет — const UActorComponent* NetworkComponent = static_cast<const UActorComponent*>(ActorComponent);
130   Цикл — for (int32 FrameIndex = 0; FrameIndex < Super::NumFrames; ++FrameIndex)
132     Объявляет — DataType& FrameData = Super::DataHistory[FrameIndex];
133     Вызывает FrameData.ValidateData(NetworkComponent)
```

<a id="sym-1381500"></a>

## TNetRewindHistory::CountValidData

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 138 · function

```
int32 TNetRewindHistory::CountValidData(const uint32 StartFrame,const uint32 EndFrame,const bool bIncludeUnimportant=true,const bool bIncludeImportant=false)
```

AST · строки 138–158

```
141 Объявляет — DataType FrameData;
142 Объявляет — int32 Count = 0;
143 Цикл — for (uint32 Frame = StartFrame; Frame <= EndFrame; ++Frame)
145   Объявляет — const int32 Index = Super::GetFrameIndex(Frame);
146   Если (Frame == Super::DataHistory[Index].LocalFrame)
148     Записывает в FrameData значение Super::DataHistory[Index]
151     Если ((!FrameData.bImportant && bIncludeUnimportant) || (FrameData.bImportant && bIncludeImportant))
153       Операция — Count++
157 Возвращает Count
```

<a id="sym-1381501"></a>

## TNetRewindHistory::CountAlteredData

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 160 · function

```
int32 TNetRewindHistory::CountAlteredData(const bool bIncludeUnimportant=true,const bool bIncludeImportant=false)
```

AST · строки 160–175

```
162 Объявляет — DataType FrameData;
163 Объявляет — int32 Count = 0;
164 Цикл — for (int32 Index = 0; Index < Super::NumFrames; ++Index)
166   Записывает в FrameData значение Super::DataHistory[Index]
169   Если (FrameData.bDataAltered && ((!FrameData.bImportant && bIncludeUnimportant) || (FrameData.bImportant && bIncludeImportant)))
171     Операция — Count++
174 Возвращает Count
```

<a id="sym-1381502"></a>

## TNetRewindHistory::SetImportant

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 177 · function

```
void TNetRewindHistory::SetImportant(const bool bImportant,const int32 Frame=INDEX_NONE)
```

AST · строки 177–196

```
179 Если (Frame > INDEX_NONE)
181   Если (Super::EvalData(Frame))
184     Записывает в Super::DataHistory[Super::CurrentIndex].bImportant значение bImportant
187 Иначе
190   Цикл — for (int32 Index = 0; Index < Super::NumFrames; ++Index)
192     Записывает в Super::DataHistory[Index].bImportant значение bImportant
```

<a id="sym-1381503"></a>

## TNetRewindHistory::ApplyDataRange

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 198 · function

```
void TNetRewindHistory::ApplyDataRange(const int32 FromFrame,const int32 ToFrame,void * ActorComponent,const bool bOnlyImportant=false)
```

AST · строки 198–214

```
200 Если (bLegacyData)
202   Объявляет — UActorComponent* NetworkComponent = static_cast<UActorComponent*>(ActorComponent);
204   Цикл — for (int32 ApplyFrame = FromFrame; ApplyFrame <= ToFrame; ++ApplyFrame)
206     Объявляет — const int32 ApplyIndex = Super::GetFrameIndex(ApplyFrame);
207     Объявляет — DataType& FrameData = Super::DataHistory[ApplyIndex];
208     Если (ApplyFrame == FrameData.LocalFrame && (!bOnlyImportant || FrameData.bImportant))
210       Вызывает FrameData.ApplyData(NetworkComponent)
```

<a id="sym-1381504"></a>

## TNetRewindHistory::CopyAllData

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 216 · function

```
bool TNetRewindHistory::CopyAllData(Chaos::FBaseRewindHistory & OutHistory,bool bIncludeUnimportant=true,bool bIncludeImportant=false)
```

AST · строки 216–234

```
218 Объявляет — TNetRewindHistory& OutNetHistory = static_cast<TNetRewindHistory&>(OutHistory);
219 Объявляет — bool bHasCopiedData = false;
221 Объявляет — DataType FrameData;
222 Цикл — for (int32 CopyIndex = 0; CopyIndex < Super::NumFrames; ++CopyIndex)
224   Записывает в FrameData значение Super::DataHistory[CopyIndex]
227   Если ((!FrameData.bImportant && bIncludeUnimportant) || (FrameData.bImportant && bIncludeImportant))
229     Вызывает OutNetHistory.RecordData(FrameData.LocalFrame, &FrameData)
230     Записывает в bHasCopiedData значение true
233 Возвращает bHasCopiedData
```

<a id="sym-1381505"></a>

## TNetRewindHistory::CopyAlteredData

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 236 · function

```
bool TNetRewindHistory::CopyAlteredData(Chaos::FBaseRewindHistory & OutHistory,bool bIncludeUnimportant=true,bool bIncludeImportant=false)
```

AST · строки 236–254

```
238 Объявляет — TNetRewindHistory& OutNetHistory = static_cast<TNetRewindHistory&>(OutHistory);
239 Объявляет — bool bHasCopiedData = false;
241 Объявляет — DataType FrameData;
242 Цикл — for (int32 CopyIndex = 0; CopyIndex < Super::NumFrames; ++CopyIndex)
244   Записывает в FrameData значение Super::DataHistory[CopyIndex]
247   Если (FrameData.bDataAltered && ((!FrameData.bImportant && bIncludeUnimportant) || (FrameData.bImportant && bIncludeImportant)))
249     Вызывает OutNetHistory.RecordData(FrameData.LocalFrame, &FrameData)
250     Записывает в bHasCopiedData значение true
253 Возвращает bHasCopiedData
```

<a id="sym-1381506"></a>

## TNetRewindHistory::CopyData

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 256 · function

```
bool TNetRewindHistory::CopyData(Chaos::FBaseRewindHistory & OutHistory,const uint32 StartFrame,const uint32 EndFrame,bool bIncludeUnimportant=true,bool bIncludeImportant=false)
```

AST · строки 256–278

```
258 Объявляет — TNetRewindHistory& OutNetHistory = static_cast<TNetRewindHistory&>(OutHistory);
259 Объявляет — bool bHasCopiedData = false;
261 Объявляет — DataType FrameData;
262 Цикл — for (uint32 CopyFrame = StartFrame; CopyFrame <= EndFrame; ++CopyFrame)
264   Объявляет — const int32 CopyIndex = Super::GetFrameIndex(CopyFrame);
265   Если (CopyFrame == Super::DataHistory[CopyIndex].LocalFrame)
267     Записывает в FrameData значение Super::DataHistory[CopyIndex]
270     Если ((!FrameData.bImportant && bIncludeUnimportant) || (FrameData.bImportant && bIncludeImportant))
272       Вызывает OutNetHistory.RecordData(CopyFrame, &FrameData)
273       Записывает в bHasCopiedData значение true
277 Возвращает bHasCopiedData
```

<a id="sym-1381507"></a>

## TNetRewindHistory::CopyFramesWithOffset

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 280 · function

```
TUniquePtr<Chaos::FBaseRewindHistory> TNetRewindHistory::CopyFramesWithOffset(const uint32 StartFrame,const uint32 EndFrame,const int32 FrameOffset)
```

AST · строки 280–299

```
282 Объявляет — uint32 FramesCount = (uint32)Super::NumValidData(StartFrame, EndFrame);
284 Объявляет — TUniquePtr<TNetRewindHistory> Copy = MakeUnique<TNetRewindHistory>(FramesCount, Super::bIsLocalHistory);
286 Объявляет — DataType FrameData;
287 Цикл — for (uint32 CopyFrame = StartFrame; CopyFrame < EndFrame; ++CopyFrame)
289   Объявляет — const int32 CopyIndex = Super::GetFrameIndex(CopyFrame);
290   Если (CopyFrame == Super::DataHistory[CopyIndex].LocalFrame)
292     Записывает в FrameData значение Super::DataHistory[CopyIndex]
293     Записывает в FrameData.ServerFrame значение FrameData.LocalFrame + FrameOffset
294     Вызывает Copy->RecordData(CopyFrame, &FrameData)
298 Возвращает Copy
```

<a id="sym-1381508"></a>

## TNetRewindHistory::ReceiveNewData

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 301 · function

```
int32 TNetRewindHistory::ReceiveNewData(Chaos::FBaseRewindHistory & NewData,const int32 FrameOffset,bool CompareDataForRewind=false,const bool bImportant=false,int32 TryInjectAtFrame=INDEX_NONE)
```

AST · строки 301–355

```
303 Объявляет — TNetRewindHistory& NetNewData = static_cast<TNetRewindHistory&>(NewData);
305 Объявляет — int32 RewindFrame = INDEX_NONE;
306 Объявляет — DataType* ReceiveData = &NetNewData.GetAndLoadEarliestData();
308 Цикл — for (int32 Itr = 0; Itr < NetNewData.GetHistorySize(); Itr++)
310   Объявляет — DataType* NextReceiveData = NetNewData.GetAndLoadNextIncrementalData();
312   Записывает в ReceiveData->bImportant значение bImportant
313   Записывает в ReceiveData->bReceivedData значение true
315   Записывает в ReceiveData->LocalFrame значение ReceiveData->ServerFrame - FrameOffset
317   Если (ShouldRecordReceivedDataOnFrame(*ReceiveData, NextReceiveData))
319     Если (CompareDataForRewind && ReceiveData->LocalFrame > RewindFrame && TriggerRewindFromNewData(*ReceiveData))
321       Записывает в RewindFrame значение ReceiveData->LocalFrame
324     Вызывает Super::RecordData(ReceiveData->LocalFrame, ReceiveData)
327   Если (NextReceiveData)
329     Записывает в ReceiveData значение NextReceiveData
331   Иначе
334     Если (TryInjectAtFrame > Super::GetLatestFrame())
336       Ветка препроцессора — #if DEBUG_NETWORK_PHYSICS
337         Вызывает UE_LOGF(LogChaos, Log, "SERVER | PT | Input Buffer Empty, Injecting Received Input at frame %d || LocalFrame = %d || ServerFrame = %d || bDataAltered = %d || Data: %ls" , TryInjectAtFrame, ReceiveData.LocalFrame, ReceiveData.ServerFrame, ReceiveData.bDataAltered, *ReceiveData.DebugData())
341       Объявляет — DataType InjectData = *ReceiveData;
342       Записывает в InjectData.bReceivedData значение false
343       Записывает в InjectData.bDataAltered значение true
344       Записывает в InjectData.LocalFrame значение TryInjectAtFrame
345       Записывает в InjectData.ServerFrame значение TryInjectAtFrame + FrameOffset
347       Вызывает Super::RecordData(TryInjectAtFrame, &InjectData)
350     Выходит из ближайшего цикла или switch — break;
354 Возвращает RewindFrame
```

<a id="sym-1381509"></a>

## TNetRewindHistory::ShouldRecordReceivedDataOnFrame

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 359 · function

```
bool TNetRewindHistory::ShouldRecordReceivedDataOnFrame(const DataType & ReceivedData,DataType * NextReceivedData=nullptr)
```

AST · строки 359–398

```
361 Если (ReceivedData.LocalFrame < 0)
363   Возвращает false
367 Вызывает Super::LoadData(ReceivedData.LocalFrame)
368 Объявляет — DataType& Data = Super::DataHistory[Super::CurrentIndex];
370 Если (Data.LocalFrame < ReceivedData.LocalFrame)
373   Возвращает true
375 Иначе
375   Если (!Data.bReceivedData && Data.LocalFrame == ReceivedData.LocalFrame)
378     Если (Data.bDataAltered)
381       Если (NextReceivedData != nullptr)
383         Вызывает NextReceivedData->MergeData(ReceivedData)
384         Записывает в NextReceivedData->bDataAltered значение true
388       Записывает в Data.bReceivedData значение true
389       Возвращает false
391     Иначе
394       Возвращает true
397 Возвращает false
```

<a id="sym-1381510"></a>

## TNetRewindHistory::TriggerRewindFromNewData

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 401 · function

```
bool TNetRewindHistory::TriggerRewindFromNewData(DataType & NewData)
```

AST · строки 401–409

```
403 Если (Super::EvalData(NewData.LocalFrame) && !Super::DataHistory[Super::CurrentIndex].bReceivedData)
405   Возвращает !NewData.CompareData(Super::DataHistory[Super::CurrentIndex])
408 Возвращает false
```

<a id="sym-1381511"></a>

## TNetRewindHistory::NetSerialize

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 412 · function

```
void TNetRewindHistory::NetSerialize(FArchive & Ar,UPackageMap * InPackageMap)
```

AST · строки 412–415

```
414 Вызывает NetSerialize(Ar, InPackageMap, [](void* Data, const int32 DataIndex) {})
```

<a id="sym-1381512"></a>

## TNetRewindHistory::NetSerialize::__anon654628b30102

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 414 · function

```
TNetRewindHistory::NetSerialize::__anon654628b30102(void* Data, const int32 DataIndex)
```

Лямбда AST · строки 414–414

```
414 Захват лямбды — []
414 Пустое тело функции.
```

<a id="sym-1381513"></a>

## TNetRewindHistory::NetSerialize

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 417 · function

```
void TNetRewindHistory::NetSerialize(FArchive & Ar,UPackageMap * InPackageMap,TUniqueFunction<void (void * Data,const int32 DataIndex)> DataSetupFunction)
```

AST · строки 417–550

```
419 Объявляет — bool bOneEntry = Super::NumFrames == 1;
420 Если (Ar.IsSaving())
422   Вызывает Ar.SerializeBits(&bOneEntry, 1)
424   Если (!bOneEntry)
426     Объявляет — uint32 NumFramesUnsigned = static_cast<uint32>(Super::NumFrames);
428     Объявляет — constexpr uint32 NumBitsNumFramesUnsigned = FMath::CeilLogTwo(NetworkPhysicsComponentConstants::MaxNumberOfElementsToNetwork);
429     Вызывает Ar.SerializeBits(&NumFramesUnsigned, NumBitsNumFramesUnsigned)
431     Записывает в Super::NumFrames значение static_cast<int32>(NumFramesUnsigned)
433   Иначе
435     Записывает в Super::NumFrames значение 1
438   Если (Super::NumFrames > GetMaxArraySize() || Super::NumFrames <= 0)
440     Вызывает UE_LOGF(LogChaos, Warning, "TNetRewindHistory: serialized array of size %d exceeds maximum size %d.", Super::NumFrames, GetMaxArraySize())
441     Вызывает Ar.SetError()
442     Завершает вызов без значения
446   Объявляет — DataType* LastData = nullptr;
447   Объявляет — DataType* CurrentData = &Super::GetAndLoadEarliestData();
448   Цикл — for (int32 Itr = 0; Itr < Super::GetHistorySize(); Itr++)
451     Если (DataSetupFunction)
453       Вызывает DataSetupFunction(CurrentData, Itr)
457     Если (bLegacyData)
459       Если (LastData)
461         Вызывает CurrentData->SetDeltaSourceData(LastData)
465     Вызывает NetSerializeData(*CurrentData, Ar, InPackageMap)
468     Если (DataType* NextData = Super::GetAndLoadNextData())
470       Записывает в LastData значение CurrentData
471       Записывает в CurrentData значение NextData
473     Иначе
475       Вызывает ensureMsgf(false, TEXT("TNetRewindHistory: Serialization failed to get the next data."))
479   Перебор — for (DataType& Data : Super::DataHistory)
482     Если (bLegacyData)
484       Вызывает Data.ClearImplementationComponent()
485       Вызывает Data.ClearDeltaSourceData()
489 Иначе
491   Вызывает Ar.SerializeBits(&bOneEntry, 1)
493   Если (!bOneEntry)
495     Объявляет — uint32 NumFramesUnsigned = static_cast<uint32>(Super::NumFrames);
497     Объявляет — constexpr uint32 NumBitsNumFramesUnsigned = FMath::CeilLogTwo(NetworkPhysicsComponentConstants::MaxNumberOfElementsToNetwork);
498     Вызывает Ar.SerializeBits(&NumFramesUnsigned, NumBitsNumFramesUnsigned)
500     Записывает в Super::NumFrames значение static_cast<int32>(NumFramesUnsigned)
502   Иначе
504     Записывает в Super::NumFrames значение 1
507   Если (Super::NumFrames > GetMaxArraySize())
509     Вызывает UE_LOGF(LogChaos, Warning, "TNetRewindHistory: serialized array of size %d exceeds maximum size %d.", Super::NumFrames, GetMaxArraySize())
510     Вызывает Ar.SetError()
511     Завершает вызов без значения
514   Вызывает Super::DataHistory.SetNum(Super::NumFrames)
516   Цикл — for (int32 I = 0; I < Super::DataHistory.Num(); I++)
518     Объявляет — DataType& Data = Super::DataHistory[I];
521     Если (DataSetupFunction)
523       Вызывает DataSetupFunction(&Data, I)
527     Если (bLegacyData)
529       Если (I > 0)
531         Вызывает Data.SetDeltaSourceData(&Super::DataHistory[I - 1])
535     Вызывает NetSerializeData(Data, Ar, InPackageMap)
538   Перебор — for (DataType& Data : Super::DataHistory)
541     Если (bLegacyData)
543       Вызывает Data.ClearImplementationComponent()
544       Вызывает Data.ClearDeltaSourceData()
549 Вызывает Super::Initialize()
```

<a id="sym-1381514"></a>

## TNetRewindHistory::DebugData

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 553 · function

```
void TNetRewindHistory::DebugData(const Chaos::FBaseRewindHistory & DebugHistory,TArray<int32> & LocalFrames,TArray<int32> & ServerFrames,TArray<int32> & InputFrames)
```

AST · строки 553–572

```
555 Объявляет — const TNetRewindHistory& NetDebugHistory = static_cast<const TNetRewindHistory&>(DebugHistory);
557 Если (NetDebugHistory.NumFrames >= 0)
559   Вызывает LocalFrames.SetNum(NetDebugHistory.NumFrames)
560   Вызывает ServerFrames.SetNum(NetDebugHistory.NumFrames)
561   Вызывает InputFrames.SetNum(NetDebugHistory.NumFrames)
563   Объявляет — DataType FrameData;
564   Цикл — for (int32 FrameIndex = 0; FrameIndex < NetDebugHistory.NumFrames; ++FrameIndex)
566     Записывает в FrameData значение NetDebugHistory.DataHistory[FrameIndex]
567     Записывает в LocalFrames[FrameIndex] значение FrameData.LocalFrame
568     Записывает в ServerFrames[FrameIndex] значение FrameData.ServerFrame
569     Записывает в InputFrames[FrameIndex] значение FrameData.bDataAltered ? 1 : 0
```

<a id="sym-1381515"></a>

## TNetRewindHistory::DebugData

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 575 · function

```
void TNetRewindHistory::DebugData(const FString & DebugText)
```

AST · строки 575–594

```
577 Вызывает UE_LOGF(LogChaos, Log, "%ls", *DebugText)
578 Вызывает UE_LOGF(LogChaos, Log, "	NumFrames in data collection: %d", Super::NumFrames)
580 Если (Super::NumFrames >= 0)
582   Цикл — for (int32 FrameIndex = 0; FrameIndex < Super::NumFrames; ++FrameIndex)
584     Вызывает UE_LOGF(LogChaos, Log, "		Index: %d || LocalFrame = %d || ServerFrame = %d || bDataAltered = %d || bReceivedData = %d || bImportant = %d  ||  Data: %ls" , FrameIndex , Super::DataHistory[FrameIndex].LocalFrame , Super::DataHistory[FrameIndex].ServerFrame , Super::DataHistory[FrameIndex].bDataAltered , Super::DataHistory[FrameIndex].bReceivedData , Super::DataHistory[FrameIndex].bImportant , *Super::DataHistory[FrameIndex].DebugData())
```

<a id="sym-1381516"></a>

## TNetRewindHistory::GetMaxArraySize

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 599 · function

```
int32 TNetRewindHistory::GetMaxArraySize()
```

AST · строки 599–603

```
601 Объявляет — static int32 MaxArraySize = UPhysicsSettings::Get()->GetPhysicsHistoryCount() * 4;
602 Возвращает MaxArraySize
```

<a id="sym-1381517"></a>

## TNetRewindHistory::NetSerializeData

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 606 · function

```
bool TNetRewindHistory::NetSerializeData(DataType & FrameData,FArchive & Ar,UPackageMap * PackageMap) const
```

AST · строки 606–632

```
608 Объявляет — bool bOutSuccess = false;
609 Объявляет — UScriptStruct* ScriptStruct = DataType::StaticStruct();
610 Если (ScriptStruct->StructFlags & STRUCT_NetSerializeNative)
612   Вызывает ScriptStruct->GetCppStructOps()->NetSerialize(Ar, PackageMap, bOutSuccess, &FrameData)
614 Иначе
616   Вызывает UE_LOGF(LogChaos, Error, "TNetRewindHistory::NetSerializeData called on data struct %ls without a native NetSerialize", *ScriptStruct->GetName())
631 Возвращает bOutSuccess
```

<a id="sym-1381518"></a>

## FNetworkPhysicsActionPayload::~FNetworkPhysicsActionPayload

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 656 · prototype

```
FNetworkPhysicsActionPayload::~FNetworkPhysicsActionPayload()
```

Явное объявление · строки 656–656

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1381519"></a>

## FNetworkPhysicsActionPayload::GetAuthorStyle

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 666 · function

```
const EActionAuthorStyle FNetworkPhysicsActionPayload::GetAuthorStyle() const
```

AST · строки 666–666

```
666 Возвращает EActionAuthorStyle::Authority
```

<a id="sym-1381520"></a>

## FNetworkPhysicsActionPayload::IsNearlyEqual

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 677 · function

```
bool FNetworkPhysicsActionPayload::IsNearlyEqual(const FNetworkPhysicsActionPayload & Other) const
```

AST · строки 677–681

```
679 Вызывает ensureMsgf(false, TEXT("FNetworkPhysicsActionPayload::IsNearlyEqual is not overridden for an action."))
680 Возвращает false
```

<a id="sym-1381521"></a>

## FNetworkPhysicsActionPayload::DebugAction

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 683 · function

```
void FNetworkPhysicsActionPayload::DebugAction() const
```

AST · строки 683–683

```
683 Вызывает UE_LOGF(LogChaos, Log, "		DEBUG || ActionPayload || DebugAction() Not Implemented!")
```

<a id="sym-1381522"></a>

## FActionHistoryEntry::Reset

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 698 · function

```
void FActionHistoryEntry::Reset()
```

AST · строки 698–706

```
700 Вызывает ActionInstance.Reset()
701 Записывает в bActive значение false
702 Записывает в bApplied значение false
703 Записывает в bHasBeenQueuedForReplication значение false
704 Записывает в bReliable значение false
705 Записывает в bClaimedThisResim значение false
```

<a id="sym-1381523"></a>

## FActionHistoryFrameData::ResetForFrame

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 715 · function

```
void FActionHistoryFrameData::ResetForFrame(const int32 InLocalFrame)
```

AST · строки 715–719

```
717 Записывает в LocalFrame значение InLocalFrame
718 Вызывает Entries.Reset()
```

<a id="sym-1381524"></a>

## FActionHistoryFrameData::IsForFrame

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 721 · function

```
bool FActionHistoryFrameData::IsForFrame(const int32 InLocalFrame) const
```

Результат определяет оператор == для левого операнда LocalFrame и правого операнда InLocalFrame.

AST · строки 721–724

```
723 Возвращает LocalFrame == InLocalFrame
```

<a id="sym-1381525"></a>

## FActionHistoryLocation::IsValid

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 733 · function

```
bool FActionHistoryLocation::IsValid() const
```

AST · строки 733–736

```
735 Возвращает FrameIndex != INDEX_NONE && EntryIndex != INDEX_NONE
```

<a id="sym-1381526"></a>

## FActionHistory::Initialize

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 746 · function

```
void FActionHistory::Initialize(const int32 InHistorySize)
```

AST · строки 746–755

```
748 Записывает в HistorySize значение FMath::Max(1, InHistorySize)
749 Вызывает FrameHistory.SetNum(HistorySize)
751 Перебор — for (FActionHistoryFrameData& FrameData : FrameHistory)
753   Вызывает FrameData.ResetForFrame(INDEX_NONE)
```

<a id="sym-1381527"></a>

## FActionHistory::Reset

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 757 · function

```
void FActionHistory::Reset()
```

AST · строки 757–763

```
759 Перебор — for (FActionHistoryFrameData& FrameData : FrameHistory)
761   Вызывает FrameData.ResetForFrame(INDEX_NONE)
```

<a id="sym-1381528"></a>

## FActionHistory::IsInitialized

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 765 · function

```
bool FActionHistory::IsInitialized() const
```

AST · строки 765–768

```
767 Возвращает HistorySize > 0 && FrameHistory.Num() == HistorySize
```

<a id="sym-1381529"></a>

## FActionHistory::GetFrameIndex

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 770 · function

```
int32 FActionHistory::GetFrameIndex(const int32 LocalFrame) const
```

AST · строки 770–781

```
772 Вызывает check(IsInitialized())
774 Объявляет — int32 FrameIndex = LocalFrame % HistorySize;
775 Если (FrameIndex < 0)
777   Обновляет FrameIndex операцией += с HistorySize
780 Возвращает FrameIndex
```

<a id="sym-1381530"></a>

## FActionHistory::FindFrameData

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 783 · function

```
FActionHistoryFrameData * FActionHistory::FindFrameData(const int32 LocalFrame)
```

AST · строки 783–797

```
785 Если (IsInitialized() == false)
787   Возвращает nullptr
790 Объявляет — FActionHistoryFrameData& FrameData = FrameHistory[GetFrameIndex(LocalFrame)];
791 Если (FrameData.IsForFrame(LocalFrame))
793   Возвращает &FrameData
796 Возвращает nullptr
```

<a id="sym-1381531"></a>

## FActionHistory::FindFrameData

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 799 · function

```
const FActionHistoryFrameData * FActionHistory::FindFrameData(const int32 LocalFrame) const
```

AST · строки 799–813

```
801 Если (IsInitialized() == false)
803   Возвращает nullptr
806 Объявляет — const FActionHistoryFrameData& FrameData = FrameHistory[GetFrameIndex(LocalFrame)];
807 Если (FrameData.IsForFrame(LocalFrame))
809   Возвращает &FrameData
812 Возвращает nullptr
```

<a id="sym-1381532"></a>

## FActionHistory::FindOrAddFrameData

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 815 · function

```
FActionHistoryFrameData & FActionHistory::FindOrAddFrameData(const int32 LocalFrame)
```

Границы Ctags · строки 815–827

```
817 Вызывает check(IsInitialized())
819 Объявляет — FActionHistoryFrameData& FrameData = FrameHistory[GetFrameIndex(LocalFrame)];
820 Если (FrameData.IsForFrame(LocalFrame) == false)
823   Вызывает FrameData.ResetForFrame(LocalFrame)
826 Возвращает FrameData
```

<a id="sym-1381533"></a>

## FActionHistory::GetRef

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 832 · function

```
const FNetworkPhysicsActionPayload & FActionHistory::GetRef(const FActionInstance & ActionInstance)
```

Границы Ctags · строки 832–835

```
834 Возвращает ActionInstance.Get<FNetworkPhysicsActionPayload>()
```

<a id="sym-1381534"></a>

## FActionHistory::GetRefMutable

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 837 · function

```
FNetworkPhysicsActionPayload & FActionHistory::GetRefMutable(FActionInstance & ActionInstance)
```

Границы Ctags · строки 837–840

```
839 Возвращает ActionInstance.GetMutable<FNetworkPhysicsActionPayload>()
```

<a id="sym-1381535"></a>

## FActionHistory::IsUsableEntry

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 844 · function

```
bool FActionHistory::IsUsableEntry(const FActionHistoryEntry & Entry,const bool bAllowApplied)
```

AST · строки 844–858

```
846 Если (Entry.bActive == false)
848   Возвращает false
852 Если (bAllowApplied == false && Entry.bApplied == true)
854   Возвращает false
857 Возвращает Entry.ActionInstance.IsValid()
```

<a id="sym-1381536"></a>

## FActionHistory::SameConcreteType

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 860 · function

```
bool FActionHistory::SameConcreteType(const FActionInstance & AActionInstance,const FActionInstance & BActionInstance)
```

AST · строки 860–868

```
862 Если (AActionInstance.IsValid() == false || BActionInstance.IsValid() == false)
864   Возвращает false
867 Возвращает AActionInstance.GetScriptStruct() == BActionInstance.GetScriptStruct()
```

<a id="sym-1381537"></a>

## FActionHistory::HasSameValidActionId

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 870 · function

```
bool FActionHistory::HasSameValidActionId(const FActionInstance & AActionInstance,const FActionInstance & BActionInstance)
```

AST · строки 870–881

```
872 Объявляет — const FNetworkPhysicsActionPayload& AAction = GetRef(AActionInstance);
873 Объявляет — const FNetworkPhysicsActionPayload& BAction = GetRef(BActionInstance);
875 Если (AAction.ActionId == 0u)
877   Возвращает false
880 Возвращает AAction.ActionId == BAction.ActionId
```

<a id="sym-1381538"></a>

## FActionHistory::AreSourceEquivalent

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 884 · function

```
bool FActionHistory::AreSourceEquivalent(const FActionInstance & ExistingActionInstance,const FActionInstance & CandidateActionInstance)
```

AST · строки 884–895

```
886 Если (SameConcreteType(ExistingActionInstance, CandidateActionInstance) == false)
888   Возвращает false
891 Объявляет — const FNetworkPhysicsActionPayload& ExistingAction = GetRef(ExistingActionInstance);
892 Объявляет — const FNetworkPhysicsActionPayload& CandidateAction = GetRef(CandidateActionInstance);
894 Возвращает ExistingAction.SourceId == CandidateAction.SourceId
```

<a id="sym-1381539"></a>

## FActionHistory::AreEquivalent

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 898 · function

```
bool FActionHistory::AreEquivalent(const FActionInstance & ExistingActionInstance,const FActionInstance & CandidateActionInstance)
```

AST · строки 898–914

```
900 Если (SameConcreteType(ExistingActionInstance, CandidateActionInstance) == false)
902   Возвращает false
905 Объявляет — const FNetworkPhysicsActionPayload& ExistingAction = GetRef(ExistingActionInstance);
906 Объявляет — const FNetworkPhysicsActionPayload& CandidateAction = GetRef(CandidateActionInstance);
908 Если (ExistingAction.SourceId != CandidateAction.SourceId)
910   Возвращает false
913 Возвращает ExistingAction.IsNearlyEqual(CandidateAction)
```

<a id="sym-1381540"></a>

## FActionHistory::MakeCopy

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 921 · function

```
FActionInstance FActionHistory::MakeCopy(const FActionInstance & ActionInstance,const int32 LocalFrame,const int32 TickOffset,const uint16 OverrideActionId=0u,const bool bClearActionId=false) const
```

AST · строки 921–942

```
923 Объявляет — FActionInstance ActionInstanceCopy = ActionInstance;
924 Объявляет — FNetworkPhysicsActionPayload& ActionCopy = GetRefMutable(ActionInstanceCopy);
927 Если (ActionCopy.ServerFrame == INDEX_NONE)
929   Записывает в ActionCopy.ServerFrame значение LocalFrame + TickOffset
932 Если (OverrideActionId != 0u)
934   Записывает в ActionCopy.ActionId значение OverrideActionId
936 Иначе
936   Если (bClearActionId)
938     Записывает в ActionCopy.ActionId значение 0u
941 Возвращает ActionInstanceCopy
```

<a id="sym-1381541"></a>

## FActionHistory::FindActiveActionById

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 944 · function

```
FActionHistoryLocation FActionHistory::FindActiveActionById(const uint16 ActionId,const bool bIncludeApplied=false) const
```

AST · строки 944–979

```
946 Объявляет — FActionHistoryLocation FoundLocation;
948 Если (IsInitialized() == false || ActionId == 0u)
950   Возвращает FoundLocation
953 Цикл — for (int32 FrameIndex = 0; FrameIndex < FrameHistory.Num(); ++FrameIndex)
955   Объявляет — const FActionHistoryFrameData& FrameData = FrameHistory[FrameIndex];
956   Если (FrameData.LocalFrame == INDEX_NONE)
958     Переходит к следующей итерации — continue;
961   Цикл — for (int32 EntryIndex = 0; EntryIndex < FrameData.Entries.Num(); ++EntryIndex)
963     Объявляет — const FActionHistoryEntry& Entry = FrameData.Entries[EntryIndex];
964     Если (IsUsableEntry(Entry, bIncludeApplied) == false)
966       Переходит к следующей итерации — continue;
969     Если (GetRef(Entry.ActionInstance).ActionId == ActionId)
971       Записывает в FoundLocation.FrameIndex значение FrameIndex
972       Записывает в FoundLocation.EntryIndex значение EntryIndex
973       Возвращает FoundLocation
978 Возвращает FoundLocation
```

<a id="sym-1381542"></a>

## FActionHistory::FindEquivalentActionInRange

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 981 · function

```
FActionHistoryLocation FActionHistory::FindEquivalentActionInRange(const FActionInstance & CandidateActionInstance,const int32 MinLocalFrame,const int32 MaxLocalFrame,const bool bIncludeApplied=false,const bool bCheckSourceEquivalent=false,const bool bSkipClaimedThisResim=false) const
```

AST · строки 981–1036

```
983 Объявляет — FActionHistoryLocation FoundLocation;
985 Если (IsInitialized() == false || CandidateActionInstance.IsValid() == false)
987   Возвращает FoundLocation
990 Объявляет — const int32 StartLocalFrame = FMath::Min(MinLocalFrame, MaxLocalFrame);
991 Объявляет — const int32 EndLocalFrame = FMath::Max(MinLocalFrame, MaxLocalFrame);
993 Цикл — for (int32 QueryLocalFrame = StartLocalFrame; QueryLocalFrame <= EndLocalFrame; ++QueryLocalFrame)
995   Объявляет — const FActionHistoryFrameData* FrameData = FindFrameData(QueryLocalFrame);
996   Если (FrameData == nullptr)
998     Переходит к следующей итерации — continue;
1001   Цикл — for (int32 EntryIndex = 0; EntryIndex < FrameData->Entries.Num(); ++EntryIndex)
1003     Объявляет — const FActionHistoryEntry& Entry = FrameData->Entries[EntryIndex];
1004     Если (IsUsableEntry(Entry, bIncludeApplied) == false)
1006       Переходит к следующей итерации — continue;
1009     Если (bSkipClaimedThisResim && Entry.bClaimedThisResim)
1011       Переходит к следующей итерации — continue;
1014     Если (bCheckSourceEquivalent)
1016       Если (AreSourceEquivalent(Entry.ActionInstance, CandidateActionInstance))
1018         Записывает в FoundLocation.FrameIndex значение GetFrameIndex(QueryLocalFrame)
1019         Записывает в FoundLocation.EntryIndex значение EntryIndex
1020         Возвращает FoundLocation
1023     Иначе
1025       Если (AreEquivalent(Entry.ActionInstance, CandidateActionInstance))
1027         Записывает в FoundLocation.FrameIndex значение GetFrameIndex(QueryLocalFrame)
1028         Записывает в FoundLocation.EntryIndex значение EntryIndex
1029         Возвращает FoundLocation
1035 Возвращает FoundLocation
```

<a id="sym-1381543"></a>

## FActionHistory::HasEquivalentActionInRange

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 1038 · function

```
bool FActionHistory::HasEquivalentActionInRange(const FActionInstance & CandidateActionInstance,const int32 MinLocalFrame,const int32 MaxLocalFrame,const bool bIncludeApplied=false,const bool bCheckSourceEquivalent=false,const bool bSkipClaimedThisResim=false) const
```

AST · строки 1038–1041

```
1040 Возвращает FindEquivalentActionInRange(CandidateActionInstance, MinLocalFrame, MaxLocalFrame, bIncludeApplied, bCheckSourceEquivalent, bSkipClaimedThisResim).IsValid()
```

<a id="sym-1381544"></a>

## FActionHistory::AddAction

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 1043 · function

```
bool FActionHistory::AddAction(const FActionInstance & ActionInstance,const int32 LocalFrame,const int32 TickOffset,const uint16 OverrideActionId=0u,const bool bClearActionId=false,const bool bInReliable=false)
```

AST · строки 1043–1070

```
1046 Если (IsInitialized() == false || ActionInstance.IsValid() == false)
1048   Возвращает false
1051 Объявляет — FActionInstance ActionInstanceCopy = MakeCopy(ActionInstance, LocalFrame, TickOffset, OverrideActionId, bClearActionId);
1052 Объявляет — const FNetworkPhysicsActionPayload& ActionCopy = GetRef(ActionInstanceCopy);
1055 Если (ActionCopy.ActionId != 0u && FindActiveActionById(ActionCopy.ActionId, true).IsValid())
1057   Возвращает false
1060 Объявляет — FActionHistoryFrameData& FrameData = FindOrAddFrameData(LocalFrame);
1062 Объявляет — FActionHistoryEntry& NewEntry = FrameData.Entries.Emplace_GetRef();
1063 Записывает в NewEntry.ActionInstance значение MoveTemp(ActionInstanceCopy)
1064 Записывает в NewEntry.bActive значение true
1065 Записывает в NewEntry.bApplied значение false
1066 Записывает в NewEntry.bHasBeenQueuedForReplication значение false
1067 Записывает в NewEntry.bReliable значение bInReliable
1068 Записывает в NewEntry.bClaimedThisResim значение false
1069 Возвращает true
```

<a id="sym-1381545"></a>

## FActionHistory::ClearResimClaims

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 1073 · function

```
void FActionHistory::ClearResimClaims()
```

AST · строки 1073–1087

```
1075 Если (IsInitialized() == false)
1077   Завершает вызов без значения
1080 Перебор — for (FActionHistoryFrameData& FrameData : FrameHistory)
1082   Перебор — for (FActionHistoryEntry& Entry : FrameData.Entries)
1084     Записывает в Entry.bClaimedThisResim значение false
```

<a id="sym-1381546"></a>

## FActionHistory::MarkClaimed

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 1090 · function

```
bool FActionHistory::MarkClaimed(const FActionHistoryLocation & Location)
```

AST · строки 1090–1110

```
1092 Если (Location.IsValid() == false)
1094   Возвращает false
1097 Если (FrameHistory.IsValidIndex(Location.FrameIndex) == false)
1099   Возвращает false
1102 Объявляет — FActionHistoryFrameData& FrameData = FrameHistory[Location.FrameIndex];
1103 Если (FrameData.Entries.IsValidIndex(Location.EntryIndex) == false)
1105   Возвращает false
1108 Записывает в FrameData.Entries[Location.EntryIndex].bClaimedThisResim значение true
1109 Возвращает true
```

<a id="sym-1381547"></a>

## FActionHistory::GetAction

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 1112 · function

```
const FActionInstance * FActionHistory::GetAction(const FActionHistoryLocation & Location) const
```

AST · строки 1112–1139

```
1114 Если (Location.IsValid() == false)
1116   Возвращает nullptr
1119 Если (FrameHistory.IsValidIndex(Location.FrameIndex) == false)
1121   Возвращает nullptr
1124 Объявляет — const FActionHistoryFrameData& FrameData = FrameHistory[Location.FrameIndex];
1126 Если (FrameData.Entries.IsValidIndex(Location.EntryIndex) == false)
1128   Возвращает nullptr
1131 Объявляет — const FActionHistoryEntry& Entry = FrameData.Entries[Location.EntryIndex];
1133 Если (Entry.ActionInstance.IsValid() == false)
1135   Возвращает nullptr
1138 Возвращает &Entry.ActionInstance
```

<a id="sym-1381548"></a>

## FActionHistory::GetLocalFrame

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 1141 · function

```
int32 FActionHistory::GetLocalFrame(const FActionHistoryLocation & Location) const
```

AST · строки 1141–1154

```
1143 Если (Location.IsValid() == false)
1145   Возвращает INDEX_NONE
1148 Если (FrameHistory.IsValidIndex(Location.FrameIndex) == false)
1150   Возвращает INDEX_NONE
1153 Возвращает FrameHistory[Location.FrameIndex].LocalFrame
```

<a id="sym-1381549"></a>

## FActionHistory::Deactivate

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 1156 · function

```
bool FActionHistory::Deactivate(const FActionHistoryLocation & Location)
```

AST · строки 1156–1177

```
1158 Если (Location.IsValid() == false)
1160   Возвращает false
1163 Если (FrameHistory.IsValidIndex(Location.FrameIndex) == false)
1165   Возвращает false
1168 Объявляет — FActionHistoryFrameData& FrameData = FrameHistory[Location.FrameIndex];
1170 Если (FrameData.Entries.IsValidIndex(Location.EntryIndex) == false)
1172   Возвращает false
1175 Записывает в FrameData.Entries[Location.EntryIndex].bActive значение false
1176 Возвращает true
```

<a id="sym-1381550"></a>

## FActionHistory::DeactivateAllByActionId

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 1179 · function

```
bool FActionHistory::DeactivateAllByActionId(const uint16 ActionId)
```

AST · строки 1179–1211

```
1181 Объявляет — bool bDeactivatedAny = false;
1183 Если (IsInitialized() == false || ActionId == 0u)
1185   Возвращает false
1188 Перебор — for (FActionHistoryFrameData& FrameData : FrameHistory)
1190   Если (FrameData.LocalFrame == INDEX_NONE)
1192     Переходит к следующей итерации — continue;
1195   Перебор — for (FActionHistoryEntry& Entry : FrameData.Entries)
1197     Если (Entry.ActionInstance.IsValid() == false)
1199       Переходит к следующей итерации — continue;
1202     Если (GetRef(Entry.ActionInstance).ActionId == ActionId)
1204       Записывает в Entry.bActive значение false
1205       Записывает в bDeactivatedAny значение true
1210 Возвращает bDeactivatedAny
```

<a id="sym-1381551"></a>

## FActionHistory::DeactivateEquivalentActionsInRange

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 1213 · function

```
bool FActionHistory::DeactivateEquivalentActionsInRange(const FActionInstance & CandidateActionInstance,const int32 MinLocalFrame,const int32 MaxLocalFrame,const bool bCheckSourceEquivalent=false)
```

AST · строки 1213–1258

```
1215 Объявляет — bool bDeactivatedAny = false;
1217 Если (IsInitialized() == false || CandidateActionInstance.IsValid() == false)
1219   Возвращает false
1222 Объявляет — const int32 StartLocalFrame = FMath::Min(MinLocalFrame, MaxLocalFrame);
1223 Объявляет — const int32 EndLocalFrame = FMath::Max(MinLocalFrame, MaxLocalFrame);
1224 Объявляет — const uint16 CandidateActionId = GetRef(CandidateActionInstance).ActionId;
1226 Цикл — for (int32 QueryLocalFrame = StartLocalFrame; QueryLocalFrame <= EndLocalFrame; ++QueryLocalFrame)
1228   Объявляет — FActionHistoryFrameData* FrameData = FindFrameData(QueryLocalFrame);
1229   Если (FrameData == nullptr)
1231     Переходит к следующей итерации — continue;
1234   Перебор — for (FActionHistoryEntry& Entry : FrameData->Entries)
1236     Если (IsUsableEntry(Entry, /*bAllowApplied*/false) == false)
1238       Переходит к следующей итерации — continue;
1241     Объявляет — bool bMatches = CandidateActionId != 0u && GetRef(Entry.ActionInstance).ActionId == CandidateActionId;
1242     Если (!bMatches)
1244       Записывает в bMatches значение bCheckSourceEquivalent ? AreSourceEquivalent(Entry.ActionInstance, CandidateActionInstance) : AreEquivalent(Entry.ActionInstance, CandidateActionInstance)
1249     Если (bMatches)
1251       Записывает в Entry.bActive значение false
1252       Записывает в bDeactivatedAny значение true
1257 Возвращает bDeactivatedAny
```

<a id="sym-1381552"></a>

## FActionHistory::GetActionsToReplicate

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 1261 · function

```
void FActionHistory::GetActionsToReplicate(TArray<FActionInstance> & OutUnreliableActions,TArray<FActionInstance> & OutReliableActions,const bool bResetOutArray=true,const bool bMarkAsQueuedForReplication=true,const bool bOnlyActiveActions=true)
```

AST · строки 1261–1349

```
1263 Если (IsInitialized() == false)
1265   Завершает вызов без значения
1268 Если (bResetOutArray == true)
1270   Вызывает OutUnreliableActions.Reset()
1271   Вызывает OutReliableActions.Reset()
1274 Операция — struct FPendingReplicationLocation { int32 FrameIndex = INDEX_NONE; int32 EntryIndex = INDEX_NONE; int32 LocalFrame = INDEX_NONE; }
1281 Объявляет — TArray<FPendingReplicationLocation, TInlineAllocator<16>> PendingReplicationLocations;
1283 Цикл — for (int32 FrameIndex = 0; FrameIndex < FrameHistory.Num(); ++FrameIndex)
1285   Объявляет — const FActionHistoryFrameData& FrameData = FrameHistory[FrameIndex];
1287   Если (FrameData.LocalFrame == INDEX_NONE)
1289     Переходит к следующей итерации — continue;
1292   Цикл — for (int32 EntryIndex = 0; EntryIndex < FrameData.Entries.Num(); ++EntryIndex)
1294     Объявляет — const FActionHistoryEntry& Entry = FrameData.Entries[EntryIndex];
1296     Если (Entry.bHasBeenQueuedForReplication == true)
1298       Переходит к следующей итерации — continue;
1300     Если (bOnlyActiveActions == true && Entry.bActive == false)
1302       Переходит к следующей итерации — continue;
1304     Если (Entry.ActionInstance.IsValid() == false)
1306       Переходит к следующей итерации — continue;
1309     Объявляет — FPendingReplicationLocation& Location = PendingReplicationLocations.Emplace_GetRef();
1310     Записывает в Location.FrameIndex значение FrameIndex
1311     Записывает в Location.EntryIndex значение EntryIndex
1312     Записывает в Location.LocalFrame значение FrameData.LocalFrame
1317 Вызывает PendingReplicationLocations.Sort([](const FPendingReplicationLocation& A, const FPendingReplicationLocation& B) { if (A.LocalFrame != B.LocalFrame) { return A.LocalFrame < B.LocalFrame; } if (A.FrameIndex != B.FrameIndex) { return A.FrameIndex < B.FrameIndex; } return A.EntryIndex < B.EntryIndex; })
1330 Перебор — for (const FPendingReplicationLocation& Location : PendingReplicationLocations)
1332   Объявляет — FActionHistoryFrameData& FrameData = FrameHistory[Location.FrameIndex];
1333   Объявляет — FActionHistoryEntry& Entry = FrameData.Entries[Location.EntryIndex];
1335   Если (Entry.bReliable)
1337     Вызывает OutReliableActions.Add(Entry.ActionInstance)
1339   Иначе
1341     Вызывает OutUnreliableActions.Add(Entry.ActionInstance)
1344   Если (bMarkAsQueuedForReplication == true)
1346     Записывает в Entry.bHasBeenQueuedForReplication значение true
```

<a id="sym-1381553"></a>

## FActionHistory::GetActionsToReplicate::__anon654628b30202

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 1318 · function

```
FActionHistory::GetActionsToReplicate::__anon654628b30202(const FPendingReplicationLocation& A, const FPendingReplicationLocation& B)
```

Лямбда AST · строки 1318–1328

```
1317 Захват лямбды — []
1319 Если (A.LocalFrame != B.LocalFrame)
1321   Возвращает A.LocalFrame < B.LocalFrame
1323 Если (A.FrameIndex != B.FrameIndex)
1325   Возвращает A.FrameIndex < B.FrameIndex
1327 Возвращает A.EntryIndex < B.EntryIndex
```

<a id="sym-1381554"></a>

## FNetworkPhysicsRewindDataProxy::~FNetworkPhysicsRewindDataProxy

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 1364 · function

```
FNetworkPhysicsRewindDataProxy::~FNetworkPhysicsRewindDataProxy()
```

AST · строки 1364–1364

```
1364 Пустое тело функции.
```

<a id="sym-1381555"></a>

## FNetworkPhysicsRewindDataProxy::operator =

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 1365 · prototype

```
FNetworkPhysicsRewindDataProxy & FNetworkPhysicsRewindDataProxy::operator =(const FNetworkPhysicsRewindDataProxy & Other)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345117)

<a id="sym-1381556"></a>

## FNetworkPhysicsRewindDataProxy::operator ==

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 1368 · function

```
bool FNetworkPhysicsRewindDataProxy::operator ==(const FNetworkPhysicsRewindDataProxy & Other) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1368–1368

```
1368 Возвращает false
```

<a id="sym-1381557"></a>

## FNetworkPhysicsRewindDataProxy::NetSerializeBase

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 1371 · prototype

```
bool FNetworkPhysicsRewindDataProxy::NetSerializeBase(FArchive & Ar,class UPackageMap * Map,bool & bOutSuccess,TUniqueFunction<TUniquePtr<Chaos::FBaseRewindHistory> ()> CreateHistoryFunction,TUniqueFunction<const uint32 ()> GetLatestDeltaSourceIndex,TUniqueFunction<FNetworkPhysicsData * (const int32)> GetDeltaSourceData)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345114)

<a id="sym-1381558"></a>

## FNetworkPhysicsRewindDataProxyRPC::~FNetworkPhysicsRewindDataProxyRPC

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 1392 · function

```
FNetworkPhysicsRewindDataProxyRPC::~FNetworkPhysicsRewindDataProxyRPC()
```

AST · строки 1392–1392

```
1392 Пустое тело функции.
```

<a id="sym-1381559"></a>

## FNetworkPhysicsRewindDataProxyRPC::operator =

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 1393 · prototype

```
FNetworkPhysicsRewindDataProxyRPC & FNetworkPhysicsRewindDataProxyRPC::operator =(const FNetworkPhysicsRewindDataProxyRPC & Other)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345118)

<a id="sym-1381560"></a>

## FNetworkPhysicsRewindDataProxyRPC::operator ==

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 1396 · function

```
bool FNetworkPhysicsRewindDataProxyRPC::operator ==(const FNetworkPhysicsRewindDataProxyRPC & Other) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1396–1396

```
1396 Возвращает false
```

<a id="sym-1381561"></a>

## FNetworkPhysicsRewindDataProxyRPC::NetSerializeBase

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 1399 · function

```
bool FNetworkPhysicsRewindDataProxyRPC::NetSerializeBase(FArchive & Ar,class UPackageMap * Map,bool & bOutSuccess,TUniqueFunction<TUniquePtr<Chaos::FBaseRewindHistory> ()> CreateHistoryFunction,TUniqueFunction<const uint32 ()> GetLatestDeltaSourceIndex,TUniqueFunction<FNetworkPhysicsData * (const int32)> GetDeltaSourceData)
```

AST · строки 1399–1404

```
1402 Операция — Ar << Owner
1403 Возвращает Super::NetSerializeBase(Ar, Map, bOutSuccess, MoveTemp(CreateHistoryFunction), MoveTemp(GetLatestDeltaSourceIndex), MoveTemp(GetDeltaSourceData))
```

<a id="sym-1381562"></a>

## FNetworkPhysicsRewindDataInputProxy::NetSerialize

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 1415 · prototype

```
bool FNetworkPhysicsRewindDataInputProxy::NetSerialize(FArchive & Ar,class UPackageMap * Map,bool & bOutSuccess)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345122)

<a id="sym-1381563"></a>

## FNetworkPhysicsRewindDataOwnerInputProxy::NetSerialize

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 1436 · prototype

```
bool FNetworkPhysicsRewindDataOwnerInputProxy::NetSerialize(FArchive & Ar,class UPackageMap * Map,bool & bOutSuccess)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345126)

<a id="sym-1381564"></a>

## FNetworkPhysicsRewindDataRemoteInputProxy::NetSerialize

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 1457 · prototype

```
bool FNetworkPhysicsRewindDataRemoteInputProxy::NetSerialize(FArchive & Ar,class UPackageMap * Map,bool & bOutSuccess)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345130)

<a id="sym-1381565"></a>

## FNetworkPhysicsRewindDataStateProxy::NetSerialize

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 1478 · prototype

```
bool FNetworkPhysicsRewindDataStateProxy::NetSerialize(FArchive & Ar,class UPackageMap * Map,bool & bOutSuccess)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345134)

<a id="sym-1381566"></a>

## FNetworkPhysicsRewindDataImportantInputProxy::NetSerialize

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 1498 · prototype

```
bool FNetworkPhysicsRewindDataImportantInputProxy::NetSerialize(FArchive & Ar,class UPackageMap * Map,bool & bOutSuccess)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345138)

<a id="sym-1381567"></a>

## FNetworkPhysicsRewindDataImportantStateProxy::NetSerialize

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 1519 · prototype

```
bool FNetworkPhysicsRewindDataImportantStateProxy::NetSerialize(FArchive & Ar,class UPackageMap * Map,bool & bOutSuccess)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345142)

<a id="sym-1381568"></a>

## FNetworkPhysicsRewindDataDeltaSourceStateProxy::NetSerialize

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 1541 · prototype

```
bool FNetworkPhysicsRewindDataDeltaSourceStateProxy::NetSerialize(FArchive & Ar,class UPackageMap * Map,bool & bOutSuccess)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345151)

<a id="sym-1381569"></a>

## FNetworkPhysicsRewindDataDeltaSourceInputProxy::NetSerialize

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 1565 · prototype

```
bool FNetworkPhysicsRewindDataDeltaSourceInputProxy::NetSerialize(FArchive & Ar,class UPackageMap * Map,bool & bOutSuccess)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345146)

<a id="sym-1381570"></a>

## FNetworkPhysicsCallback::FNetworkPhysicsCallback

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 1587 · function

```
FNetworkPhysicsCallback::FNetworkPhysicsCallback(UWorld * InWorld)
```

AST · строки 1587–1588

```
1587 Инициализирует — : World(InWorld)
1588 Пустое тело функции.
```

<a id="sym-1381571"></a>

## FNetworkPhysicsCallback::InjectInputs_External

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 1599 · prototype

```
void FNetworkPhysicsCallback::InjectInputs_External(int32 PhysicsStep,int32 NumSteps)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345156)

Комментарий исходника

```
Rewind API
```

<a id="sym-1381572"></a>

## FNetworkPhysicsCallback::ProcessInputs_External

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 1600 · prototype

```
void FNetworkPhysicsCallback::ProcessInputs_External(int32 PhysicsStep,const TArray<Chaos::FSimCallbackInputAndObject> & SimCallbackInputs)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345157)

<a id="sym-1381573"></a>

## FNetworkPhysicsCallback::PreProcessInputs_Internal

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 1601 · prototype

```
void FNetworkPhysicsCallback::PreProcessInputs_Internal(int32 PhysicsStep)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345158)

<a id="sym-1381574"></a>

## FNetworkPhysicsCallback::ProcessInputs_Internal

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 1602 · prototype

```
void FNetworkPhysicsCallback::ProcessInputs_Internal(int32 PhysicsStep,const TArray<Chaos::FSimCallbackInputAndObject> & SimCallbackInputs)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345159)

<a id="sym-1381575"></a>

## FNetworkPhysicsCallback::PostProcessInputs_Internal

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 1603 · prototype

```
void FNetworkPhysicsCallback::PostProcessInputs_Internal(int32 PhysicsStep)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345160)

<a id="sym-1381576"></a>

## FNetworkPhysicsCallback::PreResimStep_Internal

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 1604 · prototype

```
void FNetworkPhysicsCallback::PreResimStep_Internal(int32 PhysicsStep,bool bFirst)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345161)

<a id="sym-1381577"></a>

## FNetworkPhysicsCallback::PostResimStep_Internal

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 1605 · prototype

```
void FNetworkPhysicsCallback::PostResimStep_Internal(int32 PhysicsStep)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345162)

<a id="sym-1381578"></a>

## FNetworkPhysicsCallback::TriggerRewindIfNeeded_Internal

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 1606 · prototype

```
int32 FNetworkPhysicsCallback::TriggerRewindIfNeeded_Internal(int32 LatestStepCompleted)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345164)

<a id="sym-1381579"></a>

## FNetworkPhysicsCallback::RegisterRewindableSimCallback_Internal

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 1607 · function

```
void FNetworkPhysicsCallback::RegisterRewindableSimCallback_Internal(Chaos::ISimCallbackObject * SimCallbackObject)
```

AST · строки 1607–1613

```
1609 Если (SimCallbackObject && SimCallbackObject->HasOption(Chaos::ESimCallbackOptions::Rewind))
1611   Вызывает RewindableCallbackObjects.Add(SimCallbackObject)
```

<a id="sym-1381580"></a>

## FNetworkPhysicsCallback::UnregisterRewindableSimCallback_Internal

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 1615 · function

```
void FNetworkPhysicsCallback::UnregisterRewindableSimCallback_Internal(Chaos::ISimCallbackObject * SimCallbackObject)
```

Передаёт управление RewindableCallbackObjects.Remove с аргументами SimCallbackObject. Сам вызов записан как отдельная инструкция.

AST · строки 1615–1618

```
1617 Вызывает RewindableCallbackObjects.Remove(SimCallbackObject)
```

<a id="sym-1381581"></a>

## FNetworkPhysicsCallback::AddResimulationRequest_Internal

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 1621 · prototype

```
void FNetworkPhysicsCallback::AddResimulationRequest_Internal(const int32 PhysicsStep,const float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345163)

Комментарий исходника

```
Add potential resimulation requests to the rewind data
```

<a id="sym-1381582"></a>

## UNetworkPhysicsSystem::UNetworkPhysicsSystem

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 1640 · prototype

```
UNetworkPhysicsSystem::UNetworkPhysicsSystem()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345165)

<a id="sym-1381583"></a>

## UNetworkPhysicsSystem::Initialize

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 1645 · prototype

```
void UNetworkPhysicsSystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345166)

Комментарий исходника

```
Subsystem Init/Deinit
```

<a id="sym-1381584"></a>

## UNetworkPhysicsSystem::Deinitialize

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 1646 · prototype

```
void UNetworkPhysicsSystem::Deinitialize()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345167)

<a id="sym-1381585"></a>

## UNetworkPhysicsSystem::OnWorldPostInit

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 1649 · prototype

```
void UNetworkPhysicsSystem::OnWorldPostInit(UWorld * World,const UWorld::InitializationValues)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345168)

Комментарий исходника

```
Delegate at world init
```

<a id="sym-1381586"></a>

## FNetworkPhysicsPayload::~FNetworkPhysicsPayload

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 1660 · prototype

```
FNetworkPhysicsPayload::~FNetworkPhysicsPayload()
```

Явное объявление · строки 1660–1660

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1381587"></a>

## FNetworkPhysicsPayload::InterpolateData

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 1673 · function

```
void FNetworkPhysicsPayload::InterpolateData(const FNetworkPhysicsPayload & MinData,const FNetworkPhysicsPayload & MaxData,float LerpAlpha)
```

AST · строки 1673–1673

```
1673 Пустое тело функции.
```

<a id="sym-1381588"></a>

## FNetworkPhysicsPayload::MergeData

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 1686 · function

```
void FNetworkPhysicsPayload::MergeData(const FNetworkPhysicsPayload & FromData)
```

AST · строки 1686–1686

```
1686 Пустое тело функции.
```

<a id="sym-1381589"></a>

## FNetworkPhysicsPayload::DecayData

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 1693 · function

```
void FNetworkPhysicsPayload::DecayData(float DecayAmount)
```

AST · строки 1693–1693

```
1693 Пустое тело функции.
```

<a id="sym-1381590"></a>

## FNetworkPhysicsPayload::CompareData

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 1700 · function

```
bool FNetworkPhysicsPayload::CompareData(const FNetworkPhysicsPayload & PredictedData) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1700–1700

```
1700 Возвращает true
```

<a id="sym-1381591"></a>

## FNetworkPhysicsPayload::DebugData

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 1703 · function

```
const FString FNetworkPhysicsPayload::DebugData()
```

AST · строки 1703–1703

```
1703 Возвращает FString(" - DebugData() not implemented - ")
```

<a id="sym-1381592"></a>

## FNetworkPhysicsPayload::DebugData

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 1704 · function

```
const FString FNetworkPhysicsPayload::DebugData() const
```

AST · строки 1704–1704

```
1704 Возвращает FString(" - DebugData() not implemented - ")
```

<a id="sym-1381593"></a>

## FNetworkPhysicsPayload::PrepareFrame

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 1715 · function

```
void FNetworkPhysicsPayload::PrepareFrame(int32 CurrentFrame,bool bIsServer,int32 ClientFrameOffset)
```

AST · строки 1715–1722

```
1717 Записывает в LocalFrame значение CurrentFrame
1718 Записывает в ServerFrame значение bIsServer ? CurrentFrame : CurrentFrame + ClientFrameOffset
1719 Записывает в bDataAltered значение false
1720 Записывает в bReceivedData значение false
1721 Записывает в bImportant значение false
```

<a id="sym-1381594"></a>

## FNetworkPhysicsPayload::DoInterpolateData

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 1726 · function

```
void FNetworkPhysicsPayload::DoInterpolateData(const FNetworkPhysicsPayload & MinData,const FNetworkPhysicsPayload & MaxData)
```

AST · строки 1726–1735

```
1728 Объявляет — float LerpAlpha = 0.5f;
1729 Если (MaxData.LocalFrame != MinData.LocalFrame)
1731   Записывает в LerpAlpha значение static_cast<float>(LocalFrame - MinData.LocalFrame) / static_cast<float>(MaxData.LocalFrame - MinData.LocalFrame)
1732   Записывает в LerpAlpha значение FMath::Clamp(LerpAlpha, 0.0f, 1.0f)
1734 Вызывает InterpolateData(MinData, MaxData, LerpAlpha)
```

<a id="sym-1381595"></a>

## FNetworkPhysicsDataCollection::UpdateLocalFrameFromServerFrame

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 1756 · function

```
void FNetworkPhysicsDataCollection::UpdateLocalFrameFromServerFrame(const int32 ClientFrameOffset) const
```

AST · строки 1756–1765

```
1758 Перебор — for (const TInstancedStruct<FNetworkPhysicsPayload>& DataInstance : DataArray)
1760   Если (const FNetworkPhysicsPayload* Data = DataInstance.GetPtr<FNetworkPhysicsPayload>())
1762     Записывает в Data->LocalFrame значение Data->ServerFrame - ClientFrameOffset
```

<a id="sym-1381596"></a>

## FNetworkPhysicsDataCollection::DebugCollection

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 1767 · function

```
void FNetworkPhysicsDataCollection::DebugCollection(const FString & DebugText) const
```

AST · строки 1767–1796

```
1769 Вызывает UE_LOGF(LogChaos, Log, "%ls", *DebugText)
1770 Вызывает UE_LOGF(LogChaos, Log, "	NumFrames in data collection: %d", DataArray.Num())
1772 Если (DataArray.Num() >= 0)
1774   Цикл — for (int32 FrameIndex = 0; FrameIndex < DataArray.Num(); ++FrameIndex)
1776     Объявляет — const TInstancedStruct<FNetworkPhysicsPayload>& DataInstance = DataArray[FrameIndex];
1777     Объявляет — const FNetworkPhysicsPayload* Data = DataInstance.GetPtr<FNetworkPhysicsPayload>();
1779     Если (Data)
1781       Вызывает UE_LOGF(LogChaos, Log, "		Index: %d || LocalFrame = %d || ServerFrame = %d || bDataAltered = %d || bReceivedData = %d || bImportant = %d  ||  Data: %ls" , FrameIndex , Data->LocalFrame , Data->ServerFrame , Data->bDataAltered , Data->bReceivedData , Data->bImportant , *Data->DebugData())
1790     Иначе
1792       Вызывает UE_LOGF(LogChaos, Log, "		No data in collection")
```

<a id="sym-1381597"></a>

## INetworkPhysicsInputState_External::~INetworkPhysicsInputState_External

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 1804 · prototype

```
INetworkPhysicsInputState_External::~INetworkPhysicsInputState_External()
```

Явное объявление · строки 1804–1804

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1381598"></a>

## INetworkPhysicsInputState_External::ValidateInput

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 1807 · prototype

```
void INetworkPhysicsInputState_External::ValidateInput(FNetworkPhysicsPayload & Input) const
```

Явное объявление · строки 1807–1807

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1381599"></a>

## TNetworkPhysicsInputState_External::~TNetworkPhysicsInputState_External

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 1814 · prototype

```
TNetworkPhysicsInputState_External::~TNetworkPhysicsInputState_External()
```

Явное объявление · строки 1814–1814

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1381600"></a>

## TNetworkPhysicsInputState_External::ValidateInput

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 1818 · function

```
void TNetworkPhysicsInputState_External::ValidateInput(FNetworkPhysicsPayload & Input) const
```

AST · строки 1818–1818

```
1818 Вызывает ValidateInput_External(static_cast<InputType&>(Input))
```

<a id="sym-1381601"></a>

## TNetworkPhysicsInputState_External::ValidateInput_External

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 1824 · prototype

```
void TNetworkPhysicsInputState_External::ValidateInput_External(InputType & Input) const
```

Явное объявление · строки 1824–1824

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1381602"></a>

## INetworkPhysicsActionHandler_Internal::~INetworkPhysicsActionHandler_Internal

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 1831 · prototype

```
INetworkPhysicsActionHandler_Internal::~INetworkPhysicsActionHandler_Internal()
```

Явное объявление · строки 1831–1831

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1381603"></a>

## INetworkPhysicsActionHandler_Internal::ApplyAction_Internal

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 1834 · prototype

```
void INetworkPhysicsActionHandler_Internal::ApplyAction_Internal(const TInstancedStruct<FNetworkPhysicsActionPayload> & ActionInstance)
```

Явное объявление · строки 1834–1834

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1381604"></a>

## INetworkPhysicsInputState_Internal::~INetworkPhysicsInputState_Internal

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 1841 · prototype

```
INetworkPhysicsInputState_Internal::~INetworkPhysicsInputState_Internal()
```

Явное объявление · строки 1841–1841

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1381605"></a>

## INetworkPhysicsInputState_Internal::BuildInput

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 1844 · prototype

```
void INetworkPhysicsInputState_Internal::BuildInput(FNetworkPhysicsPayload & Input) const
```

Явное объявление · строки 1844–1844

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1381606"></a>

## INetworkPhysicsInputState_Internal::ValidateInput

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 1845 · prototype

```
void INetworkPhysicsInputState_Internal::ValidateInput(FNetworkPhysicsPayload & Input) const
```

Явное объявление · строки 1845–1845

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1381607"></a>

## INetworkPhysicsInputState_Internal::ApplyInput

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 1846 · prototype

```
void INetworkPhysicsInputState_Internal::ApplyInput(const FNetworkPhysicsPayload & Input)
```

Явное объявление · строки 1846–1846

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1381608"></a>

## INetworkPhysicsInputState_Internal::BuildState

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 1848 · prototype

```
void INetworkPhysicsInputState_Internal::BuildState(FNetworkPhysicsPayload & State) const
```

Явное объявление · строки 1848–1848

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1381609"></a>

## INetworkPhysicsInputState_Internal::ApplyState

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 1849 · prototype

```
void INetworkPhysicsInputState_Internal::ApplyState(const FNetworkPhysicsPayload & State)
```

Явное объявление · строки 1849–1849

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1381610"></a>

## TNetworkPhysicsInputState_Internal::~TNetworkPhysicsInputState_Internal

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 1856 · prototype

```
TNetworkPhysicsInputState_Internal::~TNetworkPhysicsInputState_Internal()
```

Явное объявление · строки 1856–1856

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1381611"></a>

## TNetworkPhysicsInputState_Internal::BuildInput

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 1860 · function

```
void TNetworkPhysicsInputState_Internal::BuildInput(FNetworkPhysicsPayload & Input) const
```

AST · строки 1860–1860

```
1860 Вызывает BuildInput_Internal(static_cast<InputType&>(Input))
```

<a id="sym-1381612"></a>

## TNetworkPhysicsInputState_Internal::ValidateInput

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 1861 · function

```
void TNetworkPhysicsInputState_Internal::ValidateInput(FNetworkPhysicsPayload & Input) const
```

AST · строки 1861–1861

```
1861 Вызывает ValidateInput_Internal(static_cast<InputType&>(Input))
```

<a id="sym-1381613"></a>

## TNetworkPhysicsInputState_Internal::ApplyInput

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 1862 · function

```
void TNetworkPhysicsInputState_Internal::ApplyInput(const FNetworkPhysicsPayload & Input)
```

AST · строки 1862–1862

```
1862 Вызывает ApplyInput_Internal(static_cast<const InputType&>(Input))
```

<a id="sym-1381614"></a>

## TNetworkPhysicsInputState_Internal::BuildState

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 1864 · function

```
void TNetworkPhysicsInputState_Internal::BuildState(FNetworkPhysicsPayload & State) const
```

AST · строки 1864–1864

```
1864 Вызывает BuildState_Internal(static_cast<StateType&>(State))
```

<a id="sym-1381615"></a>

## TNetworkPhysicsInputState_Internal::ApplyState

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 1865 · function

```
void TNetworkPhysicsInputState_Internal::ApplyState(const FNetworkPhysicsPayload & State)
```

AST · строки 1865–1865

```
1865 Вызывает ApplyState_Internal(static_cast<const StateType&>(State))
```

<a id="sym-1381616"></a>

## TNetworkPhysicsInputState_Internal::BuildInput_Internal

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 1869 · prototype

```
void TNetworkPhysicsInputState_Internal::BuildInput_Internal(InputType & Input) const
```

Явное объявление · строки 1869–1869

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1381617"></a>

## TNetworkPhysicsInputState_Internal::ValidateInput_Internal

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 1874 · prototype

```
void TNetworkPhysicsInputState_Internal::ValidateInput_Internal(InputType & Input) const
```

Явное объявление · строки 1874–1874

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1381618"></a>

## TNetworkPhysicsInputState_Internal::ApplyInput_Internal

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 1877 · prototype

```
void TNetworkPhysicsInputState_Internal::ApplyInput_Internal(const InputType & Input)
```

Явное объявление · строки 1877–1877

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1381619"></a>

## TNetworkPhysicsInputState_Internal::BuildState_Internal

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 1880 · prototype

```
void TNetworkPhysicsInputState_Internal::BuildState_Internal(StateType & State) const
```

Явное объявление · строки 1880–1880

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1381620"></a>

## TNetworkPhysicsInputState_Internal::ApplyState_Internal

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 1883 · prototype

```
void TNetworkPhysicsInputState_Internal::ApplyState_Internal(const StateType & State)
```

Явное объявление · строки 1883–1883

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1381621"></a>

## FNetworkPhysicsData::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 1895 · prototype

```
FNetworkPhysicsData::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1381622"></a>

## FNetworkPhysicsData::~FNetworkPhysicsData

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 1899 · prototype

```
FNetworkPhysicsData::~FNetworkPhysicsData()
```

Явное объявление · строки 1899–1899

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1381623"></a>

## FNetworkPhysicsData::FNetworkPhysicsData

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 1900 · prototype

```
FNetworkPhysicsData::FNetworkPhysicsData(const FNetworkPhysicsData &)
```

Явное объявление · строки 1900–1900

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1381624"></a>

## FNetworkPhysicsData::FNetworkPhysicsData

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 1901 · prototype

```
FNetworkPhysicsData::FNetworkPhysicsData(FNetworkPhysicsData &&)
```

Явное объявление · строки 1901–1901

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1381625"></a>

## FNetworkPhysicsData::operator =

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 1902 · prototype

```
FNetworkPhysicsData & FNetworkPhysicsData::operator =(const FNetworkPhysicsData &)
```

Явное объявление · строки 1902–1902

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1381626"></a>

## FNetworkPhysicsData::operator =

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 1903 · prototype

```
FNetworkPhysicsData & FNetworkPhysicsData::operator =(FNetworkPhysicsData &&)
```

Явное объявление · строки 1903–1903

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1381627"></a>

## FNetworkPhysicsData::SetImplementationComponent

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 1917 · function

```
void FNetworkPhysicsData::SetImplementationComponent(UActorComponent * InImplementationComponent)
```

AST · строки 1917–1920

```
1919 Записывает в ImplementationComponent значение TStrongObjectPtr<UActorComponent>(InImplementationComponent)
```

<a id="sym-1381628"></a>

## FNetworkPhysicsData::ClearImplementationComponent

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 1921 · function

```
void FNetworkPhysicsData::ClearImplementationComponent()
```

Выполняет присваивание ImplementationComponent из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1921–1921

```
1921 Записывает в ImplementationComponent значение nullptr
```

<a id="sym-1381629"></a>

## FNetworkPhysicsData::SetDeltaSourceData

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 1928 · function

```
void FNetworkPhysicsData::SetDeltaSourceData(FNetworkPhysicsData * InDeltaSourceData)
```

AST · строки 1928–1932

```
1930 Записывает в DeltaSourceData значение InDeltaSourceData
1931 Записывает в bIsUsingDeltaSerialization значение DeltaSourceData != nullptr
```

<a id="sym-1381630"></a>

## FNetworkPhysicsData::ClearDeltaSourceData

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 1933 · function

```
void FNetworkPhysicsData::ClearDeltaSourceData()
```

AST · строки 1933–1937

```
1935 Записывает в DeltaSourceData значение nullptr
1936 Записывает в bIsUsingDeltaSerialization значение false
```

<a id="sym-1381631"></a>

## FNetworkPhysicsData::SerializeFrames

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 1940 · function

```
void FNetworkPhysicsData::SerializeFrames(FArchive & Ar)
```

AST · строки 1940–2008

```
1943 Если (DeltaSourceData)
1945   Объявляет — uint32 ServerFrameUnsigned = 0;
1947   Объявляет — bool bIncrememtalFrame = false;
1948   Если (Ar.IsSaving())
1950     Записывает в bIncrememtalFrame значение ServerFrame == (DeltaSourceData->ServerFrame + 1)
1952     Вызывает Ar.SerializeBits(&bIncrememtalFrame, 1)
1955     Если (!bIncrememtalFrame)
1957       Объявляет — int32 FrameDelta = ServerFrame - DeltaSourceData->ServerFrame;
1958       Объявляет — bool bFrameDeltaNegative = FrameDelta < 0;
1960       Вызывает Ar.SerializeBits(&bFrameDeltaNegative, 1)
1962       Объявляет — uint32 FrameDeltaUnsigned = FMath::Abs(FrameDelta);
1964       Вызывает Ar.SerializeIntPacked(FrameDeltaUnsigned)
1968   Иначе
1970     Вызывает Ar.SerializeBits(&bIncrememtalFrame, 1)
1971     Если (!bIncrememtalFrame)
1973       Объявляет — bool bFrameDeltaNegative = false;
1974       Вызывает Ar.SerializeBits(&bFrameDeltaNegative, 1)
1975       Объявляет — uint32 FrameDeltaUnsigned = 0;
1976       Вызывает Ar.SerializeIntPacked(FrameDeltaUnsigned)
1979       Записывает в ServerFrame значение bFrameDeltaNegative ? (DeltaSourceData->ServerFrame - FrameDeltaUnsigned) : (DeltaSourceData->ServerFrame + FrameDeltaUnsigned)
1981     Иначе
1984       Записывает в ServerFrame значение DeltaSourceData->ServerFrame + 1
1987     Записывает в LocalFrame значение ServerFrame
1990 Иначе
1992   Объявляет — uint32 ServerFrameUnsigned = 0;
1993   Если (Ar.IsSaving())
1995     Вызывает check((ServerFrame + 1) >= 0)
1996     Записывает в ServerFrameUnsigned значение static_cast<uint32>(ServerFrame + 1)
1998     Вызывает Ar.SerializeIntPacked(ServerFrameUnsigned)
2001   Иначе
2003     Вызывает Ar.SerializeIntPacked(ServerFrameUnsigned)
2004     Записывает в ServerFrame значение static_cast<int32>(ServerFrameUnsigned) - 1
2005     Записывает в LocalFrame значение ServerFrame
```

<a id="sym-1381632"></a>

## FNetworkPhysicsData::SetImportant

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2012 · function

```
void FNetworkPhysicsData::SetImportant(bool bIsImportant)
```

Выполняет присваивание bImportant из bIsImportant. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2012–2015

```
2014 Записывает в bImportant значение bIsImportant
```

<a id="sym-1381633"></a>

## FNetworkPhysicsData::ApplyData

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2018 · function

```
void FNetworkPhysicsData::ApplyData(UActorComponent * NetworkComponent) const
```

AST · строки 2018–2018

```
2018 Пустое тело функции.
```

<a id="sym-1381634"></a>

## FNetworkPhysicsData::BuildData

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2021 · function

```
void FNetworkPhysicsData::BuildData(const UActorComponent * NetworkComponent)
```

AST · строки 2021–2021

```
2021 Пустое тело функции.
```

<a id="sym-1381635"></a>

## FNetworkPhysicsData::InterpolateData

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2028 · function

```
void FNetworkPhysicsData::InterpolateData(const FNetworkPhysicsData & MinData,const FNetworkPhysicsData & MaxData)
```

AST · строки 2028–2028

```
2028 Пустое тело функции.
```

<a id="sym-1381636"></a>

## FNetworkPhysicsData::DecayData

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2035 · function

```
void FNetworkPhysicsData::DecayData(float DecayAmount)
```

AST · строки 2035–2035

```
2035 Пустое тело функции.
```

<a id="sym-1381637"></a>

## FNetworkPhysicsData::MergeData

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2048 · function

```
void FNetworkPhysicsData::MergeData(const FNetworkPhysicsData & FromData)
```

AST · строки 2048–2048

```
2048 Пустое тело функции.
```

<a id="sym-1381638"></a>

## FNetworkPhysicsData::ValidateData

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2054 · function

```
void FNetworkPhysicsData::ValidateData(const UActorComponent * NetworkComponent)
```

AST · строки 2054–2054

```
2054 Пустое тело функции.
```

<a id="sym-1381639"></a>

## FNetworkPhysicsData::CompareData

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2061 · function

```
bool FNetworkPhysicsData::CompareData(const FNetworkPhysicsData & PredictedData)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2061–2061

```
2061 Возвращает true
```

<a id="sym-1381640"></a>

## FNetworkPhysicsData::DebugData

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2064 · function

```
const FString FNetworkPhysicsData::DebugData()
```

AST · строки 2064–2064

```
2064 Возвращает FString(" - DebugData() not implemented - ")
```

<a id="sym-1381641"></a>

## FNetworkPhysicsData::operator ==

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2066 · function

```
bool FNetworkPhysicsData::operator ==(const FNetworkPhysicsData & Other) const
```

AST · строки 2066–2069

```
2068 Возвращает ServerFrame == Other.ServerFrame && LocalFrame == Other.LocalFrame
```

<a id="sym-1381642"></a>

## FNetworkPhysicsData::DoInterpolateData

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2073 · function

```
void FNetworkPhysicsData::DoInterpolateData(const FNetworkPhysicsPayload & MinData,const FNetworkPhysicsPayload & MaxData)
```

AST · строки 2073–2073

```
2073 Вызывает this->InterpolateData(static_cast<const FNetworkPhysicsData&>(MinData), static_cast<const FNetworkPhysicsData&>(MaxData))
```

<a id="sym-1381643"></a>

## FNetworkPhysicsData::MergeData

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2074 · function

```
void FNetworkPhysicsData::MergeData(const FNetworkPhysicsPayload & FromData)
```

AST · строки 2074–2074

```
2074 Вызывает this->MergeData(static_cast<const FNetworkPhysicsData&>(FromData))
```

<a id="sym-1381644"></a>

## FNetworkPhysicsData::CompareData

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2075 · function

```
bool FNetworkPhysicsData::CompareData(const FNetworkPhysicsPayload & PredictedData) const
```

AST · строки 2075–2075

```
2075 Возвращает const_cast<FNetworkPhysicsData*>(this)->CompareData(static_cast<const FNetworkPhysicsData&>(PredictedData))
```

<a id="sym-1381645"></a>

## FNetworkPhysicsDataHelper::~FNetworkPhysicsDataHelper

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2082 · prototype

```
FNetworkPhysicsDataHelper::~FNetworkPhysicsDataHelper()
```

Явное объявление · строки 2082–2082

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1381646"></a>

## FNetworkPhysicsDataHelper::GetTypeId

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2083 · prototype

```
const void * FNetworkPhysicsDataHelper::GetTypeId() const
```

Явное объявление · строки 2083–2083

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1381647"></a>

## FNetworkPhysicsDataHelper::Clone

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2084 · prototype

```
TUniquePtr<FNetworkPhysicsDataHelper> FNetworkPhysicsDataHelper::Clone() const
```

Явное объявление · строки 2084–2084

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1381648"></a>

## FNetworkPhysicsDataHelper::CreateUniqueData

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2085 · prototype

```
TUniquePtr<FNetworkPhysicsPayload> FNetworkPhysicsDataHelper::CreateUniqueData() const
```

Явное объявление · строки 2085–2085

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1381649"></a>

## FNetworkPhysicsDataHelper::CreateUniqueRewindHistory

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2086 · prototype

```
TUniquePtr<Chaos::FBaseRewindHistory> FNetworkPhysicsDataHelper::CreateUniqueRewindHistory(const int32 Size) const
```

Явное объявление · строки 2086–2086

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1381650"></a>

## FNetworkPhysicsDataHelper::IsUsingLegacyData

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2087 · prototype

```
bool FNetworkPhysicsDataHelper::IsUsingLegacyData()
```

Явное объявление · строки 2087–2087

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1381651"></a>

## FNetworkPhysicsDataHelper::CopyData

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2090 · prototype

```
void FNetworkPhysicsDataHelper::CopyData(const FNetworkPhysicsDataCollection & From,Chaos::FBaseRewindHistory * To)
```

Явное объявление · строки 2090–2090

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1381652"></a>

## FNetworkPhysicsDataHelper::CopyData

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2093 · prototype

```
void FNetworkPhysicsDataHelper::CopyData(const Chaos::FBaseRewindHistory * From,FNetworkPhysicsDataCollection & To)
```

Явное объявление · строки 2093–2093

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1381653"></a>

## FNetworkPhysicsDataHelper::CopyIncrementalData

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2096 · prototype

```
void FNetworkPhysicsDataHelper::CopyIncrementalData(const Chaos::FBaseRewindHistory * From,FNetworkPhysicsDataCollection & To)
```

Явное объявление · строки 2096–2096

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1381654"></a>

## FNetworkPhysicsDataHelper::CopyAlteredData

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2099 · prototype

```
bool FNetworkPhysicsDataHelper::CopyAlteredData(const Chaos::FBaseRewindHistory * From,FNetworkPhysicsDataCollection & To)
```

Явное объявление · строки 2099–2099

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1381655"></a>

## FNetworkPhysicsDataHelper::CopyDataGrowingOrdered

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2102 · prototype

```
void FNetworkPhysicsDataHelper::CopyDataGrowingOrdered(const FNetworkPhysicsDataCollection & From,Chaos::FBaseRewindHistory * To)
```

Явное объявление · строки 2102–2102

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1381656"></a>

## FNetworkPhysicsDataHelper::ValidateData

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2105 · prototype

```
void FNetworkPhysicsDataHelper::ValidateData(Chaos::FBaseRewindHistory * History,INetworkPhysicsInputState_External & Interface)
```

Явное объявление · строки 2105–2105

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1381657"></a>

## FNetworkPhysicsDataHelper::ValidateData

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2108 · prototype

```
void FNetworkPhysicsDataHelper::ValidateData(Chaos::FBaseRewindHistory * History,INetworkPhysicsInputState_Internal & Interface)
```

Явное объявление · строки 2108–2108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1381658"></a>

## TNetworkPhysicsDataHelper::~TNetworkPhysicsDataHelper

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2119 · prototype

```
TNetworkPhysicsDataHelper::~TNetworkPhysicsDataHelper()
```

Явное объявление · строки 2119–2119

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1381659"></a>

## TNetworkPhysicsDataHelper::GetTypeId

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2125 · function

```
const void * TNetworkPhysicsDataHelper::GetTypeId() const
```

Применяет унарный оператор & к StaticTypeId и возвращает результат.

AST · строки 2125–2125

```
2125 Возвращает &StaticTypeId
```

<a id="sym-1381660"></a>

## TNetworkPhysicsDataHelper::Clone

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2127 · function

```
TUniquePtr<FNetworkPhysicsDataHelper> TNetworkPhysicsDataHelper::Clone() const
```

AST · строки 2127–2127

```
2127 Возвращает MakeUnique<TNetworkPhysicsDataHelper>(*this)
```

<a id="sym-1381661"></a>

## TNetworkPhysicsDataHelper::CreateUniqueData

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2128 · function

```
TUniquePtr<FNetworkPhysicsPayload> TNetworkPhysicsDataHelper::CreateUniqueData() const
```

AST · строки 2128–2128

```
2128 Возвращает MakeUnique<DataType>()
```

<a id="sym-1381662"></a>

## TNetworkPhysicsDataHelper::CreateUniqueRewindHistory

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2129 · function

```
TUniquePtr<Chaos::FBaseRewindHistory> TNetworkPhysicsDataHelper::CreateUniqueRewindHistory(const int32 Size) const
```

AST · строки 2129–2129

```
2129 Возвращает MakeUnique<TNetRewindHistory<DataType, bLegacyData>>(Size)
```

<a id="sym-1381663"></a>

## TNetworkPhysicsDataHelper::IsUsingLegacyData

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2130 · function

```
bool TNetworkPhysicsDataHelper::IsUsingLegacyData()
```

AST · строки 2130–2130

```
2130 Возвращает bLegacyData
```

<a id="sym-1381664"></a>

## TNetworkPhysicsDataHelper::CopyData

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2133 · function

```
void TNetworkPhysicsDataHelper::CopyData(const FNetworkPhysicsDataCollection & From,Chaos::FBaseRewindHistory * To)
```

AST · строки 2133–2145

```
2135 Объявляет — Chaos::TDataRewindHistory<DataType>* NetHistory = static_cast<Chaos::TDataRewindHistory<DataType>*>(To);
2138 Объявляет — int32 Idx = 0;
2139 Перебор — for (const TInstancedStruct<FNetworkPhysicsPayload>& DataInstance : From.DataArray)
2141   Объявляет — const DataType& Data = DataInstance.Get<DataType>();
2142   Вызывает NetHistory->RecordData(Idx, &Data)
2143   Операция — Idx++
```

<a id="sym-1381665"></a>

## TNetworkPhysicsDataHelper::CopyData

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2148 · function

```
void TNetworkPhysicsDataHelper::CopyData(const Chaos::FBaseRewindHistory * From,FNetworkPhysicsDataCollection & To)
```

AST · строки 2148–2162

```
2150 Если (ensure(To.DataArray.Num() > 0) == false)
2152   Завершает вызов без значения
2155 Объявляет — const Chaos::TDataRewindHistory<DataType>* NetHistory = static_cast<const Chaos::TDataRewindHistory<DataType>*>(From);
2156 Объявляет — const TArray<DataType>& HistoryArray = NetHistory->GetDataHistoryConst();
2157 Цикл — for (int32 FromIdx = 0; FromIdx < NetHistory->GetHistorySize(); FromIdx++)
2159   Объявляет — const int32 ToIdx = FromIdx % To.DataArray.Num();
2160   Записывает в To.DataArray[ToIdx] значение TInstancedStruct<DataType>::Make(HistoryArray[FromIdx])
```

<a id="sym-1381666"></a>

## TNetworkPhysicsDataHelper::CopyIncrementalData

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2165 · function

```
void TNetworkPhysicsDataHelper::CopyIncrementalData(const Chaos::FBaseRewindHistory * From,FNetworkPhysicsDataCollection & To)
```

AST · строки 2165–2187

```
2167 Если (ensure(To.DataArray.Num() > 0) == false)
2169   Завершает вызов без значения
2171 Объявляет — const Chaos::TDataRewindHistory<DataType>* NetHistory = static_cast<const Chaos::TDataRewindHistory<DataType>*>(From);
2173 Объявляет — const TArray<DataType>& HistoryArray = NetHistory->GetDataHistoryConst();
2174 Цикл — for (int32 FromIdx = 0; FromIdx < NetHistory->GetHistorySize(); FromIdx++)
2176   Объявляет — const DataType& FromData = HistoryArray[FromIdx];
2178   Объявляет — const int32 ToIdx = FromIdx % To.DataArray.Num();
2179   Объявляет — const FNetworkPhysicsPayload* ToData = To.DataArray[ToIdx].GetPtr<FNetworkPhysicsPayload>();
2182   Если (!ToData || ToData->LocalFrame < FromData.LocalFrame)
2184     Записывает в To.DataArray[ToIdx] значение TInstancedStruct<DataType>::Make(FromData)
```

<a id="sym-1381667"></a>

## TNetworkPhysicsDataHelper::CopyAlteredData

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2190 · function

```
bool TNetworkPhysicsDataHelper::CopyAlteredData(const Chaos::FBaseRewindHistory * From,FNetworkPhysicsDataCollection & To)
```

AST · строки 2190–2215

```
2192 Объявляет — bool bHasCopiedData = false;
2193 Если (ensure(To.DataArray.Num() > 0) == false)
2195   Возвращает bHasCopiedData
2198 Объявляет — const Chaos::TDataRewindHistory<DataType>* NetHistory = static_cast<const Chaos::TDataRewindHistory<DataType>*>(From);
2200 Объявляет — const TArray<DataType>& HistoryArray = NetHistory->GetDataHistoryConst();
2201 Цикл — for (int32 FromIdx = 0; FromIdx < NetHistory->GetHistorySize(); FromIdx++)
2203   Объявляет — const DataType& FromData = HistoryArray[FromIdx];
2206   Если (FromData.bDataAltered)
2208     Объявляет — const int32 ToIdx = FromIdx % To.DataArray.Num();
2209     Записывает в To.DataArray[ToIdx] значение TInstancedStruct<DataType>::Make(FromData)
2210     Записывает в bHasCopiedData значение true
2214 Возвращает bHasCopiedData
```

<a id="sym-1381668"></a>

## TNetworkPhysicsDataHelper::CopyDataGrowingOrdered

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2218 · function

```
void TNetworkPhysicsDataHelper::CopyDataGrowingOrdered(const FNetworkPhysicsDataCollection & From,Chaos::FBaseRewindHistory * To)
```

AST · строки 2218–2226

```
2220 Объявляет — Chaos::TDataRewindHistory<DataType>* NetHistory = static_cast<Chaos::TDataRewindHistory<DataType>*>(To);
2222 Перебор — for (const TInstancedStruct<FNetworkPhysicsPayload>& DataInstance : From.DataArray)
2224   Вызывает NetHistory->RecordDataGrowingOrdered(&DataInstance.Get<DataType>())
```

<a id="sym-1381669"></a>

## TNetworkPhysicsDataHelper::ValidateData

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2229 · function

```
void TNetworkPhysicsDataHelper::ValidateData(Chaos::FBaseRewindHistory * History,INetworkPhysicsInputState_External & Interface)
```

AST · строки 2229–2243

```
2231 Объявляет — Chaos::TDataRewindHistory<DataType>* NetHistory = static_cast<Chaos::TDataRewindHistory<DataType>*>(History);
2232 Объявляет — TArray<DataType>& HistoryArray = NetHistory->GetDataHistory();
2234 Цикл — for (int32 Idx = 0; Idx < NetHistory->GetHistorySize(); Idx++)
2236   Объявляет — FNetworkPhysicsPayload& Data = HistoryArray[Idx];
2237   Если (Data.LocalFrame > LatestValidatedInput_External)
2239     Вызывает Interface.ValidateInput(Data)
2242 Записывает в LatestValidatedInput_External значение FMath::Max(LatestValidatedInput_External, NetHistory->GetLatestFrame())
```

<a id="sym-1381670"></a>

## TNetworkPhysicsDataHelper::ValidateData

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2246 · function

```
void TNetworkPhysicsDataHelper::ValidateData(Chaos::FBaseRewindHistory * History,INetworkPhysicsInputState_Internal & Interface)
```

AST · строки 2246–2260

```
2248 Объявляет — Chaos::TDataRewindHistory<DataType>* NetHistory = static_cast<Chaos::TDataRewindHistory<DataType>*>(History);
2249 Объявляет — TArray<DataType>& HistoryArray = NetHistory->GetDataHistory();
2251 Цикл — for (int32 Idx = 0; Idx < NetHistory->GetHistorySize(); Idx++)
2253   Объявляет — FNetworkPhysicsPayload& Data = HistoryArray[Idx];
2254   Если (Data.LocalFrame > LatestValidatedInput_Internal)
2256     Вызывает Interface.ValidateInput(Data)
2259 Записывает в LatestValidatedInput_Internal значение FMath::Max(LatestValidatedInput_Internal, NetHistory->GetLatestFrame())
```

<a id="sym-1381671"></a>

## UNetworkPhysicsComponent::UNetworkPhysicsComponent

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2294 · prototype

```
UNetworkPhysicsComponent::UNetworkPhysicsComponent()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345170)

<a id="sym-1381672"></a>

## UNetworkPhysicsComponent::GetPlayerController

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2297 · prototype

```
APlayerController * UNetworkPhysicsComponent::GetPlayerController() const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345222)

Комментарий исходника

```
Get the player controller
```

<a id="sym-1381673"></a>

## UNetworkPhysicsComponent::GetController

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2300 · prototype

```
AController * UNetworkPhysicsComponent::GetController() const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345223)

Комментарий исходника

```
Get the controller for this pawn
```

<a id="sym-1381674"></a>

## UNetworkPhysicsComponent::InitPhysics

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2303 · prototype

```
void UNetworkPhysicsComponent::InitPhysics()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345171)

Комментарий исходника

```
Init the network physics component
```

<a id="sym-1381675"></a>

## UNetworkPhysicsComponent::TickComponent

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2306 · prototype

```
void UNetworkPhysicsComponent::TickComponent(float DeltaTime,ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345183)

Комментарий исходника

```
Called every frame
```

<a id="sym-1381676"></a>

## UNetworkPhysicsComponent::GetLifetimeReplicatedProps

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2309 · prototype

```
void UNetworkPhysicsComponent::GetLifetimeReplicatedProps(TArray<FLifetimeProperty> & OutLifeTimeProps) const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345181)

Комментарий исходника

```
Function to init the replicated properties
```

<a id="sym-1381677"></a>

## UNetworkPhysicsComponent::PreReplication

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2312 · prototype

```
void UNetworkPhysicsComponent::PreReplication(IRepChangedPropertyTracker & ChangedPropertyTracker)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345182)

Комментарий исходника

```
Function called just before replication, alter the active state of replicated properties
```

<a id="sym-1381678"></a>

## UNetworkPhysicsComponent::BeginPlay

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2315 · prototype

```
void UNetworkPhysicsComponent::BeginPlay()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345179)

Комментарий исходника

```
Used to create any physics engine information for this component
```

<a id="sym-1381679"></a>

## UNetworkPhysicsComponent::OnRegister

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2319 · prototype

```
void UNetworkPhysicsComponent::OnRegister()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345172)

Комментарий исходника

```
Register the component into the network manager. Triggers initialization only during
seamless travel; normal init uses InitializeComponent instead.
```

<a id="sym-1381680"></a>

## UNetworkPhysicsComponent::InitializeComponent

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2323 · prototype

```
void UNetworkPhysicsComponent::InitializeComponent()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345173)

Комментарий исходника

```
Called after all sibling components have registered, ensuring NetworkPhysicsSettingsComponent
data is available. Handles normal spawning, level load, and dynamic component addition.
```

<a id="sym-1381681"></a>

## UNetworkPhysicsComponent::OnUnregister

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2326 · prototype

```
void UNetworkPhysicsComponent::OnUnregister()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345176)

Комментарий исходника

```
Unregister the component from the network manager
```

<a id="sym-1381682"></a>

## UNetworkPhysicsComponent::RemoveDataHistory

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2329 · prototype

```
void UNetworkPhysicsComponent::RemoveDataHistory()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345228)

Комментарий исходника

```
Remove state/input history from rewind data
```

<a id="sym-1381683"></a>

## UNetworkPhysicsComponent::AddDataHistory

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2332 · prototype

```
void UNetworkPhysicsComponent::AddDataHistory()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345229)

Комментарий исходника

```
Add state/input history to rewind data
```

<a id="sym-1381684"></a>

## UNetworkPhysicsComponent::GetStateHistory_External

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2335 · function

```
TSharedPtr<Chaos::FBaseRewindHistory> & UNetworkPhysicsComponent::GetStateHistory_External()
```

Границы Ctags · строки 2335–2335

```
2335 Возвращает StateHistory
```

<a id="sym-1381685"></a>

## UNetworkPhysicsComponent::GetStateHistory_Internal

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2338 · prototype

```
TSharedPtr<Chaos::FBaseRewindHistory> & UNetworkPhysicsComponent::GetStateHistory_Internal()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345230)

Комментарий исходника

```
Get the PhysicsThread state history (if there is none it returns the GameThread history)
```

<a id="sym-1381686"></a>

## UNetworkPhysicsComponent::GetInputHistory_External

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2341 · function

```
TSharedPtr<Chaos::FBaseRewindHistory> & UNetworkPhysicsComponent::GetInputHistory_External()
```

Границы Ctags · строки 2341–2341

```
2341 Возвращает InputHistory
```

<a id="sym-1381687"></a>

## UNetworkPhysicsComponent::GetInputHistory_Internal

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2344 · prototype

```
TSharedPtr<Chaos::FBaseRewindHistory> & UNetworkPhysicsComponent::GetInputHistory_Internal()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345231)

Комментарий исходника

```
Get the PhysicsThread input history (if there is none it returns the GameThread history)
```

<a id="sym-1381688"></a>

## UNetworkPhysicsComponent::HasServerWorld

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2347 · prototype

```
bool UNetworkPhysicsComponent::HasServerWorld() const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345217)

Комментарий исходника

```
Check if the world is on server
```

<a id="sym-1381689"></a>

## UNetworkPhysicsComponent::IsLocallyControlled

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2350 · prototype

```
bool UNetworkPhysicsComponent::IsLocallyControlled() const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345218)

Комментарий исходника

```
Check if this is controlled locally through relayed inputs or an existing local player controller
```

<a id="sym-1381690"></a>

## UNetworkPhysicsComponent::IsNetworkPhysicsTickOffsetAssigned

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2353 · prototype

```
bool UNetworkPhysicsComponent::IsNetworkPhysicsTickOffsetAssigned() const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345219)

Комментарий исходника

```
Check if networked physics is setup with a synchronized physics tick offset
```

<a id="sym-1381691"></a>

## UNetworkPhysicsComponent::EnqueueImmediateActionInstance_External

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2358 · prototype

```
void UNetworkPhysicsComponent::EnqueueImmediateActionInstance_External(TInstancedStruct<FNetworkPhysicsActionPayload> && ActionInstance,const UObject * SourceObject,const bool bReliable=false)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345211)

Комментарий исходника

```
Enqueue a TInstancedStruct with an action based on FNetworkPhysicsActionPayload, to be executed as soon as possible.
@param SourceObject is the object that is the source of this action, not necessarily the object that the action should run on.
@param bReliable if true, the action will be sent via a reliable RPC instead of unreliable property replication.
```

<a id="sym-1381692"></a>

## UNetworkPhysicsComponent::EnqueueImmediateActionInstance_External

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2364 · prototype

```
void UNetworkPhysicsComponent::EnqueueImmediateActionInstance_External(TInstancedStruct<FNetworkPhysicsActionPayload> && ActionInstance,const uint32 SourceId,const bool bReliable=false)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345212)

Комментарий исходника

```
Enqueue a TInstancedStruct with an action based on FNetworkPhysicsActionPayload, to be executed as soon as possible.
@param SourceId can be left at 0 for actions triggered by the owner of this implementation, else if triggered by an external actor pass in a network stable hash.
@param bReliable if true, the action will be sent via a reliable RPC instead of unreliable property replication.
Note: On the game thread a network stable hash can be retrieved from replicated UObjects or level baked UObjects (for example actors) via UE::NetworkPhysicsUtils::GetNetworkStableHash_External(UObject);
```

<a id="sym-1381693"></a>

## UNetworkPhysicsComponent::EnqueueImmediateAction_External

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2370 · function

```
void UNetworkPhysicsComponent::EnqueueImmediateAction_External(TActionType & Action,const UObject * SourceObject,const bool bReliable=false)
```

AST · строки 2370–2374

```
2372 Операция — static_assert(TIsDerivedFrom<TActionType, FNetworkPhysicsActionPayload>::Value, "EnqueueImmediateAction_External - Action needs to derive from FNetworkPhysicsActionPayload");
2373 Вызывает EnqueueImmediateActionInstance_External(TInstancedStruct<FNetworkPhysicsActionPayload>::Make<TActionType>(Action), SourceObject, bReliable)
```

<a id="sym-1381694"></a>

## UNetworkPhysicsComponent::EnqueueImmediateAction_External

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2381 · function

```
void UNetworkPhysicsComponent::EnqueueImmediateAction_External(TActionType & Action,const uint32 SourceId,const bool bReliable=false)
```

AST · строки 2381–2385

```
2383 Операция — static_assert(TIsDerivedFrom<TActionType, FNetworkPhysicsActionPayload>::Value, "EnqueueImmediateAction_External - Action needs to derive from FNetworkPhysicsActionPayload");
2384 Вызывает EnqueueImmediateActionInstance_External(TInstancedStruct<FNetworkPhysicsActionPayload>::Make<TActionType>(Action), SourceId, bReliable)
```

<a id="sym-1381695"></a>

## UNetworkPhysicsComponent::EnqueueScheduledActionInstance_External

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2390 · prototype

```
void UNetworkPhysicsComponent::EnqueueScheduledActionInstance_External(TInstancedStruct<FNetworkPhysicsActionPayload> && ActionInstance,const UObject * SourceObject,const float DelaySeconds,const bool bReliable=false)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345213)

Комментарий исходника

```
Enqueue a TInstancedStruct with an action based on FNetworkPhysicsActionPayload, to be executed after a delay of @param DelaySeconds.
@param SourceObject is the object that is the source of this action, not necessarily the object that the action should run on.
@param bReliable if true, the action will be sent via a reliable RPC instead of unreliable property replication.
```

<a id="sym-1381696"></a>

## UNetworkPhysicsComponent::EnqueueScheduledActionInstance_External

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2396 · prototype

```
void UNetworkPhysicsComponent::EnqueueScheduledActionInstance_External(TInstancedStruct<FNetworkPhysicsActionPayload> && ActionInstance,const uint32 SourceId,const float DelaySeconds,const bool bReliable=false)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345214)

Комментарий исходника

```
Enqueue a TInstancedStruct with an action based on FNetworkPhysicsActionPayload, to be executed after a delay of @param DelaySeconds.
@param SourceId can be left at 0 for actions triggered by the owner of this implementation, else if triggered by an external actor pass in a network stable hash.
@param bReliable if true, the action will be sent via a reliable RPC instead of unreliable property replication.
Note: On the game thread a network stable hash can be retrieved from replicated UObjects or level baked UObjects (for example actors) via UE::NetworkPhysicsUtils::GetNetworkStableHash_External(UObject);
```

<a id="sym-1381697"></a>

## UNetworkPhysicsComponent::EnqueueScheduledAction_External

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2402 · function

```
void UNetworkPhysicsComponent::EnqueueScheduledAction_External(TActionType & Action,const UObject * SourceObject,const float DelaySeconds,const bool bReliable=false)
```

AST · строки 2402–2406

```
2404 Операция — static_assert(TIsDerivedFrom<TActionType, FNetworkPhysicsActionPayload>::Value, "EnqueueScheduledAction_External - Action needs to derive from FNetworkPhysicsActionPayload");
2405 Вызывает EnqueueScheduledActionInstance_External(TInstancedStruct<FNetworkPhysicsActionPayload>::Make<TActionType>(Action), SourceObject, DelaySeconds, bReliable)
```

<a id="sym-1381698"></a>

## UNetworkPhysicsComponent::EnqueueScheduledAction_External

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2413 · function

```
void UNetworkPhysicsComponent::EnqueueScheduledAction_External(TActionType & Action,const uint32 SourceId,const float DelaySeconds,const bool bReliable=false)
```

AST · строки 2413–2417

```
2415 Операция — static_assert(TIsDerivedFrom<TActionType, FNetworkPhysicsActionPayload>::Value, "EnqueueScheduledAction_External - Action needs to derive from FNetworkPhysicsActionPayload");
2416 Вызывает EnqueueScheduledActionInstance_External(TInstancedStruct<FNetworkPhysicsActionPayload>::Make<TActionType>(Action), SourceId, DelaySeconds, bReliable)
```

<a id="sym-1381699"></a>

## UNetworkPhysicsComponent::EnqueueScheduledActionInstanceAtFrame_External

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2422 · prototype

```
void UNetworkPhysicsComponent::EnqueueScheduledActionInstanceAtFrame_External(TInstancedStruct<FNetworkPhysicsActionPayload> && ActionInstance,const UObject * SourceObject,const int32 LocalFrame,const bool bReliable=false)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345215)

Комментарий исходника

```
Enqueue a TInstancedStruct with an action based on FNetworkPhysicsActionPayload, to be executed at @param LocalFrame.
@param SourceObject is the object that is the source of this action, not necessarily the object that the action should run on.
@param bReliable if true, the action will be sent via a reliable RPC instead of unreliable property replication.
```

<a id="sym-1381700"></a>

## UNetworkPhysicsComponent::EnqueueScheduledActionInstanceAtFrame_External

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2428 · prototype

```
void UNetworkPhysicsComponent::EnqueueScheduledActionInstanceAtFrame_External(TInstancedStruct<FNetworkPhysicsActionPayload> && ActionInstance,const uint32 SourceId,const int32 LocalFrame,const bool bReliable=false)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345216)

Комментарий исходника

```
Enqueue a TInstancedStruct with an action based on FNetworkPhysicsActionPayload, to be executed at @param LocalFrame.
@param SourceId can be left at 0 for actions triggered by the owner of this implementation, else if triggered by an external actor pass in a network stable hash.
@param bReliable if true, the action will be sent via a reliable RPC instead of unreliable property replication.
Note: On the game thread a network stable hash can be retrieved from replicated UObjects or level baked UObjects (for example actors) via UE::NetworkPhysicsUtils::GetNetworkStableHash_External(UObject);
```

<a id="sym-1381701"></a>

## UNetworkPhysicsComponent::EnqueueScheduledActionAtFrame_External

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2434 · function

```
void UNetworkPhysicsComponent::EnqueueScheduledActionAtFrame_External(TActionType & Action,const UObject * SourceObject,const int32 LocalFrame,const bool bReliable=false)
```

AST · строки 2434–2438

```
2436 Операция — static_assert(TIsDerivedFrom<TActionType, FNetworkPhysicsActionPayload>::Value, "EnqueueScheduledActionAtFrame_External - Action needs to derive from FNetworkPhysicsActionPayload");
2437 Вызывает EnqueueScheduledActionInstanceAtFrame_External(TInstancedStruct<FNetworkPhysicsActionPayload>::Make<TActionType>(Action), SourceObject, LocalFrame, bReliable)
```

<a id="sym-1381702"></a>

## UNetworkPhysicsComponent::EnqueueScheduledActionAtFrame_External

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2445 · function

```
void UNetworkPhysicsComponent::EnqueueScheduledActionAtFrame_External(TActionType & Action,const uint32 SourceId,const int32 LocalFrame,const bool bReliable=false)
```

AST · строки 2445–2449

```
2447 Операция — static_assert(TIsDerivedFrom<TActionType, FNetworkPhysicsActionPayload>::Value, "EnqueueScheduledActionAtFrame_External - Action needs to derive from FNetworkPhysicsActionPayload");
2448 Вызывает EnqueueScheduledActionInstanceAtFrame_External(TInstancedStruct<FNetworkPhysicsActionPayload>::Make<TActionType>(Action), SourceId, LocalFrame, bReliable)
```

<a id="sym-1381703"></a>

## UNetworkPhysicsComponent::SetIsRelayingLocalInputs

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2454 · function

```
void UNetworkPhysicsComponent::SetIsRelayingLocalInputs(bool bInRelayingLocalInputs)
```

Выполняет присваивание bIsRelayingLocalInputs из bInRelayingLocalInputs. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2454–2457

```
2456 Записывает в bIsRelayingLocalInputs значение bInRelayingLocalInputs
```

<a id="sym-1381704"></a>

## UNetworkPhysicsComponent::StopRelayingLocalInputsDeferred

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2462 · function

```
void UNetworkPhysicsComponent::StopRelayingLocalInputsDeferred()
```

AST · строки 2462–2468

```
2464 Если (bIsRelayingLocalInputs)
2466   Записывает в bStopRelayingLocalInputsDeferred значение true
```

<a id="sym-1381705"></a>

## UNetworkPhysicsComponent::GetIsRelayingLocalInputs

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2471 · function

```
const bool UNetworkPhysicsComponent::GetIsRelayingLocalInputs() const
```

AST · строки 2471–2471

```
2471 Возвращает bIsRelayingLocalInputs
```

<a id="sym-1381706"></a>

## UNetworkPhysicsComponent::SetCompareStateToTriggerRewind

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2475 · prototype

```
void UNetworkPhysicsComponent::SetCompareStateToTriggerRewind(const bool bInCompareStateToTriggerRewind,const bool bInIncludeSimProxies=false)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345220)

Комментарий исходника

```
Override the initial value set by CVar np2.Resim.CompareStateToTriggerRewind on initialize -- When true, cache the clients FNetworkPhysicsPayload state in rewind history for autonomous proxies and compare the predicted state with incoming server state to trigger resimulations if they differ, comparison done through FNetworkPhysicsData::CompareData. 
@param bInIncludeSimProxies overrides value set by CVar np2.Resim.CompareStateToTriggerRewind.IncludeSimProxies on initialize -- When true CompareStateToTriggerRewind is also done for simulated proxies.
```

<a id="sym-1381707"></a>

## UNetworkPhysicsComponent::SetCompareInputToTriggerRewind

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2478 · prototype

```
void UNetworkPhysicsComponent::SetCompareInputToTriggerRewind(const bool bInCompareInputToTriggerRewind)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345221)

Комментарий исходника

```
Override the initial value set by CVar np2.Resim.CompareInputToTriggerRewind on initialize -- When true, compare autonomous proxies predicted FNetworkPhysicsPayload inputs with incoming server inputs to trigger resimulations if they differ, comparison done through FNetworkPhysicsData::CompareData.
```

<a id="sym-1381708"></a>

## UNetworkPhysicsComponent::GetNetworkPhysicsComponent_Internal

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2481 · function

```
FAsyncNetworkPhysicsComponent * UNetworkPhysicsComponent::GetNetworkPhysicsComponent_Internal()
```

AST · строки 2481–2481

```
2481 Возвращает NetworkPhysicsComponent_Internal
```

<a id="sym-1381709"></a>

## UNetworkPhysicsComponent::SetPhysicsObject

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2485 · prototype

```
void UNetworkPhysicsComponent::SetPhysicsObject(Chaos::FConstPhysicsObjectHandle InPhysicsObject)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345224)

Комментарий исходника

```
Set the physics object that gets affected by this NetworkPhysicsComponents inputs / states, default is the physics object from the root primitive component.
Used to link a desynced physics object that needs resimulation to its input and state history to be able to ensure there is valid data to rewind to.
```

<a id="sym-1381710"></a>

## UNetworkPhysicsComponent::OnRep_SetReplicatedDeltaSourceInput

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2491 · prototype

```
void UNetworkPhysicsComponent::OnRep_SetReplicatedDeltaSourceInput()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345187)

Комментарий исходника

```
repnotify for input, used for delta serialization
```

<a id="sym-1381711"></a>

## UNetworkPhysicsComponent::OnRep_SetReplicatedDeltaSourceState

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2495 · prototype

```
void UNetworkPhysicsComponent::OnRep_SetReplicatedDeltaSourceState()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345190)

Комментарий исходника

```
repnotify for state, used for delta serialization
```

<a id="sym-1381712"></a>

## UNetworkPhysicsComponent::ServerReceiveDeltaSourceInputFrame

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2507 · prototype

```
void UNetworkPhysicsComponent::ServerReceiveDeltaSourceInputFrame(const uint32 Index,const int32 Frame)
```

Явное объявление · строки 2507–2507

```
2507 Сетевой вызов Server. Целевая сторона исполнения — на сервере. Нативный обработчик называется ServerReceiveDeltaSourceInputFrame_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-1346.md#sym-1345188)

<a id="sym-1381713"></a>

## UNetworkPhysicsComponent::ServerReceiveDeltaSourceStateFrame

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2511 · prototype

```
void UNetworkPhysicsComponent::ServerReceiveDeltaSourceStateFrame(const uint32 Index,const int32 Frame)
```

Явное объявление · строки 2511–2511

```
2511 Сетевой вызов Server. Целевая сторона исполнения — на сервере. Нативный обработчик называется ServerReceiveDeltaSourceStateFrame_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-1346.md#sym-1345191)

<a id="sym-1381714"></a>

## UNetworkPhysicsComponent::ServerReceiveInputData

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2516 · prototype

```
void UNetworkPhysicsComponent::ServerReceiveInputData(const FNetworkPhysicsRewindDataInputProxy & ClientInputs)
```

Явное объявление · строки 2516–2516

```
2516 Сетевой вызов Server. Целевая сторона исполнения — на сервере. Нативный обработчик называется ServerReceiveInputData_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-1346.md#sym-1345198)

<a id="sym-1381715"></a>

## UNetworkPhysicsComponent::ServerReceiveImportantInputData

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2520 · prototype

```
void UNetworkPhysicsComponent::ServerReceiveImportantInputData(const FNetworkPhysicsRewindDataImportantInputProxy & ClientInputs)
```

Явное объявление · строки 2520–2520

```
2520 Сетевой вызов Server. Целевая сторона исполнения — на сервере. Нативный обработчик называется ServerReceiveImportantInputData_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-1346.md#sym-1345199)

<a id="sym-1381716"></a>

## UNetworkPhysicsComponent::MulticastReceiveImportantInputData

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2524 · prototype

```
void UNetworkPhysicsComponent::MulticastReceiveImportantInputData(const FNetworkPhysicsRewindDataImportantInputProxy & ServerInputs)
```

Явное объявление · строки 2524–2524

```
2524 Сетевой вызов NetMulticast. Целевая сторона исполнения — локально на сервере и на соответствующих клиентах при вызове сервером. Нативный обработчик называется MulticastReceiveImportantInputData_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-1346.md#sym-1345200)

<a id="sym-1381717"></a>

## UNetworkPhysicsComponent::MulticastReceiveImportantStateData

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2528 · prototype

```
void UNetworkPhysicsComponent::MulticastReceiveImportantStateData(const FNetworkPhysicsRewindDataImportantStateProxy & ServerStates)
```

Явное объявление · строки 2528–2528

```
2528 Сетевой вызов NetMulticast. Целевая сторона исполнения — локально на сервере и на соответствующих клиентах при вызове сервером. Нативный обработчик называется MulticastReceiveImportantStateData_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-1346.md#sym-1345201)

<a id="sym-1381718"></a>

## UNetworkPhysicsComponent::OnRep_SetReplicatedOwnerInputs

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2544 · prototype

```
void UNetworkPhysicsComponent::OnRep_SetReplicatedOwnerInputs()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345196)

Комментарий исходника

```
repnotify for inputs on owner client
```

<a id="sym-1381719"></a>

## UNetworkPhysicsComponent::OnRep_SetReplicatedRemoteInputs

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2548 · prototype

```
void UNetworkPhysicsComponent::OnRep_SetReplicatedRemoteInputs()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345197)

Комментарий исходника

```
repnotify for inputs on remote clients
```

<a id="sym-1381720"></a>

## UNetworkPhysicsComponent::OnRep_SetReplicatedStates

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2552 · prototype

```
void UNetworkPhysicsComponent::OnRep_SetReplicatedStates()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345195)

Комментарий исходника

```
repnotify for the states on the client
```

<a id="sym-1381721"></a>

## UNetworkPhysicsComponent::ServerReceiveInputCollection

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2569 · prototype

```
void UNetworkPhysicsComponent::ServerReceiveInputCollection(const FNetworkPhysicsDataCollection & ClientInputCollection)
```

Явное объявление · строки 2569–2569

```
2569 Сетевой вызов Server. Целевая сторона исполнения — на сервере. Нативный обработчик называется ServerReceiveInputCollection_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-1346.md#sym-1345202)

<a id="sym-1381722"></a>

## UNetworkPhysicsComponent::ServerReceiveUnreliableActionCollection

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2573 · prototype

```
void UNetworkPhysicsComponent::ServerReceiveUnreliableActionCollection(const FNetworkPhysicsActionCollection & ClientActionCollection)
```

Явное объявление · строки 2573–2573

```
2573 Сетевой вызов Server. Целевая сторона исполнения — на сервере. Нативный обработчик называется ServerReceiveUnreliableActionCollection_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-1346.md#sym-1345204)

<a id="sym-1381723"></a>

## UNetworkPhysicsComponent::ServerReceiveReliableActionCollection

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2577 · prototype

```
void UNetworkPhysicsComponent::ServerReceiveReliableActionCollection(const FNetworkPhysicsActionCollection & ClientActionCollection)
```

Явное объявление · строки 2577–2577

```
2577 Сетевой вызов Server. Целевая сторона исполнения — на сервере. Нативный обработчик называется ServerReceiveReliableActionCollection_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-1346.md#sym-1345205)

<a id="sym-1381724"></a>

## UNetworkPhysicsComponent::MulticastReceiveReliableActionCollection

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2581 · prototype

```
void UNetworkPhysicsComponent::MulticastReceiveReliableActionCollection(const FNetworkPhysicsActionCollection & ServerActionCollection)
```

Явное объявление · строки 2581–2581

```
2581 Сетевой вызов NetMulticast. Целевая сторона исполнения — локально на сервере и на соответствующих клиентах при вызове сервером. Нативный обработчик называется MulticastReceiveReliableActionCollection_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-1346.md#sym-1345206)

<a id="sym-1381725"></a>

## UNetworkPhysicsComponent::OnRep_SetReplicatedInputCollection

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2585 · prototype

```
void UNetworkPhysicsComponent::OnRep_SetReplicatedInputCollection()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345207)

Комментарий исходника

```
repnotify for inputs on owner client
```

<a id="sym-1381726"></a>

## UNetworkPhysicsComponent::OnRep_SetReplicatedRemoteInputCollection

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2589 · prototype

```
void UNetworkPhysicsComponent::OnRep_SetReplicatedRemoteInputCollection()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345208)

Комментарий исходника

```
repnotify for inputs on remote clients
```

<a id="sym-1381727"></a>

## UNetworkPhysicsComponent::OnRep_SetReplicatedStateCollection

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2593 · prototype

```
void UNetworkPhysicsComponent::OnRep_SetReplicatedStateCollection()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345209)

Комментарий исходника

```
repnotify for the states on the client
```

<a id="sym-1381728"></a>

## UNetworkPhysicsComponent::OnRep_SetReplicatedActionsCollection

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2597 · prototype

```
void UNetworkPhysicsComponent::OnRep_SetReplicatedActionsCollection()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345210)

Комментарий исходника

```
repnotify for actions on the client
```

<a id="sym-1381729"></a>

## UNetworkPhysicsComponent::PostMigrate

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2616 · prototype

```
void UNetworkPhysicsComponent::PostMigrate(const struct FUObjectMigrationContext & MigrationContext)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345180)

<a id="sym-1381730"></a>

## UNetworkPhysicsComponent::ReceiveActionCollectionData

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2621 · prototype

```
void UNetworkPhysicsComponent::ReceiveActionCollectionData(const FNetworkPhysicsActionCollection & ActionCollection)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345203)

Комментарий исходника

```
Marshal received action data (from RPCs or property replication) to the physics thread
```

<a id="sym-1381731"></a>

## UNetworkPhysicsComponent::NetworkMarshaledData

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2624 · prototype

```
void UNetworkPhysicsComponent::NetworkMarshaledData()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345184)

Комментарий исходника

```
Send network data from marshaled data
```

<a id="sym-1381732"></a>

## UNetworkPhysicsComponent::UpdateAsyncComponent

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2627 · prototype

```
void UNetworkPhysicsComponent::UpdateAsyncComponent(const bool bFullUpdate)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345226)

Комментарий исходника

```
Update the async component with GT properties
```

<a id="sym-1381733"></a>

## UNetworkPhysicsComponent::CreateAsyncDataHistory

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2630 · prototype

```
void UNetworkPhysicsComponent::CreateAsyncDataHistory()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345227)

Комментарий исходника

```
Setup data type and history in async input and trigger the creation of data history in the async component
```

<a id="sym-1381734"></a>

## UNetworkPhysicsComponent::SetNumberOfInputsToNetwork

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2635 · function

```
void UNetworkPhysicsComponent::SetNumberOfInputsToNetwork(uint16 NumInputs)
```

AST · строки 2635–2640

```
2637 Записывает в NumInputs значение FMath::Clamp(NumInputs, 1, NetworkPhysicsComponentConstants::MaxNumberOfElementsToNetwork)
2638 Записывает в InputsToNetwork_OwnerDefault значение NumInputs
2639 Записывает в InputsToNetwork_Owner значение InputsToNetwork_OwnerDefault
```

<a id="sym-1381735"></a>

## UNetworkPhysicsComponent::SetNumberOfRemoteInputsToNetwork

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2644 · function

```
void UNetworkPhysicsComponent::SetNumberOfRemoteInputsToNetwork(uint16 NumInputs)
```

AST · строки 2644–2648

```
2646 Записывает в NumInputs значение FMath::Clamp(NumInputs, 1, NetworkPhysicsComponentConstants::MaxNumberOfElementsToNetwork)
2647 Записывает в InputsToNetwork_Simulated значение NumInputs
```

<a id="sym-1381736"></a>

## UNetworkPhysicsComponent::SetNumberOfStatesToNetwork

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2652 · function

```
void UNetworkPhysicsComponent::SetNumberOfStatesToNetwork(uint16 NumInputs)
```

AST · строки 2652–2656

```
2654 Записывает в NumInputs значение FMath::Clamp(NumInputs, 1, NetworkPhysicsComponentConstants::MaxNumberOfElementsToNetwork)
2655 Записывает в StatesToNetwork значение NumInputs
```

<a id="sym-1381737"></a>

## UNetworkPhysicsComponent::AddDeltaSourceInput

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2659 · prototype

```
void UNetworkPhysicsComponent::AddDeltaSourceInput()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345189)

Комментарий исходника

```
Inject the current delta source data into array
```

<a id="sym-1381738"></a>

## UNetworkPhysicsComponent::AddDeltaSourceState

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2662 · prototype

```
void UNetworkPhysicsComponent::AddDeltaSourceState()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345192)

Комментарий исходника

```
Inject the current delta source data into array
```

<a id="sym-1381739"></a>

## UNetworkPhysicsComponent::GetLatestAcknowledgedDeltaSourceInputIndex

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2665 · function

```
const uint32 UNetworkPhysicsComponent::GetLatestAcknowledgedDeltaSourceInputIndex() const
```

AST · строки 2665–2665

```
2665 Возвращает LatestAcknowledgedDeltaSourceInputIndex
```

<a id="sym-1381740"></a>

## UNetworkPhysicsComponent::GetLatestAcknowledgedDeltaSourceStateIndex

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2668 · function

```
const uint32 UNetworkPhysicsComponent::GetLatestAcknowledgedDeltaSourceStateIndex() const
```

AST · строки 2668–2668

```
2668 Возвращает LatestAcknowledgedDeltaSourceStateIndex
```

<a id="sym-1381741"></a>

## UNetworkPhysicsComponent::GetNextDeltaSourceInputIndex

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2671 · function

```
const int32 UNetworkPhysicsComponent::GetNextDeltaSourceInputIndex() const
```

Возвращает результат GetDeltaSourceIndexForFrame с аргументами LatestCachedDeltaSourceInputIndex + 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2671–2671

```
2671 Возвращает GetDeltaSourceIndexForFrame(LatestCachedDeltaSourceInputIndex + 1)
```

<a id="sym-1381742"></a>

## UNetworkPhysicsComponent::GetNextDeltaSourceStateIndex

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2674 · function

```
const int32 UNetworkPhysicsComponent::GetNextDeltaSourceStateIndex() const
```

Возвращает результат GetDeltaSourceIndexForFrame с аргументами LatestCachedDeltaSourceStateIndex + 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2674–2674

```
2674 Возвращает GetDeltaSourceIndexForFrame(LatestCachedDeltaSourceStateIndex + 1)
```

<a id="sym-1381743"></a>

## UNetworkPhysicsComponent::IsValidNextDeltaSourceInput

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2677 · function

```
const bool UNetworkPhysicsComponent::IsValidNextDeltaSourceInput(const int32 Frame) const
```

AST · строки 2677–2677

```
2677 Возвращает GetDeltaSourceIndexForFrame(Frame) == GetNextDeltaSourceInputIndex()
```

<a id="sym-1381744"></a>

## UNetworkPhysicsComponent::IsValidNextDeltaSourceState

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2680 · function

```
const bool UNetworkPhysicsComponent::IsValidNextDeltaSourceState(const int32 Frame) const
```

AST · строки 2680–2680

```
2680 Возвращает GetDeltaSourceIndexForFrame(Frame) == GetNextDeltaSourceStateIndex()
```

<a id="sym-1381745"></a>

## UNetworkPhysicsComponent::InitializePhysicsReplication

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2683 · prototype

```
void UNetworkPhysicsComponent::InitializePhysicsReplication()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345174)

Комментарий исходника

```
Initializes necessary data for NetworkPhysicsComponent_Internal and callbacks
```

<a id="sym-1381746"></a>

## UNetworkPhysicsComponent::UninitializePhysicsReplication

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2686 · prototype

```
void UNetworkPhysicsComponent::UninitializePhysicsReplication()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345177)

Комментарий исходника

```
Uninitialize NetworkPhysicsComponent_Internal and callbacks
```

<a id="sym-1381747"></a>

## UNetworkPhysicsComponent::GetDeltaSourceInput

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2692 · prototype

```
FNetworkPhysicsData * UNetworkPhysicsComponent::GetDeltaSourceInput(const int32 Value,const bool bValueIsIndexElseFrame)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345193)

Комментарий исходника

```
Get the delta source stored at index or with frame, @param bValueIsIndex switches between grabbing frame vs index
Note, passing in @param Value as -1 returns the latest data
Note, passing in @param Value as -2 returns default data
```

<a id="sym-1381748"></a>

## UNetworkPhysicsComponent::GetDeltaSourceState

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2697 · prototype

```
FNetworkPhysicsData * UNetworkPhysicsComponent::GetDeltaSourceState(const int32 Value,const bool bValueIsIndexElseFrame)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345194)

Комментарий исходника

```
Get the delta source stored at index or with frame, @param bValueIsIndex switches between grabbing frame vs index
Note, passing in @param Value as - 1 returns the latest data
Note, passing in @param Value as - 2 returns default data
```

<a id="sym-1381749"></a>

## UNetworkPhysicsComponent::GetDeltaSourceIndexForFrame

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2700 · function

```
const int32 UNetworkPhysicsComponent::GetDeltaSourceIndexForFrame(const int32 Frame)
```

Возвращает результат FMath::Abs с аргументами Frame % NetworkPhysicsComponentConstants::DeltaSourceBufferSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2700–2700

```
2700 Возвращает FMath::Abs(Frame % NetworkPhysicsComponentConstants::DeltaSourceBufferSize)
```

<a id="sym-1381750"></a>

## UNetworkPhysicsComponent::CreateDataHistory

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2704 · prototype

```
void UNetworkPhysicsComponent::CreateDataHistory(UActorComponent * HistoryComponent)
```

[Разбор связанной реализации](symbols-1382.md#sym-1381755)

Комментарий исходника

```
Register and create both state and input to be both networked and cached in history
```

<a id="sym-1381751"></a>

## UNetworkPhysicsComponent::CreateInputHistory

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2710 · prototype

```
void UNetworkPhysicsComponent::CreateInputHistory(UActorComponent * HistoryComponent)
```

[Разбор связанной реализации](symbols-1382.md#sym-1381756)

Комментарий исходника

```
Register and create input history
Please use CreateDataHistory() if both input and custom state are supposed to be networked and cached in history.
NOTE: Registering Input without State requires networking push-model to be enabled to take advantage of all the CPU and Network Bandwidth savings, CVar: Net.IsPushModelEnabled 1
```

<a id="sym-1381752"></a>

## UNetworkPhysicsComponent::CreateDataHistory

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2714 · prototype

```
void UNetworkPhysicsComponent::CreateDataHistory(TNetworkPhysicsInputState_Internal<Input,State> * Implementation_Internal,TNetworkPhysicsInputState_External<Input,State> * Implementation_External=nullptr)
```

[Разбор связанной реализации](symbols-1382.md#sym-1381754)

Комментарий исходника

```
Register state and input to be networked and cached in history along with the interface implementation to interact with the input and state
```

<a id="sym-1381753"></a>

## UNetworkPhysicsComponent::SetActionHandler

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2719 · prototype

```
void UNetworkPhysicsComponent::SetActionHandler(INetworkPhysicsActionHandler_Internal * InActionHandler)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345225)

Комментарий исходника

```
Set action handler interface for receiving and applying actions on the physics thread.
This can be used standalone (without registering input/state types) for action-only components,
or alongside CreateDataHistory() for components that use both input/state and actions.
```

<a id="sym-1381754"></a>

## UNetworkPhysicsComponent::CreateDataHistory

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2819 · function

```
void UNetworkPhysicsComponent::CreateDataHistory(TNetworkPhysicsInputState_Internal<Input,State> * Implementation_Internal,TNetworkPhysicsInputState_External<Input,State> * Implementation_External)
```

AST · строки 2819–2831

```
2821 Записывает в bIsUsingLegacyData значение false
2822 Записывает в bHasRegisteredInputState значение true
2824 Записывает в ImplementationInterface_Internal значение Implementation_Internal
2825 Записывает в ImplementationInterface_External значение Implementation_External
2827 Записывает в InputHelper значение MakeUnique<TNetworkPhysicsDataHelper<Input, /*bLegacyData*/ false>>()
2828 Записывает в StateHelper значение MakeUnique<TNetworkPhysicsDataHelper<State, /*bLegacyData*/ false>>()
2830 Вызывает CreateAsyncDataHistory()
```

<a id="sym-1381755"></a>

## UNetworkPhysicsComponent::CreateDataHistory

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2834 · function

```
void UNetworkPhysicsComponent::CreateDataHistory(UActorComponent * HistoryComponent)
```

AST · строки 2834–2879

```
2836 Записывает в bIsUsingLegacyData значение true
2837 Записывает в bHasRegisteredInputState значение true
2839 Записывает в InputHelper значение MakeUnique<TNetworkPhysicsDataHelper<typename PhysicsTraits::InputsType, /*bLegacyData*/ true>>()
2840 Записывает в StateHelper значение MakeUnique<TNetworkPhysicsDataHelper<typename PhysicsTraits::StatesType, /*bLegacyData*/ true>>()
2842 Записывает в InputDataDefault_Legacy значение MakeUnique<typename PhysicsTraits::InputsType>()
2843 Записывает в StateDataDefault_Legacy значение MakeUnique<typename PhysicsTraits::StatesType>()
2846 Цикл — for (int32 I = 0; I < NetworkPhysicsComponentConstants::DeltaSourceBufferSize; I++)
2848   Вызывает DeltaSourceInputs.Add(MakeUnique<typename PhysicsTraits::InputsType>())
2849   Вызывает DeltaSourceStates.Add(MakeUnique<typename PhysicsTraits::StatesType>())
2852 Записывает в ReplicateClientInputs.History значение InputHelper->CreateUniqueRewindHistory(InputsToNetwork_OwnerDefault)
2853 Записывает в ReplicateClientInputs.Owner значение this
2855 Записывает в ReplicatedOwnerInputs.History значение InputHelper->CreateUniqueRewindHistory(InputsToNetwork_OwnerDefault)
2856 Записывает в ReplicatedOwnerInputs.Owner значение this
2858 Записывает в ReplicatedRemoteInputs.History значение InputHelper->CreateUniqueRewindHistory(InputsToNetwork_Simulated)
2859 Записывает в ReplicatedRemoteInputs.Owner значение this
2861 Записывает в ReplicatedStates.History значение StateHelper->CreateUniqueRewindHistory(StatesToNetwork)
2862 Записывает в ReplicatedStates.Owner значение this
2864 Записывает в ReplicatedImportantInput.History значение InputHelper->CreateUniqueRewindHistory(1)
2865 Записывает в ReplicatedImportantInput.Owner значение this
2867 Записывает в ReplicatedImportantState.History значение StateHelper->CreateUniqueRewindHistory(1)
2868 Записывает в ReplicatedImportantState.Owner значение this
2870 Записывает в ReplicatedDeltaSourceInput.History значение InputHelper->CreateUniqueRewindHistory(1)
2871 Записывает в ReplicatedDeltaSourceInput.Owner значение this
2873 Записывает в ReplicatedDeltaSourceState.History значение StateHelper->CreateUniqueRewindHistory(1)
2874 Записывает в ReplicatedDeltaSourceState.Owner значение this
2876 Записывает в ActorComponent значение TWeakObjectPtr<UActorComponent>(HistoryComponent)
2878 Вызывает CreateAsyncDataHistory()
```

<a id="sym-1381756"></a>

## UNetworkPhysicsComponent::CreateInputHistory

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2882 · function

```
void UNetworkPhysicsComponent::CreateInputHistory(UActorComponent * HistoryComponent)
```

AST · строки 2882–2915

```
2884 Записывает в bIsUsingLegacyData значение true
2885 Записывает в bHasRegisteredInputState значение true
2887 Записывает в InputHelper значение MakeUnique<TNetworkPhysicsDataHelper<InputsType, /*bLegacyData*/ true>>()
2889 Записывает в InputDataDefault_Legacy значение MakeUnique<InputsType>()
2892 Цикл — for (int32 I = 0; I < NetworkPhysicsComponentConstants::DeltaSourceBufferSize; I++)
2894   Вызывает DeltaSourceInputs.Add(MakeUnique<InputsType>())
2897 Записывает в ReplicateClientInputs.History значение InputHelper->CreateUniqueRewindHistory(InputsToNetwork_OwnerDefault)
2898 Записывает в ReplicateClientInputs.Owner значение this
2900 Записывает в ReplicatedOwnerInputs.History значение InputHelper->CreateUniqueRewindHistory(InputsToNetwork_OwnerDefault)
2901 Записывает в ReplicatedOwnerInputs.Owner значение this
2903 Записывает в ReplicatedRemoteInputs.History значение InputHelper->CreateUniqueRewindHistory(InputsToNetwork_Simulated)
2904 Записывает в ReplicatedRemoteInputs.Owner значение this
2906 Записывает в ReplicatedImportantInput.History значение InputHelper->CreateUniqueRewindHistory(1)
2907 Записывает в ReplicatedImportantInput.Owner значение this
2909 Записывает в ReplicatedDeltaSourceInput.History значение InputHelper->CreateUniqueRewindHistory(1)
2910 Записывает в ReplicatedDeltaSourceInput.Owner значение this
2912 Записывает в ActorComponent значение TWeakObjectPtr<UActorComponent>(HistoryComponent)
2914 Вызывает CreateAsyncDataHistory()
```

<a id="sym-1381757"></a>

## FAsyncNetworkPhysicsComponentInput::Reset

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 2951 · function

```
void FAsyncNetworkPhysicsComponentInput::Reset()
```

AST · строки 2951–2990

```
2953 Вызывает bIsLocallyControlled.Reset()
2954 Вызывает NetMode.Reset()
2955 Вызывает NetRole.Reset()
2956 Вызывает InputsToNetwork_Owner.Reset()
2957 Вызывает PhysicsReplicationMode.Reset()
2958 Вызывает ActorComponent.Reset()
2959 Вызывает ImplementationInterface_Internal.Reset()
2960 Вызывает PhysicsObject.Reset()
2961 Вызывает ActorName.Reset()
2962 Вызывает InputHelper.Reset()
2963 Вызывает StateHelper.Reset()
2964 Вызывает bRegisterDataHistoryInRewindData.Reset()
2965 Вызывает bUnregisterDataHistoryFromRewindData.Reset()
2966 Вызывает bCompareStateToTriggerRewind.Reset()
2967 Вызывает bCompareStateToTriggerRewindIncludeSimProxies.Reset()
2968 Вызывает bCompareInputToTriggerRewind.Reset()
2969 Вызывает SettingsComponent.Reset()
2970 Вызывает ActionHandler_Internal.Reset()
2972 Если (InputData)
2974   Вызывает InputData->ResizeDataHistory(0, EAllowShrinking::No)
2975   Вызывает InputData->ResetFast()
2977 Если (StateData)
2979   Вызывает StateData->ResizeDataHistory(0, EAllowShrinking::No)
2980   Вызывает StateData->ResetFast()
2984 Вызывает InputDataImportant.Reset()
2985 Вызывает StateDataImportant.Reset()
2987 Вызывает LocalActionData.Reset()
2988 Вызывает LocalActionDataReliable.Reset()
2989 Вызывает ReplicatedActionData.Reset()
```

<a id="sym-1381758"></a>

## FAsyncNetworkPhysicsComponentOutput::Reset

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 3007 · function

```
void FAsyncNetworkPhysicsComponentOutput::Reset()
```

AST · строки 3007–3027

```
3009 Вызывает InputsToNetwork_Owner.Reset()
3010 Вызывает TargetBufferSizeMs.Reset()
3012 Если (InputData)
3014   Вызывает InputData->ResetFast()
3016 Если (StateData)
3018   Вызывает StateData->ResetFast()
3022 Вызывает InputDataImportant.Reset()
3023 Вызывает StateDataImportant.Reset()
3025 Вызывает UnreliableActionData.Reset()
3026 Вызывает ReliableActionData.Reset()
```

<a id="sym-1381759"></a>

## FAsyncNetworkPhysicsComponent::FAsyncNetworkPhysicsComponent

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 3038 · prototype

```
FAsyncNetworkPhysicsComponent::FAsyncNetworkPhysicsComponent()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345232)

<a id="sym-1381760"></a>

## FAsyncNetworkPhysicsComponent::~FAsyncNetworkPhysicsComponent

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 3039 · prototype

```
FAsyncNetworkPhysicsComponent::~FAsyncNetworkPhysicsComponent()
```

Явное объявление · строки 3039–3039

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1381761"></a>

## FAsyncNetworkPhysicsComponent::GetAsyncOutput_Internal

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 3042 · prototype

```
FAsyncNetworkPhysicsComponentOutput & FAsyncNetworkPhysicsComponent::GetAsyncOutput_Internal()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345243)

Комментарий исходника

```
Get reference to async output for current internal frame and initialize it if not already done
```

<a id="sym-1381762"></a>

## FAsyncNetworkPhysicsComponent::IsLocallyControlled

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 3045 · function

```
const bool FAsyncNetworkPhysicsComponent::IsLocallyControlled() const
```

AST · строки 3045–3045

```
3045 Возвращает bIsLocallyControlled
```

<a id="sym-1381763"></a>

## FAsyncNetworkPhysicsComponent::IsServer

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 3048 · function

```
const bool FAsyncNetworkPhysicsComponent::IsServer() const
```

AST · строки 3048–3048

```
3048 Возвращает (NetMode == ENetMode::NM_DedicatedServer || NetMode == ENetMode::NM_ListenServer)
```

<a id="sym-1381764"></a>

## FAsyncNetworkPhysicsComponent::GetNetRole

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 3051 · function

```
const ENetRole FAsyncNetworkPhysicsComponent::GetNetRole() const
```

AST · строки 3051–3051

```
3051 Возвращает NetRole
```

<a id="sym-1381765"></a>

## FAsyncNetworkPhysicsComponent::GetActorName

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 3054 · function

```
const FString FAsyncNetworkPhysicsComponent::GetActorName() const
```

AST · строки 3054–3054

```
3054 Возвращает ActorName
```

<a id="sym-1381766"></a>

## FAsyncNetworkPhysicsComponent::GetNetworkPhysicsTickOffset

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 3057 · function

```
const int32 FAsyncNetworkPhysicsComponent::GetNetworkPhysicsTickOffset() const
```

AST · строки 3057–3060

```
3059 Возвращает UE::NetworkPhysicsUtils::GetNetworkPhysicsTickOffset_Internal(GetSolver())
```

<a id="sym-1381767"></a>

## FAsyncNetworkPhysicsComponent::GetPhysicsReplicationMode

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 3064 · function

```
const EPhysicsReplicationMode FAsyncNetworkPhysicsComponent::GetPhysicsReplicationMode() const
```

AST · строки 3064–3064

```
3064 Возвращает PhysicsReplicationMode
```

<a id="sym-1381768"></a>

## FAsyncNetworkPhysicsComponent::RegisterDataHistoryInRewindData

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 3067 · prototype

```
void FAsyncNetworkPhysicsComponent::RegisterDataHistoryInRewindData()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345261)

Комментарий исходника

```
Add state/input history to rewind data
```

<a id="sym-1381769"></a>

## FAsyncNetworkPhysicsComponent::UnregisterDataHistoryFromRewindData

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 3070 · prototype

```
void FAsyncNetworkPhysicsComponent::UnregisterDataHistoryFromRewindData()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345262)

Комментарий исходника

```
Remove state/input history from rewind data
```

<a id="sym-1381770"></a>

## FAsyncNetworkPhysicsComponent::SetupRewindData

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 3073 · prototype

```
const int32 FAsyncNetworkPhysicsComponent::SetupRewindData()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345263)

Комментарий исходника

```
Enable RewindData history caching and return the history size
```

<a id="sym-1381771"></a>

## FAsyncNetworkPhysicsComponent::IsNonResimSimProxy

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 3076 · function

```
const bool FAsyncNetworkPhysicsComponent::IsNonResimSimProxy() const
```

AST · строки 3076–3076

```
3076 Возвращает NetRole == ENetRole::ROLE_SimulatedProxy && PhysicsReplicationMode != EPhysicsReplicationMode::Resimulation
```

<a id="sym-1381772"></a>

## FAsyncNetworkPhysicsComponent::GetLatestReceivedStateFrame

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 3079 · prototype

```
int32 FAsyncNetworkPhysicsComponent::GetLatestReceivedStateFrame() const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345264)

Комментарий исходника

```
Get the frame number of the last server update
```

<a id="sym-1381773"></a>

## FAsyncNetworkPhysicsComponent::GetForwardPredictionTime

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 3085 · prototype

```
const float FAsyncNetworkPhysicsComponent::GetForwardPredictionTime() const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345258)

Комментарий исходника

```
Returns the time in seconds between the frame of the latest received state and the latest frame we have reached.
This can be used as a quantity that is stable over the course of a resimulation (from rewind to last frame of resim) and grows with the amount of time being resimulated
We use this to indicate how much more we should decay input for instance when we have high RTT compared to some baseline decay
```

<a id="sym-1381774"></a>

## FAsyncNetworkPhysicsComponent::GetCurrentInputDecay

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 3088 · prototype

```
const float FAsyncNetworkPhysicsComponent::GetCurrentInputDecay() const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345256)

Комментарий исходника

```
Returns the current amount of input decay during resimulation as a magnitude from 0.0 to 1.0. Returns 0 if not currently resimulating.
```

<a id="sym-1381775"></a>

## FAsyncNetworkPhysicsComponent::GetCurrentSimProxyInputDecayAtRuntime

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 3091 · prototype

```
const float FAsyncNetworkPhysicsComponent::GetCurrentSimProxyInputDecayAtRuntime() const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345257)

Комментарий исходника

```
Returns the current amount of input decay for sim proxies during simulation as a magnitude from 0.0 to 1.0.
```

<a id="sym-1381776"></a>

## FAsyncNetworkPhysicsComponent::EnqueueImmediateActionInstance_Internal

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 3097 · prototype

```
void FAsyncNetworkPhysicsComponent::EnqueueImmediateActionInstance_Internal(TInstancedStruct<FNetworkPhysicsActionPayload> && ActionInstance,const uint32 SourceId,const bool bReliable=false)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345265)

Комментарий исходника

```
Enqueue a TInstancedStruct with an action based on FNetworkPhysicsActionPayload, to be executed as soon as possible.
@param SourceId can be left at 0 for actions triggered by the owner of this implementation, else if triggered by an external actor pass in a network stable hash.
@param bReliable if true, the action will be sent via a reliable RPC instead of unreliable property replication.
Note: On the game thread a network stable hash can be retrieved from replicated UObjects or level baked UObjects (for example actors) via UE::NetworkPhysicsUtils::GetNetworkStableHash_External(UObject);
```

<a id="sym-1381777"></a>

## FAsyncNetworkPhysicsComponent::EnqueueImmediateAction_Internal

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 3104 · function

```
void FAsyncNetworkPhysicsComponent::EnqueueImmediateAction_Internal(TActionType & Action,const uint32 SourceId,const bool bReliable=false)
```

AST · строки 3104–3108

```
3106 Операция — static_assert(TIsDerivedFrom<TActionType, FNetworkPhysicsActionPayload>::Value, "EnqueueImmediateAction_Internal - Action needs to derive from FNetworkPhysicsActionPayload");
3107 Вызывает EnqueueImmediateActionInstance_Internal(TInstancedStruct<FNetworkPhysicsActionPayload>::Make<TActionType>(Action), SourceId, bReliable)
```

<a id="sym-1381778"></a>

## FAsyncNetworkPhysicsComponent::EnqueueScheduledActionInstance_Internal

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 3114 · prototype

```
void FAsyncNetworkPhysicsComponent::EnqueueScheduledActionInstance_Internal(TInstancedStruct<FNetworkPhysicsActionPayload> && ActionInstance,const uint32 SourceId,const float DelaySeconds,const bool bReliable=false)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345266)

Комментарий исходника

```
Enqueue a TInstancedStruct with an action based on FNetworkPhysicsActionPayload, to be executed after a delay of @param DelaySeconds.
@param SourceId can be left at 0 for actions triggered by the owner of this implementation, else if triggered by an external actor pass in a network stable hash.
@param bReliable if true, the action will be sent via a reliable RPC instead of unreliable property replication.
Note: On the game thread a network stable hash can be retrieved from replicated UObjects or level baked UObjects (for example actors) via UE::NetworkPhysicsUtils::GetNetworkStableHash_External(UObject);
```

<a id="sym-1381779"></a>

## FAsyncNetworkPhysicsComponent::EnqueueScheduledAction_Internal

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 3121 · function

```
void FAsyncNetworkPhysicsComponent::EnqueueScheduledAction_Internal(TActionType & Action,const uint32 SourceId,const float DelaySeconds,const bool bReliable=false)
```

AST · строки 3121–3125

```
3123 Операция — static_assert(TIsDerivedFrom<TActionType, FNetworkPhysicsActionPayload>::Value, "EnqueueScheduledAction_Internal - Action needs to derive from FNetworkPhysicsActionPayload");
3124 Вызывает EnqueueScheduledActionInstance_Internal(TInstancedStruct<FNetworkPhysicsActionPayload>::Make<TActionType>(Action), SourceId, DelaySeconds, bReliable)
```

<a id="sym-1381780"></a>

## FAsyncNetworkPhysicsComponent::EnqueueScheduledActionInstanceAtFrame_Internal

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 3131 · prototype

```
void FAsyncNetworkPhysicsComponent::EnqueueScheduledActionInstanceAtFrame_Internal(TInstancedStruct<FNetworkPhysicsActionPayload> && ActionInstance,const uint32 SourceId,const int32 LocalFrame,const bool bReliable=false)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345267)

Комментарий исходника

```
Enqueue a TInstancedStruct with an action based on FNetworkPhysicsActionPayload, to be executed at @param LocalFrame.
@param SourceId can be left at 0 for actions triggered by the owner of this implementation, else if triggered by an external actor pass in a network stable hash.
@param bReliable if true, the action will be sent via a reliable RPC instead of unreliable property replication.
Note: On the game thread a network stable hash can be retrieved from replicated UObjects or level baked UObjects (for example actors) via UE::NetworkPhysicsUtils::GetNetworkStableHash_External(UObject);
```

<a id="sym-1381781"></a>

## FAsyncNetworkPhysicsComponent::EnqueueScheduledActionAtFrame_Internal

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 3138 · function

```
void FAsyncNetworkPhysicsComponent::EnqueueScheduledActionAtFrame_Internal(TActionType & Action,const uint32 SourceId,const int32 LocalFrame,const bool bReliable=false)
```

AST · строки 3138–3142

```
3140 Операция — static_assert(TIsDerivedFrom<TActionType, FNetworkPhysicsActionPayload>::Value, "EnqueueScheduledActionAtFrame_Internal - Action needs to derive from FNetworkPhysicsActionPayload");
3141 Вызывает EnqueueScheduledActionInstanceAtFrame_Internal(TInstancedStruct<FNetworkPhysicsActionPayload>::Make<TActionType>(Action), SourceId, LocalFrame, bReliable)
```

<a id="sym-1381782"></a>

## FAsyncNetworkPhysicsComponent::OnInitialize_Internal

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 3146 · prototype

```
void FAsyncNetworkPhysicsComponent::OnInitialize_Internal()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345233)

Комментарий исходника

```
Initialize, bind delegates etc.
```

<a id="sym-1381783"></a>

## FAsyncNetworkPhysicsComponent::OnUninitialize_Internal

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 3149 · prototype

```
void FAsyncNetworkPhysicsComponent::OnUninitialize_Internal()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345234)

Комментарий исходника

```
Uninitialize, unbind delegates etc.
```

<a id="sym-1381784"></a>

## FAsyncNetworkPhysicsComponent::OnPreSimulate_Internal

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 3151 · prototype

```
void FAsyncNetworkPhysicsComponent::OnPreSimulate_Internal()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345247)

<a id="sym-1381785"></a>

## FAsyncNetworkPhysicsComponent::OnPostSolve_Internal

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 3153 · prototype

```
void FAsyncNetworkPhysicsComponent::OnPostSolve_Internal()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345248)

<a id="sym-1381786"></a>

## FAsyncNetworkPhysicsComponent::OnPhysicsObjectUnregistered_Internal

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 3155 · prototype

```
void FAsyncNetworkPhysicsComponent::OnPhysicsObjectUnregistered_Internal(Chaos::FConstPhysicsObjectHandle PhysicsObject)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345235)

<a id="sym-1381787"></a>

## FAsyncNetworkPhysicsComponent::OnPreProcessInputs_Internal

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 3158 · prototype

```
void FAsyncNetworkPhysicsComponent::OnPreProcessInputs_Internal(const int32 PhysicsStep)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345245)

Комментарий исходника

```
Delegate ran at the start of FNetworkPhysicsCallback::ProcessInputs_Internal, used to receive and apply inputs and states if needed.
```

<a id="sym-1381788"></a>

## FAsyncNetworkPhysicsComponent::OnPostProcessInputs_Internal

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 3161 · prototype

```
void FAsyncNetworkPhysicsComponent::OnPostProcessInputs_Internal(const int32 PhysicsStep)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345246)

Комментарий исходника

```
Delegate ran at the end of FNetworkPhysicsCallback::ProcessInputs_Internal, used to record and send inputs and states if needed.
```

<a id="sym-1381789"></a>

## FAsyncNetworkPhysicsComponent::OnAddResimulationRequest_Internal

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 3164 · prototype

```
void FAsyncNetworkPhysicsComponent::OnAddResimulationRequest_Internal(const int32 PhysicsStep)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345244)

Комментарий исходника

```
Delegate ran to potentially trigger resimulation if needed
```

<a id="sym-1381790"></a>

## FAsyncNetworkPhysicsComponent::ConsumeAsyncInput_Internal

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 3167 · prototype

```
void FAsyncNetworkPhysicsComponent::ConsumeAsyncInput_Internal(const int32 PhysicsStep,const bool bTriggerResim)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345237)

Комментарий исходника

```
Consume data from async input
```

<a id="sym-1381791"></a>

## FAsyncNetworkPhysicsComponent::RegisterAction_Internal

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 3170 · prototype

```
void FAsyncNetworkPhysicsComponent::RegisterAction_Internal(const TInstancedStruct<FNetworkPhysicsActionPayload> & NewActionInstance,const bool bWasReceivedFromReplication,const bool bReliable=false)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345239)

Комментарий исходника

```
Add new action and handle related proposed actions
```

<a id="sym-1381792"></a>

## FAsyncNetworkPhysicsComponent::ApplyActionsForFrame

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 3173 · prototype

```
void FAsyncNetworkPhysicsComponent::ApplyActionsForFrame(const int32 LocalFrame)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345241)

Комментарий исходника

```
Apply actions
```

<a id="sym-1381793"></a>

## FAsyncNetworkPhysicsComponent::GetUniqueActionId_Internal

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 3176 · prototype

```
uint16 FAsyncNetworkPhysicsComponent::GetUniqueActionId_Internal()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345242)

Комментарий исходника

```
Get a new unique ActionId
```

<a id="sym-1381794"></a>

## FAsyncNetworkPhysicsComponent::GetRigidSolver

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 3179 · prototype

```
Chaos::FPBDRigidsSolver * FAsyncNetworkPhysicsComponent::GetRigidSolver()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345252)

Комментарий исходника

```
Get the rigid solver
```

<a id="sym-1381795"></a>

## FAsyncNetworkPhysicsComponent::GetEvolution

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 3182 · prototype

```
Chaos::FPBDRigidsEvolution * FAsyncNetworkPhysicsComponent::GetEvolution()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345253)

Комментарий исходника

```
Get the rigid solver evolution
```

<a id="sym-1381796"></a>

## FAsyncNetworkPhysicsComponent::GetComponentSettings

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 3185 · prototype

```
const FNetworkPhysicsSettingsNetworkPhysicsComponent & FAsyncNetworkPhysicsComponent::GetComponentSettings() const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345236)

Комментарий исходника

```
Get the settings for this NetworkPhysicsComponent
```

<a id="sym-1381797"></a>

## FAsyncNetworkPhysicsComponent::TriggerResimulation

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 3188 · prototype

```
void FAsyncNetworkPhysicsComponent::TriggerResimulation(int32 ResimFrame)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345254)

Комментарий исходника

```
Trigger a resimulation on frame
```

<a id="sym-1381798"></a>

## FAsyncNetworkPhysicsComponent::OnRewindDataResize_Internal

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 3191 · prototype

```
void FAsyncNetworkPhysicsComponent::OnRewindDataResize_Internal(int32 InNumFrames)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345255)

Комментарий исходника

```
Rewind data has resized, also resize the Input and State histories
```

<a id="sym-1381799"></a>

## FAsyncNetworkPhysicsComponent::GetCurrentInputDecay

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 3195 · function

```
const float FAsyncNetworkPhysicsComponent::GetCurrentInputDecay(const FNetworkPhysicsPayload * PhysicsData)
```

Возвращает результат GetCurrentInputDecay без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3195–3195

```
3195 Возвращает GetCurrentInputDecay()
```

<a id="sym-1381800"></a>

## FAsyncNetworkPhysicsComponent::SendInputData_Internal

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 3198 · prototype

```
void FAsyncNetworkPhysicsComponent::SendInputData_Internal(FAsyncNetworkPhysicsComponentOutput & AsyncOutput,const int32 PhysicsStep)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345249)

Комментарий исходника

```
Populate input data in AsyncOutput to send over the network
```

<a id="sym-1381801"></a>

## FAsyncNetworkPhysicsComponent::SendStateData_Internal

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 3201 · prototype

```
void FAsyncNetworkPhysicsComponent::SendStateData_Internal(FAsyncNetworkPhysicsComponentOutput & AsyncOutput,const int32 PhysicsStep)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345250)

Комментарий исходника

```
Populate state data in AsyncOutput to send over the network
```

<a id="sym-1381802"></a>

## FAsyncNetworkPhysicsComponent::SendActionData_Internal

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 3204 · prototype

```
void FAsyncNetworkPhysicsComponent::SendActionData_Internal(FAsyncNetworkPhysicsComponentOutput & AsyncOutput,const int32 PhysicsStep)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345251)

Комментарий исходника

```
Populate action data in AsyncOutput to send over the network
```

<a id="sym-1381803"></a>

## FAsyncNetworkPhysicsComponent::UpdateDynamicInputReplicationScaling

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 3207 · prototype

```
void FAsyncNetworkPhysicsComponent::UpdateDynamicInputReplicationScaling()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345259)

Комментарий исходника

```
Update function on the server to manage how many inputs the owning client should send with each RPC
```

<a id="sym-1381804"></a>

## FAsyncNetworkPhysicsComponent::UpdateDynamicInputBufferScaling

Source/Runtime/Engine/Public/Physics/NetworkPhysicsComponent.h, строка 3210 · prototype

```
float FAsyncNetworkPhysicsComponent::UpdateDynamicInputBufferScaling()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345260)

Комментарий исходника

```
Update the dynamic input buffer and return the new size
```

<a id="sym-1381805"></a>

## FNetworkPhysicsSettings::FNetworkPhysicsSettings

Source/Runtime/Engine/Public/Physics/NetworkPhysicsSettingsComponent.h, строка 97 · function

```
FNetworkPhysicsSettings::FNetworkPhysicsSettings()
```

AST · строки 97–97

```
97 Пустое тело функции.
```

<a id="sym-1381806"></a>

## FNetworkPhysicsSettingsDefaultReplication::FNetworkPhysicsSettingsDefaultReplication

Source/Runtime/Engine/Public/Physics/NetworkPhysicsSettingsComponent.h, строка 122 · function

```
FNetworkPhysicsSettingsDefaultReplication::FNetworkPhysicsSettingsDefaultReplication()
```

AST · строки 122–127

```
123 Инициализирует — : bOverrideMaxLinearHardSnapDistance(0) , bOverrideDefaultLegacyHardsnapInPT(0) , bOverrideCorrectConnectedBodies(0) , bOverrideCorrectConnectedBodiesFriction(0)
127 Пустое тело функции.
```

<a id="sym-1381807"></a>

## FNetworkPhysicsSettingsDefaultReplication::GetMaxLinearHardSnapDistance

Source/Runtime/Engine/Public/Physics/NetworkPhysicsSettingsComponent.h, строка 142 · function

```
float FNetworkPhysicsSettingsDefaultReplication::GetMaxLinearHardSnapDistance(float DefaultValue) const
```

Выбирает возвращаемое выражение по условию bOverrideMaxLinearHardSnapDistance. При истинном условии вычисляется MaxLinearHardSnapDistance, при ложном — DefaultValue.

AST · строки 142–142

```
142 Возвращает bOverrideMaxLinearHardSnapDistance ? MaxLinearHardSnapDistance : DefaultValue
```

<a id="sym-1381808"></a>

## FNetworkPhysicsSettingsDefaultReplication::GetHardsnapDefaultLegacyInPT

Source/Runtime/Engine/Public/Physics/NetworkPhysicsSettingsComponent.h, строка 147 · function

```
bool FNetworkPhysicsSettingsDefaultReplication::GetHardsnapDefaultLegacyInPT() const
```

Выбирает возвращаемое выражение по условию bOverrideDefaultLegacyHardsnapInPT. При истинном условии вычисляется bHardsnapInPhysicsThread, при ложном — PhysicsReplicationCVars::DefaultReplicationCVars::bHardsnapLegacyInPT.

AST · строки 147–147

```
147 Возвращает bOverrideDefaultLegacyHardsnapInPT ? bHardsnapInPhysicsThread : PhysicsReplicationCVars::DefaultReplicationCVars::bHardsnapLegacyInPT
```

<a id="sym-1381809"></a>

## FNetworkPhysicsSettingsDefaultReplication::GetCorrectConnectedBodies

Source/Runtime/Engine/Public/Physics/NetworkPhysicsSettingsComponent.h, строка 152 · function

```
bool FNetworkPhysicsSettingsDefaultReplication::GetCorrectConnectedBodies() const
```

Выбирает возвращаемое выражение по условию bOverrideCorrectConnectedBodies. При истинном условии вычисляется bCorrectConnectedBodies, при ложном — PhysicsReplicationCVars::DefaultReplicationCVars::bCorrectConnectedBodies.

AST · строки 152–152

```
152 Возвращает bOverrideCorrectConnectedBodies ? bCorrectConnectedBodies : PhysicsReplicationCVars::DefaultReplicationCVars::bCorrectConnectedBodies
```

<a id="sym-1381810"></a>

## FNetworkPhysicsSettingsDefaultReplication::GetCorrectConnectedBodiesFriction

Source/Runtime/Engine/Public/Physics/NetworkPhysicsSettingsComponent.h, строка 157 · function

```
bool FNetworkPhysicsSettingsDefaultReplication::GetCorrectConnectedBodiesFriction() const
```

Выбирает возвращаемое выражение по условию bOverrideCorrectConnectedBodiesFriction. При истинном условии вычисляется bCorrectConnectedBodiesFriction, при ложном — PhysicsReplicationCVars::DefaultReplicationCVars::bCorrectConnectedBodiesFriction.

AST · строки 157–157

```
157 Возвращает bOverrideCorrectConnectedBodiesFriction ? bCorrectConnectedBodiesFriction : PhysicsReplicationCVars::DefaultReplicationCVars::bCorrectConnectedBodiesFriction
```

<a id="sym-1381811"></a>

## FNetworkPhysicsSettingsPredictiveInterpolation::FNetworkPhysicsSettingsPredictiveInterpolation

Source/Runtime/Engine/Public/Physics/NetworkPhysicsSettingsComponent.h, строка 165 · function

```
FNetworkPhysicsSettingsPredictiveInterpolation::FNetworkPhysicsSettingsPredictiveInterpolation()
```

AST · строки 165–184

```
166 Инициализирует — : bOverrideVelocityBased(0) , bOverrideCorrectionAsVelocity(0) , bOverridePosCorrectionTimeBase(0) , bOverridePosCorrectionTimeMin(0) , bOverridePosCorrectionTimeMultiplier(0) , bOverrideRotCorrectionTimeBase(0) , bOverrideRotCorrectionTimeMin(0) , bOverrideRotCorrectionTimeMultiplier(0) , bOverridePosInterpolationTimeMultiplier(0) , bOverrideRotInterpolationTimeMultiplier(0) , bOverrideSoftSnapPosStrength(0) , bOverrideSoftSnapRotStrength(0) , bOverrideSoftSnapToSource(0) , bOverrideDisableSoftSnap(0) , bOverrideSkipVelocityRepOnPosEarlyOut(0) , bOverridePostResimWaitForUpdate(0) , bOverrideCorrectConnectedBodies(0) , bOverrideCorrectConnectedBodiesFriction(0)
184 Пустое тело функции.
```

<a id="sym-1381812"></a>

## FNetworkPhysicsSettingsPredictiveInterpolation::GetVelocityBased

Source/Runtime/Engine/Public/Physics/NetworkPhysicsSettingsComponent.h, строка 227 · function

```
bool FNetworkPhysicsSettingsPredictiveInterpolation::GetVelocityBased() const
```

Выбирает возвращаемое выражение по условию bOverrideVelocityBased. При истинном условии вычисляется bVelocityBased, при ложном — PhysicsReplicationCVars::PredictiveInterpolationCVars::bVelocityBased.

AST · строки 227–227

```
227 Возвращает bOverrideVelocityBased ? bVelocityBased : PhysicsReplicationCVars::PredictiveInterpolationCVars::bVelocityBased
```

<a id="sym-1381813"></a>

## FNetworkPhysicsSettingsPredictiveInterpolation::GetCorrectionAsVelocity

Source/Runtime/Engine/Public/Physics/NetworkPhysicsSettingsComponent.h, строка 232 · function

```
bool FNetworkPhysicsSettingsPredictiveInterpolation::GetCorrectionAsVelocity() const
```

Выбирает возвращаемое выражение по условию bOverrideCorrectionAsVelocity. При истинном условии вычисляется bCorrectionAsVelocity, при ложном — PhysicsReplicationCVars::PredictiveInterpolationCVars::bCorrectionAsVelocity.

AST · строки 232–232

```
232 Возвращает bOverrideCorrectionAsVelocity ? bCorrectionAsVelocity : PhysicsReplicationCVars::PredictiveInterpolationCVars::bCorrectionAsVelocity
```

<a id="sym-1381814"></a>

## FNetworkPhysicsSettingsPredictiveInterpolation::GetPosCorrectionTimeBase

Source/Runtime/Engine/Public/Physics/NetworkPhysicsSettingsComponent.h, строка 237 · function

```
float FNetworkPhysicsSettingsPredictiveInterpolation::GetPosCorrectionTimeBase() const
```

Выбирает возвращаемое выражение по условию bOverridePosCorrectionTimeBase. При истинном условии вычисляется PosCorrectionTimeBase, при ложном — PhysicsReplicationCVars::PredictiveInterpolationCVars::PosCorrectionTimeBase.

AST · строки 237–237

```
237 Возвращает bOverridePosCorrectionTimeBase ? PosCorrectionTimeBase : PhysicsReplicationCVars::PredictiveInterpolationCVars::PosCorrectionTimeBase
```

<a id="sym-1381815"></a>

## FNetworkPhysicsSettingsPredictiveInterpolation::GetPosCorrectionTimeMin

Source/Runtime/Engine/Public/Physics/NetworkPhysicsSettingsComponent.h, строка 242 · function

```
float FNetworkPhysicsSettingsPredictiveInterpolation::GetPosCorrectionTimeMin() const
```

Выбирает возвращаемое выражение по условию bOverridePosCorrectionTimeMin. При истинном условии вычисляется PosCorrectionTimeMin, при ложном — PhysicsReplicationCVars::PredictiveInterpolationCVars::PosCorrectionTimeMin.

AST · строки 242–242

```
242 Возвращает bOverridePosCorrectionTimeMin ? PosCorrectionTimeMin : PhysicsReplicationCVars::PredictiveInterpolationCVars::PosCorrectionTimeMin
```

<a id="sym-1381816"></a>

## FNetworkPhysicsSettingsPredictiveInterpolation::GetPosCorrectionTimeMultiplier

Source/Runtime/Engine/Public/Physics/NetworkPhysicsSettingsComponent.h, строка 247 · function

```
float FNetworkPhysicsSettingsPredictiveInterpolation::GetPosCorrectionTimeMultiplier() const
```

Выбирает возвращаемое выражение по условию bOverridePosCorrectionTimeMultiplier. При истинном условии вычисляется PosCorrectionTimeMultiplier, при ложном — PhysicsReplicationCVars::PredictiveInterpolationCVars::PosCorrectionTimeMultiplier.

AST · строки 247–247

```
247 Возвращает bOverridePosCorrectionTimeMultiplier ? PosCorrectionTimeMultiplier : PhysicsReplicationCVars::PredictiveInterpolationCVars::PosCorrectionTimeMultiplier
```

<a id="sym-1381817"></a>

## FNetworkPhysicsSettingsPredictiveInterpolation::GetRotCorrectionTimeBase

Source/Runtime/Engine/Public/Physics/NetworkPhysicsSettingsComponent.h, строка 252 · function

```
float FNetworkPhysicsSettingsPredictiveInterpolation::GetRotCorrectionTimeBase() const
```

Выбирает возвращаемое выражение по условию bOverrideRotCorrectionTimeBase. При истинном условии вычисляется RotCorrectionTimeBase, при ложном — PhysicsReplicationCVars::PredictiveInterpolationCVars::RotCorrectionTimeBase.

AST · строки 252–252

```
252 Возвращает bOverrideRotCorrectionTimeBase ? RotCorrectionTimeBase : PhysicsReplicationCVars::PredictiveInterpolationCVars::RotCorrectionTimeBase
```

<a id="sym-1381818"></a>

## FNetworkPhysicsSettingsPredictiveInterpolation::GetRotCorrectionTimeMin

Source/Runtime/Engine/Public/Physics/NetworkPhysicsSettingsComponent.h, строка 257 · function

```
float FNetworkPhysicsSettingsPredictiveInterpolation::GetRotCorrectionTimeMin() const
```

Выбирает возвращаемое выражение по условию bOverrideRotCorrectionTimeMin. При истинном условии вычисляется RotCorrectionTimeMin, при ложном — PhysicsReplicationCVars::PredictiveInterpolationCVars::RotCorrectionTimeMin.

AST · строки 257–257

```
257 Возвращает bOverrideRotCorrectionTimeMin ? RotCorrectionTimeMin : PhysicsReplicationCVars::PredictiveInterpolationCVars::RotCorrectionTimeMin
```

<a id="sym-1381819"></a>

## FNetworkPhysicsSettingsPredictiveInterpolation::GetRotCorrectionTimeMultiplier

Source/Runtime/Engine/Public/Physics/NetworkPhysicsSettingsComponent.h, строка 262 · function

```
float FNetworkPhysicsSettingsPredictiveInterpolation::GetRotCorrectionTimeMultiplier() const
```

Выбирает возвращаемое выражение по условию bOverrideRotCorrectionTimeMultiplier. При истинном условии вычисляется RotCorrectionTimeMultiplier, при ложном — PhysicsReplicationCVars::PredictiveInterpolationCVars::RotCorrectionTimeMultiplier.

AST · строки 262–262

```
262 Возвращает bOverrideRotCorrectionTimeMultiplier ? RotCorrectionTimeMultiplier : PhysicsReplicationCVars::PredictiveInterpolationCVars::RotCorrectionTimeMultiplier
```

<a id="sym-1381820"></a>

## FNetworkPhysicsSettingsPredictiveInterpolation::GetPosInterpolationTimeMultiplier

Source/Runtime/Engine/Public/Physics/NetworkPhysicsSettingsComponent.h, строка 267 · function

```
float FNetworkPhysicsSettingsPredictiveInterpolation::GetPosInterpolationTimeMultiplier() const
```

Выбирает возвращаемое выражение по условию bOverridePosInterpolationTimeMultiplier. При истинном условии вычисляется PosInterpolationTimeMultiplier, при ложном — PhysicsReplicationCVars::PredictiveInterpolationCVars::PosInterpolationTimeMultiplier.

AST · строки 267–267

```
267 Возвращает bOverridePosInterpolationTimeMultiplier ? PosInterpolationTimeMultiplier : PhysicsReplicationCVars::PredictiveInterpolationCVars::PosInterpolationTimeMultiplier
```

<a id="sym-1381821"></a>

## FNetworkPhysicsSettingsPredictiveInterpolation::GetRotInterpolationTimeMultiplier

Source/Runtime/Engine/Public/Physics/NetworkPhysicsSettingsComponent.h, строка 272 · function

```
float FNetworkPhysicsSettingsPredictiveInterpolation::GetRotInterpolationTimeMultiplier() const
```

Выбирает возвращаемое выражение по условию bOverrideRotInterpolationTimeMultiplier. При истинном условии вычисляется RotInterpolationTimeMultiplier, при ложном — PhysicsReplicationCVars::PredictiveInterpolationCVars::RotInterpolationTimeMultiplier.

AST · строки 272–272

```
272 Возвращает bOverrideRotInterpolationTimeMultiplier ? RotInterpolationTimeMultiplier : PhysicsReplicationCVars::PredictiveInterpolationCVars::RotInterpolationTimeMultiplier
```

<a id="sym-1381822"></a>

## FNetworkPhysicsSettingsPredictiveInterpolation::GetSoftSnapPosStrength

Source/Runtime/Engine/Public/Physics/NetworkPhysicsSettingsComponent.h, строка 277 · function

```
float FNetworkPhysicsSettingsPredictiveInterpolation::GetSoftSnapPosStrength() const
```

Выбирает возвращаемое выражение по условию bOverrideSoftSnapPosStrength. При истинном условии вычисляется SoftSnapPosStrength, при ложном — PhysicsReplicationCVars::PredictiveInterpolationCVars::SoftSnapPosStrength.

AST · строки 277–277

```
277 Возвращает bOverrideSoftSnapPosStrength ? SoftSnapPosStrength : PhysicsReplicationCVars::PredictiveInterpolationCVars::SoftSnapPosStrength
```

<a id="sym-1381823"></a>

## FNetworkPhysicsSettingsPredictiveInterpolation::GetSoftSnapRotStrength

Source/Runtime/Engine/Public/Physics/NetworkPhysicsSettingsComponent.h, строка 282 · function

```
float FNetworkPhysicsSettingsPredictiveInterpolation::GetSoftSnapRotStrength() const
```

Выбирает возвращаемое выражение по условию bOverrideSoftSnapRotStrength. При истинном условии вычисляется SoftSnapRotStrength, при ложном — PhysicsReplicationCVars::PredictiveInterpolationCVars::SoftSnapRotStrength.

AST · строки 282–282

```
282 Возвращает bOverrideSoftSnapRotStrength ? SoftSnapRotStrength : PhysicsReplicationCVars::PredictiveInterpolationCVars::SoftSnapRotStrength
```

<a id="sym-1381824"></a>

## FNetworkPhysicsSettingsPredictiveInterpolation::GetSoftSnapToSource

Source/Runtime/Engine/Public/Physics/NetworkPhysicsSettingsComponent.h, строка 287 · function

```
bool FNetworkPhysicsSettingsPredictiveInterpolation::GetSoftSnapToSource() const
```

Выбирает возвращаемое выражение по условию bOverrideSoftSnapToSource. При истинном условии вычисляется bSoftSnapToSource, при ложном — PhysicsReplicationCVars::PredictiveInterpolationCVars::bSoftSnapToSource.

AST · строки 287–287

```
287 Возвращает bOverrideSoftSnapToSource ? bSoftSnapToSource : PhysicsReplicationCVars::PredictiveInterpolationCVars::bSoftSnapToSource
```

<a id="sym-1381825"></a>

## FNetworkPhysicsSettingsPredictiveInterpolation::GetDisableSoftSnap

Source/Runtime/Engine/Public/Physics/NetworkPhysicsSettingsComponent.h, строка 292 · function

```
bool FNetworkPhysicsSettingsPredictiveInterpolation::GetDisableSoftSnap() const
```

Выбирает возвращаемое выражение по условию bOverrideDisableSoftSnap. При истинном условии вычисляется bDisableSoftSnap, при ложном — PhysicsReplicationCVars::PredictiveInterpolationCVars::bDisableSoftSnap.

AST · строки 292–292

```
292 Возвращает bOverrideDisableSoftSnap ? bDisableSoftSnap : PhysicsReplicationCVars::PredictiveInterpolationCVars::bDisableSoftSnap
```

<a id="sym-1381826"></a>

## FNetworkPhysicsSettingsPredictiveInterpolation::GetSkipVelocityRepOnPosEarlyOut

Source/Runtime/Engine/Public/Physics/NetworkPhysicsSettingsComponent.h, строка 297 · function

```
bool FNetworkPhysicsSettingsPredictiveInterpolation::GetSkipVelocityRepOnPosEarlyOut() const
```

Выбирает возвращаемое выражение по условию bOverrideSkipVelocityRepOnPosEarlyOut. При истинном условии вычисляется bSkipVelocityRepOnPosEarlyOut, при ложном — PhysicsReplicationCVars::PredictiveInterpolationCVars::bSkipVelocityRepOnPosEarlyOut.

AST · строки 297–297

```
297 Возвращает bOverrideSkipVelocityRepOnPosEarlyOut ? bSkipVelocityRepOnPosEarlyOut : PhysicsReplicationCVars::PredictiveInterpolationCVars::bSkipVelocityRepOnPosEarlyOut
```

<a id="sym-1381827"></a>

## FNetworkPhysicsSettingsPredictiveInterpolation::GetPostResimWaitForUpdate

Source/Runtime/Engine/Public/Physics/NetworkPhysicsSettingsComponent.h, строка 302 · function

```
bool FNetworkPhysicsSettingsPredictiveInterpolation::GetPostResimWaitForUpdate() const
```

Выбирает возвращаемое выражение по условию bOverridePostResimWaitForUpdate. При истинном условии вычисляется bPostResimWaitForUpdate, при ложном — PhysicsReplicationCVars::PredictiveInterpolationCVars::bPostResimWaitForUpdate.

AST · строки 302–302

```
302 Возвращает bOverridePostResimWaitForUpdate ? bPostResimWaitForUpdate : PhysicsReplicationCVars::PredictiveInterpolationCVars::bPostResimWaitForUpdate
```

<a id="sym-1381828"></a>

## FNetworkPhysicsSettingsPredictiveInterpolation::GetCorrectConnectedBodies

Source/Runtime/Engine/Public/Physics/NetworkPhysicsSettingsComponent.h, строка 307 · function

```
bool FNetworkPhysicsSettingsPredictiveInterpolation::GetCorrectConnectedBodies() const
```

Выбирает возвращаемое выражение по условию bOverrideCorrectConnectedBodies. При истинном условии вычисляется bCorrectConnectedBodies, при ложном — PhysicsReplicationCVars::PredictiveInterpolationCVars::bCorrectConnectedBodies.

AST · строки 307–307

```
307 Возвращает bOverrideCorrectConnectedBodies ? bCorrectConnectedBodies : PhysicsReplicationCVars::PredictiveInterpolationCVars::bCorrectConnectedBodies
```

<a id="sym-1381829"></a>

## FNetworkPhysicsSettingsPredictiveInterpolation::GetCorrectConnectedBodiesFriction

Source/Runtime/Engine/Public/Physics/NetworkPhysicsSettingsComponent.h, строка 312 · function

```
bool FNetworkPhysicsSettingsPredictiveInterpolation::GetCorrectConnectedBodiesFriction() const
```

Выбирает возвращаемое выражение по условию bOverrideCorrectConnectedBodiesFriction. При истинном условии вычисляется bCorrectConnectedBodiesFriction, при ложном — PhysicsReplicationCVars::PredictiveInterpolationCVars::bCorrectConnectedBodiesFriction.

AST · строки 312–312

```
312 Возвращает bOverrideCorrectConnectedBodiesFriction ? bCorrectConnectedBodiesFriction : PhysicsReplicationCVars::PredictiveInterpolationCVars::bCorrectConnectedBodiesFriction
```

<a id="sym-1381830"></a>

## FNetworkPhysicsSettingsResimulationErrorCorrection::FNetworkPhysicsSettingsResimulationErrorCorrection

Source/Runtime/Engine/Public/Physics/NetworkPhysicsSettingsComponent.h, строка 318 · function

```
FNetworkPhysicsSettingsResimulationErrorCorrection::FNetworkPhysicsSettingsResimulationErrorCorrection()
```

AST · строки 318–329

```
319 Инициализирует — : bOverrideResimErrorInterpolationSettings(0) , ResimErrorCorrectionDuration(0.3f) , ResimErrorMaximumDistanceBeforeSnapping(250.0f) , ResimErrorMaximumDesyncTimeBeforeSnapping(0.6f) , ResimErrorDirectionalDecayMultiplier(0.0f) , bRenderInterpApplyExponentialDecay(false) , RenderInterpExponentialDecayLinearHalfLife(0.06f) , RenderInterpExponentialDecayAngularHalfLife(0.06f) , RenderInterpMinimumLinearThreshold(0.1f) , RenderInterpMinimumAngularThreshold(0.001f)
329 Пустое тело функции.
```

<a id="sym-1381831"></a>

## FNetworkPhysicsSettingsResimulationErrorCorrection::ApplySettings_External

Source/Runtime/Engine/Public/Physics/NetworkPhysicsSettingsComponent.h, строка 334 · prototype

```
void FNetworkPhysicsSettingsResimulationErrorCorrection::ApplySettings_External(Chaos::FPhysicsObjectHandle PhysicsObject,const bool bInForceOverride=false) const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345408)

Комментарий исходника

```
Apply these settings to Physics Object
```

<a id="sym-1381832"></a>

## FNetworkPhysicsSettingsResimulationErrorCorrection::ResetSettings_External

Source/Runtime/Engine/Public/Physics/NetworkPhysicsSettingsComponent.h, строка 336 · prototype

```
void FNetworkPhysicsSettingsResimulationErrorCorrection::ResetSettings_External(Chaos::FPhysicsObjectHandle PhysicsObject)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345410)

<a id="sym-1381833"></a>

## FNetworkPhysicsSettingsResimulationErrorCorrection::FromPhysicObject

Source/Runtime/Engine/Public/Physics/NetworkPhysicsSettingsComponent.h, строка 338 · prototype

```
bool FNetworkPhysicsSettingsResimulationErrorCorrection::FromPhysicObject(Chaos::FPhysicsObjectHandle PhysicsObject,FNetworkPhysicsSettingsResimulationErrorCorrection & OutValue)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345412)

<a id="sym-1381834"></a>

## FNetworkPhysicsSettingsResimulation::FNetworkPhysicsSettingsResimulation

Source/Runtime/Engine/Public/Physics/NetworkPhysicsSettingsComponent.h, строка 386 · function

```
FNetworkPhysicsSettingsResimulation::FNetworkPhysicsSettingsResimulation()
```

AST · строки 386–399

```
387 Инициализирует — : bOverrideResimulationErrorPositionThreshold(0) , bOverrideResimulationErrorRotationThreshold(0) , bOverrideResimulationErrorLinearVelocityThreshold(0) , bOverrideResimulationErrorAngularVelocityThreshold(0) , bOverrideRuntimeCorrectionEnabled(0) , bOverrideRuntimeVelocityCorrection(0) , bOverrideRuntimeCorrectConnectedBodies(0) , bOverridePosStabilityMultiplier(0) , bOverrideRotStabilityMultiplier(0) , bOverrideVelStabilityMultiplier(0) , bOverrideAngVelStabilityMultiplier(0) , ResimulationErrorCorrectionSettings()
399 Пустое тело функции.
```

<a id="sym-1381835"></a>

## FNetworkPhysicsSettingsResimulation::GetResimulationErrorPositionThreshold

Source/Runtime/Engine/Public/Physics/NetworkPhysicsSettingsComponent.h, строка 430 · function

```
float FNetworkPhysicsSettingsResimulation::GetResimulationErrorPositionThreshold(float DefaultValue) const
```

Выбирает возвращаемое выражение по условию bOverrideResimulationErrorPositionThreshold. При истинном условии вычисляется ResimulationErrorPositionThreshold, при ложном — DefaultValue.

AST · строки 430–430

```
430 Возвращает bOverrideResimulationErrorPositionThreshold ? ResimulationErrorPositionThreshold : DefaultValue
```

<a id="sym-1381836"></a>

## FNetworkPhysicsSettingsResimulation::GetResimulationErrorRotationThreshold

Source/Runtime/Engine/Public/Physics/NetworkPhysicsSettingsComponent.h, строка 435 · function

```
float FNetworkPhysicsSettingsResimulation::GetResimulationErrorRotationThreshold(float DefaultValue) const
```

Выбирает возвращаемое выражение по условию bOverrideResimulationErrorRotationThreshold. При истинном условии вычисляется ResimulationErrorRotationThreshold, при ложном — DefaultValue.

AST · строки 435–435

```
435 Возвращает bOverrideResimulationErrorRotationThreshold ? ResimulationErrorRotationThreshold : DefaultValue
```

<a id="sym-1381837"></a>

## FNetworkPhysicsSettingsResimulation::GetResimulationErrorLinearVelocityThreshold

Source/Runtime/Engine/Public/Physics/NetworkPhysicsSettingsComponent.h, строка 440 · function

```
float FNetworkPhysicsSettingsResimulation::GetResimulationErrorLinearVelocityThreshold(float DefaultValue) const
```

Выбирает возвращаемое выражение по условию bOverrideResimulationErrorLinearVelocityThreshold. При истинном условии вычисляется ResimulationErrorLinearVelocityThreshold, при ложном — DefaultValue.

AST · строки 440–440

```
440 Возвращает bOverrideResimulationErrorLinearVelocityThreshold ? ResimulationErrorLinearVelocityThreshold : DefaultValue
```

<a id="sym-1381838"></a>

## FNetworkPhysicsSettingsResimulation::GetResimulationErrorAngularVelocityThreshold

Source/Runtime/Engine/Public/Physics/NetworkPhysicsSettingsComponent.h, строка 445 · function

```
float FNetworkPhysicsSettingsResimulation::GetResimulationErrorAngularVelocityThreshold(float DefaultValue) const
```

Выбирает возвращаемое выражение по условию bOverrideResimulationErrorAngularVelocityThreshold. При истинном условии вычисляется ResimulationErrorAngularVelocityThreshold, при ложном — DefaultValue.

AST · строки 445–445

```
445 Возвращает bOverrideResimulationErrorAngularVelocityThreshold ? ResimulationErrorAngularVelocityThreshold : DefaultValue
```

<a id="sym-1381839"></a>

## FNetworkPhysicsSettingsResimulation::GetRuntimeCorrectionEnabled

Source/Runtime/Engine/Public/Physics/NetworkPhysicsSettingsComponent.h, строка 450 · function

```
bool FNetworkPhysicsSettingsResimulation::GetRuntimeCorrectionEnabled() const
```

Выбирает возвращаемое выражение по условию bOverrideRuntimeCorrectionEnabled. При истинном условии вычисляется bRuntimeCorrectionEnabled, при ложном — PhysicsReplicationCVars::ResimulationCVars::bRuntimeCorrectionEnabled.

AST · строки 450–450

```
450 Возвращает bOverrideRuntimeCorrectionEnabled ? bRuntimeCorrectionEnabled : PhysicsReplicationCVars::ResimulationCVars::bRuntimeCorrectionEnabled
```

<a id="sym-1381840"></a>

## FNetworkPhysicsSettingsResimulation::GetRuntimeVelocityCorrectionEnabled

Source/Runtime/Engine/Public/Physics/NetworkPhysicsSettingsComponent.h, строка 455 · function

```
bool FNetworkPhysicsSettingsResimulation::GetRuntimeVelocityCorrectionEnabled() const
```

Выбирает возвращаемое выражение по условию bOverrideRuntimeVelocityCorrection. При истинном условии вычисляется bRuntimeVelocityCorrection, при ложном — PhysicsReplicationCVars::ResimulationCVars::bRuntimeVelocityCorrection.

AST · строки 455–455

```
455 Возвращает bOverrideRuntimeVelocityCorrection ? bRuntimeVelocityCorrection : PhysicsReplicationCVars::ResimulationCVars::bRuntimeVelocityCorrection
```

<a id="sym-1381841"></a>

## FNetworkPhysicsSettingsResimulation::GetRuntimeCorrectConnectedBodies

Source/Runtime/Engine/Public/Physics/NetworkPhysicsSettingsComponent.h, строка 460 · function

```
bool FNetworkPhysicsSettingsResimulation::GetRuntimeCorrectConnectedBodies() const
```

Выбирает возвращаемое выражение по условию bOverrideRuntimeCorrectConnectedBodies. При истинном условии вычисляется bRuntimeCorrectConnectedBodies, при ложном — PhysicsReplicationCVars::ResimulationCVars::bRuntimeCorrectConnectedBodies.

AST · строки 460–460

```
460 Возвращает bOverrideRuntimeCorrectConnectedBodies ? bRuntimeCorrectConnectedBodies : PhysicsReplicationCVars::ResimulationCVars::bRuntimeCorrectConnectedBodies
```

<a id="sym-1381842"></a>

## FNetworkPhysicsSettingsResimulation::GetPosStabilityMultiplier

Source/Runtime/Engine/Public/Physics/NetworkPhysicsSettingsComponent.h, строка 465 · function

```
float FNetworkPhysicsSettingsResimulation::GetPosStabilityMultiplier()
```

Выбирает возвращаемое выражение по условию bOverridePosStabilityMultiplier. При истинном условии вычисляется PosStabilityMultiplier, при ложном — PhysicsReplicationCVars::ResimulationCVars::PosStabilityMultiplier.

AST · строки 465–465

```
465 Возвращает bOverridePosStabilityMultiplier ? PosStabilityMultiplier : PhysicsReplicationCVars::ResimulationCVars::PosStabilityMultiplier
```

<a id="sym-1381843"></a>

## FNetworkPhysicsSettingsResimulation::GetRotStabilityMultiplier

Source/Runtime/Engine/Public/Physics/NetworkPhysicsSettingsComponent.h, строка 470 · function

```
float FNetworkPhysicsSettingsResimulation::GetRotStabilityMultiplier() const
```

Выбирает возвращаемое выражение по условию bOverrideRotStabilityMultiplier. При истинном условии вычисляется RotStabilityMultiplier, при ложном — PhysicsReplicationCVars::ResimulationCVars::RotStabilityMultiplier.

AST · строки 470–470

```
470 Возвращает bOverrideRotStabilityMultiplier ? RotStabilityMultiplier : PhysicsReplicationCVars::ResimulationCVars::RotStabilityMultiplier
```

<a id="sym-1381844"></a>

## FNetworkPhysicsSettingsResimulation::GetVelStabilityMultiplier

Source/Runtime/Engine/Public/Physics/NetworkPhysicsSettingsComponent.h, строка 475 · function

```
float FNetworkPhysicsSettingsResimulation::GetVelStabilityMultiplier() const
```

Выбирает возвращаемое выражение по условию bOverrideVelStabilityMultiplier. При истинном условии вычисляется VelStabilityMultiplier, при ложном — PhysicsReplicationCVars::ResimulationCVars::VelStabilityMultiplier.

AST · строки 475–475

```
475 Возвращает bOverrideVelStabilityMultiplier ? VelStabilityMultiplier : PhysicsReplicationCVars::ResimulationCVars::VelStabilityMultiplier
```

<a id="sym-1381845"></a>

## FNetworkPhysicsSettingsResimulation::GetAngVelStabilityMultiplier

Source/Runtime/Engine/Public/Physics/NetworkPhysicsSettingsComponent.h, строка 480 · function

```
float FNetworkPhysicsSettingsResimulation::GetAngVelStabilityMultiplier() const
```

Выбирает возвращаемое выражение по условию bOverrideAngVelStabilityMultiplier. При истинном условии вычисляется AngVelStabilityMultiplier, при ложном — PhysicsReplicationCVars::ResimulationCVars::AngVelStabilityMultiplier.

AST · строки 480–480

```
480 Возвращает bOverrideAngVelStabilityMultiplier ? AngVelStabilityMultiplier : PhysicsReplicationCVars::ResimulationCVars::AngVelStabilityMultiplier
```

<a id="sym-1381846"></a>

## FNetworkPhysicsSettingsNetworkPhysicsComponent::FNetworkPhysicsSettingsNetworkPhysicsComponent

Source/Runtime/Engine/Public/Physics/NetworkPhysicsSettingsComponent.h, строка 489 · function

```
FNetworkPhysicsSettingsNetworkPhysicsComponent::FNetworkPhysicsSettingsNetworkPhysicsComponent()
```

AST · строки 489–512

```
490 Инициализирует — : bOverrideRedundantInputs(0) , bOverrideRedundantRemoteInputs(0) , bOverrideRedundantStates(0) , bOverrideDynamicInputBufferScalingEnabled(0) , bOverrideCompareStateToTriggerRewind(0) , bOverridebCompareStateToTriggerRewindIncludeSimProxies(0) , bOverrideCompareInputToTriggerRewind(0) , bOverrideEnableUnreliableFlow(0) , bOverrideEnableReliableFlow(0) , bOverrideApplyDataInsteadOfMergeData(0) , bOverrideAllowInputExtrapolation(0) , bOverrideValidateDataOnGameThread(0) , bOverrideTriggerResimOnInputReceive(0) , bOverrideApplySimProxyStateAtRuntime(0) , bOverrideApplySimProxyInputAtRuntime(0) , bOverrideApplyInputDecaySimProxyInputAtRuntime(0) , bOverrideInputDecaySimProxyInputAtRuntime(0) , bOverrideEnableLagScalingSimProxyRuntimeInputDecay(0) , bOverrideApplyInputDecayOverSetTime(0) , bOverrideInputDecaySetTime(0) , bOverrideEnableLagScalingInputDecay(0) , bOverrideInputDecayReferenceLagMs(0)
512 Пустое тело функции.
```

<a id="sym-1381847"></a>

## FNetworkPhysicsSettingsNetworkPhysicsComponent::Initialize

Source/Runtime/Engine/Public/Physics/NetworkPhysicsSettingsComponent.h, строка 516 · function

```
void FNetworkPhysicsSettingsNetworkPhysicsComponent::Initialize()
```

AST · строки 516–524

```
518 Если (InputDecayCurve.EditorCurveData.GetNumKeys() == 0)
520   Вызывает InputDecayCurve.GetRichCurve()->AddKey(0.0f, 0.0f)
521   Вызывает InputDecayCurve.GetRichCurve()->AddKey(0.5f, 1.0f)
522   Вызывает InputDecayCurve.GetRichCurve()->AddKey(1.0f, 1.0f)
```

<a id="sym-1381848"></a>

## FNetworkPhysicsSettingsNetworkPhysicsComponent::GetRedundantInputs

Source/Runtime/Engine/Public/Physics/NetworkPhysicsSettingsComponent.h, строка 576 · function

```
const uint16 FNetworkPhysicsSettingsNetworkPhysicsComponent::GetRedundantInputs() const
```

AST · строки 576–576

```
576 Возвращает bOverrideRedundantInputs ? RedundantInputs : (uint16)PhysicsReplicationCVars::ResimulationCVars::RedundantInputs
```

<a id="sym-1381849"></a>

## FNetworkPhysicsSettingsNetworkPhysicsComponent::GetRedundantRemoteInputs

Source/Runtime/Engine/Public/Physics/NetworkPhysicsSettingsComponent.h, строка 581 · function

```
const uint16 FNetworkPhysicsSettingsNetworkPhysicsComponent::GetRedundantRemoteInputs() const
```

AST · строки 581–581

```
581 Возвращает bOverrideRedundantRemoteInputs ? RedundantRemoteInputs : (uint16)PhysicsReplicationCVars::ResimulationCVars::RedundantRemoteInputs
```

<a id="sym-1381850"></a>

## FNetworkPhysicsSettingsNetworkPhysicsComponent::GetRedundantStates

Source/Runtime/Engine/Public/Physics/NetworkPhysicsSettingsComponent.h, строка 586 · function

```
const uint16 FNetworkPhysicsSettingsNetworkPhysicsComponent::GetRedundantStates() const
```

AST · строки 586–586

```
586 Возвращает bOverrideRedundantStates ? RedundantStates : (uint16)PhysicsReplicationCVars::ResimulationCVars::RedundantStates
```

<a id="sym-1381851"></a>

## FNetworkPhysicsSettingsNetworkPhysicsComponent::GetDynamicInputBufferScalingEnabled

Source/Runtime/Engine/Public/Physics/NetworkPhysicsSettingsComponent.h, строка 591 · function

```
const bool FNetworkPhysicsSettingsNetworkPhysicsComponent::GetDynamicInputBufferScalingEnabled() const
```

Выбирает возвращаемое выражение по условию bOverrideDynamicInputBufferScalingEnabled. При истинном условии вычисляется bDynamicInputBufferScalingEnabled, при ложном — PhysicsReplicationCVars::ResimulationCVars::bDynamicInputBufferScalingEnabled.

AST · строки 591–591

```
591 Возвращает bOverrideDynamicInputBufferScalingEnabled ? bDynamicInputBufferScalingEnabled : PhysicsReplicationCVars::ResimulationCVars::bDynamicInputBufferScalingEnabled
```

<a id="sym-1381852"></a>

## FNetworkPhysicsSettingsNetworkPhysicsComponent::GetCompareStateToTriggerRewind

Source/Runtime/Engine/Public/Physics/NetworkPhysicsSettingsComponent.h, строка 596 · function

```
const bool FNetworkPhysicsSettingsNetworkPhysicsComponent::GetCompareStateToTriggerRewind(const bool bDefaultValue) const
```

Выбирает возвращаемое выражение по условию bOverrideCompareStateToTriggerRewind. При истинном условии вычисляется bCompareStateToTriggerRewind, при ложном — bDefaultValue.

AST · строки 596–596

```
596 Возвращает bOverrideCompareStateToTriggerRewind ? bCompareStateToTriggerRewind : bDefaultValue
```

<a id="sym-1381853"></a>

## FNetworkPhysicsSettingsNetworkPhysicsComponent::GetCompareStateToTriggerRewindIncludeSimProxies

Source/Runtime/Engine/Public/Physics/NetworkPhysicsSettingsComponent.h, строка 601 · function

```
const bool FNetworkPhysicsSettingsNetworkPhysicsComponent::GetCompareStateToTriggerRewindIncludeSimProxies(const bool bDefaultValue) const
```

Выбирает возвращаемое выражение по условию bOverridebCompareStateToTriggerRewindIncludeSimProxies. При истинном условии вычисляется bCompareStateToTriggerRewindIncludeSimProxies, при ложном — bDefaultValue.

AST · строки 601–601

```
601 Возвращает bOverridebCompareStateToTriggerRewindIncludeSimProxies ? bCompareStateToTriggerRewindIncludeSimProxies : bDefaultValue
```

<a id="sym-1381854"></a>

## FNetworkPhysicsSettingsNetworkPhysicsComponent::GetCompareInputToTriggerRewind

Source/Runtime/Engine/Public/Physics/NetworkPhysicsSettingsComponent.h, строка 606 · function

```
const bool FNetworkPhysicsSettingsNetworkPhysicsComponent::GetCompareInputToTriggerRewind(const bool bDefaultValue) const
```

Выбирает возвращаемое выражение по условию bOverrideCompareInputToTriggerRewind. При истинном условии вычисляется bCompareInputToTriggerRewind, при ложном — bDefaultValue.

AST · строки 606–606

```
606 Возвращает bOverrideCompareInputToTriggerRewind ? bCompareInputToTriggerRewind : bDefaultValue
```

<a id="sym-1381855"></a>

## FNetworkPhysicsSettingsNetworkPhysicsComponent::GetEnableUnreliableFlow

Source/Runtime/Engine/Public/Physics/NetworkPhysicsSettingsComponent.h, строка 611 · function

```
const bool FNetworkPhysicsSettingsNetworkPhysicsComponent::GetEnableUnreliableFlow() const
```

Выбирает возвращаемое выражение по условию bOverrideEnableUnreliableFlow. При истинном условии вычисляется bEnableUnreliableFlow, при ложном — PhysicsReplicationCVars::ResimulationCVars::bEnableUnreliableFlow.

AST · строки 611–611

```
611 Возвращает bOverrideEnableUnreliableFlow ? bEnableUnreliableFlow : PhysicsReplicationCVars::ResimulationCVars::bEnableUnreliableFlow
```

<a id="sym-1381856"></a>

## FNetworkPhysicsSettingsNetworkPhysicsComponent::GetEnableReliableFlow

Source/Runtime/Engine/Public/Physics/NetworkPhysicsSettingsComponent.h, строка 616 · function

```
const bool FNetworkPhysicsSettingsNetworkPhysicsComponent::GetEnableReliableFlow() const
```

Выбирает возвращаемое выражение по условию bOverrideEnableReliableFlow. При истинном условии вычисляется bEnableReliableFlow, при ложном — PhysicsReplicationCVars::ResimulationCVars::bEnableReliableFlow.

AST · строки 616–616

```
616 Возвращает bOverrideEnableReliableFlow ? bEnableReliableFlow : PhysicsReplicationCVars::ResimulationCVars::bEnableReliableFlow
```

<a id="sym-1381857"></a>

## FNetworkPhysicsSettingsNetworkPhysicsComponent::GetApplyDataInsteadOfMergeData

Source/Runtime/Engine/Public/Physics/NetworkPhysicsSettingsComponent.h, строка 621 · function

```
const bool FNetworkPhysicsSettingsNetworkPhysicsComponent::GetApplyDataInsteadOfMergeData() const
```

Выбирает возвращаемое выражение по условию bOverrideApplyDataInsteadOfMergeData. При истинном условии вычисляется bApplyDataInsteadOfMergeData, при ложном — PhysicsReplicationCVars::ResimulationCVars::bApplyDataInsteadOfMergeData.

AST · строки 621–621

```
621 Возвращает bOverrideApplyDataInsteadOfMergeData ? bApplyDataInsteadOfMergeData : PhysicsReplicationCVars::ResimulationCVars::bApplyDataInsteadOfMergeData
```

<a id="sym-1381858"></a>

## FNetworkPhysicsSettingsNetworkPhysicsComponent::GetAllowInputExtrapolation

Source/Runtime/Engine/Public/Physics/NetworkPhysicsSettingsComponent.h, строка 626 · function

```
const bool FNetworkPhysicsSettingsNetworkPhysicsComponent::GetAllowInputExtrapolation() const
```

Выбирает возвращаемое выражение по условию bOverrideAllowInputExtrapolation. При истинном условии вычисляется bAllowInputExtrapolation, при ложном — PhysicsReplicationCVars::ResimulationCVars::bAllowInputExtrapolation.

AST · строки 626–626

```
626 Возвращает bOverrideAllowInputExtrapolation ? bAllowInputExtrapolation : PhysicsReplicationCVars::ResimulationCVars::bAllowInputExtrapolation
```

<a id="sym-1381859"></a>

## FNetworkPhysicsSettingsNetworkPhysicsComponent::GetValidateDataOnGameThread

Source/Runtime/Engine/Public/Physics/NetworkPhysicsSettingsComponent.h, строка 631 · function

```
const bool FNetworkPhysicsSettingsNetworkPhysicsComponent::GetValidateDataOnGameThread() const
```

Выбирает возвращаемое выражение по условию bOverrideValidateDataOnGameThread. При истинном условии вычисляется bValidateDataOnGameThread, при ложном — PhysicsReplicationCVars::ResimulationCVars::bValidateDataOnGameThread.

AST · строки 631–631

```
631 Возвращает bOverrideValidateDataOnGameThread ? bValidateDataOnGameThread : PhysicsReplicationCVars::ResimulationCVars::bValidateDataOnGameThread
```

<a id="sym-1381860"></a>

## FNetworkPhysicsSettingsNetworkPhysicsComponent::GetTriggerResimOnInputReceive

Source/Runtime/Engine/Public/Physics/NetworkPhysicsSettingsComponent.h, строка 636 · function

```
const bool FNetworkPhysicsSettingsNetworkPhysicsComponent::GetTriggerResimOnInputReceive() const
```

Выбирает возвращаемое выражение по условию bOverrideTriggerResimOnInputReceive. При истинном условии вычисляется bTriggerResimOnInputReceive, при ложном — PhysicsReplicationCVars::ResimulationCVars::bTriggerResimOnInputReceive.

AST · строки 636–636

```
636 Возвращает bOverrideTriggerResimOnInputReceive ? bTriggerResimOnInputReceive : PhysicsReplicationCVars::ResimulationCVars::bTriggerResimOnInputReceive
```

<a id="sym-1381861"></a>

## FNetworkPhysicsSettingsNetworkPhysicsComponent::GetApplySimProxyStateAtRuntime

Source/Runtime/Engine/Public/Physics/NetworkPhysicsSettingsComponent.h, строка 641 · function

```
const bool FNetworkPhysicsSettingsNetworkPhysicsComponent::GetApplySimProxyStateAtRuntime() const
```

Выбирает возвращаемое выражение по условию bOverrideApplySimProxyStateAtRuntime. При истинном условии вычисляется bApplySimProxyStateAtRuntime, при ложном — PhysicsReplicationCVars::ResimulationCVars::bApplySimProxyStateAtRuntime.

AST · строки 641–641

```
641 Возвращает bOverrideApplySimProxyStateAtRuntime ? bApplySimProxyStateAtRuntime : PhysicsReplicationCVars::ResimulationCVars::bApplySimProxyStateAtRuntime
```

<a id="sym-1381862"></a>

## FNetworkPhysicsSettingsNetworkPhysicsComponent::GetApplySimProxyInputAtRuntime

Source/Runtime/Engine/Public/Physics/NetworkPhysicsSettingsComponent.h, строка 646 · function

```
const bool FNetworkPhysicsSettingsNetworkPhysicsComponent::GetApplySimProxyInputAtRuntime() const
```

Выбирает возвращаемое выражение по условию bOverrideApplySimProxyInputAtRuntime. При истинном условии вычисляется bApplySimProxyInputAtRuntime, при ложном — PhysicsReplicationCVars::ResimulationCVars::bApplySimProxyInputAtRuntime.

AST · строки 646–646

```
646 Возвращает bOverrideApplySimProxyInputAtRuntime ? bApplySimProxyInputAtRuntime : PhysicsReplicationCVars::ResimulationCVars::bApplySimProxyInputAtRuntime
```

<a id="sym-1381863"></a>

## FNetworkPhysicsSettingsNetworkPhysicsComponent::GetApplyInputDecaySimProxyInputAtRuntime

Source/Runtime/Engine/Public/Physics/NetworkPhysicsSettingsComponent.h, строка 651 · function

```
const bool FNetworkPhysicsSettingsNetworkPhysicsComponent::GetApplyInputDecaySimProxyInputAtRuntime() const
```

Выбирает возвращаемое выражение по условию bOverrideApplyInputDecaySimProxyInputAtRuntime. При истинном условии вычисляется bApplyInputDecaySimProxyInputAtRuntime, при ложном — PhysicsReplicationCVars::ResimulationCVars::bApplyInputDecaySimProxyInputAtRuntime.

AST · строки 651–651

```
651 Возвращает bOverrideApplyInputDecaySimProxyInputAtRuntime ? bApplyInputDecaySimProxyInputAtRuntime : PhysicsReplicationCVars::ResimulationCVars::bApplyInputDecaySimProxyInputAtRuntime
```

<a id="sym-1381864"></a>

## FNetworkPhysicsSettingsNetworkPhysicsComponent::GetInputDecaySimProxyInputAtRuntime

Source/Runtime/Engine/Public/Physics/NetworkPhysicsSettingsComponent.h, строка 656 · function

```
const float FNetworkPhysicsSettingsNetworkPhysicsComponent::GetInputDecaySimProxyInputAtRuntime() const
```

Выбирает возвращаемое выражение по условию bOverrideInputDecaySimProxyInputAtRuntime. При истинном условии вычисляется InputDecaySimProxyInputAtRuntime, при ложном — PhysicsReplicationCVars::ResimulationCVars::InputDecaySimProxyInputAtRuntime.

AST · строки 656–656

```
656 Возвращает bOverrideInputDecaySimProxyInputAtRuntime ? InputDecaySimProxyInputAtRuntime : PhysicsReplicationCVars::ResimulationCVars::InputDecaySimProxyInputAtRuntime
```

<a id="sym-1381865"></a>

## FNetworkPhysicsSettingsNetworkPhysicsComponent::GetEnableLagScalingSimProxyRuntimeInputDecay

Source/Runtime/Engine/Public/Physics/NetworkPhysicsSettingsComponent.h, строка 661 · function

```
const bool FNetworkPhysicsSettingsNetworkPhysicsComponent::GetEnableLagScalingSimProxyRuntimeInputDecay() const
```

Выбирает возвращаемое выражение по условию bOverrideEnableLagScalingSimProxyRuntimeInputDecay. При истинном условии вычисляется bEnableLagScalingSimProxyRuntimeInputDecay, при ложном — PhysicsReplicationCVars::ResimulationCVars::bEnableLagScalingSimProxyRuntimeInputDecay.

AST · строки 661–661

```
661 Возвращает bOverrideEnableLagScalingSimProxyRuntimeInputDecay ? bEnableLagScalingSimProxyRuntimeInputDecay : PhysicsReplicationCVars::ResimulationCVars::bEnableLagScalingSimProxyRuntimeInputDecay
```

<a id="sym-1381866"></a>

## FNetworkPhysicsSettingsNetworkPhysicsComponent::GetApplyInputDecayOverSetTime

Source/Runtime/Engine/Public/Physics/NetworkPhysicsSettingsComponent.h, строка 666 · function

```
const bool FNetworkPhysicsSettingsNetworkPhysicsComponent::GetApplyInputDecayOverSetTime() const
```

Выбирает возвращаемое выражение по условию bOverrideApplyInputDecayOverSetTime. При истинном условии вычисляется bApplyInputDecayOverSetTime, при ложном — PhysicsReplicationCVars::ResimulationCVars::bApplyInputDecayOverSetTime.

AST · строки 666–666

```
666 Возвращает bOverrideApplyInputDecayOverSetTime ? bApplyInputDecayOverSetTime : PhysicsReplicationCVars::ResimulationCVars::bApplyInputDecayOverSetTime
```

<a id="sym-1381867"></a>

## FNetworkPhysicsSettingsNetworkPhysicsComponent::GetInputDecaySetTime

Source/Runtime/Engine/Public/Physics/NetworkPhysicsSettingsComponent.h, строка 671 · function

```
const float FNetworkPhysicsSettingsNetworkPhysicsComponent::GetInputDecaySetTime() const
```

Выбирает возвращаемое выражение по условию bOverrideInputDecaySetTime. При истинном условии вычисляется InputDecaySetTime, при ложном — PhysicsReplicationCVars::ResimulationCVars::InputDecaySetTime.

AST · строки 671–671

```
671 Возвращает bOverrideInputDecaySetTime ? InputDecaySetTime : PhysicsReplicationCVars::ResimulationCVars::InputDecaySetTime
```

<a id="sym-1381868"></a>

## FNetworkPhysicsSettingsNetworkPhysicsComponent::GetInputDecayCurve

Source/Runtime/Engine/Public/Physics/NetworkPhysicsSettingsComponent.h, строка 678 · function

```
const FRuntimeFloatCurve & FNetworkPhysicsSettingsNetworkPhysicsComponent::GetInputDecayCurve() const
```

Границы Ctags · строки 678–678

```
678 Возвращает InputDecayCurve
```

<a id="sym-1381869"></a>

## FNetworkPhysicsSettingsNetworkPhysicsComponent::GetEnableLagScalingInputDecay

Source/Runtime/Engine/Public/Physics/NetworkPhysicsSettingsComponent.h, строка 685 · function

```
const bool FNetworkPhysicsSettingsNetworkPhysicsComponent::GetEnableLagScalingInputDecay() const
```

Выбирает возвращаемое выражение по условию bOverrideEnableLagScalingInputDecay. При истинном условии вычисляется bEnableLagScalingInputDecay, при ложном — PhysicsReplicationCVars::ResimulationCVars::bEnableLagScalingInputDecay.

AST · строки 685–685

```
685 Возвращает bOverrideEnableLagScalingInputDecay ? bEnableLagScalingInputDecay : PhysicsReplicationCVars::ResimulationCVars::bEnableLagScalingInputDecay
```

<a id="sym-1381870"></a>

## FNetworkPhysicsSettingsNetworkPhysicsComponent::GetInputDecayReferenceLagMs

Source/Runtime/Engine/Public/Physics/NetworkPhysicsSettingsComponent.h, строка 692 · function

```
const float FNetworkPhysicsSettingsNetworkPhysicsComponent::GetInputDecayReferenceLagMs() const
```

Выбирает возвращаемое выражение по условию bOverrideInputDecayReferenceLagMs. При истинном условии вычисляется InputDecayReferenceLagMs, при ложном — PhysicsReplicationCVars::ResimulationCVars::InputDecayReferenceLagMs.

AST · строки 692–692

```
692 Возвращает bOverrideInputDecayReferenceLagMs ? InputDecayReferenceLagMs : PhysicsReplicationCVars::ResimulationCVars::InputDecayReferenceLagMs
```

<a id="sym-1381871"></a>

## UNetworkPhysicsSettingsDataAsset::PostInitProperties

Source/Runtime/Engine/Public/Physics/NetworkPhysicsSettingsComponent.h, строка 742 · function

```
void UNetworkPhysicsSettingsDataAsset::PostInitProperties()
```

AST · строки 742–749

```
744 Вызывает Super::PostInitProperties()
745 Если (!HasAnyFlags(RF_ClassDefaultObject))
747   Вызывает Settings.NetworkPhysicsComponentSettings.Initialize()
```

<a id="sym-1381872"></a>

## UNetworkPhysicsSettingsDataAsset::InitializeInternalSettings

Source/Runtime/Engine/Public/Physics/NetworkPhysicsSettingsComponent.h, строка 753 · function

```
void UNetworkPhysicsSettingsDataAsset::InitializeInternalSettings()
```

AST · строки 753–763

```
755 Если (bInitialized)
757   Завершает вызов без значения
760 Записывает в Settings_Internal значение MakeShared<FNetworkPhysicsSettingsData>(Settings)
762 Записывает в bInitialized значение true
```

<a id="sym-1381873"></a>

## UNetworkPhysicsSettingsDataAsset::MarkUninitialized

Source/Runtime/Engine/Public/Physics/NetworkPhysicsSettingsComponent.h, строка 765 · function

```
void UNetworkPhysicsSettingsDataAsset::MarkUninitialized()
```

Выполняет присваивание bInitialized из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 765–768

```
767 Записывает в bInitialized значение false
```

<a id="sym-1381874"></a>

## UNetworkPhysicsSettingsDataAsset::GetSettings_External

Source/Runtime/Engine/Public/Physics/NetworkPhysicsSettingsComponent.h, строка 771 · function

```
const FNetworkPhysicsSettingsData & UNetworkPhysicsSettingsDataAsset::GetSettings_External() const
```

Границы Ctags · строки 771–771

```
771 Возвращает Settings
```

<a id="sym-1381875"></a>

## UNetworkPhysicsSettingsDataAsset::GetSettings_Internal

Source/Runtime/Engine/Public/Physics/NetworkPhysicsSettingsComponent.h, строка 774 · function

```
TWeakPtr<const FNetworkPhysicsSettingsData> UNetworkPhysicsSettingsDataAsset::GetSettings_Internal() const
```

Возвращает результат Settings_Internal.ToWeakPtr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 774–774

```
774 Возвращает Settings_Internal.ToWeakPtr()
```

<a id="sym-1381876"></a>

## UNetworkPhysicsSettingsComponent::UNetworkPhysicsSettingsComponent

Source/Runtime/Engine/Public/Physics/NetworkPhysicsSettingsComponent.h, строка 797 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UNetworkPhysicsSettingsComponent::UNetworkPhysicsSettingsComponent()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345399)

<a id="sym-1381877"></a>

## UNetworkPhysicsSettingsComponent::~UNetworkPhysicsSettingsComponent

Source/Runtime/Engine/Public/Physics/NetworkPhysicsSettingsComponent.h, строка 798 · prototype

```
UNetworkPhysicsSettingsComponent::~UNetworkPhysicsSettingsComponent()
```

Явное объявление · строки 798–798

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1381878"></a>

## UNetworkPhysicsSettingsComponent::OnRegister

Source/Runtime/Engine/Public/Physics/NetworkPhysicsSettingsComponent.h, строка 801 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void UNetworkPhysicsSettingsComponent::OnRegister()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345400)

<a id="sym-1381879"></a>

## UNetworkPhysicsSettingsComponent::OnUnregister

Source/Runtime/Engine/Public/Physics/NetworkPhysicsSettingsComponent.h, строка 802 · prototype

```
void UNetworkPhysicsSettingsComponent::OnUnregister()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345401)

<a id="sym-1381880"></a>

## UNetworkPhysicsSettingsComponent::BeginPlay

Source/Runtime/Engine/Public/Physics/NetworkPhysicsSettingsComponent.h, строка 804 · prototype

```
void UNetworkPhysicsSettingsComponent::BeginPlay()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345402)

<a id="sym-1381881"></a>

## UNetworkPhysicsSettingsComponent::GetNetworkPhysicsSettings_Internal

Source/Runtime/Engine/Public/Physics/NetworkPhysicsSettingsComponent.h, строка 807 · function

```
FNetworkPhysicsSettingsComponentAsync * UNetworkPhysicsSettingsComponent::GetNetworkPhysicsSettings_Internal() const
```

AST · строки 807–807

```
807 Возвращает NetworkPhysicsSettings_Internal
```

<a id="sym-1381882"></a>

## UNetworkPhysicsSettingsComponent::OnComponentPhysicsStateChanged

Source/Runtime/Engine/Public/Physics/NetworkPhysicsSettingsComponent.h, строка 811 · prototype

```
void UNetworkPhysicsSettingsComponent::OnComponentPhysicsStateChanged(UPrimitiveComponent * ChangedComponent,EComponentPhysicsStateChange StateChange)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345403)

<a id="sym-1381883"></a>

## UNetworkPhysicsSettingsComponent::RegisterInPhysicsReplicationLOD

Source/Runtime/Engine/Public/Physics/NetworkPhysicsSettingsComponent.h, строка 814 · prototype

```
void UNetworkPhysicsSettingsComponent::RegisterInPhysicsReplicationLOD()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345404)

Комментарий исходника

```
Perform logic to register this actor into physics replication LOD, depending on settings
```

<a id="sym-1381884"></a>

## UNetworkPhysicsSettingsComponent::UnregisterFromPhysicsReplicationLOD

Source/Runtime/Engine/Public/Physics/NetworkPhysicsSettingsComponent.h, строка 817 · prototype

```
void UNetworkPhysicsSettingsComponent::UnregisterFromPhysicsReplicationLOD()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345405)

Комментарий исходника

```
Unregister this actor from physics replication LOD
```

<a id="sym-1381885"></a>

## UNetworkPhysicsSettingsComponent::OnControllerChanged

Source/Runtime/Engine/Public/Physics/NetworkPhysicsSettingsComponent.h, строка 821 · prototype

```
void UNetworkPhysicsSettingsComponent::OnControllerChanged(APawn * InPawn,AController * OldController,AController * NewController)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345406)

Комментарий исходника

```
Callback for pawn controller changes to register/unregister as focal particle
```

<a id="sym-1381886"></a>

## UNetworkPhysicsSettingsComponent::GetSettings

Source/Runtime/Engine/Public/Physics/NetworkPhysicsSettingsComponent.h, строка 825 · function

```
const FNetworkPhysicsSettingsData & UNetworkPhysicsSettingsComponent::GetSettings() const
```

Границы Ctags · строки 825–825

```
825 Возвращает SettingsDataAsset ? SettingsDataAsset->GetSettings_External() : SettingsNetworkPhysicsData_Default
```

<a id="sym-1381887"></a>

## UNetworkPhysicsSettingsComponent::GetSettings_Internal

Source/Runtime/Engine/Public/Physics/NetworkPhysicsSettingsComponent.h, строка 828 · function

```
TWeakPtr<const FNetworkPhysicsSettingsData> UNetworkPhysicsSettingsComponent::GetSettings_Internal() const
```

AST · строки 828–828

```
828 Возвращает SettingsDataAsset ? SettingsDataAsset->GetSettings_Internal() : nullptr
```

<a id="sym-1381888"></a>

## UNetworkPhysicsSettingsComponent::GetSettingsForActor

Source/Runtime/Engine/Public/Physics/NetworkPhysicsSettingsComponent.h, строка 867 · prototype

```
UNetworkPhysicsSettingsComponent * UNetworkPhysicsSettingsComponent::GetSettingsForActor(AActor * Owner)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345407)

Комментарий исходника

```
Get the settings component for a specified actor
```

<a id="sym-1381889"></a>

## FNetworkPhysicsSettingsAsyncInput::Reset

Source/Runtime/Engine/Public/Physics/NetworkPhysicsSettingsComponent.h, строка 894 · function

```
void FNetworkPhysicsSettingsAsyncInput::Reset()
```

AST с фрагментами · строки 894–901

```
896 Вызывает PhysicsObject.Reset()
897 Вызывает Settings_Internal.Reset()
898 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Settings.Reset();
900 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1381890"></a>

## FNetworkPhysicsSettingsComponentAsync::FNetworkPhysicsSettingsComponentAsync

Source/Runtime/Engine/Public/Physics/NetworkPhysicsSettingsComponent.h, строка 908 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FNetworkPhysicsSettingsComponentAsync::FNetworkPhysicsSettingsComponentAsync()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345414)

<a id="sym-1381891"></a>

## FNetworkPhysicsSettingsComponentAsync::~FNetworkPhysicsSettingsComponentAsync

Source/Runtime/Engine/Public/Physics/NetworkPhysicsSettingsComponent.h, строка 909 · prototype

```
FNetworkPhysicsSettingsComponentAsync::~FNetworkPhysicsSettingsComponentAsync()
```

Явное объявление · строки 909–909

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1381892"></a>

## FNetworkPhysicsSettingsComponentAsync::OnPreSimulate_Internal

Source/Runtime/Engine/Public/Physics/NetworkPhysicsSettingsComponent.h, строка 912 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void FNetworkPhysicsSettingsComponentAsync::OnPreSimulate_Internal()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345415)

<a id="sym-1381893"></a>

## FNetworkPhysicsSettingsComponentAsync::ConsumeAsyncInput

Source/Runtime/Engine/Public/Physics/NetworkPhysicsSettingsComponent.h, строка 915 · prototype

```
void FNetworkPhysicsSettingsComponentAsync::ConsumeAsyncInput()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345416)

<a id="sym-1381894"></a>

## FNetworkPhysicsSettingsComponentAsync::RegisterSettingsInPhysicsReplication

Source/Runtime/Engine/Public/Physics/NetworkPhysicsSettingsComponent.h, строка 916 · prototype

```
void FNetworkPhysicsSettingsComponentAsync::RegisterSettingsInPhysicsReplication()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345417)

<a id="sym-1381895"></a>

## FPhysScene_Base::Init

Source/Runtime/Engine/Public/Physics/PhysScene.h, строка 13 · function

```
void FPhysScene_Base::Init()
```

Передаёт управление ConcreteScene.Init без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 13–16

```
15 Вызывает ConcreteScene.Init()
```

<a id="sym-1381896"></a>

## FPhysScene_Base::Tick

Source/Runtime/Engine/Public/Physics/PhysScene.h, строка 18 · function

```
void FPhysScene_Base::Tick(float InDeltaSeconds)
```

Передаёт управление ConcreteScene.Tick с аргументами InDeltaSeconds. Сам вызов записан как отдельная инструкция.

AST · строки 18–21

```
20 Вызывает ConcreteScene.Tick(InDeltaSeconds)
```

<a id="sym-1381897"></a>

## FPhysScene_Base::SetKinematicUpdateFunction

Source/Runtime/Engine/Public/Physics/PhysScene.h, строка 23 · function

```
void FPhysScene_Base::SetKinematicUpdateFunction(TFunction<void (typename ImplType::DataType &,const float,const float,const int32)> KinematicUpdate)
```

Передаёт управление ConcreteScene.SetKinematicUpdateFunction с аргументами KinematicUpdate. Сам вызов записан как отдельная инструкция.

AST · строки 23–26

```
25 Вызывает ConcreteScene.SetKinematicUpdateFunction(KinematicUpdate)
```

<a id="sym-1381898"></a>

## FPhysScene_Base::SetStartFrameFunction

Source/Runtime/Engine/Public/Physics/PhysScene.h, строка 28 · function

```
void FPhysScene_Base::SetStartFrameFunction(TFunction<void (const float)> StartFrame)
```

Передаёт управление ConcreteScene.SetStartFrameFunction с аргументами StartFrame. Сам вызов записан как отдельная инструкция.

AST · строки 28–31

```
30 Вызывает ConcreteScene.SetStartFrameFunction(StartFrame)
```

<a id="sym-1381899"></a>

## FPhysScene_Base::SetEndFrameFunction

Source/Runtime/Engine/Public/Physics/PhysScene.h, строка 33 · function

```
void FPhysScene_Base::SetEndFrameFunction(TFunction<void (const float)> EndFrame)
```

Передаёт управление ConcreteScene.SetEndFrameFunction с аргументами EndFrame. Сам вызов записан как отдельная инструкция.

AST · строки 33–36

```
35 Вызывает ConcreteScene.SetEndFrameFunction(EndFrame)
```

<a id="sym-1381900"></a>

## FPhysScene_Base::SetCreateBodiesFunction

Source/Runtime/Engine/Public/Physics/PhysScene.h, строка 38 · function

```
void FPhysScene_Base::SetCreateBodiesFunction(TFunction<void (typename ImplType::DataType &)> CreateBodies)
```

Передаёт управление ConcreteScene.SetCreateBodiesFunction с аргументами CreateBodies. Сам вызов записан как отдельная инструкция.

AST · строки 38–41

```
40 Вызывает ConcreteScene.SetCreateBodiesFunction(CreateBodies)
```

<a id="sym-1381901"></a>

## FPhysScene_Base::SetParameterUpdateFunction

Source/Runtime/Engine/Public/Physics/PhysScene.h, строка 43 · function

```
void FPhysScene_Base::SetParameterUpdateFunction(TFunction<void (typename ImplType::DataType &,const float,const int32)> ParameterUpdate)
```

Передаёт управление ConcreteScene.SetParameterUpdateFunction с аргументами ParameterUpdate. Сам вызов записан как отдельная инструкция.

AST · строки 43–46

```
45 Вызывает ConcreteScene.SetParameterUpdateFunction(ParameterUpdate)
```

<a id="sym-1381902"></a>

## FPhysScene_Base::SetDisableCollisionsUpdateFunction

Source/Runtime/Engine/Public/Physics/PhysScene.h, строка 48 · function

```
void FPhysScene_Base::SetDisableCollisionsUpdateFunction(TFunction<void (TSet<TTuple<int32,int32>> &)> DisableCollisionsUpdate)
```

Передаёт управление ConcreteScene.SetDisableCollisionsUpdateFunction с аргументами DisableCollisionsUpdate. Сам вызов записан как отдельная инструкция.

AST · строки 48–51

```
50 Вызывает ConcreteScene.SetDisableCollisionsUpdateFunction(DisableCollisionsUpdate)
```

<a id="sym-1381903"></a>

## FPhysScene_Base::AddPBDConstraintFunction

Source/Runtime/Engine/Public/Physics/PhysScene.h, строка 53 · function

```
void FPhysScene_Base::AddPBDConstraintFunction(TFunction<void (typename ImplType::DataType &,const float)> ConstraintFunction)
```

Передаёт управление ConcreteScene.AddPBDConstraintFunction с аргументами ConstraintFunction. Сам вызов записан как отдельная инструкция.

AST · строки 53–56

```
55 Вызывает ConcreteScene.AddPBDConstraintFunction(ConstraintFunction)
```

<a id="sym-1381904"></a>

## FPhysScene_Base::AddForceFunction

Source/Runtime/Engine/Public/Physics/PhysScene.h, строка 58 · function

```
void FPhysScene_Base::AddForceFunction(TFunction<void (typename ImplType::DataType &,const float,const int32)> ForceFunction)
```

Передаёт управление ConcreteScene.AddForceFunction с аргументами ForceFunction. Сам вызов записан как отдельная инструкция.

AST · строки 58–61

```
60 Вызывает ConcreteScene.AddForceFunction(ForceFunction)
```

<a id="sym-1381905"></a>

## FPhysScene_Base::GetImpl

Source/Runtime/Engine/Public/Physics/PhysScene.h, строка 63 · function

```
ImplType & FPhysScene_Base::GetImpl()
```

Границы Ctags · строки 63–66

```
65 Возвращает ConcreteScene
```

<a id="sym-1381906"></a>

## FPhysScene_Base::GetImpl

Source/Runtime/Engine/Public/Physics/PhysScene.h, строка 68 · function

```
const ImplType & FPhysScene_Base::GetImpl() const
```

Границы Ctags · строки 68–71

```
70 Возвращает ConcreteScene
```

<a id="sym-1381907"></a>

## FSimulationScratchBuffer2::FSimulationScratchBuffer2

Source/Runtime/Engine/Public/Physics/PhysScene_PhysX.h, строка 14 · function

```
FSimulationScratchBuffer2::FSimulationScratchBuffer2()
```

AST · строки 14–17

```
15 Инициализирует — : Buffer(nullptr) , BufferSize(0)
17 Пустое тело функции.
```

<a id="sym-1381908"></a>

## FPhysicsDebugMode::FPhysicsDebugMode

Source/Runtime/Engine/Public/Physics/PhysicsDebugMode.h, строка 12 · prototype

```
FPhysicsDebugMode::FPhysicsDebugMode()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345850)

<a id="sym-1381909"></a>

## FPhysicsDebugMode::~FPhysicsDebugMode

Source/Runtime/Engine/Public/Physics/PhysicsDebugMode.h, строка 13 · prototype

```
FPhysicsDebugMode::~FPhysicsDebugMode()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345851)

<a id="sym-1381910"></a>

## FPhysicsDebugMode::Initialize

Source/Runtime/Engine/Public/Physics/PhysicsDebugMode.h, строка 17 · prototype

```
void FPhysicsDebugMode::Initialize()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345852)

Комментарий исходника

```
FEdMode interface
```

<a id="sym-1381911"></a>

## FPhysicsDebugMode::Enter

Source/Runtime/Engine/Public/Physics/PhysicsDebugMode.h, строка 18 · prototype

```
void FPhysicsDebugMode::Enter()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345853)

<a id="sym-1381912"></a>

## FPhysicsDebugMode::Exit

Source/Runtime/Engine/Public/Physics/PhysicsDebugMode.h, строка 19 · prototype

```
void FPhysicsDebugMode::Exit()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345854)

<a id="sym-1381913"></a>

## FPhysicsDebugMode::Tick

Source/Runtime/Engine/Public/Physics/PhysicsDebugMode.h, строка 20 · prototype

```
void FPhysicsDebugMode::Tick(FEditorViewportClient * ViewportClient,float DeltaTime)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345855)

<a id="sym-1381914"></a>

## FPhysicsDebugMode::InputKey

Source/Runtime/Engine/Public/Physics/PhysicsDebugMode.h, строка 21 · prototype

```
bool FPhysicsDebugMode::InputKey(FEditorViewportClient * ViewportClient,FViewport * Viewport,FKey Key,EInputEvent Event)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345856)

<a id="sym-1381915"></a>

## FPhysicsDebugMode::InputAxis

Source/Runtime/Engine/Public/Physics/PhysicsDebugMode.h, строка 22 · prototype

```
bool FPhysicsDebugMode::InputAxis(FEditorViewportClient * ViewportClient,FViewport * Viewport,int32 ControllerId,FKey Key,float Delta,float DeltaTime)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345857)

<a id="sym-1381916"></a>

## FPhysicsDebugMode::InputDelta

Source/Runtime/Engine/Public/Physics/PhysicsDebugMode.h, строка 23 · prototype

```
bool FPhysicsDebugMode::InputDelta(FEditorViewportClient * ViewportClient,FViewport * Viewport,FVector & Drag,FRotator & Rotation,FVector & Scale)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345858)

<a id="sym-1381917"></a>

## FPhysicsDebugMode::IsCompatibleWith

Source/Runtime/Engine/Public/Physics/PhysicsDebugMode.h, строка 24 · prototype

```
bool FPhysicsDebugMode::IsCompatibleWith(FEditorModeID OtherModeID) const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345859)

<a id="sym-1381918"></a>

## FPhysicsDebugMode::AddReferencedObjects

Source/Runtime/Engine/Public/Physics/PhysicsDebugMode.h, строка 25 · prototype

```
void FPhysicsDebugMode::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345860)

<a id="sym-1381919"></a>

## FPhysicsDebugMode::Render

Source/Runtime/Engine/Public/Physics/PhysicsDebugMode.h, строка 26 · prototype

```
void FPhysicsDebugMode::Render(const FSceneView * SceneView,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345861)

<a id="sym-1381920"></a>

## FPhysicsDebugMode::PostUndo

Source/Runtime/Engine/Public/Physics/PhysicsDebugMode.h, строка 27 · prototype

```
void FPhysicsDebugMode::PostUndo()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345862)

<a id="sym-1381921"></a>

## FPhysicsDebugMode::FrustumSelect

Source/Runtime/Engine/Public/Physics/PhysicsDebugMode.h, строка 28 · prototype

```
bool FPhysicsDebugMode::FrustumSelect(const FConvexVolume & InFrustum,FEditorViewportClient * InViewportClient,bool InSelect=true)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345863)

<a id="sym-1381922"></a>

## FPhysicsDebugMode::ShouldDrawWidget

Source/Runtime/Engine/Public/Physics/PhysicsDebugMode.h, строка 29 · prototype

```
bool FPhysicsDebugMode::ShouldDrawWidget() const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345864)

<a id="sym-1381923"></a>

## FPhysicsFilterBuilder::FPhysicsFilterBuilder

Source/Runtime/Engine/Public/Physics/PhysicsFiltering.h, строка 40 · prototype

```
UE_INTERNAL FPhysicsFilterBuilder::FPhysicsFilterBuilder()
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1381924"></a>

## FPhysicsFilterBuilder::FPhysicsFilterBuilder

Source/Runtime/Engine/Public/Physics/PhysicsFiltering.h, строка 41 · prototype

```
FPhysicsFilterBuilder::FPhysicsFilterBuilder(const FPhysicsFilterBuilder &)
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1381925"></a>

## FPhysicsFilterBuilder::FPhysicsFilterBuilder

Source/Runtime/Engine/Public/Physics/PhysicsFiltering.h, строка 42 · prototype

```
FPhysicsFilterBuilder::FPhysicsFilterBuilder(FPhysicsFilterBuilder &&)
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1381926"></a>

## FPhysicsFilterBuilder::FPhysicsFilterBuilder

Source/Runtime/Engine/Public/Physics/PhysicsFiltering.h, строка 43 · prototype

```
FPhysicsFilterBuilder::FPhysicsFilterBuilder(const FChaosScene * InScene)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319446)

<a id="sym-1381927"></a>

## FPhysicsFilterBuilder::FPhysicsFilterBuilder

Source/Runtime/Engine/Public/Physics/PhysicsFiltering.h, строка 44 · prototype

```
UE_INTERNAL FPhysicsFilterBuilder::FPhysicsFilterBuilder(const Chaos::Filter::FShapeFilterData & InShapeFilter,const Chaos::Filter::FInstanceData & InInstanceData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1381928"></a>

## FPhysicsFilterBuilder::FPhysicsFilterBuilder

Source/Runtime/Engine/Public/Physics/PhysicsFiltering.h, строка 45 · prototype

```
FPhysicsFilterBuilder::FPhysicsFilterBuilder(const FChaosScene * InScene,const Chaos::Filter::FShapeFilterData & InShapeFilter,const Chaos::Filter::FInstanceData & InInstanceData)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319448)

<a id="sym-1381929"></a>

## FPhysicsFilterBuilder::FPhysicsFilterBuilder

Source/Runtime/Engine/Public/Physics/PhysicsFiltering.h, строка 47 · prototype

```
FPhysicsFilterBuilder::FPhysicsFilterBuilder(TEnumAsByte<enum ECollisionChannel> InObjectType,FMaskFilter MaskFilter,const struct FCollisionResponseContainer & ResponseToChannels)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319449)

<a id="sym-1381930"></a>

## FPhysicsFilterBuilder::operator =

Source/Runtime/Engine/Public/Physics/PhysicsFiltering.h, строка 49 · prototype

```
FPhysicsFilterBuilder & FPhysicsFilterBuilder::operator =(const FPhysicsFilterBuilder &)
```

Явное объявление · строки 49–49

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1381931"></a>

## FPhysicsFilterBuilder::operator =

Source/Runtime/Engine/Public/Physics/PhysicsFiltering.h, строка 50 · prototype

```
FPhysicsFilterBuilder & FPhysicsFilterBuilder::operator =(FPhysicsFilterBuilder &&)
```

Явное объявление · строки 50–50

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1381932"></a>

## FPhysicsFilterBuilder::SetCollisionChannelIndex

Source/Runtime/Engine/Public/Physics/PhysicsFiltering.h, строка 52 · prototype

```
FPhysicsFilterBuilder & FPhysicsFilterBuilder::SetCollisionChannelIndex(const TEnumAsByte<enum ECollisionChannel> InObjectType)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319450)

<a id="sym-1381933"></a>

## FPhysicsFilterBuilder::SetResponses

Source/Runtime/Engine/Public/Physics/PhysicsFiltering.h, строка 53 · prototype

```
FPhysicsFilterBuilder & FPhysicsFilterBuilder::SetResponses(const FCollisionResponseContainer & InResponses)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319451)

<a id="sym-1381934"></a>

## FPhysicsFilterBuilder::SetMaskFilter

Source/Runtime/Engine/Public/Physics/PhysicsFiltering.h, строка 54 · prototype

```
FPhysicsFilterBuilder & FPhysicsFilterBuilder::SetMaskFilter(const FMaskFilter InMaskFilter)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319452)

<a id="sym-1381935"></a>

## FPhysicsFilterBuilder::SetFlags

Source/Runtime/Engine/Public/Physics/PhysicsFiltering.h, строка 55 · prototype

```
FPhysicsFilterBuilder & FPhysicsFilterBuilder::SetFlags(const Chaos::EFilterFlags InFlags,bool bEnabled)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319453)

<a id="sym-1381936"></a>

## FPhysicsFilterBuilder::SetOwnerID

Source/Runtime/Engine/Public/Physics/PhysicsFiltering.h, строка 56 · prototype

```
FPhysicsFilterBuilder & FPhysicsFilterBuilder::SetOwnerID(const uint32 InOwnerID)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319454)

<a id="sym-1381937"></a>

## FPhysicsFilterBuilder::SetComponentID

Source/Runtime/Engine/Public/Physics/PhysicsFiltering.h, строка 57 · prototype

```
FPhysicsFilterBuilder & FPhysicsFilterBuilder::SetComponentID(const uint32 InComponentID)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319455)

<a id="sym-1381938"></a>

## FPhysicsFilterBuilder::BuildShapeFilterData

Source/Runtime/Engine/Public/Physics/PhysicsFiltering.h, строка 59 · prototype

```
Chaos::Filter::FShapeFilterData FPhysicsFilterBuilder::BuildShapeFilterData() const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319456)

<a id="sym-1381939"></a>

## FPhysicsFilterBuilder::BuildInstanceData

Source/Runtime/Engine/Public/Physics/PhysicsFiltering.h, строка 60 · prototype

```
Chaos::Filter::FInstanceData FPhysicsFilterBuilder::BuildInstanceData() const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319457)

<a id="sym-1381940"></a>

## FPhysicsFilterBuilder::ConditionalSetFlags

Source/Runtime/Engine/Public/Physics/PhysicsFiltering.h, строка 63 · function

```
void FPhysicsFilterBuilder::ConditionalSetFlags(EPhysXFilterDataFlags Flag,bool bEnabled)
```

AST · строки 63–69

```
65 Если (bEnabled)
67   Вызывает SetFlags((Chaos::EFilterFlags)Flag, bEnabled)
```

<a id="sym-1381941"></a>

## FPhysicsFilterBuilder::GetQueryData

Source/Runtime/Engine/Public/Physics/PhysicsFiltering.h, строка 72 · function

```
void FPhysicsFilterBuilder::GetQueryData(uint32 SourceObjectID,uint32 & OutWord0,uint32 & OutWord1,uint32 & OutWord2,uint32 & OutWord3) const
```

AST с фрагментами · строки 72–88

```
81 Объявляет — PRAGMA_DISABLE_INTERNAL_WARNINGS const Chaos::Filter::FShapeFilterData
82 Записывает в & FilterData значение BuildShapeFilterData()
83 Записывает в OutWord0 значение SourceObjectID
84 Записывает в OutWord1 значение (uint32)FilterData.GetBlockChannels()
85 Записывает в OutWord2 значение (uint32)FilterData.GetOverlapChannels()
86 Записывает в OutWord3 значение FilterData.GetLegacyWord3()
87 Операция — PRAGMA_ENABLE_INTERNAL_WARNINGS
```

<a id="sym-1381942"></a>

## FPhysicsFilterBuilder::GetSimData

Source/Runtime/Engine/Public/Physics/PhysicsFiltering.h, строка 91 · function

```
void FPhysicsFilterBuilder::GetSimData(uint32 BodyIndex,uint32 ComponentID,uint32 & OutWord0,uint32 & OutWord1,uint32 & OutWord2,uint32 & OutWord3) const
```

AST с фрагментами · строки 91–107

```
100 Объявляет — PRAGMA_DISABLE_INTERNAL_WARNINGS const Chaos::Filter::FShapeFilterData
101 Записывает в & FilterData значение BuildShapeFilterData()
102 Записывает в OutWord0 значение BodyIndex
103 Записывает в OutWord1 значение (uint32)FilterData.GetBlockChannels()
104 Записывает в OutWord2 значение ComponentID
105 Записывает в OutWord3 значение FilterData.GetLegacyWord3()
106 Операция — PRAGMA_ENABLE_INTERNAL_WARNINGS
```

<a id="sym-1381943"></a>

## FPhysicsFilterBuilder::GetCombinedData

Source/Runtime/Engine/Public/Physics/PhysicsFiltering.h, строка 110 · function

```
void FPhysicsFilterBuilder::GetCombinedData(uint32 & OutBlockingBits,uint32 & OutTouchingBits,uint32 & OutObjectTypeAndFlags) const
```

AST с фрагментами · строки 110–118

```
112 Объявляет — PRAGMA_DISABLE_INTERNAL_WARNINGS const Chaos::Filter::FShapeFilterData
113 Записывает в & FilterData значение BuildShapeFilterData()
114 Записывает в OutBlockingBits значение (uint32)FilterData.GetBlockChannels()
115 Записывает в OutTouchingBits значение (uint32)FilterData.GetOverlapChannels()
116 Записывает в OutObjectTypeAndFlags значение FilterData.GetLegacyWord3()
117 Операция — PRAGMA_ENABLE_INTERNAL_WARNINGS
```

<a id="sym-1381944"></a>

## FPhysicsObjectQueryFilterBuilder::FPhysicsObjectQueryFilterBuilder

Source/Runtime/Engine/Public/Physics/PhysicsFiltering.h, строка 129 · prototype

```
UE_INTERNAL FPhysicsObjectQueryFilterBuilder::FPhysicsObjectQueryFilterBuilder()
```

Явное объявление · строки 129–129

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1381945"></a>

## FPhysicsObjectQueryFilterBuilder::FPhysicsObjectQueryFilterBuilder

Source/Runtime/Engine/Public/Physics/PhysicsFiltering.h, строка 130 · prototype

```
FPhysicsObjectQueryFilterBuilder::FPhysicsObjectQueryFilterBuilder(const FPhysicsObjectQueryFilterBuilder &)
```

Явное объявление · строки 130–130

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1381946"></a>

## FPhysicsObjectQueryFilterBuilder::FPhysicsObjectQueryFilterBuilder

Source/Runtime/Engine/Public/Physics/PhysicsFiltering.h, строка 131 · prototype

```
FPhysicsObjectQueryFilterBuilder::FPhysicsObjectQueryFilterBuilder(FPhysicsObjectQueryFilterBuilder &&)
```

Явное объявление · строки 131–131

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1381947"></a>

## FPhysicsObjectQueryFilterBuilder::FPhysicsObjectQueryFilterBuilder

Source/Runtime/Engine/Public/Physics/PhysicsFiltering.h, строка 132 · prototype

```
FPhysicsObjectQueryFilterBuilder::FPhysicsObjectQueryFilterBuilder(const FChaosScene * InScene)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319458)

<a id="sym-1381948"></a>

## FPhysicsObjectQueryFilterBuilder::operator =

Source/Runtime/Engine/Public/Physics/PhysicsFiltering.h, строка 134 · prototype

```
FPhysicsObjectQueryFilterBuilder & FPhysicsObjectQueryFilterBuilder::operator =(const FPhysicsObjectQueryFilterBuilder &)
```

Явное объявление · строки 134–134

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1381949"></a>

## FPhysicsObjectQueryFilterBuilder::operator =

Source/Runtime/Engine/Public/Physics/PhysicsFiltering.h, строка 135 · prototype

```
FPhysicsObjectQueryFilterBuilder & FPhysicsObjectQueryFilterBuilder::operator =(FPhysicsObjectQueryFilterBuilder &&)
```

Явное объявление · строки 135–135

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1381950"></a>

## FPhysicsObjectQueryFilterBuilder::SetObjectTypes

Source/Runtime/Engine/Public/Physics/PhysicsFiltering.h, строка 137 · prototype

```
FPhysicsObjectQueryFilterBuilder & FPhysicsObjectQueryFilterBuilder::SetObjectTypes(const uint64 ObjectTypes)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319459)

<a id="sym-1381951"></a>

## FPhysicsObjectQueryFilterBuilder::SetMultiQuery

Source/Runtime/Engine/Public/Physics/PhysicsFiltering.h, строка 138 · prototype

```
FPhysicsObjectQueryFilterBuilder & FPhysicsObjectQueryFilterBuilder::SetMultiQuery(const bool bMultiQuery)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319460)

<a id="sym-1381952"></a>

## FPhysicsObjectQueryFilterBuilder::SetMaskFilter

Source/Runtime/Engine/Public/Physics/PhysicsFiltering.h, строка 139 · prototype

```
FPhysicsObjectQueryFilterBuilder & FPhysicsObjectQueryFilterBuilder::SetMaskFilter(const uint8 InMaskFilter)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319461)

<a id="sym-1381953"></a>

## FPhysicsObjectQueryFilterBuilder::SetFlags

Source/Runtime/Engine/Public/Physics/PhysicsFiltering.h, строка 140 · prototype

```
FPhysicsObjectQueryFilterBuilder & FPhysicsObjectQueryFilterBuilder::SetFlags(const Chaos::EFilterFlags InFlags,bool bEnabled)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319462)

<a id="sym-1381954"></a>

## FPhysicsObjectQueryFilterBuilder::Build

Source/Runtime/Engine/Public/Physics/PhysicsFiltering.h, строка 142 · prototype

```
Chaos::Filter::FQueryFilterData FPhysicsObjectQueryFilterBuilder::Build() const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319463)

<a id="sym-1381955"></a>

## FPhysicsTraceQueryFilterBuilder::FPhysicsTraceQueryFilterBuilder

Source/Runtime/Engine/Public/Physics/PhysicsFiltering.h, строка 152 · prototype

```
UE_INTERNAL FPhysicsTraceQueryFilterBuilder::FPhysicsTraceQueryFilterBuilder()
```

Явное объявление · строки 152–152

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1381956"></a>

## FPhysicsTraceQueryFilterBuilder::FPhysicsTraceQueryFilterBuilder

Source/Runtime/Engine/Public/Physics/PhysicsFiltering.h, строка 153 · prototype

```
FPhysicsTraceQueryFilterBuilder::FPhysicsTraceQueryFilterBuilder(const FPhysicsTraceQueryFilterBuilder &)
```

Явное объявление · строки 153–153

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1381957"></a>

## FPhysicsTraceQueryFilterBuilder::FPhysicsTraceQueryFilterBuilder

Source/Runtime/Engine/Public/Physics/PhysicsFiltering.h, строка 154 · prototype

```
FPhysicsTraceQueryFilterBuilder::FPhysicsTraceQueryFilterBuilder(FPhysicsTraceQueryFilterBuilder &&)
```

Явное объявление · строки 154–154

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1381958"></a>

## FPhysicsTraceQueryFilterBuilder::FPhysicsTraceQueryFilterBuilder

Source/Runtime/Engine/Public/Physics/PhysicsFiltering.h, строка 155 · prototype

```
FPhysicsTraceQueryFilterBuilder::FPhysicsTraceQueryFilterBuilder(const FChaosScene * InScene)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319464)

<a id="sym-1381959"></a>

## FPhysicsTraceQueryFilterBuilder::operator =

Source/Runtime/Engine/Public/Physics/PhysicsFiltering.h, строка 157 · prototype

```
FPhysicsTraceQueryFilterBuilder & FPhysicsTraceQueryFilterBuilder::operator =(const FPhysicsTraceQueryFilterBuilder &)
```

Явное объявление · строки 157–157

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1381960"></a>

## FPhysicsTraceQueryFilterBuilder::operator =

Source/Runtime/Engine/Public/Physics/PhysicsFiltering.h, строка 158 · prototype

```
FPhysicsTraceQueryFilterBuilder & FPhysicsTraceQueryFilterBuilder::operator =(FPhysicsTraceQueryFilterBuilder &&)
```

Явное объявление · строки 158–158

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1381961"></a>

## FPhysicsTraceQueryFilterBuilder::SetCollisionChannelIndex

Source/Runtime/Engine/Public/Physics/PhysicsFiltering.h, строка 160 · prototype

```
FPhysicsTraceQueryFilterBuilder & FPhysicsTraceQueryFilterBuilder::SetCollisionChannelIndex(const TEnumAsByte<enum ECollisionChannel> InObjectType)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319465)

<a id="sym-1381962"></a>

## FPhysicsTraceQueryFilterBuilder::SetResponses

Source/Runtime/Engine/Public/Physics/PhysicsFiltering.h, строка 161 · prototype

```
FPhysicsTraceQueryFilterBuilder & FPhysicsTraceQueryFilterBuilder::SetResponses(const FCollisionResponseContainer & InResponses)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319466)

<a id="sym-1381963"></a>

## FPhysicsTraceQueryFilterBuilder::SetMaskFilter

Source/Runtime/Engine/Public/Physics/PhysicsFiltering.h, строка 162 · prototype

```
FPhysicsTraceQueryFilterBuilder & FPhysicsTraceQueryFilterBuilder::SetMaskFilter(const FMaskFilter InMaskFilter)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319467)

<a id="sym-1381964"></a>

## FPhysicsTraceQueryFilterBuilder::SetFlags

Source/Runtime/Engine/Public/Physics/PhysicsFiltering.h, строка 163 · prototype

```
FPhysicsTraceQueryFilterBuilder & FPhysicsTraceQueryFilterBuilder::SetFlags(const Chaos::EFilterFlags InFlags,bool bEnabled)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319468)

<a id="sym-1381965"></a>

## FPhysicsTraceQueryFilterBuilder::Build

Source/Runtime/Engine/Public/Physics/PhysicsFiltering.h, строка 165 · prototype

```
Chaos::Filter::FQueryFilterData FPhysicsTraceQueryFilterBuilder::Build() const
```

[Разбор связанной реализации](symbols-1320.md#sym-1319469)

<a id="sym-1381966"></a>

## CreateShapeFilterData

Source/Runtime/Engine/Public/Physics/PhysicsFiltering.h, строка 176 · function

```
void CreateShapeFilterData(const uint8 MyChannel,const FMaskFilter MaskFilter,const int32 SourceObjectID,const FCollisionResponseContainer & ResponseToChannels,uint32 ComponentID,uint16 BodyIndex,FCollisionFilterData & OutQueryData,FCollisionFilterData & OutSimData,bool bEnableCCD,bool bEnableContactNotify,bool bStaticShape,bool bModifyContacts=false)
```

AST с фрагментами · строки 176–205

```
190 Объявляет — PRAGMA_DISABLE_INTERNAL_WARNINGS FPhysicsFilterBuilder Builder;
192 Вызывает Builder.SetCollisionChannelIndex((ECollisionChannel)MyChannel)
193 Вызывает Builder.SetMaskFilter(MaskFilter)
194 Вызывает Builder.SetResponses(ResponseToChannels)
195 Вызывает Builder.SetFlags(Chaos::EFilterFlags::CCD, bEnableCCD)
196 Вызывает Builder.SetFlags(Chaos::EFilterFlags::ContactNotify, bEnableContactNotify)
197 Вызывает Builder.SetFlags(Chaos::EFilterFlags::StaticShape, bStaticShape)
198 Вызывает Builder.SetFlags(Chaos::EFilterFlags::ModifyContacts, bModifyContacts)
199 Вызывает Builder.SetOwnerID(SourceObjectID)
200 Вызывает Builder.SetComponentID(ComponentID)
202 Объявляет — const Chaos::Filter::FCombinedShapeFilterData CombinedShapeFilter(Builder.BuildShapeFilterData(), Builder.BuildInstanceData());
203 Вызывает Chaos::Filter::FShapeFilterBuilder::GetLegacyShapeFilter(CombinedShapeFilter, OutQueryData, OutSimData)
204 Операция — PRAGMA_ENABLE_INTERNAL_WARNINGS
```

<a id="sym-1381967"></a>

## GetCollisionChannel

Source/Runtime/Engine/Public/Physics/PhysicsFiltering.h, строка 207 · prototype

```
ECollisionChannel GetCollisionChannel(const Chaos::Filter::FShapeFilterData & ShapeFilterData)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319470)

<a id="sym-1381968"></a>

## GetCollisionChannel

Source/Runtime/Engine/Public/Physics/PhysicsFiltering.h, строка 208 · prototype

```
ECollisionChannel GetCollisionChannel(const Chaos::Filter::FQueryFilterData & QueryFilterData)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319471)

<a id="sym-1381969"></a>

## HasCollisionChannel

Source/Runtime/Engine/Public/Physics/PhysicsFiltering.h, строка 209 · prototype

```
bool HasCollisionChannel(const Chaos::Filter::FShapeFilterData & ShapeFilterData,ECollisionChannel Channel)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319472)

<a id="sym-1381970"></a>

## HasCollisionChannel

Source/Runtime/Engine/Public/Physics/PhysicsFiltering.h, строка 210 · prototype

```
bool HasCollisionChannel(const Chaos::Filter::FQueryFilterData & QueryFilterData,ECollisionChannel Channel)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319473)

<a id="sym-1381971"></a>

## GetCollisionChannel

Source/Runtime/Engine/Public/Physics/PhysicsFiltering.h, строка 212 · function

```
ECollisionChannel GetCollisionChannel(uint32 Word3)
```

AST · строки 212–216

```
214 Объявляет — uint32 ChannelMask = (Word3 << NumExtraFilterBits) >> (32 - NumCollisionChannelBits);
215 Возвращает (ECollisionChannel)ChannelMask
```

<a id="sym-1381972"></a>

## GetCollisionChannelAndExtraFilter

Source/Runtime/Engine/Public/Physics/PhysicsFiltering.h, строка 219 · function

```
ECollisionChannel GetCollisionChannelAndExtraFilter(uint32 Word3,FMaskFilter & OutMaskFilter)
```

AST · строки 219–224

```
221 Объявляет — uint32 ChannelMask = GetCollisionChannel(Word3);
222 Записывает в OutMaskFilter значение Word3 >> (32 - NumExtraFilterBits)
223 Возвращает (ECollisionChannel)ChannelMask
```

<a id="sym-1381973"></a>

## CreateChannelAndFilter

Source/Runtime/Engine/Public/Physics/PhysicsFiltering.h, строка 227 · function

```
uint32 CreateChannelAndFilter(ECollisionChannel CollisionChannel,FMaskFilter MaskFilter)
```

AST · строки 227–231

```
229 Объявляет — uint32 ResultMask = (uint32(MaskFilter) << NumCollisionChannelBits) | (uint32)CollisionChannel;
230 Возвращает ResultMask << NumFilterDataFlagBits
```

<a id="sym-1381974"></a>

## UpdateMaskFilter

Source/Runtime/Engine/Public/Physics/PhysicsFiltering.h, строка 234 · function

```
void UpdateMaskFilter(uint32 & Word3,FMaskFilter NewMaskFilter)
```

AST · строки 234–239

```
236 Операция — static_assert(NumExtraFilterBits <= 8, "Only up to 8 extra filter bits are supported.");
237 Обновляет Word3 операцией &= с (0xFFFFFFFFu >> NumExtraFilterBits)
238 Обновляет Word3 операцией |= с uint32(NewMaskFilter) << (32 - NumExtraFilterBits)
```

<a id="sym-1381975"></a>

## ExtractSimCollisionResponseContainer

Source/Runtime/Engine/Public/Physics/PhysicsFiltering.h, строка 242 · function

```
FCollisionResponseContainer ExtractSimCollisionResponseContainer(const FCollisionFilterData & InSimFilterData)
```

AST · строки 242–260

```
244 Объявляет — FCollisionResponseContainer CollisionResponseContainer;
246 Цикл — for (int32 ChannelIndex = 0; ChannelIndex < UE_ARRAY_COUNT(CollisionResponseContainer.EnumArray); ++ChannelIndex)
248   Объявляет — const uint64 ChannelBit = 1LLU << ChannelIndex;
249   Если (uint64(InSimFilterData.Word1) & ChannelBit)
251     Записывает в CollisionResponseContainer.EnumArray[ChannelIndex] значение ECR_Block
253   Иначе
255     Записывает в CollisionResponseContainer.EnumArray[ChannelIndex] значение ECR_Ignore
259 Возвращает CollisionResponseContainer
```

<a id="sym-1381976"></a>

## ExtractQueryCollisionResponseContainer

Source/Runtime/Engine/Public/Physics/PhysicsFiltering.h, строка 263 · function

```
FCollisionResponseContainer ExtractQueryCollisionResponseContainer(const FCollisionFilterData & InQueryFilterData)
```

AST · строки 263–285

```
265 Объявляет — FCollisionResponseContainer CollisionResponseContainer;
267 Цикл — for (int32 ChannelIndex = 0; ChannelIndex < UE_ARRAY_COUNT(CollisionResponseContainer.EnumArray); ++ChannelIndex)
269   Объявляет — const uint64 ChannelBit = 1LLU << ChannelIndex;
270   Если (uint64(InQueryFilterData.Word1) & ChannelBit)
272     Записывает в CollisionResponseContainer.EnumArray[ChannelIndex] значение ECR_Block
274   Иначе
274     Если (uint64(InQueryFilterData.Word2) & ChannelBit)
276       Записывает в CollisionResponseContainer.EnumArray[ChannelIndex] значение ECR_Overlap
278     Иначе
280       Записывает в CollisionResponseContainer.EnumArray[ChannelIndex] значение ECR_Ignore
284 Возвращает CollisionResponseContainer
```

<a id="sym-1381977"></a>

## ExtractCollisionResponseContainer

Source/Runtime/Engine/Public/Physics/PhysicsFiltering.h, строка 287 · prototype

```
UE_INTERNAL FCollisionResponseContainer ExtractCollisionResponseContainer(const Chaos::Filter::FShapeFilterData & ShapeFilterData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1381978"></a>

## FBodySetupShapeIterator::FBodySetupShapeIterator

Source/Runtime/Engine/Public/Physics/PhysicsGeometry.h, строка 15 · prototype

```
FBodySetupShapeIterator::FBodySetupShapeIterator()
```

Реализация для этой записи пока не установлена.

<a id="sym-1381979"></a>

## FGeometryAddParams::FGeometryAddParams

Source/Runtime/Engine/Public/Physics/PhysicsInterfaceTypes.h, строка 44 · prototype

```
FGeometryAddParams::FGeometryAddParams()
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1381980"></a>

## FGeometryAddParams::FGeometryAddParams

Source/Runtime/Engine/Public/Physics/PhysicsInterfaceTypes.h, строка 46 · function

```
FGeometryAddParams::FGeometryAddParams(const FGeometryAddParams & Other)
```

AST · строки 46–61

```
47 Инициализирует — : bDoubleSided(Other.bDoubleSided) , CollisionData(Other.CollisionData) , CollisionTraceType(Other.CollisionTraceType) , Scale(Other.Scale) , SimpleMaterial(Other.SimpleMaterial) , ComplexMaterials(Other.ComplexMaterials) , ComplexMaterialMasks(Other.ComplexMaterialMasks) , LocalTransform(Other.LocalTransform) , WorldTransform(Other.WorldTransform) , Geometry(Other.Geometry) PRAGMA_DISABLE_DEPRECATION_WARNINGS , ChaosTriMeshes(Other.ChaosTriMeshes) PRAGMA_ENABLE_DEPRECATION_WARNINGS , TriMeshGeometries(Other.TriMeshGeometries)
61 Пустое тело функции.
```

<a id="sym-1381981"></a>

## CreateQueryFilterData

Source/Runtime/Engine/Public/Physics/PhysicsInterfaceUtils.h, строка 19 · prototype

```
FCollisionFilterData CreateQueryFilterData(const uint8 MyChannel,const bool bTraceComplex,const FCollisionResponseContainer & InCollisionResponseContainer,const struct FCollisionQueryParams & QueryParam,const struct FCollisionObjectQueryParams & ObjectParam,const bool bMultitrace)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345888)

Комментарий исходника

```
Utility for creating a filter data object for performing a query (trace) against the scene
```

<a id="sym-1381982"></a>

## CreateChaosQueryFilterData

Source/Runtime/Engine/Public/Physics/PhysicsInterfaceUtils.h, строка 20 · prototype

```
Chaos::Filter::FQueryFilterData CreateChaosQueryFilterData(const uint8 MyChannel,const bool bTraceComplex,const FCollisionResponseContainer & InCollisionResponseContainer,const struct FCollisionQueryParams & QueryParam,const struct FCollisionObjectQueryParams & ObjectParam,const bool bMultitrace)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345889)

Комментарий исходника

```
Utility for creating a filter data object for performing a query (trace) against the scene
```

<a id="sym-1381983"></a>

## FConstraintBrokenDelegateData::FConstraintBrokenDelegateData

Source/Runtime/Engine/Public/Physics/PhysicsInterfaceUtils.h, строка 24 · prototype

```
FConstraintBrokenDelegateData::FConstraintBrokenDelegateData(FConstraintInstance * ConstraintInstance)
```

Реализация для этой записи пока не установлена.

<a id="sym-1381984"></a>

## FConstraintBrokenDelegateData::DispatchOnBroken

Source/Runtime/Engine/Public/Physics/PhysicsInterfaceUtils.h, строка 26 · function

```
void FConstraintBrokenDelegateData::DispatchOnBroken()
```

Передаёт управление OnConstraintBrokenDelegate.ExecuteIfBound с аргументами ConstraintIndex. Сам вызов записан как отдельная инструкция.

AST · строки 26–29

```
28 Вызывает OnConstraintBrokenDelegate.ExecuteIfBound(ConstraintIndex)
```

<a id="sym-1381985"></a>

## IPhysicsReplicationFactory::CreatePhysicsReplication

Source/Runtime/Engine/Public/Physics/PhysicsInterfaceUtils.h, строка 40 · function

```
TUniquePtr<IPhysicsReplication> IPhysicsReplicationFactory::CreatePhysicsReplication(FPhysScene * OwningPhysScene)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 40–40

```
40 Возвращает nullptr
```

<a id="sym-1381986"></a>

## IPhysicsReplicationFactory::CreatePhysicsReplicationLOD

Source/Runtime/Engine/Public/Physics/PhysicsInterfaceUtils.h, строка 41 · function

```
TUniquePtr<IPhysicsReplicationLOD> IPhysicsReplicationFactory::CreatePhysicsReplicationLOD(FPhysScene * OwningPhysScene)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 41–41

```
41 Возвращает nullptr
```

<a id="sym-1381987"></a>

## UPhysicsQueryHandler::Overlap

Source/Runtime/Engine/Public/Physics/PhysicsQueryHandler.h, строка 42 · prototype

```
bool UPhysicsQueryHandler::Overlap(const EQueryInfo InfoType,const EThreadQueryContext ThreadContext,const UWorld * World,const FOverlapQueryData & OverlapData,const FCommonQueryData & CommonData,TArray<FOverlapResult> & OutOverlaps)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345908)

<a id="sym-1381988"></a>

## UPhysicsQueryHandler::RaycastTest

Source/Runtime/Engine/Public/Physics/PhysicsQueryHandler.h, строка 44 · prototype

```
bool UPhysicsQueryHandler::RaycastTest(const EThreadQueryContext ThreadContext,const UWorld * World,const FRayQueryData & RayData,const FCommonQueryData & CommonData,FHitResult & OutHits)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345909)

<a id="sym-1381989"></a>

## UPhysicsQueryHandler::RaycastSingle

Source/Runtime/Engine/Public/Physics/PhysicsQueryHandler.h, строка 45 · prototype

```
bool UPhysicsQueryHandler::RaycastSingle(const EThreadQueryContext ThreadContext,const UWorld * World,const FRayQueryData & RayData,const FCommonQueryData & CommonData,FHitResult & OutHits)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345910)

<a id="sym-1381990"></a>

## UPhysicsQueryHandler::RaycastMulti

Source/Runtime/Engine/Public/Physics/PhysicsQueryHandler.h, строка 46 · prototype

```
bool UPhysicsQueryHandler::RaycastMulti(const EThreadQueryContext ThreadContext,const UWorld * World,const FRayQueryData & RayData,const FCommonQueryData & CommonData,TArray<FHitResult> & OutHits)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345911)

<a id="sym-1381991"></a>

## UPhysicsQueryHandler::SweepTest

Source/Runtime/Engine/Public/Physics/PhysicsQueryHandler.h, строка 48 · prototype

```
bool UPhysicsQueryHandler::SweepTest(const EThreadQueryContext ThreadContext,const UWorld * World,const FSweepQueryData & SweepData,const FCommonQueryData & CommonData,FHitResult & OutHits)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345912)

<a id="sym-1381992"></a>

## UPhysicsQueryHandler::SweepSingle

Source/Runtime/Engine/Public/Physics/PhysicsQueryHandler.h, строка 49 · prototype

```
bool UPhysicsQueryHandler::SweepSingle(const EThreadQueryContext ThreadContext,const UWorld * World,const FSweepQueryData & SweepData,const FCommonQueryData & CommonData,FHitResult & OutHits)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345913)

<a id="sym-1381993"></a>

## UPhysicsQueryHandler::SweepMulti

Source/Runtime/Engine/Public/Physics/PhysicsQueryHandler.h, строка 50 · prototype

```
bool UPhysicsQueryHandler::SweepMulti(const EThreadQueryContext ThreadContext,const UWorld * World,const FSweepQueryData & SweepData,const FCommonQueryData & CommonData,TArray<FHitResult> & OutHits)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345914)

<a id="sym-1381994"></a>

## UPhysicsQueryHandler::QueueAsyncOverlap

Source/Runtime/Engine/Public/Physics/PhysicsQueryHandler.h, строка 53 · prototype

```
void UPhysicsQueryHandler::QueueAsyncOverlap(const FTraceHandle & TraceHandle,const EQueryInfo InfoType,const EThreadQueryContext ThreadContext,const UWorld * World,const FOverlapQueryData & OverlapData,const FCommonQueryData & CommonData)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345915)

Комментарий исходника

```
Async
```

<a id="sym-1381995"></a>

## UPhysicsQueryHandler::QueueAsyncRaycast

Source/Runtime/Engine/Public/Physics/PhysicsQueryHandler.h, строка 54 · prototype

```
void UPhysicsQueryHandler::QueueAsyncRaycast(const FTraceHandle & TraceHandle,const EPhysicsQueryKind QueryKind,const EThreadQueryContext ThreadContext,const UWorld * World,const FRayQueryData & RayData,const FCommonQueryData & CommonData)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345916)

<a id="sym-1381996"></a>

## UPhysicsQueryHandler::QueueAsyncSweep

Source/Runtime/Engine/Public/Physics/PhysicsQueryHandler.h, строка 55 · prototype

```
void UPhysicsQueryHandler::QueueAsyncSweep(const FTraceHandle & TraceHandle,const EPhysicsQueryKind QueryKind,const EThreadQueryContext ThreadContext,const UWorld * World,const FSweepQueryData & SweepData,const FCommonQueryData & CommonData)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345917)

<a id="sym-1381997"></a>

## UPhysicsQueryHandler::AreAsyncRequestsAdded

Source/Runtime/Engine/Public/Physics/PhysicsQueryHandler.h, строка 57 · prototype

```
bool UPhysicsQueryHandler::AreAsyncRequestsAdded()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345918)

<a id="sym-1381998"></a>

## UPhysicsQueryHandler::VerifyAsyncRequestsAreCompletedOrAbort

Source/Runtime/Engine/Public/Physics/PhysicsQueryHandler.h, строка 58 · prototype

```
void UPhysicsQueryHandler::VerifyAsyncRequestsAreCompletedOrAbort()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345919)

<a id="sym-1381999"></a>

## FPhysicsReplicationCache::FPhysicsReplicationCache

Source/Runtime/Engine/Public/Physics/PhysicsReplicationCache.h, строка 21 · prototype

```
FPhysicsReplicationCache::FPhysicsReplicationCache(FPhysScene_Chaos * InPhysicsScene)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345971)

<a id="sym-1382000"></a>

## FPhysicsReplicationCache::~FPhysicsReplicationCache

Source/Runtime/Engine/Public/Physics/PhysicsReplicationCache.h, строка 23 · prototype

```
FPhysicsReplicationCache::~FPhysicsReplicationCache()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345972)

