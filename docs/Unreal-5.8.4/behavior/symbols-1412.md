# Записи 1411001–1412000

[По модулям](README.md) · [Предыдущий том](symbols-1411.md) · [Следующий том](symbols-1413.md)

<a id="sym-1411001"></a>

## Chaos::Softs::FPerParticleDampVelocity::UpdatePositionBasedState

Source/Runtime/Experimental/Chaos/Public/Chaos/PerParticleDampVelocity.h, строка 30 · prototype

```
UE_INTERNAL void Chaos::Softs::FPerParticleDampVelocity::UpdatePositionBasedState(const FSolverParticlesRange & Particles)
```

Реализация для этой записи пока не установлена.

<a id="sym-1411002"></a>

## Chaos::Softs::FPerParticleDampVelocity::ApplyFast

Source/Runtime/Experimental/Chaos/Public/Chaos/PerParticleDampVelocity.h, строка 33 · function

```
void Chaos::Softs::FPerParticleDampVelocity::ApplyFast(FSolverParticles & Particles,const FSolverReal,const int32 Index) const
```

AST · строки 33–36

```
35 Вызывает Apply(Particles.GetX(Index), Particles.V(Index))
```

<a id="sym-1411003"></a>

## Chaos::Softs::FPerParticleDampVelocity::Apply

Source/Runtime/Experimental/Chaos/Public/Chaos/PerParticleDampVelocity.h, строка 38 · function

```
void Chaos::Softs::FPerParticleDampVelocity::Apply(const FSolverVec3 & X,FSolverVec3 & V) const
```

AST · строки 38–43

```
40 Объявляет — const FSolverVec3 R = X - Xcm;
41 Объявляет — const FSolverVec3 Dv = LinearCoefficient * (Vcm - V) + AngularCoefficient * FSolverVec3::CrossProduct(R, Omega);
42 Обновляет V операцией += с Dv
```

<a id="sym-1411004"></a>

## Chaos::Softs::FPerParticleDampVelocity::IsEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/PerParticleDampVelocity.h, строка 45 · function

```
bool Chaos::Softs::FPerParticleDampVelocity::IsEnabled() const
```

AST · строки 45–48

```
47 Возвращает LinearCoefficient > 0.f || AngularCoefficient > 0.f
```

<a id="sym-1411005"></a>

## Chaos::Softs::FPerParticleDampVelocity::RequiresUpdatePositionBasedState

Source/Runtime/Experimental/Chaos/Public/Chaos/PerParticleDampVelocity.h, строка 50 · function

```
bool Chaos::Softs::FPerParticleDampVelocity::RequiresUpdatePositionBasedState() const
```

Результат определяет оператор == для левого операнда LocalDampingSpace и правого операнда EChaosSoftsLocalDampingSpace::CenterOfMass.

AST · строки 50–53

```
52 Возвращает LocalDampingSpace == EChaosSoftsLocalDampingSpace::CenterOfMass
```

<a id="sym-1411006"></a>

## Chaos::Softs::FPerParticleDampVelocity::SetProperties

Source/Runtime/Experimental/Chaos/Public/Chaos/PerParticleDampVelocity.h, строка 55 · prototype

```
UE_INTERNAL void Chaos::Softs::FPerParticleDampVelocity::SetProperties(const FCollectionPropertyConstFacade & PropertyCollection,const FSolverVec3 & ReferenceLocation,const FSolverVec3 & ReferenceVelocity,const FSolverVec3 & ReferenceAngularVelocity)
```

Реализация для этой записи пока не установлена.

<a id="sym-1411007"></a>

## Chaos::Softs::FPerParticleDampVelocity::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/PerParticleDampVelocity.h, строка 68 · prototype

```
Chaos::Softs::FPerParticleDampVelocity::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME(LocalDampingCoefficient,float)
```

[Одноимённые определения макроса](macros.md#macro-1909)

<a id="sym-1411008"></a>

## Chaos::Softs::FPerParticleDampVelocity::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/PerParticleDampVelocity.h, строка 69 · prototype

```
Chaos::Softs::FPerParticleDampVelocity::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME(LocalDampingLinearCoefficient,float)
```

[Одноимённые определения макроса](macros.md#macro-1909)

<a id="sym-1411009"></a>

## Chaos::Softs::FPerParticleDampVelocity::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/PerParticleDampVelocity.h, строка 70 · prototype

```
Chaos::Softs::FPerParticleDampVelocity::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME(LocalDampingAngularCoefficient,float)
```

[Одноимённые определения макроса](macros.md#macro-1909)

<a id="sym-1411010"></a>

## Chaos::Softs::FPerParticleDampVelocity::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/PerParticleDampVelocity.h, строка 71 · prototype

```
Chaos::Softs::FPerParticleDampVelocity::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME(LocalDampingSpace,int32)
```

[Одноимённые определения макроса](macros.md#macro-1909)

<a id="sym-1411011"></a>

## Chaos::FPerParticleEtherDrag::FPerParticleEtherDrag

Source/Runtime/Experimental/Chaos/Public/Chaos/PerParticleEtherDrag.h, строка 16 · function

```
Chaos::FPerParticleEtherDrag::FPerParticleEtherDrag()
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-1411012"></a>

## Chaos::FPerParticleEtherDrag::~FPerParticleEtherDrag

Source/Runtime/Experimental/Chaos/Public/Chaos/PerParticleEtherDrag.h, строка 17 · prototype

```
Chaos::FPerParticleEtherDrag::~FPerParticleEtherDrag()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1411013"></a>

## Chaos::FPerParticleEtherDrag::ApplyHelper

Source/Runtime/Experimental/Chaos/Public/Chaos/PerParticleEtherDrag.h, строка 19 · function

```
void Chaos::FPerParticleEtherDrag::ApplyHelper(FVec3 & V,FVec3 & W,FReal LinearDamp,FReal AngularDamp,FReal LinearLimitSq,FReal AngularLimitSq,FReal Dt) const
```

AST · строки 19–41

```
21 Объявляет — const FReal LinearDrag = LinearEtherDragOverride >= 0 ? LinearEtherDragOverride : LinearDamp * Dt;
22 Объявляет — const FReal LinearMultiplier = FMath::Max(FReal(0), FReal(1) - LinearDrag);
23 Обновляет V операцией *= с LinearMultiplier
25 Объявляет — const FReal AngularDrag = AngularEtherDragOverride >= 0 ? AngularEtherDragOverride : AngularDamp * Dt;
26 Объявляет — const FReal AngularMultiplier = FMath::Max(FReal(0), FReal(1) - AngularDrag);
27 Обновляет W операцией *= с AngularMultiplier
29 Объявляет — const FReal LinearSpeedSq = V.SizeSquared();
30 Объявляет — const FReal AngularSpeedSq = W.SizeSquared();
32 Если (LinearSpeedSq > LinearLimitSq)
34   Обновляет V операцией *= с FMath::Sqrt(LinearLimitSq / LinearSpeedSq)
37 Если (AngularSpeedSq > AngularLimitSq)
39   Обновляет W операцией *= с FMath::Sqrt(AngularLimitSq / AngularSpeedSq)
```

<a id="sym-1411014"></a>

## Chaos::FPerParticleEtherDrag::Apply

Source/Runtime/Experimental/Chaos/Public/Chaos/PerParticleEtherDrag.h, строка 43 · function

```
void Chaos::FPerParticleEtherDrag::Apply(FDynamicParticles & InParticles,const FReal Dt,const int32 Index) const
```

Передаёт управление ensure с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 43–46

```
45 Вызывает ensure(false)
```

<a id="sym-1411015"></a>

## Chaos::FPerParticleEtherDrag::Apply

Source/Runtime/Experimental/Chaos/Public/Chaos/PerParticleEtherDrag.h, строка 48 · function

```
void Chaos::FPerParticleEtherDrag::Apply(TRigidParticles<FReal,3> & InParticles,const FReal Dt,const int32 Index) const
```

AST · строки 48–55

```
50 Объявляет — FVec3 V = InParticles.GetV(Index);
51 Объявляет — FVec3 W = InParticles.GetW(Index);
52 Вызывает ApplyHelper(V, W, InParticles.LinearEtherDrag(Index), InParticles.AngularEtherDrag(Index), InParticles.MaxLinearSpeedSq(Index), InParticles.MaxAngularSpeedSq(Index), Dt)
53 Вызывает InParticles.SetV(Index, V)
54 Вызывает InParticles.SetW(Index, W)
```

<a id="sym-1411016"></a>

## Chaos::FPerParticleEtherDrag::Apply

Source/Runtime/Experimental/Chaos/Public/Chaos/PerParticleEtherDrag.h, строка 57 · function

```
void Chaos::FPerParticleEtherDrag::Apply(TTransientPBDRigidParticleHandle<FReal,3> & Particle,const FReal Dt) const
```

AST · строки 57–64

```
59 Объявляет — FVec3 V = Particle.GetV();
60 Объявляет — FVec3 W = Particle.GetW();
61 Вызывает ApplyHelper(V, W, Particle.LinearEtherDrag(), Particle.AngularEtherDrag(), Particle.MaxLinearSpeedSq(), Particle.MaxAngularSpeedSq(), Dt)
62 Вызывает Particle.SetV(V)
63 Вызывает Particle.SetW(W)
```

<a id="sym-1411017"></a>

## Chaos::FPerParticleEulerStepVelocity::FPerParticleEulerStepVelocity

Source/Runtime/Experimental/Chaos/Public/Chaos/PerParticleEulerStepVelocity.h, строка 13 · function

```
Chaos::FPerParticleEulerStepVelocity::FPerParticleEulerStepVelocity()
```

AST · строки 13–13

```
13 Пустое тело функции.
```

<a id="sym-1411018"></a>

## Chaos::FPerParticleEulerStepVelocity::~FPerParticleEulerStepVelocity

Source/Runtime/Experimental/Chaos/Public/Chaos/PerParticleEulerStepVelocity.h, строка 14 · prototype

```
Chaos::FPerParticleEulerStepVelocity::~FPerParticleEulerStepVelocity()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1411019"></a>

## Chaos::FPerParticleEulerStepVelocity::ApplyHelper

Source/Runtime/Experimental/Chaos/Public/Chaos/PerParticleEulerStepVelocity.h, строка 17 · function

```
void Chaos::FPerParticleEulerStepVelocity::ApplyHelper(T_PARTICLES & InParticles,const FReal Dt,const int32 Index) const
```

AST · строки 17–20

```
19 Вызывает InParticles.SetV(Index, InParticles.GetV(Index) + InParticles.Acceleration(Index) * Dt)
```

<a id="sym-1411020"></a>

## Chaos::FPerParticleEulerStepVelocity::Apply

Source/Runtime/Experimental/Chaos/Public/Chaos/PerParticleEulerStepVelocity.h, строка 22 · function

```
void Chaos::FPerParticleEulerStepVelocity::Apply(FDynamicParticles & InParticles,const FReal Dt,const int32 Index) const
```

AST · строки 22–27

```
24 Если (InParticles.InvM(Index) == 0)
25   Завершает вызов без значения
26 Вызывает ApplyHelper(InParticles, Dt, Index)
```

<a id="sym-1411021"></a>

## Chaos::FPerParticleEulerStepVelocity::Apply

Source/Runtime/Experimental/Chaos/Public/Chaos/PerParticleEulerStepVelocity.h, строка 29 · function

```
void Chaos::FPerParticleEulerStepVelocity::Apply(TRigidParticles<FReal,3> & InParticles,const FReal Dt,const int32 Index) const
```

AST · строки 29–43

```
31 Если (InParticles.InvM(Index) == 0 || InParticles.Disabled(Index) || InParticles.Sleeping(Index))
32   Завершает вызов без значения
33 Вызывает ApplyHelper(InParticles, Dt, Index)
42 Вызывает InParticles.SetW(Index, InParticles.GetW(Index) + InParticles.AngularAcceleration(Index) * Dt)
```

<a id="sym-1411022"></a>

## Chaos::FPerParticleEulerStepVelocity::Apply

Source/Runtime/Experimental/Chaos/Public/Chaos/PerParticleEulerStepVelocity.h, строка 45 · function

```
void Chaos::FPerParticleEulerStepVelocity::Apply(TTransientPBDRigidParticleHandle<FReal,3> & Particle,const FReal Dt) const
```

AST · строки 45–49

```
47 Вызывает Particle.SetV(Particle.GetV() + Particle.Acceleration() * Dt)
48 Вызывает Particle.SetW(Particle.GetW() + Particle.AngularAcceleration() * Dt)
```

<a id="sym-1411023"></a>

## Chaos::FPerParticleExternalForces::FPerParticleExternalForces

Source/Runtime/Experimental/Chaos/Public/Chaos/PerParticleExternalForces.h, строка 12 · function

```
Chaos::FPerParticleExternalForces::FPerParticleExternalForces()
```

AST · строки 12–12

```
12 Пустое тело функции.
```

<a id="sym-1411024"></a>

## Chaos::FPerParticleExternalForces::~FPerParticleExternalForces

Source/Runtime/Experimental/Chaos/Public/Chaos/PerParticleExternalForces.h, строка 14 · prototype

```
Chaos::FPerParticleExternalForces::~FPerParticleExternalForces()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1411025"></a>

## Chaos::FPerParticleExternalForces::Apply

Source/Runtime/Experimental/Chaos/Public/Chaos/PerParticleExternalForces.h, строка 16 · function

```
void Chaos::FPerParticleExternalForces::Apply(TTransientPBDRigidParticleHandle<FReal,3> & HandleIn,const FReal Dt) const
```

AST · строки 16–25

```
18 Если (TPBDRigidParticleHandleImp<FReal, 3, true>* Handle = HandleIn.Handle())
20   Ветка препроцессора — #if CHAOS_PARTICLEHANDLE_TODO
21     Обновляет Handle->F() операцией += с Handle->ExternalForce()
22     Обновляет Handle->Torque() операцией += с Handle->ExternalTorque()
```

<a id="sym-1411026"></a>

## Chaos::FPerParticleGravity::FPerParticleGravity

Source/Runtime/Experimental/Chaos/Public/Chaos/PerParticleGravity.h, строка 15 · function

```
Chaos::FPerParticleGravity::FPerParticleGravity()
```

AST · строки 15–18

```
17 Вызывает SetAllGravities(FVec3(0, 0, (FReal)-980.665))
```

<a id="sym-1411027"></a>

## Chaos::FPerParticleGravity::FPerParticleGravity

Source/Runtime/Experimental/Chaos/Public/Chaos/PerParticleGravity.h, строка 20 · function

```
Chaos::FPerParticleGravity::FPerParticleGravity(const FVec3 & G)
```

Передаёт управление SetAllGravities с аргументами G. Сам вызов записан как отдельная инструкция.

AST · строки 20–23

```
22 Вызывает SetAllGravities(G)
```

<a id="sym-1411028"></a>

## Chaos::FPerParticleGravity::FPerParticleGravity

Source/Runtime/Experimental/Chaos/Public/Chaos/PerParticleGravity.h, строка 24 · function

```
Chaos::FPerParticleGravity::FPerParticleGravity(const FVec3 & Direction,const FReal Magnitude)
```

Передаёт управление SetAllGravities с аргументами Direction * Magnitude. Сам вызов записан как отдельная инструкция.

AST · строки 24–27

```
26 Вызывает SetAllGravities(Direction * Magnitude)
```

<a id="sym-1411029"></a>

## Chaos::FPerParticleGravity::~FPerParticleGravity

Source/Runtime/Experimental/Chaos/Public/Chaos/PerParticleGravity.h, строка 28 · prototype

```
Chaos::FPerParticleGravity::~FPerParticleGravity()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1411030"></a>

## Chaos::FPerParticleGravity::Apply

Source/Runtime/Experimental/Chaos/Public/Chaos/PerParticleGravity.h, строка 30 · function

```
void Chaos::FPerParticleGravity::Apply(TTransientPBDRigidParticleHandle<FReal,3> & Particle,const FReal Dt) const
```

AST · строки 30–36

```
32 Если (Particle.GravityEnabled())
34   Обновляет Particle.Acceleration() операцией += с MAccelerations[Particle.GravityGroupIndex()]
```

<a id="sym-1411031"></a>

## Chaos::FPerParticleGravity::SetAcceleration

Source/Runtime/Experimental/Chaos/Public/Chaos/PerParticleGravity.h, строка 38 · function

```
void Chaos::FPerParticleGravity::SetAcceleration(const FVec3 & Acceleration,int32 GroupIndex)
```

AST · строки 38–41

```
40 Записывает в MAccelerations[GroupIndex] значение Acceleration
```

<a id="sym-1411032"></a>

## Chaos::FPerParticleGravity::GetAcceleration

Source/Runtime/Experimental/Chaos/Public/Chaos/PerParticleGravity.h, строка 43 · function

```
const FVec3 & Chaos::FPerParticleGravity::GetAcceleration(int32 GroupIndex) const
```

Возвращает результат индексирования MAccelerations значением GroupIndex. Проверка допустимости индекса внутри оператора [] зависит от типа MAccelerations.

Границы Ctags · строки 43–46

```
45 Возвращает MAccelerations[GroupIndex]
```

<a id="sym-1411033"></a>

## Chaos::FPerParticleGravity::SetAllGravities

Source/Runtime/Experimental/Chaos/Public/Chaos/PerParticleGravity.h, строка 49 · function

```
void Chaos::FPerParticleGravity::SetAllGravities(const FVec3 & Gravity)
```

AST · строки 49–55

```
51 Цикл — for (int32 Index = 0; Index < MaxGravityGroups; Index++)
53   Записывает в MAccelerations[Index] значение Gravity
```

<a id="sym-1411034"></a>

## Chaos::FPerParticleInitForce::FPerParticleInitForce

Source/Runtime/Experimental/Chaos/Public/Chaos/PerParticleInitForce.h, строка 13 · function

```
Chaos::FPerParticleInitForce::FPerParticleInitForce()
```

AST · строки 13–13

```
13 Пустое тело функции.
```

<a id="sym-1411035"></a>

## Chaos::FPerParticleInitForce::~FPerParticleInitForce

Source/Runtime/Experimental/Chaos/Public/Chaos/PerParticleInitForce.h, строка 14 · prototype

```
Chaos::FPerParticleInitForce::~FPerParticleInitForce()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1411036"></a>

## Chaos::FPerParticleInitForce::Apply

Source/Runtime/Experimental/Chaos/Public/Chaos/PerParticleInitForce.h, строка 16 · function

```
void Chaos::FPerParticleInitForce::Apply(FDynamicParticles & InParticles,const FReal Dt,const int Index) const
```

AST · строки 16–19

```
18 Записывает в InParticles.Acceleration(Index) значение FVec3(0)
```

<a id="sym-1411037"></a>

## Chaos::FPerParticleInitForce::Apply

Source/Runtime/Experimental/Chaos/Public/Chaos/PerParticleInitForce.h, строка 21 · function

```
void Chaos::FPerParticleInitForce::Apply(TRigidParticles<FReal,3> & InParticles,const FReal Dt,const int Index) const
```

AST · строки 21–25

```
23 Записывает в InParticles.Acceleration(Index) значение FVec3(0)
24 Записывает в InParticles.AngularAcceleration(Index) значение FVec3(0)
```

<a id="sym-1411038"></a>

## Chaos::FPerParticleInitForce::Apply

Source/Runtime/Experimental/Chaos/Public/Chaos/PerParticleInitForce.h, строка 27 · function

```
void Chaos::FPerParticleInitForce::Apply(TTransientPBDRigidParticleHandle<FReal,3> & Particle,const FReal Dt) const
```

AST · строки 27–31

```
29 Записывает в Particle.Acceleration() значение FVec3(0)
30 Записывает в Particle.AngularAcceleration() значение FVec3(0)
```

<a id="sym-1411039"></a>

## Chaos::Softs::FPerParticlePBDCCDCollisionConstraint::FPerParticlePBDCCDCollisionConstraint

Source/Runtime/Experimental/Chaos/Public/Chaos/PerParticlePBDCCDCollisionConstraint.h, строка 20 · function

```
Chaos::Softs::FPerParticlePBDCCDCollisionConstraint::FPerParticlePBDCCDCollisionConstraint(const TPBDActiveView<FSolverCollisionParticles> & InCollisionParticlesActiveView,TArray<FSolverRigidTransform3> & InCollisionTransforms,TArray<bool> & InCollided,TArray<FSolverVec3> & InContacts,TArray<FSolverVec3> & InNormals,TArray<uint32> & InDynamicGroupIds,TArray<uint32> & InKinematicGroupIds,const TArray<FSolverReal> & InPerGroupThicknesses,const TArray<FSolverReal> & InPerGroupFriction,bool bWriteCCDContacts)
```

AST · строки 20–42

```
31 Инициализирует — : CollisionParticlesActiveView(InCollisionParticlesActiveView) , CollisionTransforms(InCollisionTransforms) , Collided(InCollided) , Contacts(InContacts) , Normals(InNormals) , DynamicGroupIds(InDynamicGroupIds) , KinematicGroupIds(InKinematicGroupIds) , PerGroupThicknesses(InPerGroupThicknesses) , PerGroupFriction(InPerGroupFriction) , Mutex(bWriteCCDContacts ? new FCriticalSection : nullptr)
41 Пустое тело функции.
```

<a id="sym-1411040"></a>

## Chaos::Softs::FPerParticlePBDCCDCollisionConstraint::~FPerParticlePBDCCDCollisionConstraint

Source/Runtime/Experimental/Chaos/Public/Chaos/PerParticlePBDCCDCollisionConstraint.h, строка 44 · function

```
Chaos::Softs::FPerParticlePBDCCDCollisionConstraint::~FPerParticlePBDCCDCollisionConstraint()
```

AST · строки 44–47

```
46 Операция — delete Mutex
```

<a id="sym-1411041"></a>

## Chaos::Softs::FPerParticlePBDCCDCollisionConstraint::ApplyRange

Source/Runtime/Experimental/Chaos/Public/Chaos/PerParticlePBDCCDCollisionConstraint.h, строка 49 · function

```
void Chaos::Softs::FPerParticlePBDCCDCollisionConstraint::ApplyRange(FSolverParticles & Particles,const FSolverReal Dt,const int32 Offset,const int32 Range) const
```

AST · строки 49–59

```
51 Если (Mutex)
53   Вызывает ApplyRangeHelper<true>(Particles, Dt, Offset, Range)
55 Иначе
57   Вызывает ApplyRangeHelper<false>(Particles, Dt, Offset, Range)
```

<a id="sym-1411042"></a>

## Chaos::Softs::FPerParticlePBDCCDCollisionConstraint::ApplyRangeHelper

Source/Runtime/Experimental/Chaos/Public/Chaos/PerParticlePBDCCDCollisionConstraint.h, строка 63 · function

```
void Chaos::Softs::FPerParticlePBDCCDCollisionConstraint::ApplyRangeHelper(FSolverParticles & Particles,const FSolverReal Dt,const int32 Offset,const int32 Range) const
```

AST · строки 63–127

```
65 Объявляет — const uint32 DynamicGroupId = DynamicGroupIds[Offset];
66 Объявляет — const FSolverReal Friction = PerGroupFriction[DynamicGroupId];
67 Объявляет — const FSolverReal Thickness = PerGroupThicknesses[DynamicGroupId];
69 Вызывает PhysicsParallelFor(Range - Offset, [this, &Particles, Offset, DynamicGroupId, Thickness, Friction, Dt](int32 i) { const int32 Index = Offset + i; if (Particles.InvM(Index) == (FSolverReal)0.) { return; // Continue } CollisionParticlesActiveView.SequentialFor([this, &Particles, &Index, DynamicGroupId, Thickness, Friction, Dt](FSolverCollisionParticles& CollisionParticles, int32 CollisionIndex) { const uint32 KinematicGroupId = KinematicGroupIds[CollisionIndex]; // Collision group Id if (KinematicGroupId != (uint32)INDEX_NONE && DynamicGroupId != KinematicGroupId) { return; // Bail out if the collision groups doesn't match the particle group id, or use INDEX_NONE (= global collision that affects all particle) } const FSolverRigidTransform3 Frame(CollisionParticles.GetX(CollisionIndex), CollisionParticles.GetR(CollisionIndex)); const Pair<FVec3, bool> PointPair = CollisionParticles.GetGeometry(CollisionIndex)->FindClosestIntersection( // Geometry operates in FReal FVec3(CollisionTransforms[CollisionIndex].InverseTransformPositionNoScale(Particles.GetX(Index))), // hence the back and forth FVec3(Frame.InverseTransformPositionNoScale(Particles.P(Index))), (FReal)Thickness); // FVec3/FReal conversions if (PointPair.Second) { Collided[CollisionIndex] = true; const FSolverVec3 Normal = FSolverVec3(CollisionParticles.GetGeometry(CollisionIndex)->Normal(PointPair.First)); const FSolverVec3 NormalWorld = Frame.TransformVectorNoScale(Normal); const FSolverVec3 ContactWorld = Frame.TransformPositionNoScale(UE::Math::TVector<FSolverReal>(PointPair.First)); if (bLockAndWriteContacts) { check(Mutex); FScopeLock Lock(Mutex); Contacts.Emplace(ContactWorld); Normals.Emplace(NormalWorld); } const FSolverVec3 Direction = ContactWorld - Particles.P(Index); const FSolverReal Penetration = FMath::Max((FSolverReal)0., FSolverVec3::DotProduct(NormalWorld, Direction)) + (FSolverReal)UE_THRESH_POINT_ON_PLANE; Particles.P(Index) += Penetration * NormalWorld; // Friction const FSolverVec3 VectorToPoint = Particles.P(Index) - CollisionParticles.GetX(CollisionIndex); const FSolverVec3 RelativeDisplacement = (Particles.P(Index) - Particles.GetX(Index)) - (CollisionParticles.V(CollisionIndex) + FSolverVec3::CrossProduct(CollisionParticles.W(CollisionIndex), VectorToPoint)) * Dt; // This corresponds to the tangential velocity multiplied by dt (friction will drive this to zero if it is high enough) const FSolverVec3 RelativeDisplacementTangent = RelativeDisplacement - FSolverVec3::DotProduct(RelativeDisplacement, NormalWorld) * NormalWorld; // Project displacement into the tangential plane const FSolverReal RelativeDisplacementTangentLength = RelativeDisplacementTangent.Size(); if (RelativeDisplacementTangentLength >= UE_SMALL_NUMBER) { const FSolverReal PositionCorrection = FMath::Min<FSolverReal>(Penetration * Friction, RelativeDisplacementTangentLength); const FSolverReal CorrectionRatio = PositionCorrection / RelativeDisplacementTangentLength; Particles.P(Index) -= CorrectionRatio * RelativeDisplacementTangent; } } }); })
```

<a id="sym-1411043"></a>

## Chaos::Softs::FPerParticlePBDCCDCollisionConstraint::ApplyRangeHelper::__anon05199f9f0102

Source/Runtime/Experimental/Chaos/Public/Chaos/PerParticlePBDCCDCollisionConstraint.h, строка 70 · function

```
Chaos::Softs::FPerParticlePBDCCDCollisionConstraint::ApplyRangeHelper::__anon05199f9f0102(int32 i)
```

Лямбда AST · строки 70–126

```
69 Захват лямбды — [this, &Particles, Offset, DynamicGroupId, Thickness, Friction, Dt]
71 Объявляет — const int32 Index = Offset + i;
73 Если (Particles.InvM(Index) == (FSolverReal)0.)
75   Завершает вызов без значения
78 Вызывает CollisionParticlesActiveView.SequentialFor([this, &Particles, &Index, DynamicGroupId, Thickness, Friction, Dt](FSolverCollisionParticles& CollisionParticles, int32 CollisionIndex) { const uint32 KinematicGroupId = KinematicGroupIds[CollisionIndex]; // Collision group Id if (KinematicGroupId != (uint32)INDEX_NONE && DynamicGroupId != KinematicGroupId) { return; // Bail out if the collision groups doesn't match the particle group id, or use INDEX_NONE (= global collision that affects all particle) } const FSolverRigidTransform3 Frame(CollisionParticles.GetX(CollisionIndex), CollisionParticles.GetR(CollisionIndex)); const Pair<FVec3, bool> PointPair = CollisionParticles.GetGeometry(CollisionIndex)->FindClosestIntersection( // Geometry operates in FReal FVec3(CollisionTransforms[CollisionIndex].InverseTransformPositionNoScale(Particles.GetX(Index))), // hence the back and forth FVec3(Frame.InverseTransformPositionNoScale(Particles.P(Index))), (FReal)Thickness); // FVec3/FReal conversions if (PointPair.Second) { Collided[CollisionIndex] = true; const FSolverVec3 Normal = FSolverVec3(CollisionParticles.GetGeometry(CollisionIndex)->Normal(PointPair.First)); const FSolverVec3 NormalWorld = Frame.TransformVectorNoScale(Normal); const FSolverVec3 ContactWorld = Frame.TransformPositionNoScale(UE::Math::TVector<FSolverReal>(PointPair.First)); if (bLockAndWriteContacts) { check(Mutex); FScopeLock Lock(Mutex); Contacts.Emplace(ContactWorld); Normals.Emplace(NormalWorld); } const FSolverVec3 Direction = ContactWorld - Particles.P(Index); const FSolverReal Penetration = FMath::Max((FSolverReal)0., FSolverVec3::DotProduct(NormalWorld, Direction)) + (FSolverReal)UE_THRESH_POINT_ON_PLANE; Particles.P(Index) += Penetration * NormalWorld; // Friction const FSolverVec3 VectorToPoint = Particles.P(Index) - CollisionParticles.GetX(CollisionIndex); const FSolverVec3 RelativeDisplacement = (Particles.P(Index) - Particles.GetX(Index)) - (CollisionParticles.V(CollisionIndex) + FSolverVec3::CrossProduct(CollisionParticles.W(CollisionIndex), VectorToPoint)) * Dt; // This corresponds to the tangential velocity multiplied by dt (friction will drive this to zero if it is high enough) const FSolverVec3 RelativeDisplacementTangent = RelativeDisplacement - FSolverVec3::DotProduct(RelativeDisplacement, NormalWorld) * NormalWorld; // Project displacement into the tangential plane const FSolverReal RelativeDisplacementTangentLength = RelativeDisplacementTangent.Size(); if (RelativeDisplacementTangentLength >= UE_SMALL_NUMBER) { const FSolverReal PositionCorrection = FMath::Min<FSolverReal>(Penetration * Friction, RelativeDisplacementTangentLength); const FSolverReal CorrectionRatio = PositionCorrection / RelativeDisplacementTangentLength; Particles.P(Index) -= CorrectionRatio * RelativeDisplacementTangent; } } })
```

<a id="sym-1411044"></a>

## Chaos::Softs::FPerParticlePBDCCDCollisionConstraint::ApplyRangeHelper::__anon05199f9f0102::__anon05199f9f0202

Source/Runtime/Experimental/Chaos/Public/Chaos/PerParticlePBDCCDCollisionConstraint.h, строка 79 · function

```
Chaos::Softs::FPerParticlePBDCCDCollisionConstraint::ApplyRangeHelper::__anon05199f9f0102::__anon05199f9f0202(FSolverCollisionParticles& CollisionParticles, int32 CollisionIndex)
```

Лямбда AST · строки 79–125

```
78 Захват лямбды — [this, &Particles, &Index, DynamicGroupId, Thickness, Friction, Dt]
80 Объявляет — const uint32 KinematicGroupId = KinematicGroupIds[CollisionIndex];
82 Если (KinematicGroupId != (uint32)INDEX_NONE && DynamicGroupId != KinematicGroupId)
84   Завершает вызов без значения
87 Объявляет — const FSolverRigidTransform3 Frame(CollisionParticles.GetX(CollisionIndex), CollisionParticles.GetR(CollisionIndex));
89 Объявляет — const Pair<FVec3, bool> PointPair = CollisionParticles.GetGeometry(CollisionIndex)->FindClosestIntersection( // Geometry operates in FReal FVec3(CollisionTransforms[CollisionIndex].InverseTransformPositionNoScale(Particles.GetX(Index))), // hence the back and forth FVec3(Frame.InverseTransformPositionNoScale(Particles.P(Index))), (FReal)Thickness);
93 Если (PointPair.Second)
95   Записывает в Collided[CollisionIndex] значение true
97   Объявляет — const FSolverVec3 Normal = FSolverVec3(CollisionParticles.GetGeometry(CollisionIndex)->Normal(PointPair.First));
98   Объявляет — const FSolverVec3 NormalWorld = Frame.TransformVectorNoScale(Normal);
99   Объявляет — const FSolverVec3 ContactWorld = Frame.TransformPositionNoScale(UE::Math::TVector<FSolverReal>(PointPair.First));
101   Если (bLockAndWriteContacts)
103     Вызывает check(Mutex)
104     Объявляет — FScopeLock Lock(Mutex);
105     Вызывает Contacts.Emplace(ContactWorld)
106     Вызывает Normals.Emplace(NormalWorld)
108   Объявляет — const FSolverVec3 Direction = ContactWorld - Particles.P(Index);
109   Объявляет — const FSolverReal Penetration = FMath::Max((FSolverReal)0., FSolverVec3::DotProduct(NormalWorld, Direction)) + (FSolverReal)UE_THRESH_POINT_ON_PLANE;
111   Обновляет Particles.P(Index) операцией += с Penetration * NormalWorld
114   Объявляет — const FSolverVec3 VectorToPoint = Particles.P(Index) - CollisionParticles.GetX(CollisionIndex);
115   Объявляет — const FSolverVec3 RelativeDisplacement = (Particles.P(Index) - Particles.GetX(Index)) - (CollisionParticles.V(CollisionIndex) + FSolverVec3::CrossProduct(CollisionParticles.W(CollisionIndex), VectorToPoint)) * Dt;
116   Объявляет — const FSolverVec3 RelativeDisplacementTangent = RelativeDisplacement - FSolverVec3::DotProduct(RelativeDisplacement, NormalWorld) * NormalWorld;
117   Объявляет — const FSolverReal RelativeDisplacementTangentLength = RelativeDisplacementTangent.Size();
118   Если (RelativeDisplacementTangentLength >= UE_SMALL_NUMBER)
120     Объявляет — const FSolverReal PositionCorrection = FMath::Min<FSolverReal>(Penetration * Friction, RelativeDisplacementTangentLength);
121     Объявляет — const FSolverReal CorrectionRatio = PositionCorrection / RelativeDisplacementTangentLength;
122     Обновляет Particles.P(Index) операцией -= с CorrectionRatio * RelativeDisplacementTangent
```

<a id="sym-1411045"></a>

## Chaos::Softs::FPerParticlePBDCollisionConstraint::FPerParticlePBDCollisionConstraint

Source/Runtime/Experimental/Chaos/Public/Chaos/PerParticlePBDCollisionConstraint.h, строка 40 · function

```
Chaos::Softs::FPerParticlePBDCollisionConstraint::FPerParticlePBDCollisionConstraint(const TPBDActiveView<FSolverCollisionParticles> & InParticlesActiveView,TArray<bool> & Collided,TArray<uint32> & DynamicGroupIds,TArray<uint32> & KinematicGroupIds,const TArray<FSolverReal> & PerGroupThickness,const TArray<FSolverReal> & PerGroupFriction)
```

AST · строки 40–45

```
41 Инициализирует — : bFastPositionBasedFriction(true) , MCollisionParticlesActiveView(InParticlesActiveView) , MCollided(Collided), MDynamicGroupIds(DynamicGroupIds) , MKinematicGroupIds(KinematicGroupIds), MPerGroupThickness(PerGroupThickness) , MPerGroupFriction(PerGroupFriction)
45 Пустое тело функции.
```

<a id="sym-1411046"></a>

## Chaos::Softs::FPerParticlePBDCollisionConstraint::FPerParticlePBDCollisionConstraint

Source/Runtime/Experimental/Chaos/Public/Chaos/PerParticlePBDCollisionConstraint.h, строка 47 · function

```
Chaos::Softs::FPerParticlePBDCollisionConstraint::FPerParticlePBDCollisionConstraint(const TPBDActiveView<FSolverCollisionParticles> & InParticlesActiveView,TArray<bool> & Collided,TArray<FSolverVec3> & InContacts,TArray<FSolverVec3> & InNormals,TArray<FSolverReal> & InPhis,TArray<uint32> & DynamicGroupIds,TArray<uint32> & KinematicGroupIds,const TArray<FSolverReal> & PerGroupThickness,const TArray<FSolverReal> & PerGroupFriction,bool bWriteCCDContacts)
```

AST · строки 47–58

```
53 Инициализирует — : bFastPositionBasedFriction(true), MCollisionParticlesActiveView(InParticlesActiveView), MCollided(Collided) , Contacts(&InContacts) , Normals(&InNormals) , Phis(&InPhis) , MDynamicGroupIds(DynamicGroupIds), MKinematicGroupIds(KinematicGroupIds), MPerGroupThickness(PerGroupThickness), MPerGroupFriction(PerGroupFriction) , Mutex(bWriteCCDContacts ? new FCriticalSection : nullptr)
58 Пустое тело функции.
```

<a id="sym-1411047"></a>

## Chaos::Softs::FPerParticlePBDCollisionConstraint::~FPerParticlePBDCollisionConstraint

Source/Runtime/Experimental/Chaos/Public/Chaos/PerParticlePBDCollisionConstraint.h, строка 60 · function

```
Chaos::Softs::FPerParticlePBDCollisionConstraint::~FPerParticlePBDCollisionConstraint()
```

AST · строки 60–63

```
62 Операция — delete Mutex
```

<a id="sym-1411048"></a>

## Chaos::Softs::FPerParticlePBDCollisionConstraint::ApplyRange

Source/Runtime/Experimental/Chaos/Public/Chaos/PerParticlePBDCollisionConstraint.h, строка 65 · prototype

```
void Chaos::Softs::FPerParticlePBDCollisionConstraint::ApplyRange(FSolverParticles & Particles,const FSolverReal Dt,const int32 Offset,const int32 Range) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398236)

<a id="sym-1411049"></a>

## Chaos::Softs::FPerParticlePBDCollisionConstraint::ApplyFriction

Source/Runtime/Experimental/Chaos/Public/Chaos/PerParticlePBDCollisionConstraint.h, строка 67 · function

```
void Chaos::Softs::FPerParticlePBDCollisionConstraint::ApplyFriction(FSolverParticles & Particles,const FSolverReal Dt,const int32 Index) const
```

AST · строки 67–86

```
69 Вызывает check(!bFastPositionBasedFriction)
71 Если (!MVelocityConstraints.Contains(Index))
73   Завершает вызов без значения
75 Объявляет — const FSolverReal VN = FSolverVec3::DotProduct(Particles.V(Index), MVelocityConstraints[Index].Normal);
76 Объявляет — const FSolverReal VNBody = FSolverVec3::DotProduct(MVelocityConstraints[Index].Velocity, MVelocityConstraints[Index].Normal);
77 Объявляет — const FSolverVec3 VTBody = MVelocityConstraints[Index].Velocity - VNBody * MVelocityConstraints[Index].Normal;
78 Объявляет — const FSolverVec3 VTRelative = Particles.V(Index) - VN * MVelocityConstraints[Index].Normal - VTBody;
79 Объявляет — const FSolverReal VTRelativeSize = VTRelative.Size();
80 Объявляет — const FSolverReal VNMax = FMath::Max(VN, VNBody);
81 Объявляет — const FSolverReal VNDelta = VNMax - VN;
82 Объявляет — const FSolverReal CoefficientOfFriction = MPerGroupFriction[MDynamicGroupIds[Index]];
83 Вызывает check(CoefficientOfFriction > 0)
84 Объявляет — const FSolverReal Friction = CoefficientOfFriction * VNDelta < VTRelativeSize ? CoefficientOfFriction * VNDelta / VTRelativeSize : 1;
85 Записывает в Particles.V(Index) значение VNMax * MVelocityConstraints[Index].Normal + VTBody + VTRelative * (1 - Friction)
```

<a id="sym-1411050"></a>

## Chaos::Softs::FPerParticlePBDCollisionConstraint::ApplyHelper

Source/Runtime/Experimental/Chaos/Public/Chaos/PerParticlePBDCollisionConstraint.h, строка 90 · prototype

```
void Chaos::Softs::FPerParticlePBDCollisionConstraint::ApplyHelper(FSolverParticles & Particles,const FSolverReal Dt,const int32 Offset,const int32 Range) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398231)

<a id="sym-1411051"></a>

## Chaos::Softs::FPerParticlePBDCollisionConstraint::ApplyHelperISPC

Source/Runtime/Experimental/Chaos/Public/Chaos/PerParticlePBDCollisionConstraint.h, строка 91 · prototype

```
void Chaos::Softs::FPerParticlePBDCollisionConstraint::ApplyHelperISPC(FSolverParticles & Particles,const FSolverReal Dt,const int32 Offset,const int32 Range) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398226)

<a id="sym-1411052"></a>

## Chaos::FPerParticlePBDEulerStep::FPerParticlePBDEulerStep

Source/Runtime/Experimental/Chaos/Public/Chaos/PerParticlePBDEulerStep.h, строка 16 · function

```
Chaos::FPerParticlePBDEulerStep::FPerParticlePBDEulerStep()
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-1411053"></a>

## Chaos::FPerParticlePBDEulerStep::~FPerParticlePBDEulerStep

Source/Runtime/Experimental/Chaos/Public/Chaos/PerParticlePBDEulerStep.h, строка 17 · prototype

```
Chaos::FPerParticlePBDEulerStep::~FPerParticlePBDEulerStep()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1411054"></a>

## Chaos::FPerParticlePBDEulerStep::ApplyHelper

Source/Runtime/Experimental/Chaos/Public/Chaos/PerParticlePBDEulerStep.h, строка 20 · function

```
void Chaos::FPerParticlePBDEulerStep::ApplyHelper(T_PARTICLES & InParticles,const FReal Dt,const int32 Index) const
```

AST · строки 20–23

```
22 Вызывает InParticles.SetP(Index, InParticles.GetX(Index) + InParticles.GetV(Index) * Dt)
```

<a id="sym-1411055"></a>

## Chaos::FPerParticlePBDEulerStep::Apply

Source/Runtime/Experimental/Chaos/Public/Chaos/PerParticlePBDEulerStep.h, строка 25 · function

```
void Chaos::FPerParticlePBDEulerStep::Apply(FPBDParticles & InParticles,const FReal Dt,const int32 Index) const
```

Передаёт управление ApplyHelper с аргументами InParticles, Dt, Index. Сам вызов записан как отдельная инструкция.

AST · строки 25–28

```
27 Вызывает ApplyHelper(InParticles, Dt, Index)
```

<a id="sym-1411056"></a>

## Chaos::FPerParticlePBDEulerStep::Apply

Source/Runtime/Experimental/Chaos/Public/Chaos/PerParticlePBDEulerStep.h, строка 30 · function

```
void Chaos::FPerParticlePBDEulerStep::Apply(TPBDRigidParticles<FReal,3> & InParticles,const FReal Dt,const int32 Index) const
```

AST · строки 30–39

```
32 Объявляет — FVec3 PCoM = InParticles.XCom(Index);
33 Объявляет — FRotation3 QCoM = InParticles.RCom(Index);
35 Записывает в PCoM значение PCoM + InParticles.GetV(Index) * Dt
36 Записывает в QCoM значение FRotation3::IntegrateRotationWithAngularVelocity(QCoM, InParticles.GetW(Index), Dt)
38 Вызывает InParticles.SetTransformPQCom(Index, PCoM, QCoM)
```

<a id="sym-1411057"></a>

## Chaos::FPerParticlePBDEulerStep::Apply

Source/Runtime/Experimental/Chaos/Public/Chaos/PerParticlePBDEulerStep.h, строка 41 · function

```
void Chaos::FPerParticlePBDEulerStep::Apply(TTransientPBDRigidParticleHandle<FReal,3> & Particle,const FReal Dt) const
```

AST · строки 41–50

```
43 Объявляет — FVec3 PCoM = Particle.XCom();
44 Объявляет — FRotation3 QCoM = Particle.RCom();
46 Записывает в PCoM значение PCoM + Particle.GetV() * Dt
47 Записывает в QCoM значение FRotation3::IntegrateRotationWithAngularVelocity(QCoM, Particle.GetW(), Dt)
49 Вызывает Particle.SetTransformPQCom(PCoM, QCoM)
```

<a id="sym-1411058"></a>

## Chaos::FPerParticlePBDGroundConstraint::FPerParticlePBDGroundConstraint

Source/Runtime/Experimental/Chaos/Public/Chaos/PerParticlePBDGroundConstraint.h, строка 11 · function

```
Chaos::FPerParticlePBDGroundConstraint::FPerParticlePBDGroundConstraint(const FReal Height=0)
```

AST · строки 11–12

```
12 Инициализирует — : MHeight(Height)
12 Пустое тело функции.
```

<a id="sym-1411059"></a>

## Chaos::FPerParticlePBDGroundConstraint::~FPerParticlePBDGroundConstraint

Source/Runtime/Experimental/Chaos/Public/Chaos/PerParticlePBDGroundConstraint.h, строка 13 · prototype

```
Chaos::FPerParticlePBDGroundConstraint::~FPerParticlePBDGroundConstraint()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1411060"></a>

## Chaos::FPerParticlePBDGroundConstraint::Apply

Source/Runtime/Experimental/Chaos/Public/Chaos/PerParticlePBDGroundConstraint.h, строка 15 · function

```
void Chaos::FPerParticlePBDGroundConstraint::Apply(FPBDParticles & InParticles,const FReal Dt,const int32 Index) const
```

AST · строки 15–20

```
17 Если (InParticles.P(Index)[1] >= MHeight || InParticles.InvM(Index) == 0)
18   Завершает вызов без значения
19 Записывает в InParticles.P(Index)[1] значение MHeight
```

<a id="sym-1411061"></a>

## Chaos::Softs::FPerParticlePBDShapeConstraints::FPerParticlePBDShapeConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PerParticlePBDShapeConstraints.h, строка 18 · function

```
Chaos::Softs::FPerParticlePBDShapeConstraints::FPerParticlePBDShapeConstraints(const FSolverReal Stiffness=(FSolverReal)1.)
```

AST · строки 18–21

```
19 Инициализирует — : Base(Stiffness)
20 Пустое тело функции.
```

<a id="sym-1411062"></a>

## Chaos::Softs::FPerParticlePBDShapeConstraints::FPerParticlePBDShapeConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PerParticlePBDShapeConstraints.h, строка 22 · function

```
Chaos::Softs::FPerParticlePBDShapeConstraints::FPerParticlePBDShapeConstraints(const FSolverParticles & InParticles,const TArray<FSolverVec3> & TargetPositions,const FSolverReal Stiffness=(FSolverReal)1.)
```

AST · строки 22–25

```
23 Инициализирует — : Base(InParticles, TargetPositions, Stiffness)
24 Пустое тело функции.
```

<a id="sym-1411063"></a>

## Chaos::Softs::FPerParticlePBDShapeConstraints::~FPerParticlePBDShapeConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PerParticlePBDShapeConstraints.h, строка 26 · function

```
Chaos::Softs::FPerParticlePBDShapeConstraints::~FPerParticlePBDShapeConstraints()
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-1411064"></a>

## Chaos::Softs::FPerParticlePBDShapeConstraints::Apply

Source/Runtime/Experimental/Chaos/Public/Chaos/PerParticlePBDShapeConstraints.h, строка 29 · function

```
void Chaos::Softs::FPerParticlePBDShapeConstraints::Apply(FSolverParticles & InParticles,const FSolverReal Dt,const int32 Index) const
```

AST · строки 29–35

```
31 Если (InParticles.InvM(Index) > 0)
33   Обновляет InParticles.P(Index) операцией -= с InParticles.InvM(Index) * Base::GetDelta(InParticles, Index)
```

<a id="sym-1411065"></a>

## Chaos::Softs::FPerParticlePBDShapeConstraints::Apply

Source/Runtime/Experimental/Chaos/Public/Chaos/PerParticlePBDShapeConstraints.h, строка 37 · function

```
void Chaos::Softs::FPerParticlePBDShapeConstraints::Apply(FSolverParticles & InParticles,const FSolverReal Dt) const
```

AST · строки 37–42

```
39 Вызывает PhysicsParallelFor(InParticles.Size(), [&](int32 Index) { Apply(InParticles, Dt, Index); })
```

<a id="sym-1411066"></a>

## Chaos::Softs::FPerParticlePBDShapeConstraints::Apply::__anon3e45710d0102

Source/Runtime/Experimental/Chaos/Public/Chaos/PerParticlePBDShapeConstraints.h, строка 39 · function

```
Chaos::Softs::FPerParticlePBDShapeConstraints::Apply::__anon3e45710d0102(int32 Index)
```

Лямбда AST · строки 39–41

```
39 Захват лямбды — [&]
40 Вызывает Apply(InParticles, Dt, Index)
```

<a id="sym-1411067"></a>

## Chaos::Softs::FPerParticlePBDSpringConstraints::FPerParticlePBDSpringConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PerParticlePBDSpringConstraints.h, строка 16 · function

```
Chaos::Softs::FPerParticlePBDSpringConstraints::FPerParticlePBDSpringConstraints(const FSolverParticles & InParticles,const TArray<TVec2<int32>> & InConstraints,const FSolverReal InStiffness=(FSolverReal)1.)
```

AST · строки 16–35

```
17 Инициализирует — : Base(InParticles, 0, 0, InConstraints, TConstArrayView<FRealSingle>(), FSolverVec2(InStiffness))
19 Цикл — for (int32 i = 0; i < Constraints.Num(); ++i)
21   Объявляет — const auto& Constraint = Constraints[i];
22   Объявляет — int32 i1 = Constraint[0];
23   Объявляет — int32 i2 = Constraint[1];
24   Если (i1 >= ParticleToConstraints.Num())
26     Вызывает ParticleToConstraints.SetNum(i1 + 1)
28   Если (i2 >= ParticleToConstraints.Num())
30     Вызывает ParticleToConstraints.SetNum(i2 + 1)
32   Вызывает ParticleToConstraints[i1].Add(i)
33   Вызывает ParticleToConstraints[i2].Add(i)
```

<a id="sym-1411068"></a>

## Chaos::Softs::FPerParticlePBDSpringConstraints::~FPerParticlePBDSpringConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PerParticlePBDSpringConstraints.h, строка 36 · function

```
Chaos::Softs::FPerParticlePBDSpringConstraints::~FPerParticlePBDSpringConstraints()
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-1411069"></a>

## Chaos::Softs::FPerParticlePBDSpringConstraints::Apply

Source/Runtime/Experimental/Chaos/Public/Chaos/PerParticlePBDSpringConstraints.h, строка 39 · function

```
void Chaos::Softs::FPerParticlePBDSpringConstraints::Apply(FSolverParticles & InParticles,const FSolverReal Dt,const int32 Index) const
```

AST · строки 39–57

```
41 Цикл — for (int32 i = 0; i < ParticleToConstraints[Index].Num(); ++i)
43   Объявляет — int32 CIndex = ParticleToConstraints[Index][i];
44   Объявляет — const auto& Constraint = Constraints[CIndex];
45   Объявляет — int32 i1 = Constraint[0];
46   Объявляет — int32 i2 = Constraint[1];
47   Если (Index == i1 && InParticles.InvM(i1) > 0)
49     Обновляет InParticles.P(i1) операцией -= с InParticles.InvM(i1) * Base::GetDelta(InParticles, CIndex, (FSolverReal)Stiffness)
51   Иначе
51     Если (InParticles.InvM(i2) > 0)
53       Вызывает check(Index == i2)
54       Обновляет InParticles.P(i2) операцией += с InParticles.InvM(i2) * Base::GetDelta(InParticles, CIndex, (FSolverReal)Stiffness)
```

<a id="sym-1411070"></a>

## Chaos::Softs::FPerParticlePBDTetConstraints::FPerParticlePBDTetConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PerParticlePBDTetConstraints.h, строка 16 · function

```
Chaos::Softs::FPerParticlePBDTetConstraints::FPerParticlePBDTetConstraints(const FSolverParticles & InParticles,TArray<TVec4<int32>> && InConstraints,const FSolverReal InStiffness=(FSolverReal)1.)
```

AST · строки 16–47

```
17 Инициализирует — : Base(InParticles, MoveTemp(InConstraints), InStiffness)
19 Цикл — for (int32 i = 0; i < Constraints.Num(); ++i)
21   Объявляет — const TVec4<int32>& Constraint = Constraints[i];
22   Объявляет — int32 i1 = Constraint[0];
23   Объявляет — int32 i2 = Constraint[1];
24   Объявляет — int32 i3 = Constraint[2];
25   Объявляет — int32 i4 = Constraint[3];
26   Если (i1 >= ParticleToConstraints.Num())
28     Вызывает ParticleToConstraints.SetNum(i1 + 1)
30   Если (i2 >= ParticleToConstraints.Num())
32     Вызывает ParticleToConstraints.SetNum(i2 + 1)
34   Если (i3 >= ParticleToConstraints.Num())
36     Вызывает ParticleToConstraints.SetNum(i3 + 1)
38   Если (i4 >= ParticleToConstraints.Num())
40     Вызывает ParticleToConstraints.SetNum(i4 + 1)
42   Вызывает ParticleToConstraints[i1].Add(i)
43   Вызывает ParticleToConstraints[i2].Add(i)
44   Вызывает ParticleToConstraints[i2].Add(i)
45   Вызывает ParticleToConstraints[i2].Add(i)
```

<a id="sym-1411071"></a>

## Chaos::Softs::FPerParticlePBDTetConstraints::~FPerParticlePBDTetConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PerParticlePBDTetConstraints.h, строка 48 · function

```
Chaos::Softs::FPerParticlePBDTetConstraints::~FPerParticlePBDTetConstraints()
```

AST · строки 48–50

```
49 Пустое тело функции.
```

<a id="sym-1411072"></a>

## Chaos::Softs::FPerParticlePBDTetConstraints::Apply

Source/Runtime/Experimental/Chaos/Public/Chaos/PerParticlePBDTetConstraints.h, строка 52 · function

```
void Chaos::Softs::FPerParticlePBDTetConstraints::Apply(FSolverParticles & InParticles,const FSolverReal Dt,const int32 Index) const
```

AST · строки 52–82

```
54 Цикл — for (int i = 0; i < ParticleToConstraints[Index].Num(); ++i)
56   Объявляет — int32 CIndex = ParticleToConstraints[Index][i];
57   Объявляет — const TVec4<int32>& Constraint = Constraints[CIndex];
58   Объявляет — int32 i1 = Constraint[0];
59   Объявляет — int32 i2 = Constraint[1];
60   Объявляет — int32 i3 = Constraint[2];
61   Объявляет — int32 i4 = Constraint[3];
62   Объявляет — const TVec4<FSolverVec3> Grads = Base::GetGradients(InParticles, CIndex);
63   Объявляет — const FSolverReal S = Base::GetScalingFactor(InParticles, CIndex, Grads);
64   Если (Index == i1)
66     Обновляет InParticles.P(i1) операцией -= с S * InParticles.InvM(i1) * Grads[0]
68   Иначе
68     Если (Index == i2)
70       Обновляет InParticles.P(i2) операцией -= с S * InParticles.InvM(i2) * Grads[1]
72     Иначе
72       Если (Index == i3)
74         Обновляет InParticles.P(i3) операцией -= с S * InParticles.InvM(i3) * Grads[2]
76       Иначе
78         Вызывает check(Index == i4)
79         Обновляет InParticles.P(i4) операцией -= с S * InParticles.InvM(i4) * Grads[3]
```

<a id="sym-1411073"></a>

## Chaos::FPerParticlePBDUpdateFromDeltaPosition::FPerParticlePBDUpdateFromDeltaPosition

Source/Runtime/Experimental/Chaos/Public/Chaos/PerParticlePBDUpdateFromDeltaPosition.h, строка 14 · function

```
Chaos::FPerParticlePBDUpdateFromDeltaPosition::FPerParticlePBDUpdateFromDeltaPosition()
```

AST · строки 14–14

```
14 Пустое тело функции.
```

<a id="sym-1411074"></a>

## Chaos::FPerParticlePBDUpdateFromDeltaPosition::~FPerParticlePBDUpdateFromDeltaPosition

Source/Runtime/Experimental/Chaos/Public/Chaos/PerParticlePBDUpdateFromDeltaPosition.h, строка 15 · prototype

```
Chaos::FPerParticlePBDUpdateFromDeltaPosition::~FPerParticlePBDUpdateFromDeltaPosition()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1411075"></a>

## Chaos::FPerParticlePBDUpdateFromDeltaPosition::ApplyHelper

Source/Runtime/Experimental/Chaos/Public/Chaos/PerParticlePBDUpdateFromDeltaPosition.h, строка 18 · function

```
void Chaos::FPerParticlePBDUpdateFromDeltaPosition::ApplyHelper(T_PARTICLES & InParticles,const FReal Dt,const int32 Index) const
```

AST · строки 18–21

```
20 Вызывает InParticles.SetV(Index, (InParticles.GetP(Index) - InParticles.GetX(Index)) / Dt)
```

<a id="sym-1411076"></a>

## Chaos::FPerParticlePBDUpdateFromDeltaPosition::Apply

Source/Runtime/Experimental/Chaos/Public/Chaos/PerParticlePBDUpdateFromDeltaPosition.h, строка 23 · function

```
void Chaos::FPerParticlePBDUpdateFromDeltaPosition::Apply(FPBDParticles & InParticles,const FReal Dt,const int32 Index) const
```

AST · строки 23–27

```
25 Записывает в InParticles.V(Index) значение (InParticles.GetP(Index) - InParticles.GetX(Index)) / Dt
26 Вызывает InParticles.SetX(Index, InParticles.GetP(Index))
```

<a id="sym-1411077"></a>

## Chaos::FPerParticlePBDUpdateFromDeltaPosition::Apply

Source/Runtime/Experimental/Chaos/Public/Chaos/PerParticlePBDUpdateFromDeltaPosition.h, строка 29 · function

```
void Chaos::FPerParticlePBDUpdateFromDeltaPosition::Apply(TPBDRigidParticles<FReal,3> & InParticles,const FReal Dt,const int32 Index) const
```

AST · строки 29–33

```
31 Вызывает ApplyHelper(InParticles, Dt, Index)
32 Вызывает InParticles.SetW(Index, FRotation3f::CalculateAngularVelocity(InParticles.GetRf(Index), InParticles.GetQf(Index), FRealSingle(Dt)))
```

<a id="sym-1411078"></a>

## Chaos::FPerParticlePBDUpdateFromDeltaPosition::Apply

Source/Runtime/Experimental/Chaos/Public/Chaos/PerParticlePBDUpdateFromDeltaPosition.h, строка 35 · function

```
void Chaos::FPerParticlePBDUpdateFromDeltaPosition::Apply(FPBDRigidParticleHandle * Particle,const FReal Dt) const
```

AST · строки 35–42

```
37 Объявляет — const FVec3& CenterOfMass = Particle->CenterOfMass();
38 Объявляет — const FVec3 CenteredX = Particle->XCom();
39 Объявляет — const FVec3 CenteredP = Particle->PCom();
40 Вызывает Particle->SetV(FVec3::CalculateVelocity(CenteredX, CenteredP, Dt))
41 Вызывает Particle->SetWf(FRotation3f::CalculateAngularVelocity(Particle->GetRf(), Particle->GetQf(), FRealSingle(Dt)))
```

<a id="sym-1411079"></a>

## Chaos::FPerParticlePBDUpdateFromDeltaPosition::Apply

Source/Runtime/Experimental/Chaos/Public/Chaos/PerParticlePBDUpdateFromDeltaPosition.h, строка 44 · function

```
void Chaos::FPerParticlePBDUpdateFromDeltaPosition::Apply(TTransientPBDRigidParticleHandle<FReal,3> & Particle,const FReal Dt) const
```

AST · строки 44–51

```
46 Объявляет — const FVec3& CenterOfMass = Particle.CenterOfMass();
47 Объявляет — const FVec3 CenteredX = Particle.XCom();
48 Объявляет — const FVec3 CenteredP = Particle.PCom();
49 Вызывает Particle.SetV(FVec3::CalculateVelocity(CenteredX, CenteredP, Dt))
50 Вызывает Particle.SetWf(FRotation3f::CalculateAngularVelocity(Particle.GetRf(), Particle.GetQf(), FRealSingle(Dt)))
```

<a id="sym-1411080"></a>

## Chaos::FPerParticleRule::Apply

Source/Runtime/Experimental/Chaos/Public/Chaos/PerParticleRule.h, строка 20 · function

```
void Chaos::FPerParticleRule::Apply(FParticles & InParticles,const FReal Dt) const
```

Передаёт управление ApplyPerParticle с аргументами InParticles, Dt. Сам вызов записан как отдельная инструкция.

AST · строки 20–23

```
22 Вызывает ApplyPerParticle(InParticles, Dt)
```

<a id="sym-1411081"></a>

## Chaos::FPerParticleRule::Apply

Source/Runtime/Experimental/Chaos/Public/Chaos/PerParticleRule.h, строка 25 · function

```
void Chaos::FPerParticleRule::Apply(FDynamicParticles & InParticles,const FReal Dt) const
```

Передаёт управление ApplyPerParticle с аргументами InParticles, Dt. Сам вызов записан как отдельная инструкция.

AST · строки 25–28

```
27 Вызывает ApplyPerParticle(InParticles, Dt)
```

<a id="sym-1411082"></a>

## Chaos::FPerParticleRule::Apply

Source/Runtime/Experimental/Chaos/Public/Chaos/PerParticleRule.h, строка 30 · function

```
void Chaos::FPerParticleRule::Apply(FPBDParticles & InParticles,const FReal Dt) const
```

Передаёт управление ApplyPerParticle с аргументами InParticles, Dt. Сам вызов записан как отдельная инструкция.

AST · строки 30–33

```
32 Вызывает ApplyPerParticle(InParticles, Dt)
```

<a id="sym-1411083"></a>

## Chaos::FPerParticleRule::ApplyPerParticle

Source/Runtime/Experimental/Chaos/Public/Chaos/PerParticleRule.h, строка 36 · function

```
void Chaos::FPerParticleRule::ApplyPerParticle(T_PARTICLES & InParticles,const FReal Dt) const
```

AST · строки 36–41

```
38 Вызывает PhysicsParallelFor(InParticles.Size(), [&](int32 Index) { Apply(InParticles, Dt, Index); })
```

<a id="sym-1411084"></a>

## Chaos::FPerParticleRule::ApplyPerParticle::__anonaae46c460102

Source/Runtime/Experimental/Chaos/Public/Chaos/PerParticleRule.h, строка 38 · function

```
Chaos::FPerParticleRule::ApplyPerParticle::__anonaae46c460102(int32 Index)
```

Лямбда AST · строки 38–40

```
38 Захват лямбды — [&]
39 Вызывает Apply(InParticles, Dt, Index)
```

<a id="sym-1411085"></a>

## Chaos::FPerParticleRule::Apply

Source/Runtime/Experimental/Chaos/Public/Chaos/PerParticleRule.h, строка 43 · function

```
void Chaos::FPerParticleRule::Apply(FParticles & InParticles,const FReal Dt,const int Index) const
```

Передаёт управление check с аргументами 0. Сам вызов записан как отдельная инструкция.

AST · строки 43–43

```
43 Вызывает check(0)
```

<a id="sym-1411086"></a>

## Chaos::FPerParticleRule::Apply

Source/Runtime/Experimental/Chaos/Public/Chaos/PerParticleRule.h, строка 44 · function

```
void Chaos::FPerParticleRule::Apply(FDynamicParticles & InParticles,const FReal Dt,const int Index) const
```

AST · строки 44–44

```
44 Вызывает Apply(static_cast<FParticles&>(InParticles), Dt, Index)
```

<a id="sym-1411087"></a>

## Chaos::FPerParticleRule::Apply

Source/Runtime/Experimental/Chaos/Public/Chaos/PerParticleRule.h, строка 45 · function

```
void Chaos::FPerParticleRule::Apply(FPBDParticles & InParticles,const FReal Dt,const int Index) const
```

AST · строки 45–45

```
45 Вызывает Apply(static_cast<FDynamicParticles&>(InParticles), Dt, Index)
```

<a id="sym-1411088"></a>

## Chaos::FPerParticleRule::Apply

Source/Runtime/Experimental/Chaos/Public/Chaos/PerParticleRule.h, строка 46 · function

```
void Chaos::FPerParticleRule::Apply(TRigidParticles<FReal,3> & InParticles,const FReal Dt,const int Index) const
```

AST · строки 46–46

```
46 Вызывает Apply(static_cast<FParticles&>(InParticles), Dt, Index)
```

<a id="sym-1411089"></a>

## Chaos::FPerParticleRule::Apply

Source/Runtime/Experimental/Chaos/Public/Chaos/PerParticleRule.h, строка 47 · function

```
void Chaos::FPerParticleRule::Apply(FPBDRigidParticles & InParticles,const FReal Dt,const int Index) const
```

AST · строки 47–47

```
47 Вызывает Apply(static_cast<TRigidParticles<FReal, 3>&>(InParticles), Dt, Index)
```

<a id="sym-1411090"></a>

## Chaos::FPerParticleRule::Apply

Source/Runtime/Experimental/Chaos/Public/Chaos/PerParticleRule.h, строка 49 · function

```
void Chaos::FPerParticleRule::Apply(TPBDRigidParticleHandle<FReal,3> * Particle,const FReal Dt) const
```

Передаёт управление check с аргументами 0. Сам вызов записан как отдельная инструкция.

AST · строки 49–49

```
49 Вызывает check(0)
```

<a id="sym-1411091"></a>

## Chaos::FPerParticleRule::Apply

Source/Runtime/Experimental/Chaos/Public/Chaos/PerParticleRule.h, строка 50 · function

```
void Chaos::FPerParticleRule::Apply(TTransientPBDRigidParticleHandle<FReal,3> & Particle,const FReal Dt) const
```

Передаёт управление check с аргументами 0. Сам вызов записан как отдельная инструкция.

AST · строки 50–50

```
50 Вызывает check(0)
```

<a id="sym-1411092"></a>

## Chaos::FMaterialHandle::Get

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicalMaterials.h, строка 26 · prototype

```
FChaosPhysicsMaterial * Chaos::FMaterialHandle::Get() const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398248)

Комментарий исходника

```
Get should be only called on the Game Thread, instead use GetInternal on Physics Thread
```

<a id="sym-1411093"></a>

## Chaos::FMaterialHandle::GetInternal

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicalMaterials.h, строка 27 · prototype

```
FChaosPhysicsMaterial * Chaos::FMaterialHandle::GetInternal(const THandleArray<FChaosPhysicsMaterial> * const SimMaterials) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398250)

<a id="sym-1411094"></a>

## Chaos::FMaterialHandle::IsValid

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicalMaterials.h, строка 31 · function

```
bool Chaos::FMaterialHandle::IsValid() const
```

AST · строки 31–31

```
31 Возвращает Get() != nullptr
```

<a id="sym-1411095"></a>

## Chaos::FMaterialHandle::IsValidInternal

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicalMaterials.h, строка 32 · function

```
bool Chaos::FMaterialHandle::IsValidInternal(const THandleArray<FChaosPhysicsMaterial> * const SimMaterials) const
```

AST · строки 32–32

```
32 Возвращает GetInternal(SimMaterials) != nullptr
```

<a id="sym-1411096"></a>

## Chaos::FMaterialHandle::Reset

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicalMaterials.h, строка 33 · function

```
void Chaos::FMaterialHandle::Reset()
```

AST · строки 33–33

```
33 Записывает в InnerHandle значение FChaosMaterialHandle()
```

<a id="sym-1411097"></a>

## Chaos::operator ==

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicalMaterials.h, строка 35 · function

```
bool Chaos::operator ==(const FMaterialHandle & A,const FMaterialHandle & B)
```

Результат определяет оператор == для левого операнда A.InnerHandle и правого операнда B.InnerHandle.

AST · строки 35–35

```
35 Возвращает A.InnerHandle == B.InnerHandle
```

<a id="sym-1411098"></a>

## Chaos::operator <<

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicalMaterials.h, строка 37 · function

```
FArchive & Chaos::operator <<(FArchive & Ar,FMaterialHandle & Value)
```

Границы Ctags · строки 37–37

```
37 Операция — Ar << Value.InnerHandle
37 Возвращает Ar
```

<a id="sym-1411099"></a>

## Chaos::FConstMaterialHandle::Get

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicalMaterials.h, строка 47 · prototype

```
const FChaosPhysicsMaterial * Chaos::FConstMaterialHandle::Get() const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398249)

<a id="sym-1411100"></a>

## Chaos::FConstMaterialHandle::IsValid

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicalMaterials.h, строка 50 · function

```
bool Chaos::FConstMaterialHandle::IsValid() const
```

AST · строки 50–50

```
50 Возвращает Get() != nullptr
```

<a id="sym-1411101"></a>

## Chaos::operator ==

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicalMaterials.h, строка 52 · function

```
bool Chaos::operator ==(const FConstMaterialHandle & A,const FConstMaterialHandle & B)
```

Результат определяет оператор == для левого операнда A.InnerHandle и правого операнда B.InnerHandle.

AST · строки 52–52

```
52 Возвращает A.InnerHandle == B.InnerHandle
```

<a id="sym-1411102"></a>

## Chaos::operator <<

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicalMaterials.h, строка 54 · function

```
FArchive & Chaos::operator <<(FArchive & Ar,FConstMaterialHandle & Value)
```

Границы Ctags · строки 54–54

```
54 Операция — Ar << Value.InnerHandle
54 Возвращает Ar
```

<a id="sym-1411103"></a>

## Chaos::FMaterialMaskHandle::Get

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicalMaterials.h, строка 64 · prototype

```
FChaosPhysicsMaterialMask * Chaos::FMaterialMaskHandle::Get() const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398251)

<a id="sym-1411104"></a>

## Chaos::FMaterialMaskHandle::IsValid

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicalMaterials.h, строка 67 · function

```
bool Chaos::FMaterialMaskHandle::IsValid() const
```

AST · строки 67–67

```
67 Возвращает Get() != nullptr
```

<a id="sym-1411105"></a>

## Chaos::operator ==

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicalMaterials.h, строка 69 · function

```
bool Chaos::operator ==(const FMaterialMaskHandle & A,const FMaterialMaskHandle & B)
```

Результат определяет оператор == для левого операнда A.InnerHandle и правого операнда B.InnerHandle.

AST · строки 69–69

```
69 Возвращает A.InnerHandle == B.InnerHandle
```

<a id="sym-1411106"></a>

## Chaos::operator <<

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicalMaterials.h, строка 71 · function

```
FArchive & Chaos::operator <<(FArchive & Ar,FMaterialMaskHandle & Value)
```

Границы Ctags · строки 71–71

```
71 Операция — Ar << Value.InnerHandle
71 Возвращает Ar
```

<a id="sym-1411107"></a>

## Chaos::FConstMaterialMaskHandle::Get

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicalMaterials.h, строка 81 · prototype

```
const FChaosPhysicsMaterialMask * Chaos::FConstMaterialMaskHandle::Get() const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398252)

<a id="sym-1411108"></a>

## Chaos::FConstMaterialMaskHandle::IsValid

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicalMaterials.h, строка 84 · function

```
bool Chaos::FConstMaterialMaskHandle::IsValid() const
```

AST · строки 84–84

```
84 Возвращает Get() != nullptr
```

<a id="sym-1411109"></a>

## Chaos::operator ==

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicalMaterials.h, строка 86 · function

```
bool Chaos::operator ==(const FConstMaterialMaskHandle & A,const FConstMaterialMaskHandle & B)
```

Результат определяет оператор == для левого операнда A.InnerHandle и правого операнда B.InnerHandle.

AST · строки 86–86

```
86 Возвращает A.InnerHandle == B.InnerHandle
```

<a id="sym-1411110"></a>

## Chaos::operator <<

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicalMaterials.h, строка 88 · function

```
FArchive & Chaos::operator <<(FArchive & Ar,FConstMaterialMaskHandle & Value)
```

Границы Ctags · строки 88–88

```
88 Операция — Ar << Value.InnerHandle
88 Возвращает Ar
```

<a id="sym-1411111"></a>

## Chaos::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicalMaterials.h, строка 91 · prototype

```
Chaos::DECLARE_MULTICAST_DELEGATE_OneParam(FOnMaterialCreated,FMaterialHandle)
```

Явное объявление · строки 91–91

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMaterialCreated,FMaterialHandle). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1411112"></a>

## Chaos::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicalMaterials.h, строка 92 · prototype

```
Chaos::DECLARE_MULTICAST_DELEGATE_OneParam(FOnMaterialDestroyed,FMaterialHandle)
```

Явное объявление · строки 92–92

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMaterialDestroyed,FMaterialHandle). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1411113"></a>

## Chaos::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicalMaterials.h, строка 93 · prototype

```
Chaos::DECLARE_MULTICAST_DELEGATE_OneParam(FOnMaterialUpdated,FMaterialHandle)
```

Явное объявление · строки 93–93

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMaterialUpdated,FMaterialHandle). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1411114"></a>

## Chaos::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicalMaterials.h, строка 95 · prototype

```
Chaos::DECLARE_MULTICAST_DELEGATE_OneParam(FOnMaterialMaskCreated,FMaterialMaskHandle)
```

Явное объявление · строки 95–95

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMaterialMaskCreated,FMaterialMaskHandle). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1411115"></a>

## Chaos::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicalMaterials.h, строка 96 · prototype

```
Chaos::DECLARE_MULTICAST_DELEGATE_OneParam(FOnMaterialMaskDestroyed,FMaterialMaskHandle)
```

Явное объявление · строки 96–96

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMaterialMaskDestroyed,FMaterialMaskHandle). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1411116"></a>

## Chaos::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicalMaterials.h, строка 97 · prototype

```
Chaos::DECLARE_MULTICAST_DELEGATE_OneParam(FOnMaterialMaskUpdated,FMaterialMaskHandle)
```

Явное объявление · строки 97–97

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMaterialMaskUpdated,FMaterialMaskHandle). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1411117"></a>

## Chaos::FPhysicalMaterialManager::Get

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicalMaterials.h, строка 121 · prototype

```
FPhysicalMaterialManager & Chaos::FPhysicalMaterialManager::Get()
```

[Разбор связанной реализации](symbols-1399.md#sym-1398254)

<a id="sym-1411118"></a>

## Chaos::FPhysicalMaterialManager::Create

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicalMaterials.h, строка 124 · prototype

```
FMaterialHandle Chaos::FPhysicalMaterialManager::Create()
```

[Разбор связанной реализации](symbols-1399.md#sym-1398265)

Комментарий исходника

```
Create a new material, returning a stable handle to it - this should be stored and not the actual material pointer
```

<a id="sym-1411119"></a>

## Chaos::FPhysicalMaterialManager::CreateMask

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicalMaterials.h, строка 125 · prototype

```
FMaterialMaskHandle Chaos::FPhysicalMaterialManager::CreateMask()
```

[Разбор связанной реализации](symbols-1399.md#sym-1398266)

<a id="sym-1411120"></a>

## Chaos::FPhysicalMaterialManager::Destroy

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicalMaterials.h, строка 128 · prototype

```
void Chaos::FPhysicalMaterialManager::Destroy(FMaterialHandle InHandle)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398267)

Комментарий исходника

```
Destroy the material referenced by the provided handle
```

<a id="sym-1411121"></a>

## Chaos::FPhysicalMaterialManager::Destroy

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicalMaterials.h, строка 129 · prototype

```
void Chaos::FPhysicalMaterialManager::Destroy(FMaterialMaskHandle InHandle)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398268)

<a id="sym-1411122"></a>

## Chaos::FPhysicalMaterialManager::Resolve

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicalMaterials.h, строка 132 · prototype

```
FChaosPhysicsMaterial * Chaos::FPhysicalMaterialManager::Resolve(FChaosMaterialHandle InHandle) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398255)

Комментарий исходника

```
Get the actual material from a handle
```

<a id="sym-1411123"></a>

## Chaos::FPhysicalMaterialManager::Resolve

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicalMaterials.h, строка 133 · prototype

```
const FChaosPhysicsMaterial * Chaos::FPhysicalMaterialManager::Resolve(FChaosConstMaterialHandle InHandle) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398256)

<a id="sym-1411124"></a>

## Chaos::FPhysicalMaterialManager::Resolve

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicalMaterials.h, строка 135 · prototype

```
FChaosPhysicsMaterialMask * Chaos::FPhysicalMaterialManager::Resolve(FChaosMaterialMaskHandle InHandle) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398257)

<a id="sym-1411125"></a>

## Chaos::FPhysicalMaterialManager::Resolve

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicalMaterials.h, строка 136 · prototype

```
const FChaosPhysicsMaterialMask * Chaos::FPhysicalMaterialManager::Resolve(FChaosConstMaterialMaskHandle InHandle) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398258)

<a id="sym-1411126"></a>

## Chaos::FPhysicalMaterialManager::UpdateMaterial

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicalMaterials.h, строка 139 · prototype

```
void Chaos::FPhysicalMaterialManager::UpdateMaterial(FMaterialHandle InHandle)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398259)

Комментарий исходника

```
Signals stakeholders that the stored material for the provided handle has changed
```

<a id="sym-1411127"></a>

## Chaos::FPhysicalMaterialManager::UpdateMaterialMask

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicalMaterials.h, строка 140 · prototype

```
void Chaos::FPhysicalMaterialManager::UpdateMaterialMask(FMaterialMaskHandle InHandle)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398260)

<a id="sym-1411128"></a>

## Chaos::FPhysicalMaterialManager::GetMasterMaterials_External

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicalMaterials.h, строка 144 · prototype

```
const THandleArray<FChaosPhysicsMaterial> & Chaos::FPhysicalMaterialManager::GetMasterMaterials_External() const
```

Комментарий исходника

```
Gets the internal list of primary materials representing the current user state of the material data
```

<a id="sym-1411129"></a>

## Chaos::FPhysicalMaterialManager::GetMasterMaterialMasks_External

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicalMaterials.h, строка 146 · prototype

```
const THandleArray<FChaosPhysicsMaterialMask> & Chaos::FPhysicalMaterialManager::GetMasterMaterialMasks_External() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1411130"></a>

## Chaos::FPhysicalMaterialManager::GetPrimaryMaterials_External

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicalMaterials.h, строка 148 · prototype

```
const THandleArray<FChaosPhysicsMaterial> & Chaos::FPhysicalMaterialManager::GetPrimaryMaterials_External() const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 106](symbols-1399.md#sym-1398261)

<a id="sym-1411131"></a>

## Chaos::FPhysicalMaterialManager::GetPrimaryMaterialMasks_External

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicalMaterials.h, строка 149 · prototype

```
const THandleArray<FChaosPhysicsMaterialMask> & Chaos::FPhysicalMaterialManager::GetPrimaryMaterialMasks_External() const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 111](symbols-1399.md#sym-1398262)

<a id="sym-1411132"></a>

## Chaos::FPhysicalMaterialManager::FPhysicalMaterialManager

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicalMaterials.h, строка 166 · prototype

```
Chaos::FPhysicalMaterialManager::FPhysicalMaterialManager()
```

[Разбор связанной реализации](symbols-1399.md#sym-1398253)

Комментарий исходника

```
Material manager is a singleton - access with Get()
```

<a id="sym-1411133"></a>

## Chaos::Private::GetPhysicsMaterial

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicsMaterialUtilities.h, строка 19 · prototype

```
const FChaosPhysicsMaterial * Chaos::Private::GetPhysicsMaterial(const FGeometryParticleHandle * Particle,const FShapeInstance * Shape,const int32 FaceIndex,const TArrayCollectionArray<TSerializablePtr<FChaosPhysicsMaterial>> * PhysicsMaterials,const TArrayCollectionArray<TUniquePtr<FChaosPhysicsMaterial>> * PerParticlePhysicsMaterials,const THandleArray<FChaosPhysicsMaterial> * const SimMaterials)
```

Комментарий исходника

```
Get the physical material for the specified Shape on the particle.
NOTE: each shape may have its own material, but the particle may also have an override.
```

<a id="sym-1411134"></a>

## Chaos::Private::GetFirstPhysicsMaterial

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicsMaterialUtilities.h, строка 28 · prototype

```
const FChaosPhysicsMaterial * Chaos::Private::GetFirstPhysicsMaterial(const FGeometryParticleHandle * Particle,const TArrayCollectionArray<TSerializablePtr<FChaosPhysicsMaterial>> * PhysicsMaterials,const TArrayCollectionArray<TUniquePtr<FChaosPhysicsMaterial>> * PerParticlePhysicsMaterials,const THandleArray<FChaosPhysicsMaterial> * const SimMaterials)
```

Комментарий исходника

```
Get the first physical material on the particle (a multi-shape particle may have many)
```

<a id="sym-1411135"></a>

## Chaos::FPhysicsObjectDeleter::operator ()

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicsObject.h, строка 24 · prototype

```
void Chaos::FPhysicsObjectDeleter::operator ()(FPhysicsObjectHandle p)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398271)

<a id="sym-1411136"></a>

## Chaos::FPhysicsObjectCollisionInterface::FPhysicsObjectCollisionInterface

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicsObjectCollisionInterface.h, строка 23 · function

```
Chaos::FPhysicsObjectCollisionInterface::FPhysicsObjectCollisionInterface(FReadPhysicsObjectInterface<Id> & InInterface)
```

AST · строки 23–25

```
23 Инициализирует — : Interface(InInterface)
25 Пустое тело функции.
```

<a id="sym-1411137"></a>

## Chaos::FPhysicsObjectCollisionInterface::PhysicsObjectOverlap

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicsObjectCollisionInterface.h, строка 28 · prototype

```
bool Chaos::FPhysicsObjectCollisionInterface::PhysicsObjectOverlap(const FConstPhysicsObjectHandle ObjectA,const FTransform & InTransformA,const FConstPhysicsObjectHandle ObjectB,const FTransform & InTransformB,bool bTraceComplex)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398274)

Комментарий исходника

```
This function will not compute any overlap heuristic.
```

<a id="sym-1411138"></a>

## Chaos::FPhysicsObjectCollisionInterface::PhysicsObjectOverlap

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicsObjectCollisionInterface.h, строка 32 · function

```
bool Chaos::FPhysicsObjectCollisionInterface::PhysicsObjectOverlap(const FConstPhysicsObjectHandle ObjectA,const FTransform & InTransformA,const FConstPhysicsObjectHandle ObjectB,const FTransform & InTransformB,bool bTraceComplex,TArray<TOverlapHit> & OutOverlaps)
```

AST · строки 32–52

```
34 Операция — static_assert(std::is_same_v<TOverlapHit, ChaosInterface::TThreadOverlapHit<Id>>);
35 Возвращает PairwiseShapeOverlapHelper( ObjectA, InTransformA, ObjectB, InTransformB, bTraceComplex, false, FVector::Zero(), [this, ObjectA, &OutOverlaps](const FShapeOverlapData& A, const FShapeOverlapData& B, const FMTDInfo&) { TOverlapHit Overlap; Overlap.Shape = A.Shape; Overlap.Actor = Interface.GetParticle(ObjectA); OutOverlaps.Add(Overlap); return false; } )
```

<a id="sym-1411139"></a>

## Chaos::FPhysicsObjectCollisionInterface::PhysicsObjectOverlap::__anon4348726a0102

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicsObjectCollisionInterface.h, строка 44 · function

```
Chaos::FPhysicsObjectCollisionInterface::PhysicsObjectOverlap::__anon4348726a0102(const FShapeOverlapData& A, const FShapeOverlapData& B, const FMTDInfo&)
```

Лямбда AST · строки 44–50

```
43 Захват лямбды — [this, ObjectA, &OutOverlaps]
45 Объявляет — TOverlapHit Overlap;
46 Записывает в Overlap.Shape значение A.Shape
47 Записывает в Overlap.Actor значение Interface.GetParticle(ObjectA)
48 Вызывает OutOverlaps.Add(Overlap)
49 Возвращает false
```

<a id="sym-1411140"></a>

## Chaos::FPhysicsObjectCollisionInterface::PhysicsObjectOverlapWithMTD

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicsObjectCollisionInterface.h, строка 55 · prototype

```
bool Chaos::FPhysicsObjectCollisionInterface::PhysicsObjectOverlapWithMTD(const FConstPhysicsObjectHandle ObjectA,const FTransform & InTransformA,const FConstPhysicsObjectHandle ObjectB,const FTransform & InTransformB,bool bTraceComplex,FMTDInfo & OutMTD)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398276)

Комментарий исходника

```
This function does the same as GetPhysicsObjectOverlap but also computes the MTD metric.
```

<a id="sym-1411141"></a>

## Chaos::FPhysicsObjectCollisionInterface::PhysicsObjectOverlapWithAABB

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicsObjectCollisionInterface.h, строка 58 · prototype

```
bool Chaos::FPhysicsObjectCollisionInterface::PhysicsObjectOverlapWithAABB(const FConstPhysicsObjectHandle ObjectA,const FTransform & InTransformA,const FConstPhysicsObjectHandle ObjectB,const FTransform & InTransformB,bool bTraceComplex,const FVector & Tolerance,FBox & OutOverlap)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398278)

Комментарий исходника

```
This function does the same as GetPhysicsObjectOverlap but also computes the AABB overlap metric.
```

<a id="sym-1411142"></a>

## Chaos::FPhysicsObjectCollisionInterface::PhysicsObjectOverlapWithAABBSize

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicsObjectCollisionInterface.h, строка 59 · prototype

```
bool Chaos::FPhysicsObjectCollisionInterface::PhysicsObjectOverlapWithAABBSize(const FConstPhysicsObjectHandle ObjectA,const FTransform & InTransformA,const FConstPhysicsObjectHandle ObjectB,const FTransform & InTransformB,bool bTraceComplex,const FVector & Tolerance,FVector & OutOverlapSize)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398280)

<a id="sym-1411143"></a>

## Chaos::FPhysicsObjectCollisionInterface::PhysicsObjectOverlapWithAABBIntersections

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicsObjectCollisionInterface.h, строка 60 · prototype

```
bool Chaos::FPhysicsObjectCollisionInterface::PhysicsObjectOverlapWithAABBIntersections(const FConstPhysicsObjectHandle ObjectA,const FTransform & InTransformA,const FConstPhysicsObjectHandle ObjectB,const FTransform & InTransformB,bool bTraceComplex,const FVector & Tolerance,TArray<FBox> & Intersections)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398282)

<a id="sym-1411144"></a>

## Chaos::FPhysicsObjectCollisionInterface::LineTrace

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicsObjectCollisionInterface.h, строка 63 · function

```
bool Chaos::FPhysicsObjectCollisionInterface::LineTrace(TArrayView<const FConstPhysicsObjectHandle> InObjects,const FVector & WorldStart,const FVector & WorldEnd,bool bTraceComplex,TRaycastHit & OutBestHit)
```

AST · строки 63–138

```
65 Операция — static_assert(std::is_same_v<TRaycastHit, ChaosInterface::TThreadRaycastHit<Id>>);
66 Объявляет — bool bHit = false;
67 Записывает в OutBestHit.Distance значение TNumericLimits<float>::Max()
69 Объявляет — const FVector Delta = WorldEnd - WorldStart;
70 Объявляет — const FReal DeltaMag = Delta.Size();
71 Если (DeltaMag < UE_KINDA_SMALL_NUMBER)
73   Возвращает false
76 Объявляет — FTransform BestWorldTM = FTransform::Identity;
78 Перебор — for (const FConstPhysicsObjectHandle Object : InObjects)
80   Объявляет — const FTransform WorldTM = Interface.GetTransform(Object);
81   Объявляет — const FVector LocalStart = WorldTM.InverseTransformPositionNoScale(WorldStart);
82   Объявляет — const FVector LocalDelta = WorldTM.InverseTransformVectorNoScale(Delta);
84   Вызывает Interface.VisitEveryShape( { &Object, 1 }, [this, &bHit, &WorldTM, &LocalStart, &LocalDelta, &Delta, DeltaMag, &BestWorldTM, bTraceComplex, &OutBestHit](const FConstPhysicsObjectHandle IterObject, TThreadShapeInstance<Id>* Shape) { check(Shape); const Filter::FShapeFilterData& FilterData = Shape->GetShapeFilterData(); const bool bShapeIsComplex = FilterData.HasFlag(Chaos::EFilterFlags::ComplexCollision); const bool bShapeIsSimple = FilterData.HasFlag(Chaos::EFilterFlags::SimpleCollision); if ((bTraceComplex && bShapeIsComplex) || (!bTraceComplex && bShapeIsSimple)) { FReal Distance; FVec3 LocalPosition; FVec3 LocalNormal; int32 FaceIndex; const bool bRaycastHit = Shape->GetGeometry()->Raycast( LocalStart, LocalDelta / DeltaMag, DeltaMag, 0, Distance, LocalPosition, LocalNormal, FaceIndex ); if (bRaycastHit) { if (Distance < OutBestHit.Distance) { bHit = true; BestWorldTM = WorldTM; OutBestHit.Distance = static_cast<float>(Distance); OutBestHit.WorldNormal = LocalNormal; OutBestHit.WorldPosition = LocalPosition; OutBestHit.Shape = Shape; OutBestHit.Actor = Interface.GetParticle(IterObject); OutBestHit.FaceIndex = FaceIndex; } } } return false; } )
131 Если (bHit)
133   Записывает в OutBestHit.WorldNormal значение BestWorldTM.TransformVectorNoScale(OutBestHit.WorldNormal)
134   Записывает в OutBestHit.WorldPosition значение BestWorldTM.TransformPositionNoScale(OutBestHit.WorldPosition)
137 Возвращает bHit
```

<a id="sym-1411145"></a>

## Chaos::FPhysicsObjectCollisionInterface::LineTrace::__anon4348726a0202

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicsObjectCollisionInterface.h, строка 87 · function

```
Chaos::FPhysicsObjectCollisionInterface::LineTrace::__anon4348726a0202(const FConstPhysicsObjectHandle IterObject, TThreadShapeInstance<Id>* Shape)
```

Лямбда AST · строки 87–127

```
86 Захват лямбды — [this, &bHit, &WorldTM, &LocalStart, &LocalDelta, &Delta, DeltaMag, &BestWorldTM, bTraceComplex, &OutBestHit]
88 Вызывает check(Shape)
90 Объявляет — const Filter::FShapeFilterData& FilterData = Shape->GetShapeFilterData();
91 Объявляет — const bool bShapeIsComplex = FilterData.HasFlag(Chaos::EFilterFlags::ComplexCollision);
92 Объявляет — const bool bShapeIsSimple = FilterData.HasFlag(Chaos::EFilterFlags::SimpleCollision);
93 Если ((bTraceComplex && bShapeIsComplex) || (!bTraceComplex && bShapeIsSimple))
95   Объявляет — FReal Distance;
96   Объявляет — FVec3 LocalPosition;
97   Объявляет — FVec3 LocalNormal;
98   Объявляет — int32 FaceIndex;
100   Объявляет — const bool bRaycastHit = Shape->GetGeometry()->Raycast( LocalStart, LocalDelta / DeltaMag, DeltaMag, 0, Distance, LocalPosition, LocalNormal, FaceIndex );
111   Если (bRaycastHit)
113     Если (Distance < OutBestHit.Distance)
115       Записывает в bHit значение true
116       Записывает в BestWorldTM значение WorldTM
117       Записывает в OutBestHit.Distance значение static_cast<float>(Distance)
118       Записывает в OutBestHit.WorldNormal значение LocalNormal
119       Записывает в OutBestHit.WorldPosition значение LocalPosition
120       Записывает в OutBestHit.Shape значение Shape
121       Записывает в OutBestHit.Actor значение Interface.GetParticle(IterObject)
122       Записывает в OutBestHit.FaceIndex значение FaceIndex
126 Возвращает false
```

<a id="sym-1411146"></a>

## Chaos::FPhysicsObjectCollisionInterface::ShapeOverlap

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicsObjectCollisionInterface.h, строка 141 · function

```
bool Chaos::FPhysicsObjectCollisionInterface::ShapeOverlap(TArrayView<const FConstPhysicsObjectHandle> InObjects,const Chaos::FImplicitObject & InGeom,const FTransform & GeomTransform,TArray<TOverlapHit> & OutOverlaps)
```

Возвращает результат ShapeOverlapWithMTD с аргументами InObjects, InGeom, GeomTransform, OutOverlaps, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–144

```
143 Возвращает ShapeOverlapWithMTD(InObjects, InGeom, GeomTransform, OutOverlaps, nullptr)
```

<a id="sym-1411147"></a>

## Chaos::FPhysicsObjectCollisionInterface::ShapeOverlapWithMTD

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicsObjectCollisionInterface.h, строка 147 · function

```
bool Chaos::FPhysicsObjectCollisionInterface::ShapeOverlapWithMTD(TArrayView<const FConstPhysicsObjectHandle> InObjects,const Chaos::FImplicitObject & InGeom,const FTransform & GeomTransform,TArray<TOverlapHit> & OutOverlaps,FMTDInfo * MTD)
```

AST · строки 147–183

```
149 Операция — static_assert(std::is_same_v<TOverlapHit, ChaosInterface::TThreadOverlapHit<Id>>);
150 Объявляет — bool bHasOverlap = false;
151 Перебор — for (const FConstPhysicsObjectHandle Object : InObjects)
153   Объявляет — const FTransform WorldTM = Interface.GetTransform(Object);
155   Вызывает Interface.VisitEveryShape( { &Object, 1 }, [this, &bHasOverlap, &WorldTM, &InGeom, &GeomTransform, &OutOverlaps, MTD](const FConstPhysicsObjectHandle IterObject, TThreadShapeInstance<Id>* Shape) { check(Shape); const bool bOverlap = Chaos::Utilities::CastHelper( InGeom, GeomTransform, [Shape, &WorldTM, MTD](const auto& Downcast, const auto& FullTransformB) { return Chaos::OverlapQuery(*Shape->GetGeometry(), WorldTM, Downcast, FullTransformB, 0, MTD); } ); if (bOverlap) { bHasOverlap = true; TOverlapHit Overlap; Overlap.Shape = Shape; Overlap.Actor = Interface.GetParticle(IterObject); OutOverlaps.Add(Overlap); } return false; } )
182 Возвращает bHasOverlap
```

<a id="sym-1411148"></a>

## Chaos::FPhysicsObjectCollisionInterface::ShapeOverlapWithMTD::__anon4348726a0302

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicsObjectCollisionInterface.h, строка 158 · function

```
Chaos::FPhysicsObjectCollisionInterface::ShapeOverlapWithMTD::__anon4348726a0302(const FConstPhysicsObjectHandle IterObject, TThreadShapeInstance<Id>* Shape)
```

Лямбда AST · строки 158–179

```
157 Захват лямбды — [this, &bHasOverlap, &WorldTM, &InGeom, &GeomTransform, &OutOverlaps, MTD]
159 Вызывает check(Shape)
160 Объявляет — const bool bOverlap = Chaos::Utilities::CastHelper( InGeom, GeomTransform, [Shape, &WorldTM, MTD](const auto& Downcast, const auto& FullTransformB) { return Chaos::OverlapQuery(*Shape->GetGeometry(), WorldTM, Downcast, FullTransformB, 0, MTD); } );
169 Если (bOverlap)
171   Записывает в bHasOverlap значение true
173   Объявляет — TOverlapHit Overlap;
174   Записывает в Overlap.Shape значение Shape
175   Записывает в Overlap.Actor значение Interface.GetParticle(IterObject)
176   Вызывает OutOverlaps.Add(Overlap)
178 Возвращает false
```

<a id="sym-1411149"></a>

## Chaos::FPhysicsObjectCollisionInterface::ShapeOverlapWithMTD::__anon4348726a0302::__anon4348726a0402

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicsObjectCollisionInterface.h, строка 164 · function

```
Chaos::FPhysicsObjectCollisionInterface::ShapeOverlapWithMTD::__anon4348726a0302::__anon4348726a0402(const auto& Downcast, const auto& FullTransformB)
```

Лямбда AST · строки 164–166

```
163 Захват лямбды — [Shape, &WorldTM, MTD]
165 Возвращает Chaos::OverlapQuery(*Shape->GetGeometry(), WorldTM, Downcast, FullTransformB, 0, MTD)
```

<a id="sym-1411150"></a>

## Chaos::FPhysicsObjectCollisionInterface::ShapeSweep

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicsObjectCollisionInterface.h, строка 186 · function

```
bool Chaos::FPhysicsObjectCollisionInterface::ShapeSweep(TArrayView<const FConstPhysicsObjectHandle> InObjects,const Chaos::FImplicitObject & InGeom,const FTransform & StartTM,const FVector & EndPos,const FSweepParameters & Params,TSweepHit & OutBestHit)
```

AST · строки 186–261

```
188 Операция — static_assert(std::is_same_v<TSweepHit, ChaosInterface::TThreadSweepHit<Id>>);
189 Объявляет — bool bHit = false;
190 Объявляет — const FVector StartPos = StartTM.GetTranslation();
191 Объявляет — const FVector Delta = EndPos - StartPos;
192 Объявляет — const FReal DeltaMag = Delta.Size();
194 Объявляет — const bool bSweepHasLength = DeltaMag > 0.f;
195 Объявляет — const FVector Dir = bSweepHasLength ? (Delta / DeltaMag) : FVector(1, 0, 0);
197 Записывает в OutBestHit.Distance значение TNumericLimits<float>::Max()
198 Перебор — for (const FConstPhysicsObjectHandle Object : InObjects)
200   Объявляет — const FTransform WorldTM = Interface.GetTransform(Object);
202   Вызывает Interface.VisitEveryShape( { &Object, 1 }, [this, &WorldTM, &InGeom, &StartTM, &bHit, &Delta, DeltaMag, &Dir, &OutBestHit, &Params](const FConstPhysicsObjectHandle IterObject, TThreadShapeInstance<Id>* Shape) { check(Shape); const Filter::FShapeFilterData& FilterData = Shape->GetShapeFilterData(); const bool bShapeIsComplex = FilterData.HasFlag(Chaos::EFilterFlags::ComplexCollision); const bool bShapeIsSimple = FilterData.HasFlag(Chaos::EFilterFlags::SimpleCollision); if ((Params.bSweepComplex && bShapeIsComplex) || (!Params.bSweepComplex && bShapeIsSimple)) { FVec3 WorldPosition; FVec3 WorldNormal; FReal Distance; int32 FaceIdx; FVec3 FaceNormal; const bool bShapeHit = Chaos::Utilities::CastHelper( InGeom, StartTM, [Shape, &WorldTM, &Dir, DeltaMag, &Distance, &WorldPosition, &WorldNormal, &FaceIdx, &FaceNormal, &Params](const auto& Downcast, const auto& FullTransformB) { // Set bComputeMTD to true to better match internal SQ Visitor behavior. return Chaos::SweepQuery(*Shape->GetGeometry(), WorldTM, Downcast, FullTransformB, Dir, DeltaMag, Distance, WorldPosition, WorldNormal, FaceIdx, FaceNormal, 0.f, Params.bComputeMTD); } ); const float FloatDistance = static_cast<float>(Distance); if (bShapeHit && FloatDistance < OutBestHit.Distance) { bHit = true; OutBestHit.Shape = Shape; OutBestHit.WorldPosition = WorldPosition; OutBestHit.WorldNormal = WorldNormal; OutBestHit.Distance = FloatDistance; OutBestHit.FaceIndex = FaceIdx; OutBestHit.FaceNormal = FaceNormal; // Always compute the best face index. This used to check for non-initial overlap hits, however there's no reason to do that as we should always have valid data. const FVector LocalPosition = WorldTM.InverseTransformPositionNoScale(OutBestHit.WorldPosition); const FVector LocalUnitDir = WorldTM.InverseTransformVectorNoScale(Dir); OutBestHit.FaceIndex = Shape->GetGeometry()->FindMostOpposingFace(LocalPosition, LocalUnitDir, OutBestHit.FaceIndex, 1); OutBestHit.Actor = Interface.GetParticle(IterObject); } } return false; } )
255   Если (bHit && !bSweepHasLength)
257     Записывает в OutBestHit.WorldNormal значение OutBestHit.WorldNormal * -OutBestHit.Distance
260 Возвращает bHit
```

<a id="sym-1411151"></a>

## Chaos::FPhysicsObjectCollisionInterface::ShapeSweep::__anon4348726a0502

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicsObjectCollisionInterface.h, строка 205 · function

```
Chaos::FPhysicsObjectCollisionInterface::ShapeSweep::__anon4348726a0502(const FConstPhysicsObjectHandle IterObject, TThreadShapeInstance<Id>* Shape)
```

Лямбда AST · строки 205–250

```
204 Захват лямбды — [this, &WorldTM, &InGeom, &StartTM, &bHit, &Delta, DeltaMag, &Dir, &OutBestHit, &Params]
206 Вызывает check(Shape)
208 Объявляет — const Filter::FShapeFilterData& FilterData = Shape->GetShapeFilterData();
209 Объявляет — const bool bShapeIsComplex = FilterData.HasFlag(Chaos::EFilterFlags::ComplexCollision);
210 Объявляет — const bool bShapeIsSimple = FilterData.HasFlag(Chaos::EFilterFlags::SimpleCollision);
211 Если ((Params.bSweepComplex && bShapeIsComplex) || (!Params.bSweepComplex && bShapeIsSimple))
213   Объявляет — FVec3 WorldPosition;
214   Объявляет — FVec3 WorldNormal;
215   Объявляет — FReal Distance;
216   Объявляет — int32 FaceIdx;
217   Объявляет — FVec3 FaceNormal;
219   Объявляет — const bool bShapeHit = Chaos::Utilities::CastHelper( InGeom, StartTM, [Shape, &WorldTM, &Dir, DeltaMag, &Distance, &WorldPosition, &WorldNormal, &FaceIdx, &FaceNormal, &Params](const auto& Downcast, const auto& FullTransformB) { // Set bComputeMTD to true to better match internal SQ Visitor behavior. return Chaos::SweepQuery(*Shape->GetGeometry(), WorldTM, Downcast, FullTransformB, Dir, DeltaMag, Distance, WorldPosition, WorldNormal, FaceIdx, FaceNormal, 0.f, Params.bComputeMTD); } );
229   Объявляет — const float FloatDistance = static_cast<float>(Distance);
230   Если (bShapeHit && FloatDistance < OutBestHit.Distance)
232     Записывает в bHit значение true
234     Записывает в OutBestHit.Shape значение Shape
235     Записывает в OutBestHit.WorldPosition значение WorldPosition
236     Записывает в OutBestHit.WorldNormal значение WorldNormal
237     Записывает в OutBestHit.Distance значение FloatDistance
238     Записывает в OutBestHit.FaceIndex значение FaceIdx
239     Записывает в OutBestHit.FaceNormal значение FaceNormal
242     Объявляет — const FVector LocalPosition = WorldTM.InverseTransformPositionNoScale(OutBestHit.WorldPosition);
243     Объявляет — const FVector LocalUnitDir = WorldTM.InverseTransformVectorNoScale(Dir);
244     Записывает в OutBestHit.FaceIndex значение Shape->GetGeometry()->FindMostOpposingFace(LocalPosition, LocalUnitDir, OutBestHit.FaceIndex, 1)
246     Записывает в OutBestHit.Actor значение Interface.GetParticle(IterObject)
249 Возвращает false
```

<a id="sym-1411152"></a>

## Chaos::FPhysicsObjectCollisionInterface::ShapeSweep::__anon4348726a0502::__anon4348726a0602

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicsObjectCollisionInterface.h, строка 223 · function

```
Chaos::FPhysicsObjectCollisionInterface::ShapeSweep::__anon4348726a0502::__anon4348726a0602(const auto& Downcast, const auto& FullTransformB)
```

Лямбда AST · строки 223–226

```
222 Захват лямбды — [Shape, &WorldTM, &Dir, DeltaMag, &Distance, &WorldPosition, &WorldNormal, &FaceIdx, &FaceNormal, &Params]
225 Возвращает Chaos::SweepQuery(*Shape->GetGeometry(), WorldTM, Downcast, FullTransformB, Dir, DeltaMag, Distance, WorldPosition, WorldNormal, FaceIdx, FaceNormal, 0.f, Params.bComputeMTD)
```

<a id="sym-1411153"></a>

## Chaos::FPhysicsObjectCollisionInterface::PairwiseShapeOverlapHelper

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicsObjectCollisionInterface.h, строка 276 · prototype

```
bool Chaos::FPhysicsObjectCollisionInterface::PairwiseShapeOverlapHelper(const FConstPhysicsObjectHandle ObjectA,const FTransform & InTransformA,const FConstPhysicsObjectHandle ObjectB,const FTransform & InTransformB,bool bTraceComplex,bool bComputeMTD,const FVector & Tolerance,const TFunction<bool (const FShapeOverlapData &,const FShapeOverlapData &,const FMTDInfo &)> & Lambda)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398284)

Комментарий исходника

```
For every pair of shapes that overlap, allows the caller to perform some computation. If additional pairs of shapes need to be examined, the input TFunction should return true.
```

<a id="sym-1411154"></a>

## FClosestPhysicsObjectResult::operator bool

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicsObjectInterface.h, строка 30 · function

```
FClosestPhysicsObjectResult::operator bool() const
```

Возвращает результат IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 30–33

```
32 Возвращает IsValid()
```

<a id="sym-1411155"></a>

## FClosestPhysicsObjectResult::IsValid

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicsObjectInterface.h, строка 34 · function

```
bool FClosestPhysicsObjectResult::IsValid() const
```

Результат определяет оператор != для левого операнда PhysicsObject и правого операнда nullptr.

AST · строки 34–37

```
36 Возвращает PhysicsObject != nullptr
```

<a id="sym-1411156"></a>

## FClosestPhysicsObjectResult::HitName

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicsObjectInterface.h, строка 39 · prototype

```
FName FClosestPhysicsObjectResult::HitName() const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398290)

<a id="sym-1411157"></a>

## Chaos::FReadPhysicsObjectInterface::GetRootObject

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicsObjectInterface.h, строка 57 · prototype

```
FPhysicsObjectHandle Chaos::FReadPhysicsObjectInterface::GetRootObject(const FConstPhysicsObjectHandle Object)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398291)

<a id="sym-1411158"></a>

## Chaos::FReadPhysicsObjectInterface::HasChildren

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicsObjectInterface.h, строка 58 · prototype

```
bool Chaos::FReadPhysicsObjectInterface::HasChildren(const FConstPhysicsObjectHandle Object)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398292)

<a id="sym-1411159"></a>

## Chaos::FReadPhysicsObjectInterface::GetUserDefinedEntity

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicsObjectInterface.h, строка 59 · prototype

```
FChaosUserDefinedEntity * Chaos::FReadPhysicsObjectInterface::GetUserDefinedEntity(const FConstPhysicsObjectHandle Object)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398293)

<a id="sym-1411160"></a>

## Chaos::FReadPhysicsObjectInterface::GetClusterHierarchyLevel

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicsObjectInterface.h, строка 60 · prototype

```
int32 Chaos::FReadPhysicsObjectInterface::GetClusterHierarchyLevel(const FConstPhysicsObjectHandle Object)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398294)

<a id="sym-1411161"></a>

## Chaos::FReadPhysicsObjectInterface::GetTransform

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicsObjectInterface.h, строка 62 · prototype

```
FTransform Chaos::FReadPhysicsObjectInterface::GetTransform(const FConstPhysicsObjectHandle Object)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398295)

<a id="sym-1411162"></a>

## Chaos::FReadPhysicsObjectInterface::GetX

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicsObjectInterface.h, строка 63 · prototype

```
FVector Chaos::FReadPhysicsObjectInterface::GetX(const FConstPhysicsObjectHandle Object)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398296)

<a id="sym-1411163"></a>

## Chaos::FReadPhysicsObjectInterface::GetCoM

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicsObjectInterface.h, строка 64 · prototype

```
FVector Chaos::FReadPhysicsObjectInterface::GetCoM(const FConstPhysicsObjectHandle Object)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398297)

<a id="sym-1411164"></a>

## Chaos::FReadPhysicsObjectInterface::GetWorldCoM

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicsObjectInterface.h, строка 65 · prototype

```
FVector Chaos::FReadPhysicsObjectInterface::GetWorldCoM(const FConstPhysicsObjectHandle Object)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398298)

<a id="sym-1411165"></a>

## Chaos::FReadPhysicsObjectInterface::GetR

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicsObjectInterface.h, строка 66 · prototype

```
FQuat Chaos::FReadPhysicsObjectInterface::GetR(const FConstPhysicsObjectHandle Object)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398299)

<a id="sym-1411166"></a>

## Chaos::FReadPhysicsObjectInterface::GetV

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicsObjectInterface.h, строка 67 · prototype

```
FVector Chaos::FReadPhysicsObjectInterface::GetV(const FConstPhysicsObjectHandle Object)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398300)

<a id="sym-1411167"></a>

## Chaos::FReadPhysicsObjectInterface::GetVAtPoint

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicsObjectInterface.h, строка 68 · prototype

```
FVector Chaos::FReadPhysicsObjectInterface::GetVAtPoint(const FConstPhysicsObjectHandle Object,const FVector & Point)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398301)

<a id="sym-1411168"></a>

## Chaos::FReadPhysicsObjectInterface::GetW

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicsObjectInterface.h, строка 69 · prototype

```
FVector Chaos::FReadPhysicsObjectInterface::GetW(const FConstPhysicsObjectHandle Object)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398302)

<a id="sym-1411169"></a>

## Chaos::FReadPhysicsObjectInterface::GetSpatialIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicsObjectInterface.h, строка 70 · prototype

```
FSpatialAccelerationIdx Chaos::FReadPhysicsObjectInterface::GetSpatialIndex(const FConstPhysicsObjectHandle Object)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398303)

<a id="sym-1411170"></a>

## Chaos::FReadPhysicsObjectInterface::GetParticle

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicsObjectInterface.h, строка 72 · prototype

```
TThreadParticle<Id> * Chaos::FReadPhysicsObjectInterface::GetParticle(const FConstPhysicsObjectHandle Object)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398304)

<a id="sym-1411171"></a>

## Chaos::FReadPhysicsObjectInterface::GetKinematicParticle

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicsObjectInterface.h, строка 73 · prototype

```
TThreadKinematicParticle<Id> * Chaos::FReadPhysicsObjectInterface::GetKinematicParticle(const FConstPhysicsObjectHandle Object)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398305)

<a id="sym-1411172"></a>

## Chaos::FReadPhysicsObjectInterface::GetRigidParticle

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicsObjectInterface.h, строка 74 · prototype

```
TThreadRigidParticle<Id> * Chaos::FReadPhysicsObjectInterface::GetRigidParticle(const FConstPhysicsObjectHandle Object)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398306)

<a id="sym-1411173"></a>

## Chaos::FReadPhysicsObjectInterface::GetAllParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicsObjectInterface.h, строка 75 · prototype

```
TArray<TThreadParticle<Id> * > Chaos::FReadPhysicsObjectInterface::GetAllParticles(TArrayView<const FConstPhysicsObjectHandle> InObjects)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398307)

<a id="sym-1411174"></a>

## Chaos::FReadPhysicsObjectInterface::GetAllRigidParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicsObjectInterface.h, строка 76 · prototype

```
TArray<TThreadRigidParticle<Id> * > Chaos::FReadPhysicsObjectInterface::GetAllRigidParticles(TArrayView<const FConstPhysicsObjectHandle> InObjects,bool bIncludeNulls=false)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398308)

<a id="sym-1411175"></a>

## Chaos::FReadPhysicsObjectInterface::GetAllShapes

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicsObjectInterface.h, строка 79 · prototype

```
TArray<FPerShapeData * > Chaos::FReadPhysicsObjectInterface::GetAllShapes(TArrayView<const FConstPhysicsObjectHandle> InObjects)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398309)

<a id="sym-1411176"></a>

## Chaos::FReadPhysicsObjectInterface::GetAllThreadShapes

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicsObjectInterface.h, строка 81 · prototype

```
TArray<TThreadShapeInstance<Id> * > Chaos::FReadPhysicsObjectInterface::GetAllThreadShapes(TArrayView<const FConstPhysicsObjectHandle> InObjects)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398310)

<a id="sym-1411177"></a>

## Chaos::FReadPhysicsObjectInterface::GetGeometry

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicsObjectInterface.h, строка 82 · prototype

```
FImplicitObjectRef Chaos::FReadPhysicsObjectInterface::GetGeometry(const FConstPhysicsObjectHandle Handle)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398311)

<a id="sym-1411178"></a>

## Chaos::FReadPhysicsObjectInterface::VisitEveryShape

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicsObjectInterface.h, строка 85 · prototype

```
void Chaos::FReadPhysicsObjectInterface::VisitEveryShape(TArrayView<const FConstPhysicsObjectHandle> InObjects,TFunctionRef<bool (const FConstPhysicsObjectHandle,TThreadShapeInstance<Id> *)> Lambda)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398312)

Комментарий исходника

```
Returns true if a shape is found and we can stop iterating.
```

<a id="sym-1411179"></a>

## Chaos::FReadPhysicsObjectInterface::AreAllValid

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicsObjectInterface.h, строка 87 · prototype

```
bool Chaos::FReadPhysicsObjectInterface::AreAllValid(TArrayView<const FConstPhysicsObjectHandle> InObjects)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398313)

<a id="sym-1411180"></a>

## Chaos::FReadPhysicsObjectInterface::AreAllKinematic

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicsObjectInterface.h, строка 88 · prototype

```
bool Chaos::FReadPhysicsObjectInterface::AreAllKinematic(TArrayView<const FConstPhysicsObjectHandle> InObjects)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398314)

<a id="sym-1411181"></a>

## Chaos::FReadPhysicsObjectInterface::AreAllSleeping

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicsObjectInterface.h, строка 89 · prototype

```
bool Chaos::FReadPhysicsObjectInterface::AreAllSleeping(TArrayView<const FConstPhysicsObjectHandle> InObjects)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398315)

<a id="sym-1411182"></a>

## Chaos::FReadPhysicsObjectInterface::AreAllRigidBody

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicsObjectInterface.h, строка 90 · prototype

```
bool Chaos::FReadPhysicsObjectInterface::AreAllRigidBody(TArrayView<const FConstPhysicsObjectHandle> InObjects)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398316)

<a id="sym-1411183"></a>

## Chaos::FReadPhysicsObjectInterface::AreAllDynamic

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicsObjectInterface.h, строка 91 · prototype

```
bool Chaos::FReadPhysicsObjectInterface::AreAllDynamic(TArrayView<const FConstPhysicsObjectHandle> InObjects)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398317)

<a id="sym-1411184"></a>

## Chaos::FReadPhysicsObjectInterface::AreAllDynamicOrSleeping

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicsObjectInterface.h, строка 92 · prototype

```
bool Chaos::FReadPhysicsObjectInterface::AreAllDynamicOrSleeping(TArrayView<const FConstPhysicsObjectHandle> InObjects)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398318)

<a id="sym-1411185"></a>

## Chaos::FReadPhysicsObjectInterface::AreAllDisabled

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicsObjectInterface.h, строка 93 · prototype

```
bool Chaos::FReadPhysicsObjectInterface::AreAllDisabled(TArrayView<const FConstPhysicsObjectHandle> InObjects)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398319)

<a id="sym-1411186"></a>

## Chaos::FReadPhysicsObjectInterface::AreAllShapesQueryEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicsObjectInterface.h, строка 94 · prototype

```
bool Chaos::FReadPhysicsObjectInterface::AreAllShapesQueryEnabled(TArrayView<const FConstPhysicsObjectHandle> InObjects)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398320)

<a id="sym-1411187"></a>

## Chaos::FReadPhysicsObjectInterface::GetMass

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicsObjectInterface.h, строка 95 · prototype

```
float Chaos::FReadPhysicsObjectInterface::GetMass(TArrayView<const FConstPhysicsObjectHandle> InObjects)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398321)

<a id="sym-1411188"></a>

## Chaos::FReadPhysicsObjectInterface::GetBounds

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicsObjectInterface.h, строка 96 · prototype

```
FBox Chaos::FReadPhysicsObjectInterface::GetBounds(TArrayView<const FConstPhysicsObjectHandle> InObjects)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398322)

<a id="sym-1411189"></a>

## Chaos::FReadPhysicsObjectInterface::GetWorldBounds

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicsObjectInterface.h, строка 97 · prototype

```
FBox Chaos::FReadPhysicsObjectInterface::GetWorldBounds(TArrayView<const FConstPhysicsObjectHandle> InObjects)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398323)

<a id="sym-1411190"></a>

## Chaos::FReadPhysicsObjectInterface::GetClosestPhysicsBodyFromLocation

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicsObjectInterface.h, строка 98 · prototype

```
FClosestPhysicsObjectResult Chaos::FReadPhysicsObjectInterface::GetClosestPhysicsBodyFromLocation(TArrayView<const FConstPhysicsObjectHandle> InObjects,const FVector & WorldLocation)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398324)

<a id="sym-1411191"></a>

## Chaos::FReadPhysicsObjectInterface::CreateAccelerationStructureHandle

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicsObjectInterface.h, строка 99 · prototype

```
FAccelerationStructureHandle Chaos::FReadPhysicsObjectInterface::CreateAccelerationStructureHandle(const FConstPhysicsObjectHandle Handle)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398325)

<a id="sym-1411192"></a>

## Chaos::FReadPhysicsObjectInterface::FReadPhysicsObjectInterface

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicsObjectInterface.h, строка 103 · prototype

```
Chaos::FReadPhysicsObjectInterface::FReadPhysicsObjectInterface()
```

Явное объявление · строки 103–103

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1411193"></a>

## Chaos::FWritePhysicsObjectInterface::SetUserDefinedEntity

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicsObjectInterface.h, строка 116 · prototype

```
void Chaos::FWritePhysicsObjectInterface::SetUserDefinedEntity(TArrayView<const FPhysicsObjectHandle> InObjects,FChaosUserDefinedEntity * UserDefinedEntity)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398326)

<a id="sym-1411194"></a>

## Chaos::FWritePhysicsObjectInterface::PutToSleep

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicsObjectInterface.h, строка 117 · prototype

```
void Chaos::FWritePhysicsObjectInterface::PutToSleep(TArrayView<const FPhysicsObjectHandle> InObjects)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398327)

<a id="sym-1411195"></a>

## Chaos::FWritePhysicsObjectInterface::WakeUp

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicsObjectInterface.h, строка 118 · prototype

```
void Chaos::FWritePhysicsObjectInterface::WakeUp(TArrayView<const FPhysicsObjectHandle> InObjects)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398328)

<a id="sym-1411196"></a>

## Chaos::FWritePhysicsObjectInterface::ForceKinematic

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicsObjectInterface.h, строка 119 · prototype

```
void Chaos::FWritePhysicsObjectInterface::ForceKinematic(TArrayView<const FPhysicsObjectHandle> InObjects)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398329)

<a id="sym-1411197"></a>

## Chaos::FWritePhysicsObjectInterface::AddForce

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicsObjectInterface.h, строка 120 · prototype

```
void Chaos::FWritePhysicsObjectInterface::AddForce(TArrayView<const FPhysicsObjectHandle> InObjects,const FVector & Force,bool bInvalidate)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398330)

<a id="sym-1411198"></a>

## Chaos::FWritePhysicsObjectInterface::AddTorque

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicsObjectInterface.h, строка 122 · prototype

```
void Chaos::FWritePhysicsObjectInterface::AddTorque(TArrayView<const FPhysicsObjectHandle> InObjects,const FVector & Torque,bool bInvalidate)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398332)

<a id="sym-1411199"></a>

## Chaos::FWritePhysicsObjectInterface::AddTorque

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicsObjectInterface.h, строка 123 · prototype

```
void Chaos::FWritePhysicsObjectInterface::AddTorque(TArrayView<const FPhysicsObjectHandle> InObjects,const FVector & Torque,bool bInvalidate,bool bAccelChange=false)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398333)

<a id="sym-1411200"></a>

## Chaos::FWritePhysicsObjectInterface::SetLinearImpulseVelocity

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicsObjectInterface.h, строка 124 · prototype

```
void Chaos::FWritePhysicsObjectInterface::SetLinearImpulseVelocity(TArrayView<const FPhysicsObjectHandle> InObjects,const FVector & Impulse,bool bVelChange)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398339)

<a id="sym-1411201"></a>

## Chaos::FWritePhysicsObjectInterface::SetLinearVelocity

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicsObjectInterface.h, строка 125 · prototype

```
void Chaos::FWritePhysicsObjectInterface::SetLinearVelocity(TArrayView<const FPhysicsObjectHandle> InObjects,const FVector & InVelocity,bool bAddToCurrent=false)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398335)

<a id="sym-1411202"></a>

## Chaos::FWritePhysicsObjectInterface::SetAngularVelocityInRadians

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicsObjectInterface.h, строка 126 · prototype

```
void Chaos::FWritePhysicsObjectInterface::SetAngularVelocityInRadians(TArrayView<const FPhysicsObjectHandle> InObjects,const FVector & InAngularVelocity,bool bAddToCurrent=false)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398337)

<a id="sym-1411203"></a>

## Chaos::FWritePhysicsObjectInterface::AddRadialImpulse

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicsObjectInterface.h, строка 129 · prototype

```
void Chaos::FWritePhysicsObjectInterface::AddRadialImpulse(TArrayView<const FPhysicsObjectHandle> InObjects,FVector Origin,float Radius,float Strength,enum ERadialImpulseFalloff Falloff,bool bApplyStrain,bool bInvalidate,bool bVelChange=false)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398341)

<a id="sym-1411204"></a>

## Chaos::FWritePhysicsObjectInterface::AddRadialImpulse

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicsObjectInterface.h, строка 131 · prototype

```
void Chaos::FWritePhysicsObjectInterface::AddRadialImpulse(TArrayView<const FPhysicsObjectHandle> InObjects,FVector Origin,float Radius,float Strength,enum ERadialImpulseFalloff Falloff,bool bApplyStrain,float Strain,bool bInvalidate,bool bVelChange=false,float MinValue=0.f,float MaxValue=1.f)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398342)

<a id="sym-1411205"></a>

## Chaos::FWritePhysicsObjectInterface::SetLinearEtherDrag

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicsObjectInterface.h, строка 132 · prototype

```
void Chaos::FWritePhysicsObjectInterface::SetLinearEtherDrag(TArrayView<const FPhysicsObjectHandle> InObjects,float InLinearDrag)
```

Реализация для этой записи пока не установлена.

<a id="sym-1411206"></a>

## Chaos::FWritePhysicsObjectInterface::SetAngularEtherDrag

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicsObjectInterface.h, строка 133 · prototype

```
void Chaos::FWritePhysicsObjectInterface::SetAngularEtherDrag(TArrayView<const FPhysicsObjectHandle> InObjects,float InAngularDrag)
```

Реализация для этой записи пока не установлена.

<a id="sym-1411207"></a>

## Chaos::FWritePhysicsObjectInterface::UpdateShapeCollisionFlags

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicsObjectInterface.h, строка 135 · prototype

```
void Chaos::FWritePhysicsObjectInterface::UpdateShapeCollisionFlags(TArrayView<const FPhysicsObjectHandle> InObjects,bool bSimCollision,bool bQueryCollision)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398348)

<a id="sym-1411208"></a>

## Chaos::FWritePhysicsObjectInterface::UpdateShapeFilterData

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicsObjectInterface.h, строка 137 · prototype

```
void Chaos::FWritePhysicsObjectInterface::UpdateShapeFilterData(TArrayView<const FPhysicsObjectHandle> InObjects,const FCollisionFilterData & QueryData,const FCollisionFilterData & SimData)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398349)

<a id="sym-1411209"></a>

## Chaos::FWritePhysicsObjectInterface::UpdateCombinedShapeFilterData

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicsObjectInterface.h, строка 138 · prototype

```
void Chaos::FWritePhysicsObjectInterface::UpdateCombinedShapeFilterData(TArrayView<const FPhysicsObjectHandle> InObjects,const Chaos::Filter::FCombinedShapeFilterData & CombinedShapeFilter)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398350)

<a id="sym-1411210"></a>

## Chaos::FWritePhysicsObjectInterface::AddToSpatialAcceleration

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicsObjectInterface.h, строка 141 · function

```
void Chaos::FWritePhysicsObjectInterface::AddToSpatialAcceleration(TArrayView<const FPhysicsObjectHandle> InObjects,ISpatialAcceleration<TPayloadType,T,d> * SpatialAcceleration)
```

AST · строки 141–155

```
143 Если (!SpatialAcceleration)
145   Завершает вызов без значения
148 Перебор — for (const FConstPhysicsObjectHandle Handle : InObjects)
150   Объявляет — const FBox WorldBounds = this->GetWorldBounds({ &Handle, 1 });
151   Объявляет — const FAABB3 ChaosWorldBounds{ WorldBounds.Min, WorldBounds.Max };
152   Объявляет — FAccelerationStructureHandle AccelerationHandle = this->CreateAccelerationStructureHandle(Handle);
153   Вызывает SpatialAcceleration->UpdateElementIn(AccelerationHandle, ChaosWorldBounds, true, this->GetSpatialIndex(Handle))
```

<a id="sym-1411211"></a>

## Chaos::FWritePhysicsObjectInterface::RemoveFromSpatialAcceleration

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicsObjectInterface.h, строка 158 · function

```
void Chaos::FWritePhysicsObjectInterface::RemoveFromSpatialAcceleration(TArrayView<const FPhysicsObjectHandle> InObjects,ISpatialAcceleration<TPayloadType,T,d> * SpatialAcceleration)
```

AST · строки 158–170

```
160 Если (!SpatialAcceleration)
162   Завершает вызов без значения
165 Перебор — for (const FConstPhysicsObjectHandle Handle : InObjects)
167   Объявляет — FAccelerationStructureHandle AccelerationHandle = this->CreateAccelerationStructureHandle(Handle);
168   Вызывает SpatialAcceleration->RemoveElementFrom(AccelerationHandle, this->GetSpatialIndex(Handle))
```

<a id="sym-1411212"></a>

## Chaos::FWritePhysicsObjectInterface::AddConnectivityEdgesBetween

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicsObjectInterface.h, строка 172 · prototype

```
void Chaos::FWritePhysicsObjectInterface::AddConnectivityEdgesBetween(TArrayView<const FPhysicsObjectHandle> FromObjects,TArrayView<const FPhysicsObjectHandle> ToObjects,const FClusterCreationParameters & Parameters)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398351)

<a id="sym-1411213"></a>

## Chaos::FWritePhysicsObjectInterface::FWritePhysicsObjectInterface

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicsObjectInterface.h, строка 176 · prototype

```
Chaos::FWritePhysicsObjectInterface::FWritePhysicsObjectInterface()
```

Явное объявление · строки 176–176

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1411214"></a>

## Chaos::FPhysicsObjectInterface::SetName

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicsObjectInterface.h, строка 191 · prototype

```
void Chaos::FPhysicsObjectInterface::SetName(const FPhysicsObjectHandle Object,const FName & InName)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398353)

<a id="sym-1411215"></a>

## Chaos::FPhysicsObjectInterface::GetName

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicsObjectInterface.h, строка 192 · prototype

```
FName Chaos::FPhysicsObjectInterface::GetName(const FConstPhysicsObjectHandle Object)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398354)

<a id="sym-1411216"></a>

## Chaos::FPhysicsObjectInterface::GetDebugName

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicsObjectInterface.h, строка 196 · prototype

```
const FString & Chaos::FPhysicsObjectInterface::GetDebugName(const FConstPhysicsObjectHandle Object)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398355)

Комментарий исходника

```
Returns the debug name of the underlying particle
```

<a id="sym-1411217"></a>

## Chaos::FPhysicsObjectInterface::SetId

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicsObjectInterface.h, строка 198 · prototype

```
void Chaos::FPhysicsObjectInterface::SetId(const FPhysicsObjectHandle Object,int32 InId)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398356)

<a id="sym-1411218"></a>

## Chaos::FPhysicsObjectInterface::GetId

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicsObjectInterface.h, строка 199 · prototype

```
int32 Chaos::FPhysicsObjectInterface::GetId(const FConstPhysicsObjectHandle Object)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398357)

<a id="sym-1411219"></a>

## Chaos::FPhysicsObjectInterface::GetSolver

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicsObjectInterface.h, строка 201 · prototype

```
FPBDRigidsSolver * Chaos::FPhysicsObjectInterface::GetSolver(TArrayView<const FConstPhysicsObjectHandle> InObjects)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398358)

<a id="sym-1411220"></a>

## Chaos::FPhysicsObjectInterface::GetSolver

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicsObjectInterface.h, строка 202 · prototype

```
FPBDRigidsSolver * Chaos::FPhysicsObjectInterface::GetSolver(const FConstPhysicsObjectHandle InObject)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398359)

<a id="sym-1411221"></a>

## Chaos::FPhysicsObjectInterface::GetProxy

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicsObjectInterface.h, строка 203 · prototype

```
IPhysicsProxyBase * Chaos::FPhysicsObjectInterface::GetProxy(TArrayView<const FConstPhysicsObjectHandle> InObjects)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398360)

<a id="sym-1411222"></a>

## Chaos::FPhysicsObjectInterface::CreateReadInterface

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicsObjectInterface.h, строка 208 · function

```
FReadPhysicsObjectInterface<Id> Chaos::FPhysicsObjectInterface::CreateReadInterface()
```

AST · строки 208–208

```
208 Возвращает FReadPhysicsObjectInterface<Id>{}
```

<a id="sym-1411223"></a>

## Chaos::FPhysicsObjectInterface::CreateWriteInterface

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicsObjectInterface.h, строка 212 · function

```
FWritePhysicsObjectInterface<Id> Chaos::FPhysicsObjectInterface::CreateWriteInterface()
```

AST · строки 212–212

```
212 Возвращает FWritePhysicsObjectInterface<Id>{}
```

<a id="sym-1411224"></a>

## Chaos::FPhysicsObjectInternalInterface::GetRead

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicsObjectInternalInterface.h, строка 12 · prototype

```
FReadPhysicsObjectInterface_Internal Chaos::FPhysicsObjectInternalInterface::GetRead()
```

[Разбор связанной реализации](symbols-1399.md#sym-1398378)

<a id="sym-1411225"></a>

## Chaos::FPhysicsObjectInternalInterface::GetWrite

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicsObjectInternalInterface.h, строка 13 · prototype

```
FWritePhysicsObjectInterface_Internal Chaos::FPhysicsObjectInternalInterface::GetWrite()
```

[Разбор связанной реализации](symbols-1399.md#sym-1398379)

<a id="sym-1411226"></a>

## Chaos::FPhysicsProxyHandle::FPhysicsProxyHandle

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicsProxyHandle.h, строка 15 · prototype

```
Chaos::FPhysicsProxyHandle::FPhysicsProxyHandle()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1411227"></a>

## Chaos::FPhysicsProxyHandle::FPhysicsProxyHandle

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicsProxyHandle.h, строка 16 · prototype

```
Chaos::FPhysicsProxyHandle::FPhysicsProxyHandle(const FPhysicsProxyHandle &)
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1411228"></a>

## Chaos::FPhysicsProxyHandle::operator =

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicsProxyHandle.h, строка 17 · prototype

```
FPhysicsProxyHandle & Chaos::FPhysicsProxyHandle::operator =(const FPhysicsProxyHandle & Other)
```

Явное объявление · строки 17–17

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1411229"></a>

## Chaos::FPhysicsProxyHandle::FPhysicsProxyHandle

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicsProxyHandle.h, строка 18 · prototype

```
Chaos::FPhysicsProxyHandle::FPhysicsProxyHandle(FPhysicsProxyHandle &&)
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1411230"></a>

## Chaos::FPhysicsProxyHandle::operator =

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicsProxyHandle.h, строка 19 · prototype

```
FPhysicsProxyHandle & Chaos::FPhysicsProxyHandle::operator =(FPhysicsProxyHandle && Other)
```

Явное объявление · строки 19–19

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1411231"></a>

## Chaos::FPhysicsProxyHandle::~FPhysicsProxyHandle

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicsProxyHandle.h, строка 20 · prototype

```
Chaos::FPhysicsProxyHandle::~FPhysicsProxyHandle()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1411232"></a>

## Chaos::FPhysicsProxyHandle::FPhysicsProxyHandle

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicsProxyHandle.h, строка 22 · function

```
Chaos::FPhysicsProxyHandle::FPhysicsProxyHandle(IPhysicsProxyBase * InProxy)
```

Передаёт управление Set с аргументами InProxy. Сам вызов записан как отдельная инструкция.

AST · строки 22–25

```
24 Вызывает Set(InProxy)
```

<a id="sym-1411233"></a>

## Chaos::FPhysicsProxyHandle::operator ==

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicsProxyHandle.h, строка 26 · function

```
bool Chaos::FPhysicsProxyHandle::operator ==(const FPhysicsProxyHandle & RHS) const
```

AST · строки 26–29

```
28 Возвращает Proxy == RHS.Proxy && Timestamp == RHS.Timestamp
```

<a id="sym-1411234"></a>

## Chaos::FPhysicsProxyHandle::operator !=

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicsProxyHandle.h, строка 30 · function

```
bool Chaos::FPhysicsProxyHandle::operator !=(const FPhysicsProxyHandle & RHS) const
```

AST · строки 30–33

```
32 Возвращает !(*this == RHS)
```

<a id="sym-1411235"></a>

## Chaos::FPhysicsProxyHandle::Set

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicsProxyHandle.h, строка 36 · function

```
void Chaos::FPhysicsProxyHandle::Set(IPhysicsProxyBase * InProxy)
```

AST · строки 36–47

```
38 Если (InProxy != nullptr)
40   Записывает в Proxy значение InProxy
41   Записывает в Timestamp значение InProxy->GetSyncTimestamp()
43 Иначе
45   Вызывает Reset()
```

<a id="sym-1411236"></a>

## Chaos::FPhysicsProxyHandle::Set

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicsProxyHandle.h, строка 50 · prototype

```
void Chaos::FPhysicsProxyHandle::Set(FGeometryParticleHandle & ParticleHandle)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398380)

Комментарий исходника

```
Sets this handle to point to the physics proxy corresponding to a particle handle
```

<a id="sym-1411237"></a>

## Chaos::FPhysicsProxyHandle::Reset

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicsProxyHandle.h, строка 53 · function

```
void Chaos::FPhysicsProxyHandle::Reset()
```

AST · строки 53–57

```
55 Записывает в Proxy значение nullptr
56 Вызывает Timestamp.Reset()
```

<a id="sym-1411238"></a>

## Chaos::FPhysicsProxyHandle::IsValid

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicsProxyHandle.h, строка 60 · function

```
bool Chaos::FPhysicsProxyHandle::IsValid() const
```

AST · строки 60–64

```
63 Возвращает (Timestamp.IsValid() && !Timestamp->bDeleted && Proxy && Proxy->GetSyncTimestamp() == Timestamp)
```

<a id="sym-1411239"></a>

## Chaos::FPhysicsProxyHandle::Get

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicsProxyHandle.h, строка 67 · function

```
IPhysicsProxyBase * Chaos::FPhysicsProxyHandle::Get() const
```

AST · строки 67–70

```
69 Возвращает IsValid() ? Proxy : nullptr
```

<a id="sym-1411240"></a>

## Chaos::FPhysicsProxyHandle::GetUnsafe

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicsProxyHandle.h, строка 73 · function

```
IPhysicsProxyBase * Chaos::FPhysicsProxyHandle::GetUnsafe() const
```

AST · строки 73–76

```
75 Возвращает Proxy
```

<a id="sym-1411241"></a>

## Chaos::FPhysicsProxyHandle::IsStale

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicsProxyHandle.h, строка 79 · function

```
bool Chaos::FPhysicsProxyHandle::IsStale() const
```

AST · строки 79–82

```
81 Возвращает (Proxy != nullptr) && (Timestamp.IsValid() && Timestamp->bDeleted)
```

<a id="sym-1411242"></a>

## Chaos::Private::TPullPhysicsStateDispatchHelper::Apply

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicsSolverBaseImpl.h, строка 35 · function

```
void Chaos::Private::TPullPhysicsStateDispatchHelper::Apply(TDispatcher & Dispatcher,TProxy * Proxy)
```

AST · строки 35–41

```
37 Если (std::is_invocable_v<TDispatcher, TProxy*>)
39   Вызывает Dispatcher(Proxy)
```

<a id="sym-1411243"></a>

## Chaos::FPhysicsSolverBase::PullPhysicsStateForEachDirtyProxy_External

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicsSolverBaseImpl.h, строка 46 · function

```
void Chaos::FPhysicsSolverBase::PullPhysicsStateForEachDirtyProxy_External(TDispatcher & Dispatcher)
```

AST с фрагментами · строки 46–227

```
48 Объявляет — using namespace Chaos;
50 Объявляет — FPullPhysicsData* LatestData = nullptr;
51 Если (IsUsingAsyncResults() && UseAsyncInterpolation)
53   Вызывает SCOPE_CYCLE_COUNTER(STAT_AsyncInterpolateResults)
55   Объявляет — const FReal ResultsTime = GetPhysicsResultsTime_External();
63   Объявляет — TArray<const FChaosInterpolationResults*> ResultsPerChannel;
66   Вызывает SCOPE_CYCLE_COUNTER(STAT_AsyncPullResults)
67   Записывает в ResultsPerChannel значение PullResultsManager->PullAsyncPhysicsResults_External(ResultsTime)
70   Цикл — for (int32 ChannelIdx = 0; ChannelIdx < ResultsPerChannel.Num(); ++ChannelIdx)
72     Объявляет — const FChaosInterpolationResults& Results = *ResultsPerChannel[ChannelIdx];
73     Записывает в LatestData значение Results.Next
75     Объявляет — const int32 SolverTimestamp = Results.Next ? Results.Next->SolverTimestamp : INDEX_NONE;
79     Вызывает SCOPE_CYCLE_COUNTER(STAT_ProcessSingleProxy)
80     Перебор — for (const FChaosRigidInterpolationData& RigidInterp : Results.RigidInterpolations)
82       Если (FSingleParticlePhysicsProxy* Proxy = RigidInterp.Prev.GetProxy())
84         Объявляет — const FDirtyRigidParticleReplicationErrorData* ErrorData = LatestData->DirtyRigidErrors.Find(Proxy);
85         Если (Proxy->PullFromPhysicsState(RigidInterp.Prev, SolverTimestamp, &RigidInterp.Next, &Results.Alpha, ErrorData, GetAsyncDeltaTime()))
87           Вызывает Private::TPullPhysicsStateDispatchHelper<TDispatcher>::Apply(Dispatcher, Proxy)
89         Вызывает LatestData->DirtyRigidErrors.Remove(Proxy)
96     Вызывает SCOPE_CYCLE_COUNTER(STAT_ProcessGCProxy)
97     Перебор — for (const FChaosGeometryCollectionInterpolationData& GCInterp : Results.GeometryCollectionInterpolations)
99       Если (FGeometryCollectionPhysicsProxy* Proxy = GCInterp.Prev.GetProxy())
101         Объявляет — const FDirtyRigidParticleReplicationErrorData* ErrorData = LatestData->DirtyRigidErrors.Find(Proxy);
102         Если (Proxy->PullFromPhysicsState(GCInterp.Prev, SolverTimestamp, &GCInterp.Next, &Results.Alpha, ErrorData, GetAsyncDeltaTime()))
104           Вызывает Private::TPullPhysicsStateDispatchHelper<TDispatcher>::Apply(Dispatcher, Proxy)
106         Вызывает LatestData->DirtyRigidErrors.Remove(Proxy)
113     Вызывает SCOPE_CYCLE_COUNTER(STAT_ProcessClusterUnionProxy)
114     Перебор — for(const FChaosClusterUnionInterpolationData& ClusterInterp : Results.ClusterUnionInterpolations)
116       Если (FClusterUnionPhysicsProxy* Proxy = ClusterInterp.Prev.GetProxy())
118         Объявляет — const FDirtyRigidParticleReplicationErrorData* ErrorData = LatestData->DirtyRigidErrors.Find(Proxy);
119         Если (Proxy->PullFromPhysicsState(ClusterInterp.Prev, SolverTimestamp, &ClusterInterp.Next, &Results.Alpha, ErrorData, GetAsyncDeltaTime()))
121           Вызывает Private::TPullPhysicsStateDispatchHelper<TDispatcher>::Apply(Dispatcher, Proxy)
123         Вызывает LatestData->DirtyRigidErrors.Remove(Proxy)
129 Иначе
131   Вызывает SCOPE_CYCLE_COUNTER(STAT_SyncPullResults)
137   Объявляет — const FChaosInterpolationResults& Results = PullResultsManager->PullSyncPhysicsResults_External();
138   Записывает в LatestData значение Results.Next
140   Объявляет — const int32 SolverTimestamp = Results.Next ? Results.Next->SolverTimestamp : INDEX_NONE;
144   Вызывает SCOPE_CYCLE_COUNTER(STAT_ProcessSingleProxy)
145   Перебор — for(const FChaosRigidInterpolationData& RigidInterp : Results.RigidInterpolations)
147     Если (FSingleParticlePhysicsProxy* Proxy = RigidInterp.Prev.GetProxy())
149       Если (Proxy->PullFromPhysicsState(RigidInterp.Next, SolverTimestamp))
151         Вызывает Private::TPullPhysicsStateDispatchHelper<TDispatcher>::Apply(Dispatcher, Proxy)
159   Вызывает SCOPE_CYCLE_COUNTER(STAT_ProcessGCProxy)
160   Перебор — for(const FChaosGeometryCollectionInterpolationData& GCInterp : Results.GeometryCollectionInterpolations)
162     Если (FGeometryCollectionPhysicsProxy* Proxy = GCInterp.Prev.GetProxy())
164       Если (Proxy->PullFromPhysicsState(GCInterp.Next, SolverTimestamp))
166         Вызывает Private::TPullPhysicsStateDispatchHelper<TDispatcher>::Apply(Dispatcher, Proxy)
174   Вызывает SCOPE_CYCLE_COUNTER(STAT_ProcessClusterUnionProxy)
175   Перебор — for(const FChaosClusterUnionInterpolationData& ClusterInterp : Results.ClusterUnionInterpolations)
177     Если (FClusterUnionPhysicsProxy* Proxy = ClusterInterp.Prev.GetProxy())
179       Если (Proxy->PullFromPhysicsState(ClusterInterp.Prev, SolverTimestamp))
181         Вызывает Private::TPullPhysicsStateDispatchHelper<TDispatcher>::Apply(Dispatcher, Proxy)
189 Если (LatestData)
191   Вызывает SCOPE_CYCLE_COUNTER(STAT_PullConstraints)
192   Объявляет — const int32 SyncTimestamp = LatestData->SolverTimestamp;
202   Перебор — for (const FDirtyJointConstraintData& DirtyData : LatestData->DirtyJointConstraints)
204     Если (auto Proxy = DirtyData.GetProxy())
206       Если (Proxy->PullFromPhysicsState(DirtyData, SyncTimestamp))
208         Вызывает Private::TPullPhysicsStateDispatchHelper<TDispatcher>::Apply(Dispatcher, Proxy)
215   Вызывает LatestData->DirtyJointConstraints.Reset()
217   Перебор — for (const FDirtyCharacterGroundConstraintData& DirtyData : LatestData->DirtyCharacterGroundConstraints)
219     Если (auto Proxy = DirtyData.GetProxy())
222       Вызывает Proxy->PullFromPhysicsState(DirtyData, SyncTimestamp)
225   Вызывает LatestData->DirtyCharacterGroundConstraints.Reset()
```

<a id="sym-1411244"></a>

## Chaos::FPhysicsSolverBase::PullPhysicsStateForEachDirtyProxy_External

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicsSolverBaseImpl.h, строка 231 · function

```
void Chaos::FPhysicsSolverBase::PullPhysicsStateForEachDirtyProxy_External(const RigidLambda & RigidFunc,const ConstraintLambda & ConstraintFunc,const GeometryCollectionLambda & GeometryCollectionFunc)
```

AST · строки 231–251

```
233 Объявляет — struct FDispatcher { void operator()(FSingleParticlePhysicsProxy* Proxy) { RigidFunc(Proxy); } void operator()(FJointConstraintPhysicsProxy* Proxy) { ConstraintFunc(Proxy); } void operator()(FGeometryCollectionPhysicsProxy* Proxy) { GeometryCollectionFunc(Proxy); } } Dispatcher;
250 Вызывает PullPhysicsStateForEachDirtyProxy_External(Dispatcher)
```

<a id="sym-1411245"></a>

## Chaos::FPhysicsSolverBase::PullPhysicsStateForEachDirtyProxy_External::FDispatcher::operator ()

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicsSolverBaseImpl.h, строка 235 · function

```
void Chaos::FPhysicsSolverBase::PullPhysicsStateForEachDirtyProxy_External::FDispatcher::operator ()(FSingleParticlePhysicsProxy * Proxy)
```

Передаёт управление RigidFunc с аргументами Proxy. Сам вызов записан как отдельная инструкция.

AST · строки 235–238

```
237 Вызывает RigidFunc(Proxy)
```

<a id="sym-1411246"></a>

## Chaos::FPhysicsSolverBase::PullPhysicsStateForEachDirtyProxy_External::FDispatcher::operator ()

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicsSolverBaseImpl.h, строка 240 · function

```
void Chaos::FPhysicsSolverBase::PullPhysicsStateForEachDirtyProxy_External::FDispatcher::operator ()(FJointConstraintPhysicsProxy * Proxy)
```

Передаёт управление ConstraintFunc с аргументами Proxy. Сам вызов записан как отдельная инструкция.

AST · строки 240–243

```
242 Вызывает ConstraintFunc(Proxy)
```

<a id="sym-1411247"></a>

## Chaos::FPhysicsSolverBase::PullPhysicsStateForEachDirtyProxy_External::FDispatcher::operator ()

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicsSolverBaseImpl.h, строка 245 · function

```
void Chaos::FPhysicsSolverBase::PullPhysicsStateForEachDirtyProxy_External::FDispatcher::operator ()(FGeometryCollectionPhysicsProxy * Proxy)
```

Передаёт управление GeometryCollectionFunc с аргументами Proxy. Сам вызов записан как отдельная инструкция.

AST · строки 245–248

```
247 Вызывает GeometryCollectionFunc(Proxy)
```

<a id="sym-1411248"></a>

## Chaos::FPhysicsSolverBase::PullPhysicsStateForEachDirtyProxy_External

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicsSolverBaseImpl.h, строка 254 · function

```
void Chaos::FPhysicsSolverBase::PullPhysicsStateForEachDirtyProxy_External(const RigidLambda & RigidFunc,const ConstraintLambda & ConstraintFunc)
```

AST · строки 254–269

```
256 Объявляет — struct FDispatcher { void operator()(FSingleParticlePhysicsProxy* Proxy) { RigidFunc(Proxy); } void operator()(FJointConstraintPhysicsProxy* Proxy) { ConstraintFunc(Proxy); } } Dispatcher;
268 Вызывает PullPhysicsStateForEachDirtyProxy_External(Dispatcher)
```

<a id="sym-1411249"></a>

## Chaos::FPhysicsSolverBase::PullPhysicsStateForEachDirtyProxy_External::FDispatcher::operator ()

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicsSolverBaseImpl.h, строка 258 · function

```
void Chaos::FPhysicsSolverBase::PullPhysicsStateForEachDirtyProxy_External::FDispatcher::operator ()(FSingleParticlePhysicsProxy * Proxy)
```

Передаёт управление RigidFunc с аргументами Proxy. Сам вызов записан как отдельная инструкция.

AST · строки 258–261

```
260 Вызывает RigidFunc(Proxy)
```

<a id="sym-1411250"></a>

## Chaos::FPhysicsSolverBase::PullPhysicsStateForEachDirtyProxy_External::FDispatcher::operator ()

Source/Runtime/Experimental/Chaos/Public/Chaos/PhysicsSolverBaseImpl.h, строка 263 · function

```
void Chaos::FPhysicsSolverBase::PullPhysicsStateForEachDirtyProxy_External::FDispatcher::operator ()(FJointConstraintPhysicsProxy * Proxy)
```

Передаёт управление ConstraintFunc с аргументами Proxy. Сам вызов записан как отдельная инструкция.

AST · строки 263–266

```
265 Вызывает ConstraintFunc(Proxy)
```

<a id="sym-1411251"></a>

## Chaos::TPlane::TPlane

Source/Runtime/Experimental/Chaos/Public/Chaos/Plane.h, строка 19 · function

```
Chaos::TPlane::TPlane()
```

AST · строки 19–19

```
19 Инициализирует — : FImplicitObject(0, ImplicitObjectType::Plane)
19 Пустое тело функции.
```

<a id="sym-1411252"></a>

## Chaos::TPlane::TPlane

Source/Runtime/Experimental/Chaos/Public/Chaos/Plane.h, строка 20 · function

```
Chaos::TPlane::TPlane(const TVector<T,d> & InX,const TVector<T,d> & InNormal)
```

AST · строки 20–24

```
21 Инициализирует — : FImplicitObject(0, ImplicitObjectType::Plane) , MPlaneConcrete(InX, InNormal)
23 Пустое тело функции.
```

<a id="sym-1411253"></a>

## Chaos::TPlane::TPlane

Source/Runtime/Experimental/Chaos/Public/Chaos/Plane.h, строка 25 · function

```
Chaos::TPlane::TPlane(const TPlane<T,d> & Other)
```

AST · строки 25–29

```
26 Инициализирует — : FImplicitObject(0, ImplicitObjectType::Plane) , MPlaneConcrete(Other.MPlaneConcrete)
28 Пустое тело функции.
```

<a id="sym-1411254"></a>

## Chaos::TPlane::TPlane

Source/Runtime/Experimental/Chaos/Public/Chaos/Plane.h, строка 30 · function

```
Chaos::TPlane::TPlane(TPlane<T,d> && Other)
```

AST · строки 30–34

```
31 Инициализирует — : FImplicitObject(0, ImplicitObjectType::Plane) , MPlaneConcrete(MoveTemp(Other.MPlaneConcrete))
33 Пустое тело функции.
```

<a id="sym-1411255"></a>

## Chaos::TPlane::~TPlane

Source/Runtime/Experimental/Chaos/Public/Chaos/Plane.h, строка 35 · prototype

```
Chaos::TPlane::~TPlane()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1411256"></a>

## Chaos::TPlane::StaticType

Source/Runtime/Experimental/Chaos/Public/Chaos/Plane.h, строка 37 · function

```
EImplicitObjectType Chaos::TPlane::StaticType()
```

AST · строки 37–40

```
39 Возвращает ImplicitObjectType::Plane
```

<a id="sym-1411257"></a>

## Chaos::TPlane::GetRadius

Source/Runtime/Experimental/Chaos/Public/Chaos/Plane.h, строка 42 · function

```
FReal Chaos::TPlane::GetRadius() const
```

AST · строки 42–45

```
44 Возвращает 0.0f
```

<a id="sym-1411258"></a>

## Chaos::TPlane::SignedDistance

Source/Runtime/Experimental/Chaos/Public/Chaos/Plane.h, строка 50 · function

```
T Chaos::TPlane::SignedDistance(const TVector<T,d> & x) const
```

Возвращает результат MPlaneConcrete.SignedDistance с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–53

```
52 Возвращает MPlaneConcrete.SignedDistance(x)
```

<a id="sym-1411259"></a>

## Chaos::TPlane::PhiWithNormal

Source/Runtime/Experimental/Chaos/Public/Chaos/Plane.h, строка 58 · function

```
FReal Chaos::TPlane::PhiWithNormal(const FVec3 & x,FVec3 & Normal) const
```

Возвращает результат MPlaneConcrete.PhiWithNormal с аргументами x,Normal. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает MPlaneConcrete.PhiWithNormal(x,Normal)
```

<a id="sym-1411260"></a>

## Chaos::TPlane::FindClosestPoint

Source/Runtime/Experimental/Chaos/Public/Chaos/Plane.h, строка 63 · function

```
TVector<T,d> Chaos::TPlane::FindClosestPoint(const TVector<T,d> & x,const T Thickness=(T)0) const
```

Возвращает результат MPlaneConcrete.FindClosestPoint с аргументами x,Thickness. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–66

```
65 Возвращает MPlaneConcrete.FindClosestPoint(x,Thickness)
```

<a id="sym-1411261"></a>

## Chaos::TPlane::Raycast

Source/Runtime/Experimental/Chaos/Public/Chaos/Plane.h, строка 68 · function

```
bool Chaos::TPlane::Raycast(const FVec3 & StartPoint,const FVec3 & Dir,const FReal Length,const FReal Thickness,FReal & OutTime,FVec3 & OutPosition,FVec3 & OutNormal,int32 & OutFaceIndex) const
```

Возвращает результат MPlaneConcrete.Raycast с аргументами StartPoint,Dir,Length,Thickness,OutTime,OutPosition,OutNormal,OutFaceIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–71

```
70 Возвращает MPlaneConcrete.Raycast(StartPoint,Dir,Length,Thickness,OutTime,OutPosition,OutNormal,OutFaceIndex)
```

<a id="sym-1411262"></a>

## Chaos::TPlane::FindClosestIntersectionImp

Source/Runtime/Experimental/Chaos/Public/Chaos/Plane.h, строка 73 · function

```
Pair<FVec3,bool> Chaos::TPlane::FindClosestIntersectionImp(const FVec3 & StartPoint,const FVec3 & EndPoint,const FReal Thickness) const
```

Возвращает результат MPlaneConcrete.FindClosestIntersection с аргументами StartPoint,EndPoint,Thickness. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–76

```
75 Возвращает MPlaneConcrete.FindClosestIntersection(StartPoint,EndPoint,Thickness)
```

<a id="sym-1411263"></a>

## Chaos::TPlane::X

Source/Runtime/Experimental/Chaos/Public/Chaos/Plane.h, строка 78 · function

```
const TVector<T,d> & Chaos::TPlane::X() const
```

Возвращает результат MPlaneConcrete.X без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 78–78

```
78 Возвращает MPlaneConcrete.X()
```

<a id="sym-1411264"></a>

## Chaos::TPlane::Normal

Source/Runtime/Experimental/Chaos/Public/Chaos/Plane.h, строка 79 · function

```
const TVector<T,d> & Chaos::TPlane::Normal() const
```

Возвращает результат MPlaneConcrete.Normal без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 79–79

```
79 Возвращает MPlaneConcrete.Normal()
```

<a id="sym-1411265"></a>

## Chaos::TPlane::Normal

Source/Runtime/Experimental/Chaos/Public/Chaos/Plane.h, строка 80 · function

```
const TVector<T,d> & Chaos::TPlane::Normal(const TVector<T,d> &) const
```

Возвращает результат MPlaneConcrete.Normal без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 80–80

```
80 Возвращает MPlaneConcrete.Normal()
```

<a id="sym-1411266"></a>

## Chaos::TPlane::SerializeImp

Source/Runtime/Experimental/Chaos/Public/Chaos/Plane.h, строка 82 · function

```
void Chaos::TPlane::SerializeImp(FArchive & Ar)
```

AST · строки 82–86

```
84 Вызывает FImplicitObject::SerializeImp(Ar)
85 Вызывает MPlaneConcrete.Serialize(Ar)
```

<a id="sym-1411267"></a>

## Chaos::TPlane::Serialize

Source/Runtime/Experimental/Chaos/Public/Chaos/Plane.h, строка 88 · function

```
void Chaos::TPlane::Serialize(FChaosArchive & Ar)
```

AST · строки 88–92

```
90 Объявляет — FChaosArchiveScopedMemory ScopedMemory(Ar, GetTypeName());
91 Вызывает SerializeImp(Ar)
```

<a id="sym-1411268"></a>

## Chaos::TPlane::Serialize

Source/Runtime/Experimental/Chaos/Public/Chaos/Plane.h, строка 94 · function

```
void Chaos::TPlane::Serialize(FArchive & Ar)
```

Передаёт управление SerializeImp с аргументами Ar. Сам вызов записан как отдельная инструкция.

AST · строки 94–97

```
96 Вызывает SerializeImp(Ar)
```

<a id="sym-1411269"></a>

## Chaos::TPlane::GetTypeHash

Source/Runtime/Experimental/Chaos/Public/Chaos/Plane.h, строка 99 · function

```
uint32 Chaos::TPlane::GetTypeHash() const
```

Возвращает результат MPlaneConcrete.GetTypeHash без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–102

```
101 Возвращает MPlaneConcrete.GetTypeHash()
```

<a id="sym-1411270"></a>

## Chaos::TPlane::PlaneConcrete

Source/Runtime/Experimental/Chaos/Public/Chaos/Plane.h, строка 104 · function

```
const TPlaneConcrete<T> & Chaos::TPlane::PlaneConcrete() const
```

Границы Ctags · строки 104–104

```
104 Возвращает MPlaneConcrete
```

<a id="sym-1411271"></a>

## Chaos::ComputeBarycentricInPlane

Source/Runtime/Experimental/Chaos/Public/Chaos/Plane.h, строка 111 · function

```
TVector<T,2> Chaos::ComputeBarycentricInPlane(const TVector<T,d> & P0,const TVector<T,d> & P1,const TVector<T,d> & P2,const TVector<T,d> & P)
```

AST · строки 111–127

```
113 Объявляет — TVector<T, 2> Bary;
114 Объявляет — TVector<T, d> P10 = P1 - P0;
115 Объявляет — TVector<T, d> P20 = P2 - P0;
116 Объявляет — TVector<T, d> PP0 = P - P0;
117 Объявляет — T Size10 = P10.SizeSquared();
118 Объявляет — T Size20 = P20.SizeSquared();
119 Объявляет — T ProjSides = TVector<T, d>::DotProduct(P10, P20);
120 Объявляет — T ProjP1 = TVector<T, d>::DotProduct(PP0, P10);
121 Объявляет — T ProjP2 = TVector<T, d>::DotProduct(PP0, P20);
122 Объявляет — T Denom = Size10 * Size20 - ProjSides * ProjSides;
123 Операция — using FVec2Real = decltype(Bary.X);
124 Записывает в Bary.X значение FVec2Real((Size20 * ProjP1 - ProjSides * ProjP2) / Denom)
125 Записывает в Bary.Y значение FVec2Real((Size10 * ProjP2 - ProjSides * ProjP1) / Denom)
126 Возвращает Bary
```

<a id="sym-1411272"></a>

## Chaos::FindClosestPointAndAlphaOnLineSegment

Source/Runtime/Experimental/Chaos/Public/Chaos/Plane.h, строка 130 · function

```
const TVector<T,d> Chaos::FindClosestPointAndAlphaOnLineSegment(const TVector<T,d> & P0,const TVector<T,d> & P1,const TVector<T,d> & P,T & OutAlpha)
```

AST · строки 130–158

```
132 Объявляет — const TVector<T, d> P10 = P1 - P0;
133 Объявляет — const TVector<T, d> PP0 = P - P0;
134 Объявляет — const T Proj = TVector<T, d>::DotProduct(P10, PP0);
135 Если (Proj < (T)0)
137   Записывает в OutAlpha значение (T)0
138   Возвращает P0
141 Объявляет — const T Denom2 = P10.SizeSquared();
142 Если (Denom2 < (T)1e-4)
144   Записывает в OutAlpha значение (T)0
145   Возвращает P0
149 Объявляет — const T NormalProj = Proj / Denom2;
150 Если (NormalProj > (T)1)
152   Записывает в OutAlpha значение (T)1
153   Возвращает P1
156 Записывает в OutAlpha значение NormalProj
157 Возвращает P0 + NormalProj * P10
```

<a id="sym-1411273"></a>

## Chaos::FindClosestPointOnLineSegment

Source/Runtime/Experimental/Chaos/Public/Chaos/Plane.h, строка 161 · function

```
const TVector<T,d> Chaos::FindClosestPointOnLineSegment(const TVector<T,d> & P0,const TVector<T,d> & P1,const TVector<T,d> & P)
```

AST · строки 161–165

```
163 Объявляет — T AlphaUnused;
164 Возвращает FindClosestPointAndAlphaOnLineSegment(P0, P1, P, AlphaUnused)
```

<a id="sym-1411274"></a>

## Chaos::FindClosestPointOnTriangle

Source/Runtime/Experimental/Chaos/Public/Chaos/Plane.h, строка 168 · function

```
TVector<T,d> Chaos::FindClosestPointOnTriangle(const TVector<T,d> & ClosestPointOnPlane,const TVector<T,d> & P0,const TVector<T,d> & P1,const TVector<T,d> & P2,const TVector<T,d> & P)
```

AST · строки 168–209

```
170 Объявляет — const T Epsilon = 1e-4f;
172 Объявляет — const TVector<T, 2> Bary = ComputeBarycentricInPlane(P0, P1, P2, ClosestPointOnPlane);
174 Если (Bary[0] >= -Epsilon && Bary[0] <= 1 + Epsilon && Bary[1] >= -Epsilon && Bary[1] <= 1 + Epsilon && (Bary[0] + Bary[1]) <= (1 + Epsilon))
176   Возвращает ClosestPointOnPlane
179 Объявляет — const TVector<T, d> P10Closest = FindClosestPointOnLineSegment(P0, P1, P);
180 Объявляет — const TVector<T, d> P20Closest = FindClosestPointOnLineSegment(P0, P2, P);
181 Объявляет — const TVector<T, d> P21Closest = FindClosestPointOnLineSegment(P1, P2, P);
183 Объявляет — const T P10Dist2 = (P - P10Closest).SizeSquared();
184 Объявляет — const T P20Dist2 = (P - P20Closest).SizeSquared();
185 Объявляет — const T P21Dist2 = (P - P21Closest).SizeSquared();
187 Если (P10Dist2 < P20Dist2)
189   Если (P10Dist2 < P21Dist2)
191     Возвращает P10Closest
193   Иначе
195     Возвращает P21Closest
198 Иначе
200   Если (P20Dist2 < P21Dist2)
202     Возвращает P20Closest
204   Иначе
206     Возвращает P21Closest
```

<a id="sym-1411275"></a>

## Chaos::FindClosestPointOnTriangle

Source/Runtime/Experimental/Chaos/Public/Chaos/Plane.h, строка 212 · function

```
TVector<T,d> Chaos::FindClosestPointOnTriangle(const TPlane<T,d> & TrianglePlane,const TVector<T,d> & P0,const TVector<T,d> & P1,const TVector<T,d> & P2,const TVector<T,d> & P)
```

AST · строки 212–216

```
214 Объявляет — const TVector<T, d> PointOnPlane = TrianglePlane.FindClosestPoint(P);
215 Возвращает FindClosestPointOnTriangle(PointOnPlane, P0, P1, P2, P)
```

<a id="sym-1411276"></a>

## Chaos::FindClosestPointAndBaryOnTriangle

Source/Runtime/Experimental/Chaos/Public/Chaos/Plane.h, строка 220 · function

```
TVector<T,d> Chaos::FindClosestPointAndBaryOnTriangle(const TVector<T,d> & P0,const TVector<T,d> & P1,const TVector<T,d> & P2,const TVector<T,d> & P,TVector<T,3> & Bary)
```

AST · строки 220–387

```
222 Объявляет — const TVector<T, d> P10 = P1 - P0;
223 Объявляет — const TVector<T, d> P20 = P2 - P0;
224 Объявляет — const TVector<T, d> P21 = P2 - P1;
225 Объявляет — const TVector<T, d> PP0 = P - P0;
227 Объявляет — const T Size10 = P10.SizeSquared();
228 Объявляет — const T Size20 = P20.SizeSquared();
229 Объявляет — const T Size21 = P21.SizeSquared();
231 Объявляет — const T ProjP1 = PP0.Dot(P10);
232 Объявляет — const T ProjP2 = PP0.Dot(P20);
235 Объявляет — auto ProjectToP01 = [&Bary, &P0, &P1, Size10, ProjP1]() -> TVector<T,d> { Bary.Z = 0.f; Bary.Y = FMath::Clamp(ProjP1 / Size10, (T)0., (T)1.); Bary.X = 1.f - Bary.Y; const TVector<T,d> Result = Bary.X * P0 + Bary.Y * P1; return Result; };
244 Объявляет — auto ProjectToP02 = [&Bary, &P0, &P2, Size20, ProjP2]() -> TVector<T, d> { Bary.Y = 0.f; Bary.Z = FMath::Clamp(ProjP2 / Size20, (T)0., (T)1.); Bary.X = 1.f - Bary.Z; const TVector<T, d> Result = Bary.X * P0 + Bary.Z * P2; return Result; };
253 Объявляет — auto ProjectToP12 = [&Bary, &P1, &P2, &P]() -> TVector<T, d> { const TVector<T,d> P2P1 = P2 - P1; Bary.X = 0.f; Bary.Z = FMath::Clamp(P2P1.Dot(P - P1) / P2P1.SizeSquared(), (T)0., (T)1.); Bary.Y = 1.f - Bary.Z; const TVector<T, d> Result = Bary.Y * P1 + Bary.Z * P2; return Result; };
266 Если (Size10 < (T)UE_DOUBLE_SMALL_NUMBER)
268   Если (Size20 < (T)UE_DOUBLE_SMALL_NUMBER)
271     Записывает в Bary.X значение (T)1.
272     Записывает в Bary.Y значение Bary.Z = (T)0.
273     Возвращает P0
277   Возвращает ProjectToP02()
279 Если (Size20 < (T)UE_DOUBLE_SMALL_NUMBER)
282   Возвращает ProjectToP01()
286 Объявляет — const T ProjSides = P10.Dot(P20);
287 Объявляет — const T Denom = Size10 * Size20 - ProjSides * ProjSides;
289 Если (Denom < (T)UE_DOUBLE_SMALL_NUMBER)
292   Если (Size21 > Size20)
294     Возвращает ProjectToP12()
296   Иначе
296     Если (Size20 > Size10)
298       Возвращает ProjectToP02()
300     Иначе
302       Возвращает ProjectToP01()
309 Объявляет — const T BaryYNum = (Size20 * ProjP1 - ProjSides * ProjP2);
310 Объявляет — const T BaryZNum = (Size10 * ProjP2 - ProjSides * ProjP1);
313 Объявляет — constexpr T Epsilon = (T)1e-4;
314 Объявляет — const T EpsilonScaledByDenom = Epsilon * Denom;
316 Если (BaryYNum + BaryZNum > Denom * (1 + Epsilon))
318   Если (BaryYNum < -EpsilonScaledByDenom)
324     Если (ProjP2 < Size20)
328       Возвращает ProjectToP02()
331   Иначе
331     Если (BaryZNum < -EpsilonScaledByDenom)
337       Если (ProjP1 < Size10)
341         Возвращает ProjectToP01()
349   Возвращает ProjectToP12()
351 Иначе
351   Если (BaryYNum < -EpsilonScaledByDenom)
353     Если (BaryZNum < -EpsilonScaledByDenom)
359       Если (ProjP1 > 0.f)
363         Возвращает ProjectToP01()
370     Возвращает ProjectToP02()
372   Иначе
372     Если (BaryZNum < -EpsilonScaledByDenom)
377       Возвращает ProjectToP01()
382 Записывает в Bary.Y значение BaryYNum / Denom
383 Записывает в Bary.Z значение BaryZNum / Denom
384 Записывает в Bary.X значение (T)1. - Bary.Y - Bary.Z
385 Объявляет — const TVector<T,d> Result = Bary.X * P0 + Bary.Y * P1 + Bary.Z * P2;
386 Возвращает Result
```

<a id="sym-1411277"></a>

## Chaos::FindClosestPointAndBaryOnTriangle::__anon87b3a1830102

Source/Runtime/Experimental/Chaos/Public/Chaos/Plane.h, строка 236 · function

```
TVector<T,d> Chaos::FindClosestPointAndBaryOnTriangle::__anon87b3a1830102()
```

Лямбда AST · строки 236–242

```
235 Захват лямбды — [&Bary, &P0, &P1, Size10, ProjP1]
237 Записывает в Bary.Z значение 0.f
238 Записывает в Bary.Y значение FMath::Clamp(ProjP1 / Size10, (T)0., (T)1.)
239 Записывает в Bary.X значение 1.f - Bary.Y
240 Объявляет — const TVector<T,d> Result = Bary.X * P0 + Bary.Y * P1;
241 Возвращает Result
```

<a id="sym-1411278"></a>

## Chaos::FindClosestPointAndBaryOnTriangle::__anon87b3a1830202

Source/Runtime/Experimental/Chaos/Public/Chaos/Plane.h, строка 245 · function

```
TVector<T,d> Chaos::FindClosestPointAndBaryOnTriangle::__anon87b3a1830202()
```

Лямбда AST · строки 245–251

```
244 Захват лямбды — [&Bary, &P0, &P2, Size20, ProjP2]
246 Записывает в Bary.Y значение 0.f
247 Записывает в Bary.Z значение FMath::Clamp(ProjP2 / Size20, (T)0., (T)1.)
248 Записывает в Bary.X значение 1.f - Bary.Z
249 Объявляет — const TVector<T, d> Result = Bary.X * P0 + Bary.Z * P2;
250 Возвращает Result
```

<a id="sym-1411279"></a>

## Chaos::FindClosestPointAndBaryOnTriangle::__anon87b3a1830302

Source/Runtime/Experimental/Chaos/Public/Chaos/Plane.h, строка 254 · function

```
TVector<T,d> Chaos::FindClosestPointAndBaryOnTriangle::__anon87b3a1830302()
```

Лямбда AST · строки 254–262

```
253 Захват лямбды — [&Bary, &P1, &P2, &P]
255 Объявляет — const TVector<T,d> P2P1 = P2 - P1;
257 Записывает в Bary.X значение 0.f
258 Записывает в Bary.Z значение FMath::Clamp(P2P1.Dot(P - P1) / P2P1.SizeSquared(), (T)0., (T)1.)
259 Записывает в Bary.Y значение 1.f - Bary.Z
260 Объявляет — const TVector<T, d> Result = Bary.Y * P1 + Bary.Z * P2;
261 Возвращает Result
```

<a id="sym-1411280"></a>

## Chaos::IntersectPlanes2

Source/Runtime/Experimental/Chaos/Public/Chaos/Plane.h, строка 390 · function

```
bool Chaos::IntersectPlanes2(TVector<T,d> & I,TVector<T,d> & D,const TPlane<T,d> & P1,const TPlane<T,d> & P2)
```

AST · строки 390–397

```
392 Объявляет — FVector LI = I, LD = D;
393 Объявляет — FPlane LP1(P1.X(), P1.Normal()), LP2(P2.X(), P2.Normal());
394 Объявляет — bool RetVal = FMath::IntersectPlanes2(LI,LD,LP1,LP2);
395 Записывает в I значение LI
395 Записывает в D значение LD
396 Возвращает RetVal
```

<a id="sym-1411281"></a>

## Chaos::FindClosestPointAndBaryBetweenEdges

Source/Runtime/Experimental/Chaos/Public/Chaos/Plane.h, строка 401 · function

```
T Chaos::FindClosestPointAndBaryBetweenEdges(const TVector<T,d> & X0,const TVector<T,d> & X1,const TVector<T,d> & Y0,const TVector<T,d> & Y1,TVector<T,2> & BaryX,TVector<T,2> & BaryY,T Eps=UE_SMALL_NUMBER)
```

AST · строки 401–499

```
405 Объявляет — const TVector<T, d> U = X1 - X0;
406 Объявляет — const TVector<T, d> V = Y1 - Y0;
407 Объявляет — const TVector<T, d> W = X0 - Y0;
409 Объявляет — const T a = U.SizeSquared();
410 Объявляет — const T b = U.Dot(V);
411 Объявляет — const T c = V.SizeSquared();
412 Объявляет — const T dval = U.Dot(W);
413 Объявляет — const T eval = V.Dot(W);
415 Объявляет — const T D = a * c - b * b;
417 Объявляет — T sN, sD = D;
418 Объявляет — T tN, tD = D;
421 Если (D < Eps)
423   Записывает в sN значение (T)0
424   Записывает в sD значение (T)1
425   Записывает в tN значение eval
426   Записывает в tD значение c
428 Иначе
430   Записывает в sN значение (b * eval - c * dval)
431   Записывает в tN значение (a * eval - b * dval)
435 Если (sN <= (T)0)
437   Записывает в sN значение (T)0
438   Записывает в tN значение eval
439   Записывает в tD значение c
441 Иначе
441   Если (sN >= sD)
443     Записывает в sN значение sD
444     Записывает в tN значение eval + b
445     Записывает в tD значение c
449 Если (tN <= (T)0)
451   Записывает в tN значение (T)0
452   Если (-dval <= (T)0)
454     Записывает в sN значение (T)0
455     Записывает в sD значение (T)1
457   Иначе
457     Если (-dval >= a)
459       Записывает в sN значение sD
461     Иначе
463       Записывает в sN значение -dval
464       Записывает в sD значение a
467 Иначе
467   Если (tN >= tD)
469     Записывает в tN значение tD
470     Если ((-dval + b) <= (T)0)
472       Записывает в sN значение (T)0
473       Записывает в sD значение (T)1
475     Иначе
475       Если ((-dval + b) >= a)
477         Записывает в sN значение sD
479       Иначе
481         Записывает в sN значение (-dval + b)
482         Записывает в sD значение a
487 Объявляет — const T s = (FMath::Abs(sN) < Eps) ? (T)0 : sN / sD;
488 Объявляет — const T t = (FMath::Abs(tN) < Eps) ? (T)0 : tN / tD;
489 Записывает в BaryX[0] значение (T)1 - s
490 Записывает в BaryX[1] значение s
491 Записывает в BaryY[0] значение (T)1 - t
492 Записывает в BaryY[1] значение t
495 Объявляет — const TVector<T, d> ClosestX = X0 + U * s;
496 Объявляет — const TVector<T, d> ClosestY = Y0 + V * t;
498 Возвращает (ClosestX - ClosestY).Size()
```

<a id="sym-1411282"></a>

## Chaos::TPressureProjection::TPressureProjection

Source/Runtime/Experimental/Chaos/Public/Chaos/PressureProjection.h, строка 15 · function

```
Chaos::TPressureProjection::TPressureProjection()
```

AST · строки 15–15

```
15 Пустое тело функции.
```

<a id="sym-1411283"></a>

## Chaos::TPressureProjection::~TPressureProjection

Source/Runtime/Experimental/Chaos/Public/Chaos/PressureProjection.h, строка 16 · prototype

```
Chaos::TPressureProjection::~TPressureProjection()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1411284"></a>

## Chaos::TPressureProjection::Apply

Source/Runtime/Experimental/Chaos/Public/Chaos/PressureProjection.h, строка 18 · function

```
void Chaos::TPressureProjection::Apply(const TUniformGrid<T,d> & Grid,TArrayFaceND<T,d> & Velocity,const TArrayND<bool,d> & Dirichlet,const TArrayFaceND<bool,d> & Neumann,const T dt)
```

AST · строки 18–53

```
20 Объявляет — TArrayND<T, d> Pressure(Grid), Divergence(Grid);
22 Вызывает PhysicsParallelFor(Grid.GetNumCells(), [&](int32 Index) { const TVector<int32, d> CellIndex = Grid.GetIndex(Index); Divergence(CellIndex) = 0; for (int32 Axis = 0; Axis < d; ++Axis) { Divergence(CellIndex) += (Velocity(MakePair(Axis, CellIndex + TVector<int32, d>::AxisVector(Axis))) - Velocity(MakePair(Axis, CellIndex))) / Grid.Dx()[Axis]; } })
30 Вызывает check(false)
31 Вызывает MPressureRule(Grid, Pressure, Divergence, Dirichlet, Neumann, dt)
32 Вызывает PhysicsParallelFor(Grid.GetNumFaces(), [&](int32 Index) { const auto FaceIndex = Grid.GetFaceIndex(Index); const auto Axis = FaceIndex.First; const auto PrevIndex = FaceIndex.Second - TVector<int32, d>::AxisVector(Axis); const auto NextIndex = FaceIndex.Second; // Currently we assume that if no boundary is set on the boarder it must be dirichlet T PrevPressure = 0; T NextPressure = 0; if (NextIndex[Axis] < Grid.Counts()[Axis]) { NextPressure = Pressure(NextIndex); } if (PrevIndex[Axis] >= 0) { PrevPressure = Pressure(PrevIndex); } if (!Neumann(FaceIndex)) { Velocity(FaceIndex) -= (NextPressure - PrevPressure) / Grid.Dx()[Axis]; } })
```

<a id="sym-1411285"></a>

## Chaos::TPressureProjection::Apply::__anonf590e0090102

Source/Runtime/Experimental/Chaos/Public/Chaos/PressureProjection.h, строка 22 · function

```
Chaos::TPressureProjection::Apply::__anonf590e0090102(int32 Index)
```

Лямбда AST · строки 22–29

```
22 Захват лямбды — [&]
23 Объявляет — const TVector<int32, d> CellIndex = Grid.GetIndex(Index);
24 Вложенное определение — Divergence(CellIndex) = 0;
25 Цикл — for (int32 Axis = 0; Axis < d; ++Axis)
27   Обновляет Divergence(CellIndex) операцией += с (Velocity(MakePair(Axis, CellIndex + TVector<int32, d>::AxisVector(Axis))) - Velocity(MakePair(Axis, CellIndex))) / Grid.Dx()[Axis]
```

<a id="sym-1411286"></a>

## Chaos::TPressureProjection::Apply::__anonf590e0090202

Source/Runtime/Experimental/Chaos/Public/Chaos/PressureProjection.h, строка 32 · function

```
Chaos::TPressureProjection::Apply::__anonf590e0090202(int32 Index)
```

Лямбда AST · строки 32–52

```
32 Захват лямбды — [&]
33 Объявляет — const auto FaceIndex = Grid.GetFaceIndex(Index);
34 Объявляет — const auto Axis = FaceIndex.First;
35 Объявляет — const auto PrevIndex = FaceIndex.Second - TVector<int32, d>::AxisVector(Axis);
36 Объявляет — const auto NextIndex = FaceIndex.Second;
38 Объявляет — T PrevPressure = 0;
39 Объявляет — T NextPressure = 0;
40 Если (NextIndex[Axis] < Grid.Counts()[Axis])
42   Записывает в NextPressure значение Pressure(NextIndex)
44 Если (PrevIndex[Axis] >= 0)
46   Записывает в PrevPressure значение Pressure(PrevIndex)
48 Если (!Neumann(FaceIndex))
50   Обновляет Velocity(FaceIndex) операцией -= с (NextPressure - PrevPressure) / Grid.Dx()[Axis]
```

<a id="sym-1411287"></a>

## Chaos::TChaosProperty::TChaosProperty

Source/Runtime/Experimental/Chaos/Public/Chaos/Properties.h, строка 16 · prototype

```
Chaos::TChaosProperty::TChaosProperty()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1411288"></a>

## Chaos::TChaosProperty::TChaosProperty

Source/Runtime/Experimental/Chaos/Public/Chaos/Properties.h, строка 17 · function

```
Chaos::TChaosProperty::TChaosProperty(const T & Val)
```

AST · строки 17–20

```
18 Инициализирует — : Property(Val)
19 Пустое тело функции.
```

<a id="sym-1411289"></a>

## Chaos::TChaosProperty::TChaosProperty

Source/Runtime/Experimental/Chaos/Public/Chaos/Properties.h, строка 23 · prototype

```
Chaos::TChaosProperty::TChaosProperty(const TChaosProperty<T,PropName> & Rhs)
```

Явное объявление · строки 23–23

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1411290"></a>

## Chaos::TChaosProperty::IsDirty

Source/Runtime/Experimental/Chaos/Public/Chaos/Properties.h, строка 25 · function

```
bool Chaos::TChaosProperty::IsDirty(const FDirtyChaosPropertyFlags & Flags) const
```

Возвращает результат Flags.IsDirty с аргументами PropertyFlag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает Flags.IsDirty(PropertyFlag)
```

<a id="sym-1411291"></a>

## Chaos::TChaosProperty::Read

Source/Runtime/Experimental/Chaos/Public/Chaos/Properties.h, строка 30 · function

```
const T & Chaos::TChaosProperty::Read() const
```

Границы Ctags · строки 30–30

```
30 Возвращает Property
```

<a id="sym-1411292"></a>

## Chaos::TChaosProperty::Write

Source/Runtime/Experimental/Chaos/Public/Chaos/Properties.h, строка 31 · function

```
void Chaos::TChaosProperty::Write(const T & Val,bool bInvalidate,FDirtyChaosPropertyFlags & Dirty,IPhysicsProxyBase * Proxy)
```

AST · строки 31–35

```
33 Записывает в Property значение Val
34 Вызывает MarkDirty(bInvalidate, Dirty, Proxy)
```

<a id="sym-1411293"></a>

## Chaos::TChaosProperty::Modify

Source/Runtime/Experimental/Chaos/Public/Chaos/Properties.h, строка 38 · function

```
void Chaos::TChaosProperty::Modify(bool bInvalidate,FDirtyChaosPropertyFlags & Dirty,IPhysicsProxyBase * Proxy,const Lambda & LambdaFunc)
```

AST · строки 38–42

```
40 Вызывает LambdaFunc(Property)
41 Вызывает MarkDirty(bInvalidate, Dirty, Proxy)
```

<a id="sym-1411294"></a>

## Chaos::TChaosProperty::Clear

Source/Runtime/Experimental/Chaos/Public/Chaos/Properties.h, строка 44 · function

```
void Chaos::TChaosProperty::Clear(FDirtyChaosPropertyFlags & Dirty,IPhysicsProxyBase * Proxy)
```

AST · строки 44–54

```
46 Вызывает Dirty.MarkClean(PropertyFlag)
47 Если (Proxy && Dirty.IsClean())
49   Если (FPhysicsSolverBase* PhysicsSolverBase = Proxy->GetSolver<FPhysicsSolverBase>())
51     Вызывает PhysicsSolverBase->RemoveDirtyProxyIfNoShapesAreDirty(Proxy)
```

<a id="sym-1411295"></a>

## Chaos::TChaosProperty::SyncRemote

Source/Runtime/Experimental/Chaos/Public/Chaos/Properties.h, строка 56 · function

```
void Chaos::TChaosProperty::SyncRemote(FDirtyPropertiesManager & Manager,int32 DataIdx,const FDirtyChaosProperties & Remote) const
```

AST · строки 56–59

```
58 Вызывает Remote.SyncRemote<T,PropName>(Manager, DataIdx, Property)
```

<a id="sym-1411296"></a>

## Chaos::TChaosProperty::Serialize

Source/Runtime/Experimental/Chaos/Public/Chaos/Properties.h, строка 61 · function

```
void Chaos::TChaosProperty::Serialize(FChaosArchive & Ar)
```

AST · строки 61–64

```
63 Операция — Ar << Property
```

<a id="sym-1411297"></a>

## Chaos::TChaosProperty::MarkDirty

Source/Runtime/Experimental/Chaos/Public/Chaos/Properties.h, строка 70 · function

```
void Chaos::TChaosProperty::MarkDirty(bool bInvalidate,FDirtyChaosPropertyFlags & Dirty,IPhysicsProxyBase * Proxy)
```

AST · строки 70–84

```
72 Если (bInvalidate)
74   Вызывает Dirty.MarkDirty(PropertyFlag)
76   Если (Proxy)
78     Если (FPhysicsSolverBase* PhysicsSolverBase = Proxy->GetSolver<FPhysicsSolverBase>())
80       Вызывает PhysicsSolverBase->AddDirtyProxy(Proxy)
```

<a id="sym-1411298"></a>

## Chaos::TChaosProperty::operator =

Source/Runtime/Experimental/Chaos/Public/Chaos/Properties.h, строка 87 · prototype

```
TChaosProperty<T,PropName> & Chaos::TChaosProperty::operator =(const TChaosProperty<T,PropName> & Rhs)
```

Явное объявление · строки 87–87

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1411299"></a>

## Chaos::operator <<

Source/Runtime/Experimental/Chaos/Public/Chaos/Properties.h, строка 91 · function

```
FChaosArchive & Chaos::operator <<(FChaosArchive & Ar,TChaosProperty<T,PropName> & Prop)
```

Границы Ctags · строки 91–96

```
94 Вызывает Prop.Serialize(Ar)
95 Возвращает Ar
```

<a id="sym-1411300"></a>

## Chaos::TShapeProperty::TShapeProperty

Source/Runtime/Experimental/Chaos/Public/Chaos/Properties.h, строка 103 · prototype

```
Chaos::TShapeProperty::TShapeProperty()
```

Явное объявление · строки 103–103

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1411301"></a>

## Chaos::TShapeProperty::TShapeProperty

Source/Runtime/Experimental/Chaos/Public/Chaos/Properties.h, строка 104 · function

```
Chaos::TShapeProperty::TShapeProperty(const T & Val)
```

AST · строки 104–107

```
105 Инициализирует — : Property(Val)
106 Пустое тело функции.
```

<a id="sym-1411302"></a>

## Chaos::TShapeProperty::TShapeProperty

Source/Runtime/Experimental/Chaos/Public/Chaos/Properties.h, строка 108 · function

```
Chaos::TShapeProperty::TShapeProperty(TShapeProperty<T,PropName> && Other)
```

AST · строки 108–110

```
109 Инициализирует — : Property(MoveTemp(Other.Property))
110 Пустое тело функции.
```

<a id="sym-1411303"></a>

## Chaos::TShapeProperty::TShapeProperty

Source/Runtime/Experimental/Chaos/Public/Chaos/Properties.h, строка 113 · prototype

```
Chaos::TShapeProperty::TShapeProperty(const TShapeProperty<T,PropName> & Rhs)
```

Явное объявление · строки 113–113

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1411304"></a>

## Chaos::TShapeProperty::Read

Source/Runtime/Experimental/Chaos/Public/Chaos/Properties.h, строка 115 · function

```
const T & Chaos::TShapeProperty::Read() const
```

Границы Ctags · строки 115–115

```
115 Возвращает Property
```

<a id="sym-1411305"></a>

## Chaos::TShapeProperty::Write

Source/Runtime/Experimental/Chaos/Public/Chaos/Properties.h, строка 116 · function

```
void Chaos::TShapeProperty::Write(const T & Val,bool bInvalidate,FShapeDirtyFlags & Dirty,IPhysicsProxyBase * Proxy,int32 ShapeIdx)
```

AST · строки 116–120

```
118 Записывает в Property значение Val
119 Вызывает MarkDirty(bInvalidate,Dirty,Proxy, ShapeIdx)
```

<a id="sym-1411306"></a>

## Chaos::TShapeProperty::Modify

Source/Runtime/Experimental/Chaos/Public/Chaos/Properties.h, строка 123 · function

```
void Chaos::TShapeProperty::Modify(bool bInvalidate,FShapeDirtyFlags & Dirty,IPhysicsProxyBase * Proxy,int32 ShapeIdx,const Lambda & LambdaFunc)
```

AST · строки 123–127

```
125 Вызывает LambdaFunc(Property)
126 Вызывает MarkDirty(bInvalidate,Dirty,Proxy, ShapeIdx)
```

<a id="sym-1411307"></a>

## Chaos::TShapeProperty::SyncRemote

Source/Runtime/Experimental/Chaos/Public/Chaos/Properties.h, строка 129 · function

```
void Chaos::TShapeProperty::SyncRemote(FDirtyPropertiesManager & Manager,int32 DataIdx,FShapeDirtyData & Remote) const
```

AST · строки 129–132

```
131 Вызывает Remote.SyncRemote<T,PropName>(Manager, DataIdx, Property)
```

<a id="sym-1411308"></a>

## Chaos::TShapeProperty::Serialize

Source/Runtime/Experimental/Chaos/Public/Chaos/Properties.h, строка 134 · function

```
void Chaos::TShapeProperty::Serialize(FChaosArchive & Ar)
```

AST · строки 134–137

```
136 Операция — Ar << Property
```

<a id="sym-1411309"></a>

## Chaos::TShapeProperty::MarkDirty

Source/Runtime/Experimental/Chaos/Public/Chaos/Properties.h, строка 143 · function

```
void Chaos::TShapeProperty::MarkDirty(bool bInvalidate,FShapeDirtyFlags & Dirty,IPhysicsProxyBase * Proxy,int32 ShapeIdx)
```

AST · строки 143–158

```
145 Если (bInvalidate)
147   Объявляет — const bool bFirstDirty = Dirty.IsClean();
148   Вызывает Dirty.MarkDirty(PropertyFlag)
150   Если (bFirstDirty && Proxy)
152     Если (FPhysicsSolverBase* PhysicsSolverBase = Proxy->GetSolver<FPhysicsSolverBase>())
154       Вызывает PhysicsSolverBase->AddDirtyProxyShape(Proxy, ShapeIdx)
```

<a id="sym-1411310"></a>

## Chaos::TShapeProperty::operator =

Source/Runtime/Experimental/Chaos/Public/Chaos/Properties.h, строка 161 · prototype

```
TShapeProperty<T,PropName> & Chaos::TShapeProperty::operator =(const TShapeProperty<T,PropName> & Rhs)
```

Явное объявление · строки 161–161

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1411311"></a>

## Chaos::operator <<

Source/Runtime/Experimental/Chaos/Public/Chaos/Properties.h, строка 165 · function

```
FChaosArchive & Chaos::operator <<(FChaosArchive & Ar,TShapeProperty<T,PropName> & Prop)
```

Границы Ctags · строки 165–170

```
168 Вызывает Prop.Serialize(Ar)
169 Возвращает Ar
```

<a id="sym-1411312"></a>

## Chaos::TBasePullData::SetProxy

Source/Runtime/Experimental/Chaos/Public/Chaos/PullPhysicsDataImp.h, строка 24 · function

```
void Chaos::TBasePullData::SetProxy(TProxy & InProxy)
```

AST · строки 24–29

```
26 Вызывает ensure(Timestamp.Get() == nullptr)
27 Записывает в Timestamp значение InProxy.GetSyncTimestamp()
28 Записывает в Proxy значение &InProxy
```

<a id="sym-1411313"></a>

## Chaos::TBasePullData::GetProxy

Source/Runtime/Experimental/Chaos/Public/Chaos/PullPhysicsDataImp.h, строка 31 · function

```
TProxy * Chaos::TBasePullData::GetProxy() const
```

AST · строки 31–38

```
33 Если ( Timestamp )
35   Возвращает !Timestamp->bDeleted ? Proxy : nullptr
37 Возвращает nullptr
```

<a id="sym-1411314"></a>

## Chaos::TBasePullData::GetTimestamp

Source/Runtime/Experimental/Chaos/Public/Chaos/PullPhysicsDataImp.h, строка 40 · function

```
const TTimeStamp * Chaos::TBasePullData::GetTimestamp() const
```

AST · строки 40–40

```
40 Возвращает static_cast<TTimeStamp*>(Timestamp.Get())
```

<a id="sym-1411315"></a>

## Chaos::TBasePullData::TBasePullData

Source/Runtime/Experimental/Chaos/Public/Chaos/PullPhysicsDataImp.h, строка 43 · function

```
Chaos::TBasePullData::TBasePullData()
```

AST · строки 43–43

```
43 Инициализирует — : Proxy(nullptr)
43 Пустое тело функции.
```

<a id="sym-1411316"></a>

## Chaos::TBasePullData::~TBasePullData

Source/Runtime/Experimental/Chaos/Public/Chaos/PullPhysicsDataImp.h, строка 44 · prototype

```
Chaos::TBasePullData::~TBasePullData()
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1411317"></a>

## Chaos::FDirtyGeometryCollectionData::HasResults

Source/Runtime/Experimental/Chaos/Public/Chaos/PullPhysicsDataImp.h, строка 70 · function

```
bool Chaos::FDirtyGeometryCollectionData::HasResults() const
```

Возвращает результат ResultPtr.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–70

```
70 Возвращает ResultPtr.IsValid()
```

<a id="sym-1411318"></a>

## Chaos::FDirtyGeometryCollectionData::FDirtyGeometryCollectionData

Source/Runtime/Experimental/Chaos/Public/Chaos/PullPhysicsDataImp.h, строка 72 · function

```
Chaos::FDirtyGeometryCollectionData::FDirtyGeometryCollectionData()
```

AST · строки 72–74

```
73 Инициализирует — : ResultPtr(new FGeometryCollectionResults)
74 Пустое тело функции.
```

<a id="sym-1411319"></a>

## Chaos::FDirtyGeometryCollectionData::FDirtyGeometryCollectionData

Source/Runtime/Experimental/Chaos/Public/Chaos/PullPhysicsDataImp.h, строка 76 · prototype

```
Chaos::FDirtyGeometryCollectionData::FDirtyGeometryCollectionData(const FDirtyGeometryCollectionData & Other)
```

Явное объявление · строки 76–76

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1411320"></a>

## Chaos::FDirtyGeometryCollectionData::FDirtyGeometryCollectionData

Source/Runtime/Experimental/Chaos/Public/Chaos/PullPhysicsDataImp.h, строка 77 · prototype

```
Chaos::FDirtyGeometryCollectionData::FDirtyGeometryCollectionData(FDirtyGeometryCollectionData && Other)
```

Явное объявление · строки 77–77

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1411321"></a>

## Chaos::FDirtyGeometryCollectionData::operator =

Source/Runtime/Experimental/Chaos/Public/Chaos/PullPhysicsDataImp.h, строка 78 · prototype

```
FDirtyGeometryCollectionData & Chaos::FDirtyGeometryCollectionData::operator =(const FDirtyGeometryCollectionData & Other)
```

Явное объявление · строки 78–78

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1411322"></a>

## Chaos::FDirtyGeometryCollectionData::operator =

Source/Runtime/Experimental/Chaos/Public/Chaos/PullPhysicsDataImp.h, строка 79 · prototype

```
FDirtyGeometryCollectionData & Chaos::FDirtyGeometryCollectionData::operator =(FDirtyGeometryCollectionData && Other)
```

Явное объявление · строки 79–79

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1411323"></a>

## Chaos::FDirtyGeometryCollectionData::Results

Source/Runtime/Experimental/Chaos/Public/Chaos/PullPhysicsDataImp.h, строка 81 · function

```
FGeometryCollectionResults & Chaos::FDirtyGeometryCollectionData::Results()
```

Границы Ctags · строки 81–85

```
83 Вызывает check(ResultPtr)
84 Возвращает *ResultPtr
```

<a id="sym-1411324"></a>

## Chaos::FDirtyGeometryCollectionData::Results

Source/Runtime/Experimental/Chaos/Public/Chaos/PullPhysicsDataImp.h, строка 87 · function

```
const FGeometryCollectionResults & Chaos::FDirtyGeometryCollectionData::Results() const
```

Границы Ctags · строки 87–91

```
89 Вызывает check(ResultPtr)
90 Возвращает *ResultPtr
```

<a id="sym-1411325"></a>

## Chaos::FDirtyClusterUnionData::FDirtyClusterUnionData

Source/Runtime/Experimental/Chaos/Public/Chaos/PullPhysicsDataImp.h, строка 120 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS Chaos::FDirtyClusterUnionData::FDirtyClusterUnionData()
```

AST · строки 120–120

```
120 Пустое тело функции.
```

<a id="sym-1411326"></a>

## Chaos::FDirtyClusterUnionData::FDirtyClusterUnionData

Source/Runtime/Experimental/Chaos/Public/Chaos/PullPhysicsDataImp.h, строка 121 · prototype

```
Chaos::FDirtyClusterUnionData::FDirtyClusterUnionData(const FDirtyClusterUnionData &)
```

Явное объявление · строки 121–121

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1411327"></a>

## Chaos::FDirtyClusterUnionData::~FDirtyClusterUnionData

Source/Runtime/Experimental/Chaos/Public/Chaos/PullPhysicsDataImp.h, строка 122 · prototype

```
Chaos::FDirtyClusterUnionData::~FDirtyClusterUnionData()
```

Явное объявление · строки 122–122

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1411328"></a>

## Chaos::FDirtyClusterUnionData::operator =

Source/Runtime/Experimental/Chaos/Public/Chaos/PullPhysicsDataImp.h, строка 123 · prototype

```
Chaos::FDirtyClusterUnionData & Chaos::FDirtyClusterUnionData::operator =(const Chaos::FDirtyClusterUnionData &)
```

Явное объявление · строки 123–123

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1411329"></a>

## Chaos::FPullPhysicsData::Reset

Source/Runtime/Experimental/Chaos/Public/Chaos/PullPhysicsDataImp.h, строка 183 · prototype

```
void Chaos::FPullPhysicsData::Reset()
```

[Разбор связанной реализации](symbols-1399.md#sym-1398381)

<a id="sym-1411330"></a>

## Chaos::FChaosRefCountedObject::FChaosRefCountedObject

Source/Runtime/Experimental/Chaos/Public/Chaos/RefCountedObject.h, строка 17 · function

```
Chaos::FChaosRefCountedObject::FChaosRefCountedObject()
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-1411331"></a>

## Chaos::FChaosRefCountedObject::~FChaosRefCountedObject

Source/Runtime/Experimental/Chaos/Public/Chaos/RefCountedObject.h, строка 18 · function

```
Chaos::FChaosRefCountedObject::~FChaosRefCountedObject()
```

AST · строки 18–33

```
22 Если (GetRefCount() != 0)
28   Вложенное определение — UE_AUTORTFM_ONCOMMIT(this)
31   Операция — ;
```

<a id="sym-1411332"></a>

## Chaos::FChaosRefCountedObject::FChaosRefCountedObject

Source/Runtime/Experimental/Chaos/Public/Chaos/RefCountedObject.h, строка 34 · prototype

```
Chaos::FChaosRefCountedObject::FChaosRefCountedObject(const FChaosRefCountedObject & Rhs)
```

Явное объявление · строки 34–34

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1411333"></a>

## Chaos::FChaosRefCountedObject::operator =

Source/Runtime/Experimental/Chaos/Public/Chaos/RefCountedObject.h, строка 35 · prototype

```
FChaosRefCountedObject & Chaos::FChaosRefCountedObject::operator =(const FChaosRefCountedObject & Rhs)
```

Явное объявление · строки 35–35

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1411334"></a>

## Chaos::FChaosRefCountedObject::AddRef

Source/Runtime/Experimental/Chaos/Public/Chaos/RefCountedObject.h, строка 37 · function

```
uint32 Chaos::FChaosRefCountedObject::AddRef() const
```

AST с фрагментами · строки 37–62

```
39 Объявляет — bool bIsFirstReference;
41 Операция — UE_AUTORTFM_OPEN { bIsFirstReference = (++NumRefs == 1); }
45 Вызывает UE_AUTORTFM_ONABORT(=, this)
47 Если (bIsFirstReference)
51   Операция — --NumRefs
53 Иначе
57   Вызывает Release()
59 Операция — ;
61 Возвращает 0
```

<a id="sym-1411335"></a>

## Chaos::FChaosRefCountedObject::Release

Source/Runtime/Experimental/Chaos/Public/Chaos/RefCountedObject.h, строка 64 · function

```
uint32 Chaos::FChaosRefCountedObject::Release() const
```

AST · строки 64–75

```
66 Вложенное определение — UE_AUTORTFM_ONCOMMIT(this)
72 Операция — ;
74 Возвращает 0
```

<a id="sym-1411336"></a>

## Chaos::FChaosRefCountedObject::GetRefCount

Source/Runtime/Experimental/Chaos/Public/Chaos/RefCountedObject.h, строка 77 · function

```
uint32 Chaos::FChaosRefCountedObject::GetRefCount() const
```

AST с фрагментами · строки 77–85

```
79 Объявляет — uint32 Ret;
80 Операция — UE_AUTORTFM_OPEN { Ret = uint32(NumRefs.load()); }
84 Возвращает Ret
```

<a id="sym-1411337"></a>

## Chaos::FChaosRefCountedObject::MakePersistent

Source/Runtime/Experimental/Chaos/Public/Chaos/RefCountedObject.h, строка 87 · function

```
void Chaos::FChaosRefCountedObject::MakePersistent() const
```

AST с фрагментами · строки 87–99

```
89 Объявляет — ERCM_RefCountMode OriginalMode = RefCountMode;
91 Операция — UE_AUTORTFM_OPEN { RefCountMode = ERCM_Persistent; }
95 Вызывает UE_AUTORTFM_ONABORT(=, this)
97 Записывает в RefCountMode значение OriginalMode
98 Операция — ;
```

<a id="sym-1411338"></a>

## Chaos::IResimCacheBase::IResimCacheBase

Source/Runtime/Experimental/Chaos/Public/Chaos/ResimCacheBase.h, строка 13 · function

```
Chaos::IResimCacheBase::IResimCacheBase()
```

AST · строки 13–16

```
14 Инициализирует — : bIsResimming(false)
15 Пустое тело функции.
```

<a id="sym-1411339"></a>

## Chaos::IResimCacheBase::~IResimCacheBase

Source/Runtime/Experimental/Chaos/Public/Chaos/ResimCacheBase.h, строка 18 · prototype

```
Chaos::IResimCacheBase::~IResimCacheBase()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1411340"></a>

## Chaos::IResimCacheBase::ResetCache

Source/Runtime/Experimental/Chaos/Public/Chaos/ResimCacheBase.h, строка 19 · prototype

```
void Chaos::IResimCacheBase::ResetCache()
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1411341"></a>

## Chaos::IResimCacheBase::IsResimming

Source/Runtime/Experimental/Chaos/Public/Chaos/ResimCacheBase.h, строка 20 · function

```
bool Chaos::IResimCacheBase::IsResimming() const
```

AST · строки 20–20

```
20 Возвращает bIsResimming
```

<a id="sym-1411342"></a>

## Chaos::IResimCacheBase::SetResimming

Source/Runtime/Experimental/Chaos/Public/Chaos/ResimCacheBase.h, строка 21 · function

```
void Chaos::IResimCacheBase::SetResimming(bool bInResimming)
```

Выполняет присваивание bIsResimming из bInResimming. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 21–21

```
21 Записывает в bIsResimming значение bInResimming
```

<a id="sym-1411343"></a>

## Chaos::IResimCacheBase::GetDesyncedView

Source/Runtime/Experimental/Chaos/Public/Chaos/ResimCacheBase.h, строка 23 · function

```
const TParticleView<TGeometryParticles<FReal,3>> & Chaos::IResimCacheBase::GetDesyncedView() const
```

Границы Ctags · строки 23–26

```
25 Возвращает DesyncedView
```

<a id="sym-1411344"></a>

## Chaos::IResimCacheBase::SetDesyncedParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/ResimCacheBase.h, строка 28 · function

```
void Chaos::IResimCacheBase::SetDesyncedParticles(TArray<TGeometryParticleHandle<FReal,3> * > && InDesyncedParticles)
```

AST · строки 28–33

```
30 Записывает в DesyncedParticles значение MoveTemp(InDesyncedParticles)
31 Объявляет — TArray<TSOAView<TGeometryParticles<FReal,3>>> TmpArray = { {&DesyncedParticles} };
32 Записывает в DesyncedView значение MakeParticleView(MoveTemp(TmpArray))
```

<a id="sym-1411345"></a>

## Chaos::FRigidParticleControlFlags::FRigidParticleControlFlags

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticleControlFlags.h, строка 22 · function

```
Chaos::FRigidParticleControlFlags::FRigidParticleControlFlags()
```

AST · строки 22–25

```
23 Инициализирует — : Bits(0)
24 Пустое тело функции.
```

<a id="sym-1411346"></a>

## Chaos::FRigidParticleControlFlags::GetFlags

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticleControlFlags.h, строка 27 · function

```
FStorage Chaos::FRigidParticleControlFlags::GetFlags() const
```

AST · строки 27–27

```
27 Возвращает Bits
```

<a id="sym-1411347"></a>

## Chaos::FRigidParticleControlFlags::SetFlags

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticleControlFlags.h, строка 28 · function

```
void Chaos::FRigidParticleControlFlags::SetFlags(const FStorage InBits)
```

Выполняет присваивание Bits из InBits. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 28–28

```
28 Записывает в Bits значение InBits
```

<a id="sym-1411348"></a>

## Chaos::FRigidParticleControlFlags::GetGravityEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticleControlFlags.h, строка 30 · function

```
bool Chaos::FRigidParticleControlFlags::GetGravityEnabled() const
```

AST · строки 30–30

```
30 Возвращает Flags.bGravityEnabled
```

<a id="sym-1411349"></a>

## Chaos::FRigidParticleControlFlags::SetGravityEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticleControlFlags.h, строка 31 · function

```
FRigidParticleControlFlags & Chaos::FRigidParticleControlFlags::SetGravityEnabled(const bool bEnabled)
```

Границы Ctags · строки 31–31

```
31 Записывает в Flags.bGravityEnabled значение bEnabled
31 Возвращает *this
```

<a id="sym-1411350"></a>

## Chaos::FRigidParticleControlFlags::GetUpdateKinematicFromSimulation

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticleControlFlags.h, строка 33 · function

```
bool Chaos::FRigidParticleControlFlags::GetUpdateKinematicFromSimulation() const
```

AST · строки 33–33

```
33 Возвращает Flags.bUpdateKinematicFromSimulation
```

<a id="sym-1411351"></a>

## Chaos::FRigidParticleControlFlags::SetUpdateKinematicFromSimulation

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticleControlFlags.h, строка 34 · function

```
FRigidParticleControlFlags & Chaos::FRigidParticleControlFlags::SetUpdateKinematicFromSimulation(const bool bUpdateKinematicFromSimulation)
```

Границы Ctags · строки 34–34

```
34 Записывает в Flags.bUpdateKinematicFromSimulation значение bUpdateKinematicFromSimulation
34 Возвращает *this
```

<a id="sym-1411352"></a>

## Chaos::FRigidParticleControlFlags::GetGyroscopicTorqueEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticleControlFlags.h, строка 36 · function

```
bool Chaos::FRigidParticleControlFlags::GetGyroscopicTorqueEnabled() const
```

AST · строки 36–36

```
36 Возвращает Flags.bGyroscopicTorqueEnabled
```

<a id="sym-1411353"></a>

## Chaos::FRigidParticleControlFlags::SetGyroscopicTorqueEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticleControlFlags.h, строка 37 · function

```
FRigidParticleControlFlags & Chaos::FRigidParticleControlFlags::SetGyroscopicTorqueEnabled(const bool bEnabled)
```

Границы Ctags · строки 37–37

```
37 Записывает в Flags.bGyroscopicTorqueEnabled значение bEnabled
37 Возвращает *this
```

<a id="sym-1411354"></a>

## Chaos::FRigidParticleControlFlags::GetGravityGroupIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticleControlFlags.h, строка 39 · function

```
int32 Chaos::FRigidParticleControlFlags::GetGravityGroupIndex() const
```

AST · строки 39–39

```
39 Возвращает Flags.GravityGroupIndex
```

<a id="sym-1411355"></a>

## Chaos::FRigidParticleControlFlags::SetGravityGroupIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticleControlFlags.h, строка 40 · function

```
FRigidParticleControlFlags & Chaos::FRigidParticleControlFlags::SetGravityGroupIndex(const int32 GravityGroupIndex)
```

Границы Ctags · строки 40–45

```
42 Вызывает ensure(GravityGroupIndex < 8)
43 Записывает в Flags.GravityGroupIndex значение static_cast<FStorage>(GravityGroupIndex)
44 Возвращает *this
```

<a id="sym-1411356"></a>

## Chaos::FRigidParticleControlFlags::GetCCDEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticleControlFlags.h, строка 47 · function

```
bool Chaos::FRigidParticleControlFlags::GetCCDEnabled() const
```

AST · строки 47–47

```
47 Возвращает Flags.bCCDEnabled
```

<a id="sym-1411357"></a>

## Chaos::FRigidParticleControlFlags::SetCCDEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticleControlFlags.h, строка 48 · function

```
FRigidParticleControlFlags & Chaos::FRigidParticleControlFlags::SetCCDEnabled(const bool bEnabled)
```

Границы Ctags · строки 48–48

```
48 Записывает в Flags.bCCDEnabled значение bEnabled
48 Возвращает *this
```

<a id="sym-1411358"></a>

## Chaos::FRigidParticleControlFlags::GetMACDEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticleControlFlags.h, строка 50 · function

```
bool Chaos::FRigidParticleControlFlags::GetMACDEnabled() const
```

AST · строки 50–50

```
50 Возвращает Flags.bMACDEnabled
```

<a id="sym-1411359"></a>

## Chaos::FRigidParticleControlFlags::SetMACDEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticleControlFlags.h, строка 51 · function

```
FRigidParticleControlFlags & Chaos::FRigidParticleControlFlags::SetMACDEnabled(const bool bEnabled)
```

Границы Ctags · строки 51–51

```
51 Записывает в Flags.bMACDEnabled значение bEnabled
51 Возвращает *this
```

<a id="sym-1411360"></a>

## Chaos::FRigidParticleControlFlags::GetPartialIslandSleepAllowed

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticleControlFlags.h, строка 53 · function

```
bool Chaos::FRigidParticleControlFlags::GetPartialIslandSleepAllowed() const
```

AST · строки 53–53

```
53 Возвращает Flags.bPartialIslandSleepAllowed
```

<a id="sym-1411361"></a>

## Chaos::FRigidParticleControlFlags::SetPartialIslandSleepAllowed

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticleControlFlags.h, строка 54 · function

```
FRigidParticleControlFlags & Chaos::FRigidParticleControlFlags::SetPartialIslandSleepAllowed(const bool bEnabled)
```

Границы Ctags · строки 54–54

```
54 Записывает в Flags.bPartialIslandSleepAllowed значение bEnabled
54 Возвращает *this
```

<a id="sym-1411362"></a>

## Chaos::FRigidParticleControlFlags::GetOneWayInteractionEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticleControlFlags.h, строка 56 · function

```
bool Chaos::FRigidParticleControlFlags::GetOneWayInteractionEnabled() const
```

AST · строки 56–56

```
56 Возвращает Flags.bOneWayInteractionEnabled
```

<a id="sym-1411363"></a>

## Chaos::FRigidParticleControlFlags::SetOneWayInteractionEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticleControlFlags.h, строка 57 · function

```
FRigidParticleControlFlags & Chaos::FRigidParticleControlFlags::SetOneWayInteractionEnabled(const bool bEnabled)
```

Границы Ctags · строки 57–57

```
57 Записывает в Flags.bOneWayInteractionEnabled значение bEnabled
57 Возвращает *this
```

<a id="sym-1411364"></a>

## Chaos::FRigidParticleControlFlags::GetInertiaConditioningEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticleControlFlags.h, строка 60 · function

```
bool Chaos::FRigidParticleControlFlags::GetInertiaConditioningEnabled() const
```

AST · строки 60–60

```
60 Возвращает Flags.bInertiaConditioningEnabled
```

<a id="sym-1411365"></a>

## Chaos::FRigidParticleControlFlags::SetInertiaConditioningEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticleControlFlags.h, строка 61 · function

```
FRigidParticleControlFlags & Chaos::FRigidParticleControlFlags::SetInertiaConditioningEnabled(const bool bEnabled)
```

Границы Ctags · строки 61–61

```
61 Записывает в Flags.bInertiaConditioningEnabled значение bEnabled
61 Возвращает *this
```

<a id="sym-1411366"></a>

## Chaos::FRigidParticleControlFlags::ToString

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticleControlFlags.h, строка 64 · prototype

```
FString Chaos::FRigidParticleControlFlags::ToString() const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398382)

Комментарий исходника

```
Used by rewind system debuging
```

<a id="sym-1411367"></a>

## Chaos::operator ==

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticleControlFlags.h, строка 67 · function

```
bool Chaos::operator ==(const FRigidParticleControlFlags & L,const FRigidParticleControlFlags & R)
```

AST · строки 67–67

```
67 Возвращает L.GetFlags() == R.GetFlags()
```

<a id="sym-1411368"></a>

## Chaos::operator !=

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticleControlFlags.h, строка 68 · function

```
bool Chaos::operator !=(const FRigidParticleControlFlags & L,const FRigidParticleControlFlags & R)
```

AST · строки 68–68

```
68 Возвращает L.GetFlags() != R.GetFlags()
```

<a id="sym-1411369"></a>

## Chaos::FRigidParticleControlFlags::GetMaxDepenetrationVelocityOverrideEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticleControlFlags.h, строка 74 · function

```
bool Chaos::FRigidParticleControlFlags::GetMaxDepenetrationVelocityOverrideEnabled() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 74–74

```
74 Возвращает false
```

<a id="sym-1411370"></a>

## Chaos::FRigidParticleControlFlags::SetMaxDepenetrationVelocityOverrideEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticleControlFlags.h, строка 77 · function

```
FRigidParticleControlFlags & Chaos::FRigidParticleControlFlags::SetMaxDepenetrationVelocityOverrideEnabled(const bool bEnabled)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 77–77

```
77 Возвращает *this
```

<a id="sym-1411371"></a>

## Chaos::FRigidParticleTransientFlags::FRigidParticleTransientFlags

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticleControlFlags.h, строка 125 · function

```
Chaos::FRigidParticleTransientFlags::FRigidParticleTransientFlags()
```

AST · строки 125–128

```
126 Инициализирует — : Bits(0)
127 Пустое тело функции.
```

<a id="sym-1411372"></a>

## Chaos::FRigidParticleTransientFlags::GetFlags

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticleControlFlags.h, строка 130 · function

```
FStorage Chaos::FRigidParticleTransientFlags::GetFlags() const
```

AST · строки 130–130

```
130 Возвращает Bits
```

<a id="sym-1411373"></a>

## Chaos::FRigidParticleTransientFlags::SetFlags

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticleControlFlags.h, строка 131 · function

```
void Chaos::FRigidParticleTransientFlags::SetFlags(const FStorage InFlags)
```

Выполняет присваивание Bits из InFlags. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 131–131

```
131 Записывает в Bits значение InFlags
```

<a id="sym-1411374"></a>

## Chaos::FRigidParticleTransientFlags::GetInertiaConditioningDirty

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticleControlFlags.h, строка 134 · function

```
bool Chaos::FRigidParticleTransientFlags::GetInertiaConditioningDirty() const
```

AST · строки 134–134

```
134 Возвращает Flags.bInertiaConditioningDirty
```

<a id="sym-1411375"></a>

## Chaos::FRigidParticleTransientFlags::SetInertiaConditioningDirty

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticleControlFlags.h, строка 135 · function

```
void Chaos::FRigidParticleTransientFlags::SetInertiaConditioningDirty()
```

Выполняет присваивание Flags.bInertiaConditioningDirty из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 135–135

```
135 Записывает в Flags.bInertiaConditioningDirty значение true
```

<a id="sym-1411376"></a>

## Chaos::FRigidParticleTransientFlags::ClearInertiaConditioningDirty

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticleControlFlags.h, строка 136 · function

```
void Chaos::FRigidParticleTransientFlags::ClearInertiaConditioningDirty()
```

Выполняет присваивание Flags.bInertiaConditioningDirty из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 136–136

```
136 Записывает в Flags.bInertiaConditioningDirty значение false
```

<a id="sym-1411377"></a>

## Chaos::FRigidParticleTransientFlags::GetUseIgnoreCollisionManager

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticleControlFlags.h, строка 139 · function

```
bool Chaos::FRigidParticleTransientFlags::GetUseIgnoreCollisionManager() const
```

AST · строки 139–139

```
139 Возвращает Flags.bUseIgnoreCollisionManager
```

<a id="sym-1411378"></a>

## Chaos::FRigidParticleTransientFlags::SetUseIgnoreCollisionManager

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticleControlFlags.h, строка 140 · function

```
void Chaos::FRigidParticleTransientFlags::SetUseIgnoreCollisionManager()
```

Выполняет присваивание Flags.bUseIgnoreCollisionManager из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 140–140

```
140 Записывает в Flags.bUseIgnoreCollisionManager значение true
```

<a id="sym-1411379"></a>

## Chaos::FRigidParticleTransientFlags::ClearUseIgnoreCollisionManager

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticleControlFlags.h, строка 141 · function

```
void Chaos::FRigidParticleTransientFlags::ClearUseIgnoreCollisionManager()
```

Выполняет присваивание Flags.bUseIgnoreCollisionManager из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 141–141

```
141 Записывает в Flags.bUseIgnoreCollisionManager значение false
```

<a id="sym-1411380"></a>

## Chaos::FRigidParticleTransientFlags::GetIsMovingKinematic

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticleControlFlags.h, строка 145 · function

```
bool Chaos::FRigidParticleTransientFlags::GetIsMovingKinematic() const
```

AST · строки 145–145

```
145 Возвращает Flags.bIsMovingKinematic
```

<a id="sym-1411381"></a>

## Chaos::FRigidParticleTransientFlags::SetIsMovingKinematic

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticleControlFlags.h, строка 146 · function

```
void Chaos::FRigidParticleTransientFlags::SetIsMovingKinematic()
```

Выполняет присваивание Flags.bIsMovingKinematic из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 146–146

```
146 Записывает в Flags.bIsMovingKinematic значение true
```

<a id="sym-1411382"></a>

## Chaos::FRigidParticleTransientFlags::ClearIsMovingKinematic

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticleControlFlags.h, строка 147 · function

```
void Chaos::FRigidParticleTransientFlags::ClearIsMovingKinematic()
```

Выполняет присваивание Flags.bIsMovingKinematic из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 147–147

```
147 Записывает в Flags.bIsMovingKinematic значение false
```

<a id="sym-1411383"></a>

## Chaos::TSleepData::TSleepData

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticles.h, строка 32 · function

```
Chaos::TSleepData::TSleepData()
```

AST · строки 32–35

```
33 Инициализирует — : Particle(nullptr) , Sleeping(true)
35 Пустое тело функции.
```

<a id="sym-1411384"></a>

## Chaos::TSleepData::TSleepData

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticles.h, строка 37 · function

```
Chaos::TSleepData::TSleepData(TGeometryParticleHandle<T,d> * InParticle,bool InSleeping)
```

AST · строки 37–41

```
39 Инициализирует — : Particle(InParticle) , Sleeping(InSleeping)
41 Пустое тело функции.
```

<a id="sym-1411385"></a>

## Chaos::NumBitsNeeded

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticles.h, строка 49 · function

```
int8 Chaos::NumBitsNeeded(const int8 MaxValue)
```

AST · строки 49–52

```
51 Возвращает MaxValue == 0 ? 0 : 1 + NumBitsNeeded(MaxValue >> 1)
```

<a id="sym-1411386"></a>

## Chaos::LowBitsMask

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticles.h, строка 55 · function

```
int8 Chaos::LowBitsMask(const int8 NumBits)
```

AST · строки 55–58

```
57 Возвращает NumBits == 0 ? 0 : (int8)((1 << (NumBits - 1)) | LowBitsMask(NumBits - 1))
```

<a id="sym-1411387"></a>

## Chaos::TRigidParticles::TRigidParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticles.h, строка 85 · function

```
Chaos::TRigidParticles::TRigidParticles()
```

AST · строки 85–89

```
86 Инициализирует — : TKinematicGeometryParticles<T, d>()
88 Вызывает RegisterArrays()
```

<a id="sym-1411388"></a>

## Chaos::TRigidParticles::TRigidParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticles.h, строка 91 · prototype

```
Chaos::TRigidParticles::TRigidParticles(const TRigidParticles<T,d> & Other)
```

Явное объявление · строки 91–91

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1411389"></a>

## Chaos::TRigidParticles::TRigidParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticles.h, строка 92 · function

```
Chaos::TRigidParticles::TRigidParticles(TRigidParticles<T,d> && Other)
```

AST · строки 92–121

```
93 Инициализирует — : TKinematicGeometryParticles<T, d>(MoveTemp(Other)) , CoreData(MoveTemp(Other.CoreData)) , MVSmooth(MoveTemp(Other.MVSmooth)) , MWSmooth(MoveTemp(Other.MWSmooth)) , MAcceleration(MoveTemp(Other.MAcceleration)) , MAngularAcceleration(MoveTemp(Other.MAngularAcceleration)) , MLinearImpulseVelocity(MoveTemp(Other.MLinearImpulseVelocity)) , MAngularImpulseVelocity(MoveTemp(Other.MAngularImpulseVelocity)) , MI(MoveTemp(Other.MI)) , MInvI(MoveTemp(Other.MInvI)) , MInvIConditioning(MoveTemp(Other.MInvIConditioning)) , MM(MoveTemp(Other.MM)) , MInvM(MoveTemp(Other.MInvM)) , MCenterOfMass(MoveTemp(Other.MCenterOfMass)) , MRotationOfMass(MoveTemp(Other.MRotationOfMass)) , MLinearEtherDrag(MoveTemp(Other.MLinearEtherDrag)) , MAngularEtherDrag(MoveTemp(Other.MAngularEtherDrag)) , MaxLinearSpeedsSq(MoveTemp(Other.MaxLinearSpeedsSq)) , MaxAngularSpeedsSq(MoveTemp(Other.MaxAngularSpeedsSq)) , MInitialOverlapDepenetrationVelocity(MoveTemp(Other.MInitialOverlapDepenetrationVelocity)) , MSleepThresholdMultiplier(MoveTemp(Other.MSleepThresholdMultiplier)) , MCollisionParticles(MoveTemp(Other.MCollisionParticles)) , MSleepType(MoveTemp(Other.MSleepType)) , MSleepCounter(MoveTemp(Other.MSleepCounter)) , MDisableCounter(MoveTemp(Other.MDisableCounter)) , MParticleIterationCounts(MoveTemp(Other.MParticleIterationCounts))
120 Вызывает RegisterArrays()
```

<a id="sym-1411390"></a>

## Chaos::TRigidParticles::RegisterArrays

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticles.h, строка 123 · function

```
void Chaos::TRigidParticles::RegisterArrays()
```

AST · строки 123–152

```
125 Вызывает TArrayCollection::AddArray(&CoreData)
127 Вызывает TArrayCollection::AddArray(&MVSmooth)
128 Вызывает TArrayCollection::AddArray(&MWSmooth)
129 Вызывает TArrayCollection::AddArray(&MAcceleration)
130 Вызывает TArrayCollection::AddArray(&MAngularAcceleration)
131 Вызывает TArrayCollection::AddArray(&MLinearImpulseVelocity)
132 Вызывает TArrayCollection::AddArray(&MAngularImpulseVelocity)
133 Вызывает TArrayCollection::AddArray(&MI)
134 Вызывает TArrayCollection::AddArray(&MInvI)
135 Вызывает TArrayCollection::AddArray(&MInvIConditioning)
136 Вызывает TArrayCollection::AddArray(&MM)
137 Вызывает TArrayCollection::AddArray(&MInvM)
138 Вызывает TArrayCollection::AddArray(&MCenterOfMass)
139 Вызывает TArrayCollection::AddArray(&MRotationOfMass)
140 Вызывает TArrayCollection::AddArray(&MLinearEtherDrag)
141 Вызывает TArrayCollection::AddArray(&MAngularEtherDrag)
142 Вызывает TArrayCollection::AddArray(&MaxLinearSpeedsSq)
143 Вызывает TArrayCollection::AddArray(&MaxAngularSpeedsSq)
144 Вызывает TArrayCollection::AddArray(&MInitialOverlapDepenetrationVelocity)
145 Вызывает TArrayCollection::AddArray(&MSleepThresholdMultiplier)
146 Вызывает TArrayCollection::AddArray(&MCollisionParticles)
147 Вызывает TArrayCollection::AddArray(&MSleepType)
148 Вызывает TArrayCollection::AddArray(&MSleepCounter)
149 Вызывает TArrayCollection::AddArray(&MDisableCounter)
150 Вызывает TArrayCollection::AddArray(&MParticleIterationCounts)
```

<a id="sym-1411391"></a>

## Chaos::TRigidParticles::~TRigidParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticles.h, строка 154 · prototype

```
Chaos::TRigidParticles::~TRigidParticles()
```

Явное объявление · строки 154–154

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1411392"></a>

## Chaos::TRigidParticles::VSmooth

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticles.h, строка 156 · function

```
const TVector<T,d> & Chaos::TRigidParticles::VSmooth(const int32 Index) const
```

Возвращает результат индексирования MVSmooth значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа MVSmooth.

Границы Ctags · строки 156–156

```
156 Возвращает MVSmooth[Index]
```

<a id="sym-1411393"></a>

## Chaos::TRigidParticles::VSmooth

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticles.h, строка 157 · function

```
TVector<T,d> & Chaos::TRigidParticles::VSmooth(const int32 Index)
```

Возвращает результат индексирования MVSmooth значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа MVSmooth.

Границы Ctags · строки 157–157

```
157 Возвращает MVSmooth[Index]
```

<a id="sym-1411394"></a>

## Chaos::TRigidParticles::WSmooth

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticles.h, строка 159 · function

```
const TVector<T,d> & Chaos::TRigidParticles::WSmooth(const int32 Index) const
```

Возвращает результат индексирования MWSmooth значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа MWSmooth.

Границы Ctags · строки 159–159

```
159 Возвращает MWSmooth[Index]
```

<a id="sym-1411395"></a>

## Chaos::TRigidParticles::WSmooth

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticles.h, строка 160 · function

```
TVector<T,d> & Chaos::TRigidParticles::WSmooth(const int32 Index)
```

Возвращает результат индексирования MWSmooth значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа MWSmooth.

Границы Ctags · строки 160–160

```
160 Возвращает MWSmooth[Index]
```

<a id="sym-1411396"></a>

## Chaos::TRigidParticles::AngularAcceleration

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticles.h, строка 162 · function

```
const TVector<T,d> & Chaos::TRigidParticles::AngularAcceleration(const int32 Index) const
```

Возвращает результат индексирования MAngularAcceleration значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа MAngularAcceleration.

Границы Ctags · строки 162–162

```
162 Возвращает MAngularAcceleration[Index]
```

<a id="sym-1411397"></a>

## Chaos::TRigidParticles::AngularAcceleration

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticles.h, строка 163 · function

```
TVector<T,d> & Chaos::TRigidParticles::AngularAcceleration(const int32 Index)
```

Возвращает результат индексирования MAngularAcceleration значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа MAngularAcceleration.

Границы Ctags · строки 163–163

```
163 Возвращает MAngularAcceleration[Index]
```

<a id="sym-1411398"></a>

## Chaos::TRigidParticles::Acceleration

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticles.h, строка 165 · function

```
const TVector<T,d> & Chaos::TRigidParticles::Acceleration(const int32 Index) const
```

Возвращает результат индексирования MAcceleration значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа MAcceleration.

Границы Ctags · строки 165–165

```
165 Возвращает MAcceleration[Index]
```

<a id="sym-1411399"></a>

## Chaos::TRigidParticles::Acceleration

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticles.h, строка 166 · function

```
TVector<T,d> & Chaos::TRigidParticles::Acceleration(const int32 Index)
```

Возвращает результат индексирования MAcceleration значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа MAcceleration.

Границы Ctags · строки 166–166

```
166 Возвращает MAcceleration[Index]
```

<a id="sym-1411400"></a>

## Chaos::TRigidParticles::LinearImpulseVelocity

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticles.h, строка 168 · function

```
const TVector<T,d> & Chaos::TRigidParticles::LinearImpulseVelocity(const int32 Index) const
```

Возвращает результат индексирования MLinearImpulseVelocity значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа MLinearImpulseVelocity.

Границы Ctags · строки 168–168

```
168 Возвращает MLinearImpulseVelocity[Index]
```

<a id="sym-1411401"></a>

## Chaos::TRigidParticles::LinearImpulseVelocity

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticles.h, строка 169 · function

```
TVector<T,d> & Chaos::TRigidParticles::LinearImpulseVelocity(const int32 Index)
```

Возвращает результат индексирования MLinearImpulseVelocity значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа MLinearImpulseVelocity.

Границы Ctags · строки 169–169

```
169 Возвращает MLinearImpulseVelocity[Index]
```

<a id="sym-1411402"></a>

## Chaos::TRigidParticles::AngularImpulseVelocity

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticles.h, строка 171 · function

```
const TVector<T,d> & Chaos::TRigidParticles::AngularImpulseVelocity(const int32 Index) const
```

Возвращает результат индексирования MAngularImpulseVelocity значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа MAngularImpulseVelocity.

Границы Ctags · строки 171–171

```
171 Возвращает MAngularImpulseVelocity[Index]
```

<a id="sym-1411403"></a>

## Chaos::TRigidParticles::AngularImpulseVelocity

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticles.h, строка 172 · function

```
TVector<T,d> & Chaos::TRigidParticles::AngularImpulseVelocity(const int32 Index)
```

Возвращает результат индексирования MAngularImpulseVelocity значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа MAngularImpulseVelocity.

Границы Ctags · строки 172–172

```
172 Возвращает MAngularImpulseVelocity[Index]
```

<a id="sym-1411404"></a>

## Chaos::TRigidParticles::I

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticles.h, строка 174 · function

```
const TVec3<FRealSingle> & Chaos::TRigidParticles::I(const int32 Index) const
```

Возвращает результат индексирования MI значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа MI.

Границы Ctags · строки 174–174

```
174 Возвращает MI[Index]
```

<a id="sym-1411405"></a>

## Chaos::TRigidParticles::I

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticles.h, строка 175 · function

```
TVec3<FRealSingle> & Chaos::TRigidParticles::I(const int32 Index)
```

Возвращает результат индексирования MI значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа MI.

Границы Ctags · строки 175–175

```
175 Возвращает MI[Index]
```

<a id="sym-1411406"></a>

## Chaos::TRigidParticles::InvI

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticles.h, строка 177 · function

```
const TVec3<FRealSingle> & Chaos::TRigidParticles::InvI(const int32 Index) const
```

Возвращает результат индексирования MInvI значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа MInvI.

Границы Ctags · строки 177–177

```
177 Возвращает MInvI[Index]
```

<a id="sym-1411407"></a>

## Chaos::TRigidParticles::InvI

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticles.h, строка 178 · function

```
TVec3<FRealSingle> & Chaos::TRigidParticles::InvI(const int32 Index)
```

Возвращает результат индексирования MInvI значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа MInvI.

Границы Ctags · строки 178–178

```
178 Возвращает MInvI[Index]
```

<a id="sym-1411408"></a>

## Chaos::TRigidParticles::InvIConditioning

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticles.h, строка 180 · function

```
const TVec3<FRealSingle> & Chaos::TRigidParticles::InvIConditioning(const int32 Index) const
```

Возвращает результат индексирования MInvIConditioning значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа MInvIConditioning.

Границы Ctags · строки 180–180

```
180 Возвращает MInvIConditioning[Index]
```

<a id="sym-1411409"></a>

## Chaos::TRigidParticles::InvIConditioning

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticles.h, строка 181 · function

```
TVec3<FRealSingle> & Chaos::TRigidParticles::InvIConditioning(const int32 Index)
```

Возвращает результат индексирования MInvIConditioning значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа MInvIConditioning.

Границы Ctags · строки 181–181

```
181 Возвращает MInvIConditioning[Index]
```

<a id="sym-1411410"></a>

## Chaos::TRigidParticles::M

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticles.h, строка 183 · function

```
const T Chaos::TRigidParticles::M(const int32 Index) const
```

Возвращает результат индексирования MM значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа MM.

AST · строки 183–183

```
183 Возвращает MM[Index]
```

<a id="sym-1411411"></a>

## Chaos::TRigidParticles::M

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticles.h, строка 184 · function

```
T & Chaos::TRigidParticles::M(const int32 Index)
```

Возвращает результат индексирования MM значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа MM.

Границы Ctags · строки 184–184

```
184 Возвращает MM[Index]
```

<a id="sym-1411412"></a>

## Chaos::TRigidParticles::InvM

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticles.h, строка 186 · function

```
const T Chaos::TRigidParticles::InvM(const int32 Index) const
```

Возвращает результат индексирования MInvM значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа MInvM.

AST · строки 186–186

```
186 Возвращает MInvM[Index]
```

<a id="sym-1411413"></a>

## Chaos::TRigidParticles::InvM

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticles.h, строка 187 · function

```
T & Chaos::TRigidParticles::InvM(const int32 Index)
```

Возвращает результат индексирования MInvM значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа MInvM.

Границы Ctags · строки 187–187

```
187 Возвращает MInvM[Index]
```

<a id="sym-1411414"></a>

## Chaos::TRigidParticles::CenterOfMass

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticles.h, строка 189 · function

```
const TVector<T,d> & Chaos::TRigidParticles::CenterOfMass(const int32 Index) const
```

Возвращает результат индексирования MCenterOfMass значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа MCenterOfMass.

Границы Ctags · строки 189–189

```
189 Возвращает MCenterOfMass[Index]
```

<a id="sym-1411415"></a>

## Chaos::TRigidParticles::CenterOfMass

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticles.h, строка 190 · function

```
TVector<T,d> & Chaos::TRigidParticles::CenterOfMass(const int32 Index)
```

Возвращает результат индексирования MCenterOfMass значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа MCenterOfMass.

Границы Ctags · строки 190–190

```
190 Возвращает MCenterOfMass[Index]
```

<a id="sym-1411416"></a>

## Chaos::TRigidParticles::RotationOfMass

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticles.h, строка 192 · function

```
const TRotation<T,d> & Chaos::TRigidParticles::RotationOfMass(const int32 Index) const
```

Возвращает результат индексирования MRotationOfMass значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа MRotationOfMass.

Границы Ctags · строки 192–192

```
192 Возвращает MRotationOfMass[Index]
```

<a id="sym-1411417"></a>

## Chaos::TRigidParticles::RotationOfMass

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticles.h, строка 193 · function

```
TRotation<T,d> & Chaos::TRigidParticles::RotationOfMass(const int32 Index)
```

Возвращает результат индексирования MRotationOfMass значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа MRotationOfMass.

Границы Ctags · строки 193–193

```
193 Возвращает MRotationOfMass[Index]
```

<a id="sym-1411418"></a>

## Chaos::TRigidParticles::LinearEtherDrag

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticles.h, строка 195 · function

```
const T & Chaos::TRigidParticles::LinearEtherDrag(const int32 index) const
```

Возвращает результат индексирования MLinearEtherDrag значением index. Проверка допустимости индекса внутри оператора [] зависит от типа MLinearEtherDrag.

Границы Ctags · строки 195–195

```
195 Возвращает MLinearEtherDrag[index]
```

<a id="sym-1411419"></a>

## Chaos::TRigidParticles::LinearEtherDrag

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticles.h, строка 196 · function

```
T & Chaos::TRigidParticles::LinearEtherDrag(const int32 index)
```

Возвращает результат индексирования MLinearEtherDrag значением index. Проверка допустимости индекса внутри оператора [] зависит от типа MLinearEtherDrag.

Границы Ctags · строки 196–196

```
196 Возвращает MLinearEtherDrag[index]
```

<a id="sym-1411420"></a>

## Chaos::TRigidParticles::AngularEtherDrag

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticles.h, строка 198 · function

```
const T & Chaos::TRigidParticles::AngularEtherDrag(const int32 index) const
```

Возвращает результат индексирования MAngularEtherDrag значением index. Проверка допустимости индекса внутри оператора [] зависит от типа MAngularEtherDrag.

Границы Ctags · строки 198–198

```
198 Возвращает MAngularEtherDrag[index]
```

<a id="sym-1411421"></a>

## Chaos::TRigidParticles::AngularEtherDrag

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticles.h, строка 199 · function

```
T & Chaos::TRigidParticles::AngularEtherDrag(const int32 index)
```

Возвращает результат индексирования MAngularEtherDrag значением index. Проверка допустимости индекса внутри оператора [] зависит от типа MAngularEtherDrag.

Границы Ctags · строки 199–199

```
199 Возвращает MAngularEtherDrag[index]
```

<a id="sym-1411422"></a>

## Chaos::TRigidParticles::MaxLinearSpeedSq

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticles.h, строка 201 · function

```
const T & Chaos::TRigidParticles::MaxLinearSpeedSq(const int32 index) const
```

Возвращает результат индексирования MaxLinearSpeedsSq значением index. Проверка допустимости индекса внутри оператора [] зависит от типа MaxLinearSpeedsSq.

Границы Ctags · строки 201–201

```
201 Возвращает MaxLinearSpeedsSq[index]
```

<a id="sym-1411423"></a>

## Chaos::TRigidParticles::MaxLinearSpeedSq

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticles.h, строка 202 · function

```
T & Chaos::TRigidParticles::MaxLinearSpeedSq(const int32 index)
```

Возвращает результат индексирования MaxLinearSpeedsSq значением index. Проверка допустимости индекса внутри оператора [] зависит от типа MaxLinearSpeedsSq.

Границы Ctags · строки 202–202

```
202 Возвращает MaxLinearSpeedsSq[index]
```

<a id="sym-1411424"></a>

## Chaos::TRigidParticles::MaxAngularSpeedSq

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticles.h, строка 204 · function

```
const T & Chaos::TRigidParticles::MaxAngularSpeedSq(const int32 index) const
```

Возвращает результат индексирования MaxAngularSpeedsSq значением index. Проверка допустимости индекса внутри оператора [] зависит от типа MaxAngularSpeedsSq.

Границы Ctags · строки 204–204

```
204 Возвращает MaxAngularSpeedsSq[index]
```

<a id="sym-1411425"></a>

## Chaos::TRigidParticles::MaxAngularSpeedSq

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticles.h, строка 205 · function

```
T & Chaos::TRigidParticles::MaxAngularSpeedSq(const int32 index)
```

Возвращает результат индексирования MaxAngularSpeedsSq значением index. Проверка допустимости индекса внутри оператора [] зависит от типа MaxAngularSpeedsSq.

Границы Ctags · строки 205–205

```
205 Возвращает MaxAngularSpeedsSq[index]
```

<a id="sym-1411426"></a>

## Chaos::TRigidParticles::InitialOverlapDepenetrationVelocity

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticles.h, строка 207 · function

```
const FRealSingle & Chaos::TRigidParticles::InitialOverlapDepenetrationVelocity(const int32 index) const
```

Возвращает результат индексирования MInitialOverlapDepenetrationVelocity значением index. Проверка допустимости индекса внутри оператора [] зависит от типа MInitialOverlapDepenetrationVelocity.

Границы Ctags · строки 207–207

```
207 Возвращает MInitialOverlapDepenetrationVelocity[index]
```

<a id="sym-1411427"></a>

## Chaos::TRigidParticles::InitialOverlapDepenetrationVelocity

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticles.h, строка 208 · function

```
FRealSingle & Chaos::TRigidParticles::InitialOverlapDepenetrationVelocity(const int32 index)
```

Возвращает результат индексирования MInitialOverlapDepenetrationVelocity значением index. Проверка допустимости индекса внутри оператора [] зависит от типа MInitialOverlapDepenetrationVelocity.

Границы Ctags · строки 208–208

```
208 Возвращает MInitialOverlapDepenetrationVelocity[index]
```

<a id="sym-1411428"></a>

## Chaos::TRigidParticles::SleepThresholdMultiplier

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticles.h, строка 210 · function

```
const FRealSingle & Chaos::TRigidParticles::SleepThresholdMultiplier(const int32 Index) const
```

Возвращает результат индексирования MSleepThresholdMultiplier значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа MSleepThresholdMultiplier.

Границы Ctags · строки 210–210

```
210 Возвращает MSleepThresholdMultiplier[Index]
```

<a id="sym-1411429"></a>

## Chaos::TRigidParticles::SleepThresholdMultiplier

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticles.h, строка 211 · function

```
FRealSingle & Chaos::TRigidParticles::SleepThresholdMultiplier(const int32 Index)
```

Возвращает результат индексирования MSleepThresholdMultiplier значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа MSleepThresholdMultiplier.

Границы Ctags · строки 211–211

```
211 Возвращает MSleepThresholdMultiplier[Index]
```

<a id="sym-1411430"></a>

## Chaos::TRigidParticles::CollisionParticlesSize

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticles.h, строка 213 · function

```
int32 Chaos::TRigidParticles::CollisionParticlesSize(int32 Index) const
```

AST · строки 213–213

```
213 Возвращает MCollisionParticles[Index] == nullptr ? 0 : MCollisionParticles[Index]->Size()
```

<a id="sym-1411431"></a>

## Chaos::TRigidParticles::CollisionParticlesInitIfNeeded

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticles.h, строка 215 · prototype

```
void Chaos::TRigidParticles::CollisionParticlesInitIfNeeded(const int32 Index)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398384)

<a id="sym-1411432"></a>

## Chaos::TRigidParticles::SetCollisionParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticles.h, строка 216 · prototype

```
void Chaos::TRigidParticles::SetCollisionParticles(const int32 Index,TParticles<T,d> && Particles)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398385)

<a id="sym-1411433"></a>

## Chaos::TRigidParticles::CollisionParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticles.h, строка 218 · function

```
const TUniquePtr<TBVHParticles<T,d>> & Chaos::TRigidParticles::CollisionParticles(const int32 Index) const
```

Возвращает результат индексирования MCollisionParticles значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа MCollisionParticles.

Границы Ctags · строки 218–218

```
218 Возвращает MCollisionParticles[Index]
```

<a id="sym-1411434"></a>

## Chaos::TRigidParticles::CollisionParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticles.h, строка 219 · function

```
TUniquePtr<TBVHParticles<T,d>> & Chaos::TRigidParticles::CollisionParticles(const int32 Index)
```

Возвращает результат индексирования MCollisionParticles значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа MCollisionParticles.

Границы Ctags · строки 219–219

```
219 Возвращает MCollisionParticles[Index]
```

<a id="sym-1411435"></a>

## Chaos::TRigidParticles::CollisionGroup

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticles.h, строка 221 · function

```
const int32 Chaos::TRigidParticles::CollisionGroup(const int32 Index) const
```

AST · строки 221–221

```
221 Возвращает CoreData[Index].CollisionGroup
```

<a id="sym-1411436"></a>

## Chaos::TRigidParticles::CollisionGroup

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticles.h, строка 222 · function

```
int32 & Chaos::TRigidParticles::CollisionGroup(const int32 Index)
```

Границы Ctags · строки 222–222

```
222 Возвращает CoreData[Index].CollisionGroup
```

<a id="sym-1411437"></a>

## Chaos::TRigidParticles::HasCollisionConstraintFlag

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticles.h, строка 224 · function

```
bool Chaos::TRigidParticles::HasCollisionConstraintFlag(const ECollisionConstraintFlags Flag,const int32 Index) const
```

AST · строки 224–224

```
224 Возвращает (CoreData[Index].CollisionConstraintFlags & (uint32)Flag) != 0
```

<a id="sym-1411438"></a>

## Chaos::TRigidParticles::AddCollisionConstraintFlag

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticles.h, строка 225 · function

```
void Chaos::TRigidParticles::AddCollisionConstraintFlag(const ECollisionConstraintFlags Flag,const int32 Index)
```

AST · строки 225–225

```
225 Обновляет CoreData[Index].CollisionConstraintFlags операцией |= с (uint32)Flag
```

<a id="sym-1411439"></a>

## Chaos::TRigidParticles::RemoveCollisionConstraintFlag

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticles.h, строка 226 · function

```
void Chaos::TRigidParticles::RemoveCollisionConstraintFlag(const ECollisionConstraintFlags Flag,const int32 Index)
```

AST · строки 226–226

```
226 Обновляет CoreData[Index].CollisionConstraintFlags операцией &= с ~(uint32)Flag
```

<a id="sym-1411440"></a>

## Chaos::TRigidParticles::SetCollisionConstraintFlags

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticles.h, строка 227 · function

```
void Chaos::TRigidParticles::SetCollisionConstraintFlags(const int32 Index,const uint32 Flags)
```

AST · строки 227–227

```
227 Записывает в CoreData[Index].CollisionConstraintFlags значение Flags
```

<a id="sym-1411441"></a>

## Chaos::TRigidParticles::CollisionConstraintFlags

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticles.h, строка 228 · function

```
uint32 Chaos::TRigidParticles::CollisionConstraintFlags(const int32 Index) const
```

AST · строки 228–228

```
228 Возвращает CoreData[Index].CollisionConstraintFlags
```

<a id="sym-1411442"></a>

## Chaos::TRigidParticles::Disabled

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticles.h, строка 230 · function

```
const bool Chaos::TRigidParticles::Disabled(const int32 Index) const
```

AST · строки 230–230

```
230 Возвращает CoreData[Index].bDisabled
```

<a id="sym-1411443"></a>

## Chaos::TRigidParticles::DisabledRef

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticles.h, строка 232 · function

```
bool & Chaos::TRigidParticles::DisabledRef(const int32 Index)
```

Границы Ctags · строки 232–232

```
232 Возвращает CoreData[Index].bDisabled
```

<a id="sym-1411444"></a>

## Chaos::TRigidParticles::SetDisabledLowLevel

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticles.h, строка 236 · function

```
void Chaos::TRigidParticles::SetDisabledLowLevel(const int32 Index,bool InDisabled)
```

AST · строки 236–236

```
236 Записывает в CoreData[Index].bDisabled значение InDisabled
```

<a id="sym-1411445"></a>

## Chaos::TRigidParticles::ControlFlags

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticles.h, строка 238 · function

```
const FRigidParticleControlFlags & Chaos::TRigidParticles::ControlFlags(const int32 Index) const
```

Границы Ctags · строки 238–238

```
238 Возвращает CoreData[Index].ControlFlags
```

<a id="sym-1411446"></a>

## Chaos::TRigidParticles::ControlFlags

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticles.h, строка 239 · function

```
FRigidParticleControlFlags & Chaos::TRigidParticles::ControlFlags(const int32 Index)
```

Границы Ctags · строки 239–239

```
239 Возвращает CoreData[Index].ControlFlags
```

<a id="sym-1411447"></a>

## Chaos::TRigidParticles::TransientFlags

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticles.h, строка 241 · function

```
const FRigidParticleTransientFlags & Chaos::TRigidParticles::TransientFlags(const int32 Index) const
```

Границы Ctags · строки 241–241

```
241 Возвращает CoreData[Index].TransientFlags
```

<a id="sym-1411448"></a>

## Chaos::TRigidParticles::TransientFlags

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticles.h, строка 242 · function

```
FRigidParticleTransientFlags & Chaos::TRigidParticles::TransientFlags(const int32 Index)
```

Границы Ctags · строки 242–242

```
242 Возвращает CoreData[Index].TransientFlags
```

<a id="sym-1411449"></a>

## Chaos::TRigidParticles::SleepType

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticles.h, строка 244 · function

```
ESleepType Chaos::TRigidParticles::SleepType(const int32 Index) const
```

Возвращает результат индексирования MSleepType значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа MSleepType.

AST · строки 244–244

```
244 Возвращает MSleepType[Index]
```

<a id="sym-1411450"></a>

## Chaos::TRigidParticles::SleepType

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticles.h, строка 245 · function

```
ESleepType & Chaos::TRigidParticles::SleepType(const int32 Index)
```

Возвращает результат индексирования MSleepType значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа MSleepType.

Границы Ctags · строки 245–245

```
245 Возвращает MSleepType[Index]
```

<a id="sym-1411451"></a>

## Chaos::TRigidParticles::SleepCounter

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticles.h, строка 247 · function

```
int8 Chaos::TRigidParticles::SleepCounter(const int32 Index) const
```

Возвращает результат индексирования MSleepCounter значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа MSleepCounter.

AST · строки 247–247

```
247 Возвращает MSleepCounter[Index]
```

<a id="sym-1411452"></a>

## Chaos::TRigidParticles::SleepCounter

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticles.h, строка 248 · function

```
int8 & Chaos::TRigidParticles::SleepCounter(const int32 Index)
```

Возвращает результат индексирования MSleepCounter значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа MSleepCounter.

Границы Ctags · строки 248–248

```
248 Возвращает MSleepCounter[Index]
```

<a id="sym-1411453"></a>

## Chaos::TRigidParticles::DisableCounter

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticles.h, строка 250 · function

```
int8 Chaos::TRigidParticles::DisableCounter(const int32 Index) const
```

Возвращает результат индексирования MDisableCounter значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа MDisableCounter.

AST · строки 250–250

```
250 Возвращает MDisableCounter[Index]
```

<a id="sym-1411454"></a>

## Chaos::TRigidParticles::DisableCounter

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticles.h, строка 251 · function

```
int8 & Chaos::TRigidParticles::DisableCounter(const int32 Index)
```

Возвращает результат индексирования MDisableCounter значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа MDisableCounter.

Границы Ctags · строки 251–251

```
251 Возвращает MDisableCounter[Index]
```

<a id="sym-1411455"></a>

## Chaos::TRigidParticles::ParticleIterationCounts

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticles.h, строка 253 · function

```
Private::FIterationSettings Chaos::TRigidParticles::ParticleIterationCounts(const int32 Index) const
```

Возвращает результат индексирования MParticleIterationCounts значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа MParticleIterationCounts.

Границы Ctags · строки 253–253

```
253 Возвращает MParticleIterationCounts[Index]
```

<a id="sym-1411456"></a>

## Chaos::TRigidParticles::ParticleIterationCounts

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticles.h, строка 254 · function

```
Private::FIterationSettings & Chaos::TRigidParticles::ParticleIterationCounts(const int32 Index)
```

Возвращает результат индексирования MParticleIterationCounts значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа MParticleIterationCounts.

Границы Ctags · строки 254–254

```
254 Возвращает MParticleIterationCounts[Index]
```

<a id="sym-1411457"></a>

## Chaos::TRigidParticles::GetSleepData

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticles.h, строка 257 · function

```
TArray<TSleepData<T,d>> & Chaos::TRigidParticles::GetSleepData()
```

Границы Ctags · строки 257–257

```
257 Возвращает MSleepData
```

<a id="sym-1411458"></a>

## Chaos::TRigidParticles::AddSleepData

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticles.h, строка 258 · function

```
void Chaos::TRigidParticles::AddSleepData(TGeometryParticleHandle<T,d> * Particle,bool Sleeping)
```

AST · строки 258–267

```
260 Объявляет — TSleepData<T, d> SleepData;
261 Записывает в SleepData.Particle значение Particle
262 Записывает в SleepData.Sleeping значение Sleeping
264 Вызывает SleepDataLock.WriteLock()
265 Вызывает MSleepData.Add(SleepData)
266 Вызывает SleepDataLock.WriteUnlock()
```

<a id="sym-1411459"></a>

## Chaos::TRigidParticles::ClearSleepData

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticles.h, строка 268 · function

```
void Chaos::TRigidParticles::ClearSleepData()
```

AST · строки 268–273

```
270 Вызывает SleepDataLock.WriteLock()
271 Вызывает MSleepData.Empty()
272 Вызывает SleepDataLock.WriteUnlock()
```

<a id="sym-1411460"></a>

## Chaos::TRigidParticles::GetSleepDataLock

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticles.h, строка 274 · function

```
FTransactionallySafeRWLock & Chaos::TRigidParticles::GetSleepDataLock()
```

Границы Ctags · строки 274–274

```
274 Возвращает SleepDataLock
```

<a id="sym-1411461"></a>

## Chaos::TRigidParticles::ObjectState

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticles.h, строка 276 · function

```
const EObjectStateType Chaos::TRigidParticles::ObjectState(const int32 Index) const
```

AST · строки 276–276

```
276 Возвращает CoreData[Index].ObjectState
```

<a id="sym-1411462"></a>

## Chaos::TRigidParticles::ObjectState

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticles.h, строка 277 · function

```
EObjectStateType & Chaos::TRigidParticles::ObjectState(const int32 Index)
```

Границы Ctags · строки 277–277

```
277 Возвращает CoreData[Index].ObjectState
```

<a id="sym-1411463"></a>

## Chaos::TRigidParticles::PreObjectState

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticles.h, строка 279 · function

```
const EObjectStateType Chaos::TRigidParticles::PreObjectState(const int32 Index) const
```

AST · строки 279–279

```
279 Возвращает CoreData[Index].PreObjectState
```

<a id="sym-1411464"></a>

## Chaos::TRigidParticles::PreObjectState

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticles.h, строка 280 · function

```
EObjectStateType & Chaos::TRigidParticles::PreObjectState(const int32 Index)
```

Границы Ctags · строки 280–280

```
280 Возвращает CoreData[Index].PreObjectState
```

<a id="sym-1411465"></a>

## Chaos::TRigidParticles::Dynamic

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticles.h, строка 282 · function

```
const bool Chaos::TRigidParticles::Dynamic(const int32 Index) const
```

AST · строки 282–282

```
282 Возвращает ObjectState(Index) == EObjectStateType::Dynamic
```

<a id="sym-1411466"></a>

## Chaos::TRigidParticles::Sleeping

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticles.h, строка 284 · function

```
const bool Chaos::TRigidParticles::Sleeping(const int32 Index) const
```

AST · строки 284–284

```
284 Возвращает ObjectState(Index) == EObjectStateType::Sleeping
```

<a id="sym-1411467"></a>

## Chaos::TRigidParticles::HasInfiniteMass

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticles.h, строка 286 · function

```
const bool Chaos::TRigidParticles::HasInfiniteMass(const int32 Index) const
```

AST · строки 286–286

```
286 Возвращает MInvM[Index] == (T)0
```

<a id="sym-1411468"></a>

## Chaos::TRigidParticles::ToString

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticles.h, строка 288 · function

```
FString Chaos::TRigidParticles::ToString(int32 Index) const
```

AST · строки 288–295

```
290 Объявляет — FString BaseString = TKinematicGeometryParticles<T, d>::ToString(Index);
291 Возвращает FString::Printf(TEXT("%s, MAcceleration:%s, MAngularAcceleration:%s, MLinearImpulseVelocity:%s, MAngularImpulseVelocity:%s, MI:%s, MInvI:%s, MM:%f, MInvM:%f, MCenterOfMass:%s, MRotationOfMass:%s, MCollisionParticles(num):%d, MCollisionGroup:%d, MDisabled:%d, MSleeping:%d"), *BaseString, *Acceleration(Index).ToString(), *AngularAcceleration(Index).ToString(), *LinearImpulseVelocity(Index).ToString(), *AngularImpulseVelocity(Index).ToString(), *I(Index).ToString(), *InvI(Index).ToString(), M(Index), InvM(Index), *CenterOfMass(Index).ToString(), *RotationOfMass(Index).ToString(), CollisionParticlesSize(Index), CollisionGroup(Index), Disabled(Index), Sleeping(Index))
```

<a id="sym-1411469"></a>

## Chaos::TRigidParticles::Serialize

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticles.h, строка 297 · function

```
void Chaos::TRigidParticles::Serialize(FChaosArchive & Ar)
```

AST · строки 297–365

```
299 Вызывает TKinematicGeometryParticles<T,d>::Serialize(Ar)
305 Объявляет — FLegacyData LegacyData;
306 Объявляет — TArrayCollectionArray<int32> LegacyIslandIndex;
308 Если (!Ar.IsLoading())
310   Вызывает LegacyData.CopyFromCoreData(CoreData)
311   Вызывает LegacyIslandIndex.SetNumZeroed(MCollisionParticles.Num())
314 Вызывает Ar.UsingCustomVersion(FExternalPhysicsCustomObjectVersion::GUID)
315 Если (Ar.CustomVer(FExternalPhysicsCustomObjectVersion::GUID) >= FExternalPhysicsCustomObjectVersion::KinematicCentersOfMass)
317   Операция — Ar << MCenterOfMass
318   Операция — Ar << MRotationOfMass
321 Операция — Ar << MAcceleration << MAngularAcceleration << MLinearImpulseVelocity << MAngularImpulseVelocity
323 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
324 Вызывает Ar.UsingCustomVersion(FUE5ReleaseStreamObjectVersion::GUID)
325 Если (Ar.IsLoading() && Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::ChaosInertiaConvertedToVec3 && Ar.CustomVer(FUE5ReleaseStreamObjectVersion::GUID) < FUE5ReleaseStreamObjectVersion::ChaosInertiaConvertedToVec3)
328   Объявляет — TArray<PMatrix<T, d, d>> IArray;
329   Объявляет — TArray<PMatrix<T, d, d>> InvIArray;
330   Операция — Ar << IArray << InvIArray
332   Цикл — for (int32 Idx = 0; Idx < IArray.Num(); ++Idx)
334     Вызывает MI.Add(IArray[Idx].GetDiagonal())
335     Вызывает MInvI.Add(InvIArray[Idx].GetDiagonal())
338 Иначе
340   Операция — Ar << MI << MInvI
343 Вызывает MInvIConditioning.Resize(MInvI.Num())
344 Цикл — for (int32 Index = 0; Index < MInvI.Num(); ++Index)
346   Записывает в MInvIConditioning[Index] значение TVec3<FRealSingle>(1)
349 Операция — Ar << MM << MInvM
351 Вызывает Ar.UsingCustomVersion(FExternalPhysicsCustomObjectVersion::GUID)
352 Если (Ar.CustomVer(FExternalPhysicsCustomObjectVersion::GUID) >= FExternalPhysicsCustomObjectVersion::AddDampingToRigids)
354   Операция — Ar << MLinearEtherDrag << MAngularEtherDrag
357 Операция — Ar << MCollisionParticles << LegacyData.MCollisionGroup << LegacyIslandIndex << LegacyData.MDisabled << LegacyData.MObjectState << MSleepType
361 Если (Ar.IsLoading())
363   Вызывает LegacyData.CopyToCoreData(CoreData)
```

<a id="sym-1411470"></a>

## Chaos::TRigidParticles::IslandIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticles.h, строка 368 · function

```
const int32 Chaos::TRigidParticles::IslandIndex(const int32 Index) const
```

AST · строки 368–368

```
368 Возвращает INDEX_NONE
```

<a id="sym-1411471"></a>

## Chaos::TRigidParticles::IslandIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticles.h, строка 369 · function

```
int32 & Chaos::TRigidParticles::IslandIndex(const int32 Index)
```

Границы Ctags · строки 369–369

```
369 Объявляет — static int32 Dummy = INDEX_NONE;
369 Возвращает Dummy
```

<a id="sym-1411472"></a>

## Chaos::TRigidParticles::FLegacyData::CopyFromCoreData

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticles.h, строка 380 · function

```
void Chaos::TRigidParticles::FLegacyData::CopyFromCoreData(const TArrayCollectionArray<FRigidParticleCoreData> & Source)
```

AST · строки 380–392

```
382 Вызывает MCollisionGroup.Resize(Source.Num())
383 Вызывает MObjectState.Resize(Source.Num())
384 Вызывает MDisabled.Resize(Source.Num())
386 Цикл — for (int32 Index = 0; Index < Source.Num(); ++Index)
388   Записывает в MCollisionGroup[Index] значение Source[Index].CollisionGroup
389   Записывает в MObjectState[Index] значение Source[Index].ObjectState
390   Записывает в MDisabled[Index] значение Source[Index].bDisabled
```

<a id="sym-1411473"></a>

## Chaos::TRigidParticles::FLegacyData::CopyToCoreData

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticles.h, строка 394 · function

```
void Chaos::TRigidParticles::FLegacyData::CopyToCoreData(TArrayCollectionArray<FRigidParticleCoreData> & Dest)
```

AST · строки 394–404

```
396 Вызывает Dest.Resize(MCollisionGroup.Num())
398 Цикл — for (int32 Index = 0; Index < Dest.Num(); ++Index)
400   Записывает в Dest[Index].CollisionGroup значение MCollisionGroup[Index]
401   Записывает в Dest[Index].ObjectState значение MObjectState[Index]
402   Записывает в Dest[Index].bDisabled значение MDisabled[Index]
```

<a id="sym-1411474"></a>

## Chaos::operator <<

Source/Runtime/Experimental/Chaos/Public/Chaos/RigidParticles.h, строка 441 · function

```
FChaosArchive & Chaos::operator <<(FChaosArchive & Ar,TRigidParticles<T,d> & Particles)
```

Границы Ctags · строки 441–445

```
443 Вызывает Particles.Serialize(Ar)
444 Возвращает Ar
```

<a id="sym-1411475"></a>

## Chaos::FSATResult::FSATResult

Source/Runtime/Experimental/Chaos/Public/Chaos/SAT.h, строка 22 · function

```
Chaos::FSATResult::FSATResult()
```

AST · строки 22–26

```
23 Инициализирует — : FeatureTypes{ ESATFeatureType::None, ESATFeatureType::None } , FeatureIndices{ INDEX_NONE, INDEX_NONE } , SignedDistance(TNumericLimits<FReal>::Lowest())
26 Пустое тело функции.
```

<a id="sym-1411476"></a>

## Chaos::FSATResult::IsValid

Source/Runtime/Experimental/Chaos/Public/Chaos/SAT.h, строка 28 · function

```
bool Chaos::FSATResult::IsValid() const
```

AST · строки 28–31

```
30 Возвращает FeatureTypes[0] != ESATFeatureType::None
```

<a id="sym-1411477"></a>

## Chaos::FSATResult::IsEdgeContact

Source/Runtime/Experimental/Chaos/Public/Chaos/SAT.h, строка 33 · function

```
bool Chaos::FSATResult::IsEdgeContact() const
```

AST · строки 33–36

```
35 Возвращает (FeatureTypes[0] == ESATFeatureType::Edge)
```

<a id="sym-1411478"></a>

## Chaos::FSATResult::IsPlaneContact

Source/Runtime/Experimental/Chaos/Public/Chaos/SAT.h, строка 38 · function

```
bool Chaos::FSATResult::IsPlaneContact() const
```

AST · строки 38–41

```
40 Возвращает (FeatureTypes[0] == ESATFeatureType::Plane) || (FeatureTypes[0] == ESATFeatureType::Vertex)
```

<a id="sym-1411479"></a>

## Chaos::FSATResult::SwapShapes

Source/Runtime/Experimental/Chaos/Public/Chaos/SAT.h, строка 43 · function

```
FSATResult & Chaos::FSATResult::SwapShapes()
```

Границы Ctags · строки 43–48

```
45 Вызывает Swap(FeatureTypes[0], FeatureTypes[1])
46 Вызывает Swap(FeatureIndices[0], FeatureIndices[1])
47 Возвращает *this
```

<a id="sym-1411480"></a>

## Chaos::FSATSettings::FSATSettings

Source/Runtime/Experimental/Chaos/Public/Chaos/SAT.h, строка 58 · function

```
Chaos::FSATSettings::FSATSettings()
```

AST · строки 58–61

```
59 Инициализирует — : PlaneBias(0) , ObjectBias(0)
61 Пустое тело функции.
```

<a id="sym-1411481"></a>

## Chaos::IsMinkowskiSumFace

Source/Runtime/Experimental/Chaos/Public/Chaos/SAT.h, строка 73 · function

```
bool Chaos::IsMinkowskiSumFace(const FVec3 & A,const FVec3 & B,const FVec3 & C,const FVec3 & D)
```

AST · строки 73–84

```
75 Объявляет — const FVec3 BA = FVec3::CrossProduct(B, A);
76 Объявляет — const FVec3 DC = FVec3::CrossProduct(D, C);
77 Объявляет — const FReal CBA = FVec3::DotProduct(C, BA);
78 Объявляет — const FReal DBA = FVec3::DotProduct(D, BA);
79 Объявляет — const FReal ADC = FVec3::DotProduct(A, DC);
80 Объявляет — const FReal BDC = FVec3::DotProduct(B, DC);
82 Объявляет — const FReal Tolerance = 1.e-2f;
83 Возвращает ((CBA * DBA) < -Tolerance) && ((ADC * BDC) < -Tolerance) && ((CBA * BDC) > Tolerance)
```

<a id="sym-1411482"></a>

## Chaos::SATPlaneVertex

Source/Runtime/Experimental/Chaos/Public/Chaos/SAT.h, строка 88 · function

```
FSATResult Chaos::SATPlaneVertex(const ConvexImplicitType1 & Convex1,const FRigidTransform3 & Convex1Transform,const ConvexImplicitType2 & Convex2,const FRigidTransform3 & Convex2Transform,const FReal CullDistance)
```

AST · строки 88–140

```
95 Объявляет — FSATResult Result;
97 Объявляет — const FRigidTransform3 Convex2ToConvex1Transform = Convex2Transform.GetRelativeTransformNoScale(Convex1Transform);
99 Объявляет — const int32 NumPlanes2 = Convex2.NumPlanes();
100 Цикл — for (int32 PlaneIndex2 = 0; PlaneIndex2 < NumPlanes2; ++PlaneIndex2)
102   Объявляет — const TPlaneConcrete<FReal, 3> Plane2 = Convex2.GetPlane(PlaneIndex2);
103   Объявляет — const FVec3 PlaneN2In1 = Convex2ToConvex1Transform.TransformVectorNoScale(Plane2.Normal());
104   Объявляет — const FVec3 PlaneX2In1 = Convex2ToConvex1Transform.TransformPositionNoScale(Plane2.X());
106   Объявляет — FReal NearestVertexDistance = TNumericLimits<FReal>::Max();
107   Объявляет — int32 NearestVertexIndex1 = INDEX_NONE;
110   Объявляет — const int32 NumVertices1 = Convex1.NumVertices();
111   Цикл — for (int32 VertexIndex1 = 0; VertexIndex1 < NumVertices1; ++VertexIndex1)
113     Объявляет — const FVec3 VertexX1 = Convex1.GetVertex(VertexIndex1);
114     Объявляет — const FReal VertexDistance = FVec3::DotProduct(VertexX1 - PlaneX2In1, PlaneN2In1);
115     Если (VertexDistance < NearestVertexDistance)
117       Записывает в NearestVertexDistance значение VertexDistance
118       Записывает в NearestVertexIndex1 значение VertexIndex1
123   Если (NearestVertexDistance > CullDistance)
125     Возвращает FSATResult()
129   Если (NearestVertexDistance > Result.SignedDistance)
131     Записывает в Result.FeatureTypes[0] значение ESATFeatureType::Vertex
132     Записывает в Result.FeatureTypes[1] значение ESATFeatureType::Plane
133     Записывает в Result.FeatureIndices[0] значение NearestVertexIndex1
134     Записывает в Result.FeatureIndices[1] значение PlaneIndex2
135     Записывает в Result.SignedDistance значение NearestVertexDistance
139 Возвращает Result
```

<a id="sym-1411483"></a>

## Chaos::SATEdgeEdge

Source/Runtime/Experimental/Chaos/Public/Chaos/SAT.h, строка 144 · function

```
FSATResult Chaos::SATEdgeEdge(const ConvexImplicitType1 & Convex1,const FRigidTransform3 & Convex1Transform,const ConvexImplicitType2 & Convex2,const FRigidTransform3 & Convex2Transform,const FReal CullDistance)
```

AST · строки 144–232

```
151 Объявляет — FSATResult Result;
153 Объявляет — const FRigidTransform3 Convex2ToConvex1Transform = Convex2Transform.GetRelativeTransformNoScale(Convex1Transform);
156 Объявляет — const FVec3 Centroid2 = Convex2.GetCenterOfMass();
157 Объявляет — const FVec3 Centroid2In1 = Convex2ToConvex1Transform.TransformPositionNoScale(Centroid2);
159 Объявляет — const int32 NumEdges1 = Convex1.NumEdges();
160 Объявляет — const int32 NumEdges2 = Convex2.NumEdges();
163 Цикл — for (int32 EdgeIndex2 = 0; EdgeIndex2 < NumEdges2; ++EdgeIndex2)
166   Объявляет — const int32 EdgeVertexIndex2A = Convex2.GetEdgeVertex(EdgeIndex2, 0);
167   Объявляет — const int32 EdgeVertexIndex2B = Convex2.GetEdgeVertex(EdgeIndex2, 1);
168   Объявляет — const FVec3 EdgeVertex2AIn1 = Convex2ToConvex1Transform.TransformPositionNoScale(FVector(Convex2.GetVertex(EdgeVertexIndex2A)));
169   Объявляет — const FVec3 EdgeVertex2BIn1 = Convex2ToConvex1Transform.TransformPositionNoScale(FVector(Convex2.GetVertex(EdgeVertexIndex2B)));
172   Объявляет — const int32 EdgePlaneIndex2A = Convex2.GetEdgePlane(EdgeIndex2, 0);
173   Объявляет — const int32 EdgePlaneIndex2B = Convex2.GetEdgePlane(EdgeIndex2, 1);
174   Объявляет — const FVec3 EdgePlaneNormal2AIn1 = Convex2ToConvex1Transform.TransformVectorNoScale(Convex2.GetPlane(EdgePlaneIndex2A).Normal());
175   Объявляет — const FVec3 EdgePlaneNormal2BIn1 = Convex2ToConvex1Transform.TransformVectorNoScale(Convex2.GetPlane(EdgePlaneIndex2B).Normal());
178   Цикл — for (int32 EdgeIndex1 = 0; EdgeIndex1 < NumEdges1; ++EdgeIndex1)
181     Объявляет — const int32 EdgeVertexIndex1A = Convex1.GetEdgeVertex(EdgeIndex1, 0);
182     Объявляет — const int32 EdgeVertexIndex1B = Convex1.GetEdgeVertex(EdgeIndex1, 1);
183     Объявляет — const FVec3 EdgeVertex1A = Convex1.GetVertex(EdgeVertexIndex1A);
184     Объявляет — const FVec3 EdgeVertex1B = Convex1.GetVertex(EdgeVertexIndex1B);
187     Объявляет — const int32 EdgePlaneIndex1A = Convex1.GetEdgePlane(EdgeIndex1, 0);
188     Объявляет — const int32 EdgePlaneIndex1B = Convex1.GetEdgePlane(EdgeIndex1, 1);
189     Объявляет — const FVec3 EdgePlaneNormal1A = Convex1.GetPlane(EdgePlaneIndex1A).Normal();
190     Объявляет — const FVec3 EdgePlaneNormal1B = Convex1.GetPlane(EdgePlaneIndex1B).Normal();
193     Если (!IsMinkowskiSumFace(EdgePlaneNormal1A, EdgePlaneNormal1B, -EdgePlaneNormal2AIn1, -EdgePlaneNormal2BIn1))
195       Переходит к следующей итерации — continue;
200     Объявляет — FVec3 EdgeNormal = FVec3::CrossProduct(EdgeVertex1B - EdgeVertex1A, EdgeVertex2BIn1 - EdgeVertex2AIn1);
201     Если (!Utilities::NormalizeSafe(EdgeNormal))
203       Переходит к следующей итерации — continue;
205     Если (FVec3::DotProduct(EdgeNormal, EdgeVertex2AIn1 - Centroid2In1) < 0)
207       Записывает в EdgeNormal значение -EdgeNormal
211     Объявляет — const FReal EdgeDistance = FVec3::DotProduct(EdgeVertex1A - EdgeVertex2AIn1, EdgeNormal);
214     Если (EdgeDistance > CullDistance)
216       Возвращает FSATResult()
220     Если (EdgeDistance > Result.SignedDistance)
222       Записывает в Result.FeatureTypes[0] значение ESATFeatureType::Edge
223       Записывает в Result.FeatureTypes[1] значение ESATFeatureType::Edge
224       Записывает в Result.FeatureIndices[0] значение EdgeIndex1
225       Записывает в Result.FeatureIndices[1] значение EdgeIndex2
226       Записывает в Result.SignedDistance значение EdgeDistance
231 Возвращает Result
```

<a id="sym-1411484"></a>

## Chaos::SATPenetration

Source/Runtime/Experimental/Chaos/Public/Chaos/SAT.h, строка 237 · function

```
FSATResult Chaos::SATPenetration(const ConvexImplicitType1 & Convex1,const FRigidTransform3 & Convex1Transform,const ConvexImplicitType2 & Convex2,const FRigidTransform3 & Convex2Transform,const FReal CullDistance,const FSATSettings & Settings)
```

AST · строки 237–282

```
246 Объявляет — FSATResult PlaneResult1 = SATPlaneVertex(Convex1, Convex1Transform, Convex2, Convex2Transform, CullDistance);
247 Если (PlaneResult1.SignedDistance > CullDistance)
249   Возвращает FSATResult()
253 Объявляет — FSATResult PlaneResult2 = SATPlaneVertex(Convex2, Convex2Transform, Convex1, Convex1Transform, CullDistance).SwapShapes();
254 Если (PlaneResult2.SignedDistance > CullDistance)
256   Возвращает FSATResult()
260 Объявляет — FSATResult EdgeResult = SATEdgeEdge(Convex1, Convex1Transform, Convex2, Convex2Transform, CullDistance);
261 Если (EdgeResult.SignedDistance > CullDistance)
263   Возвращает FSATResult()
267 Объявляет — const FReal MaxPlaneDistance = FMath::Max(PlaneResult1.SignedDistance, PlaneResult2.SignedDistance);
268 Объявляет — const bool bUseEdgeResult = (EdgeResult.SignedDistance > MaxPlaneDistance + Settings.PlaneBias);
269 Если (bUseEdgeResult)
271   Возвращает EdgeResult
275 Объявляет — const bool bUsePlaneResult1 = (PlaneResult1.SignedDistance > PlaneResult2.SignedDistance - Settings.ObjectBias);
276 Если (bUsePlaneResult1)
278   Возвращает PlaneResult1
281 Возвращает PlaneResult2
```

<a id="sym-1411485"></a>

## Chaos::FSegmentMesh::FSegmentMesh

Source/Runtime/Experimental/Chaos/Public/Chaos/SegmentMesh.h, строка 20 · function

```
Chaos::FSegmentMesh::FSegmentMesh()
```

AST · строки 20–21

```
21 Пустое тело функции.
```

<a id="sym-1411486"></a>

## Chaos::FSegmentMesh::FSegmentMesh

Source/Runtime/Experimental/Chaos/Public/Chaos/SegmentMesh.h, строка 22 · prototype

```
Chaos::FSegmentMesh::FSegmentMesh(TArray<TVec2<int32>> && Elements)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398386)

<a id="sym-1411487"></a>

## Chaos::FSegmentMesh::FSegmentMesh

Source/Runtime/Experimental/Chaos/Public/Chaos/SegmentMesh.h, строка 23 · prototype

```
Chaos::FSegmentMesh::FSegmentMesh(const FSegmentMesh & Other)
```

Явное объявление · строки 23–23

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1411488"></a>

## Chaos::FSegmentMesh::FSegmentMesh

Source/Runtime/Experimental/Chaos/Public/Chaos/SegmentMesh.h, строка 24 · function

```
Chaos::FSegmentMesh::FSegmentMesh(FSegmentMesh && Other)
```

AST · строки 24–28

```
25 Инициализирует — : MElements(MoveTemp(Other.MElements)) , MPointToEdgeMap(MoveTemp(Other.MPointToEdgeMap)) , MPointToNeighborsMap(MoveTemp(Other.MPointToNeighborsMap))
28 Пустое тело функции.
```

<a id="sym-1411489"></a>

## Chaos::FSegmentMesh::~FSegmentMesh

Source/Runtime/Experimental/Chaos/Public/Chaos/SegmentMesh.h, строка 29 · prototype

```
Chaos::FSegmentMesh::~FSegmentMesh()
```

[Разбор связанной реализации](symbols-1399.md#sym-1398387)

<a id="sym-1411490"></a>

## Chaos::FSegmentMesh::Init

Source/Runtime/Experimental/Chaos/Public/Chaos/SegmentMesh.h, строка 31 · prototype

```
void Chaos::FSegmentMesh::Init(const TArray<TVec2<int32>> & Elements)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398389)

<a id="sym-1411491"></a>

## Chaos::FSegmentMesh::Init

Source/Runtime/Experimental/Chaos/Public/Chaos/SegmentMesh.h, строка 32 · prototype

```
void Chaos::FSegmentMesh::Init(TArray<TVec2<int32>> && Elements)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398390)

<a id="sym-1411492"></a>

## Chaos::FSegmentMesh::GetNumElements

Source/Runtime/Experimental/Chaos/Public/Chaos/SegmentMesh.h, строка 34 · function

```
int32 Chaos::FSegmentMesh::GetNumElements() const
```

Возвращает результат MElements.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–37

```
36 Возвращает MElements.Num()
```

<a id="sym-1411493"></a>

## Chaos::FSegmentMesh::GetElements

Source/Runtime/Experimental/Chaos/Public/Chaos/SegmentMesh.h, строка 39 · function

```
const TArray<TVec2<int32>> & Chaos::FSegmentMesh::GetElements() const
```

Границы Ctags · строки 39–42

```
41 Возвращает MElements
```

<a id="sym-1411494"></a>

## Chaos::FSegmentMesh::GetNeighbors

Source/Runtime/Experimental/Chaos/Public/Chaos/SegmentMesh.h, строка 47 · function

```
const TSet<int32> * Chaos::FSegmentMesh::GetNeighbors(const int32 index) const
```

AST · строки 47–50

```
49 Возвращает GetPointToNeighborsMap().Find(index)
```

<a id="sym-1411495"></a>

## Chaos::FSegmentMesh::GetPointToNeighborsMap

Source/Runtime/Experimental/Chaos/Public/Chaos/SegmentMesh.h, строка 55 · prototype

```
const TMap<int32,TSet<int32>> & Chaos::FSegmentMesh::GetPointToNeighborsMap() const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398391)

Комментарий исходника

```
@ret A map of each point index to the list of connected points.
```

<a id="sym-1411496"></a>

## Chaos::FSegmentMesh::GetPointToEdges

Source/Runtime/Experimental/Chaos/Public/Chaos/SegmentMesh.h, строка 60 · prototype

```
const TMap<int32,TArray<int32>> & Chaos::FSegmentMesh::GetPointToEdges() const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398393)

Комментарий исходника

```
@ret A map of each point index to the list of connected edges.
```

<a id="sym-1411497"></a>

## Chaos::FSegmentMesh::GetEdgeLengths

Source/Runtime/Experimental/Chaos/Public/Chaos/SegmentMesh.h, строка 67 · prototype

```
TArray<FReal> Chaos::FSegmentMesh::GetEdgeLengths(const TParticles<FReal,3> & InParticles,const bool lengthSquared=false) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398395)

Комментарий исходника

```
@ret Lengths (or lengths squared) of all edges.
@param InParticles - The particle positions to use.  This routine assumes it's sized appropriately.
@param lengthSquared - If true, the squared length is returned, which is faster.
```

<a id="sym-1411498"></a>

## Chaos::FSegmentMesh::_ClearAuxStructures

Source/Runtime/Experimental/Chaos/Public/Chaos/SegmentMesh.h, строка 72 · prototype

```
void Chaos::FSegmentMesh::_ClearAuxStructures()
```

[Разбор связанной реализации](symbols-1399.md#sym-1398388)

<a id="sym-1411499"></a>

## Chaos::FSegmentMesh::_UpdatePointToNeighborsMap

Source/Runtime/Experimental/Chaos/Public/Chaos/SegmentMesh.h, строка 74 · prototype

```
void Chaos::FSegmentMesh::_UpdatePointToNeighborsMap() const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398392)

<a id="sym-1411500"></a>

## Chaos::FSegmentMesh::_UpdatePointToEdgesMap

Source/Runtime/Experimental/Chaos/Public/Chaos/SegmentMesh.h, строка 76 · prototype

```
void Chaos::FSegmentMesh::_UpdatePointToEdgesMap() const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398394)

<a id="sym-1411501"></a>

## Chaos::TSerializablePtr::TSerializablePtr

Source/Runtime/Experimental/Chaos/Public/Chaos/Serializable.h, строка 12 · function

```
Chaos::TSerializablePtr::TSerializablePtr()
```

AST · строки 12–12

```
12 Инициализирует — : Ptr(nullptr)
12 Пустое тело функции.
```

<a id="sym-1411502"></a>

## Chaos::TSerializablePtr::TSerializablePtr

Source/Runtime/Experimental/Chaos/Public/Chaos/Serializable.h, строка 14 · function

```
Chaos::TSerializablePtr::TSerializablePtr(const TUniquePtr<R> & Unique)
```

AST · строки 14–14

```
14 Инициализирует — : Ptr(Unique.Get())
14 Пустое тело функции.
```

<a id="sym-1411503"></a>

## Chaos::TSerializablePtr::TSerializablePtr

Source/Runtime/Experimental/Chaos/Public/Chaos/Serializable.h, строка 15 · prototype

```
Chaos::TSerializablePtr::TSerializablePtr(TUniquePtr<T> && Unique)
```

Явное объявление · строки 15–15

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1411504"></a>

## Chaos::TSerializablePtr::TSerializablePtr

Source/Runtime/Experimental/Chaos/Public/Chaos/Serializable.h, строка 21 · function

```
Chaos::TSerializablePtr::TSerializablePtr(const TSharedPtr<T,TESPMode> & Shared)
```

AST · строки 21–21

```
21 Инициализирует — : Ptr(Shared.Get())
21 Пустое тело функции.
```

<a id="sym-1411505"></a>

## Chaos::TSerializablePtr::TSerializablePtr

Source/Runtime/Experimental/Chaos/Public/Chaos/Serializable.h, строка 23 · function

```
Chaos::TSerializablePtr::TSerializablePtr(const TRefCountPtr<T> & RefCount)
```

AST · строки 23–23

```
23 Инициализирует — : Ptr(RefCount.GetReference())
23 Пустое тело функции.
```

<a id="sym-1411506"></a>

## Chaos::TSerializablePtr::operator ->

Source/Runtime/Experimental/Chaos/Public/Chaos/Serializable.h, строка 25 · function

```
const T * Chaos::TSerializablePtr::operator ->() const
```

AST · строки 25–25

```
25 Возвращает Ptr
```

<a id="sym-1411507"></a>

## Chaos::TSerializablePtr::Get

Source/Runtime/Experimental/Chaos/Public/Chaos/Serializable.h, строка 26 · function

```
const T * Chaos::TSerializablePtr::Get() const
```

AST · строки 26–26

```
26 Возвращает Ptr
```

<a id="sym-1411508"></a>

## Chaos::TSerializablePtr::GetReference

Source/Runtime/Experimental/Chaos/Public/Chaos/Serializable.h, строка 27 · function

```
const T * Chaos::TSerializablePtr::GetReference() const
```

AST · строки 27–27

```
27 Возвращает Ptr
```

<a id="sym-1411509"></a>

## Chaos::TSerializablePtr::operator *

Source/Runtime/Experimental/Chaos/Public/Chaos/Serializable.h, строка 28 · function

```
const T & Chaos::TSerializablePtr::operator *() const
```

Границы Ctags · строки 28–28

```
28 Возвращает *Ptr
```

<a id="sym-1411510"></a>

## Chaos::TSerializablePtr::Reset

Source/Runtime/Experimental/Chaos/Public/Chaos/Serializable.h, строка 29 · function

```
void Chaos::TSerializablePtr::Reset()
```

Выполняет присваивание Ptr из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 29–29

```
29 Записывает в Ptr значение nullptr
```

<a id="sym-1411511"></a>

## Chaos::TSerializablePtr::operator !

Source/Runtime/Experimental/Chaos/Public/Chaos/Serializable.h, строка 30 · function

```
bool Chaos::TSerializablePtr::operator !() const
```

Результат определяет оператор == для левого операнда Ptr и правого операнда nullptr.

AST · строки 30–30

```
30 Возвращает Ptr == nullptr
```

<a id="sym-1411512"></a>

## Chaos::TSerializablePtr::operator ==

Source/Runtime/Experimental/Chaos/Public/Chaos/Serializable.h, строка 31 · function

```
bool Chaos::TSerializablePtr::operator ==(const TSerializablePtr<T> & Serializable) const
```

Результат определяет оператор == для левого операнда Ptr и правого операнда Serializable.Ptr.

AST · строки 31–31

```
31 Возвращает Ptr == Serializable.Ptr
```

<a id="sym-1411513"></a>

## Chaos::TSerializablePtr::operator !=

Source/Runtime/Experimental/Chaos/Public/Chaos/Serializable.h, строка 32 · function

```
bool Chaos::TSerializablePtr::operator !=(const TSerializablePtr<T> & Serializable) const
```

Результат определяет оператор != для левого операнда Ptr и правого операнда Serializable.Ptr.

AST · строки 32–32

```
32 Возвращает Ptr != Serializable.Ptr
```

<a id="sym-1411514"></a>

## Chaos::TSerializablePtr::operator bool

Source/Runtime/Experimental/Chaos/Public/Chaos/Serializable.h, строка 33 · function

```
Chaos::TSerializablePtr::operator bool() const
```

Результат определяет оператор != для левого операнда Ptr и правого операнда nullptr.

Границы Ctags · строки 33–33

```
33 Возвращает Ptr != nullptr
```

<a id="sym-1411515"></a>

## Chaos::TSerializablePtr::IsValid

Source/Runtime/Experimental/Chaos/Public/Chaos/Serializable.h, строка 34 · function

```
bool Chaos::TSerializablePtr::IsValid() const
```

Результат определяет оператор != для левого операнда Ptr и правого операнда nullptr.

AST · строки 34–34

```
34 Возвращает Ptr != nullptr
```

<a id="sym-1411516"></a>

## Chaos::TSerializablePtr::operator TSerializablePtr<R>

Source/Runtime/Experimental/Chaos/Public/Chaos/Serializable.h, строка 37 · function

```
Chaos::TSerializablePtr::operator TSerializablePtr<R>() const
```

Границы Ctags · строки 37–43

```
39 Объявляет — const R* RCast = Ptr;
40 Объявляет — TSerializablePtr<R> Ret;
41 Вызывает Ret.SetFromRawLowLevel(RCast)
42 Возвращает Ret
```

<a id="sym-1411517"></a>

## Chaos::TSerializablePtr::SetFromRawLowLevel

Source/Runtime/Experimental/Chaos/Public/Chaos/Serializable.h, строка 46 · function

```
void Chaos::TSerializablePtr::SetFromRawLowLevel(const T * InPtr)
```

Выполняет присваивание Ptr из InPtr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 46–49

```
48 Записывает в Ptr значение InPtr
```

<a id="sym-1411518"></a>

## Chaos::TSerializablePtr::TSerializablePtr

Source/Runtime/Experimental/Chaos/Public/Chaos/Serializable.h, строка 52 · function

```
Chaos::TSerializablePtr::TSerializablePtr(T * InPtr)
```

AST · строки 52–52

```
52 Инициализирует — : Ptr(InPtr)
52 Пустое тело функции.
```

<a id="sym-1411519"></a>

## Chaos::GetTypeHash

Source/Runtime/Experimental/Chaos/Public/Chaos/Serializable.h, строка 57 · function

```
uint32 Chaos::GetTypeHash(const TSerializablePtr<T> & Ptr)
```

AST · строки 57–57

```
57 Возвращает ::GetTypeHash(Ptr.Get())
```

<a id="sym-1411520"></a>

## Chaos::MakeSerializable

Source/Runtime/Experimental/Chaos/Public/Chaos/Serializable.h, строка 60 · function

```
TSerializablePtr<T> Chaos::MakeSerializable(const TUniquePtr<T> & Unique)
```

AST · строки 60–63

```
62 Возвращает TSerializablePtr<T>(Unique)
```

<a id="sym-1411521"></a>

## Chaos::MakeSerializable

Source/Runtime/Experimental/Chaos/Public/Chaos/Serializable.h, строка 66 · function

```
TSerializablePtr<Ret> Chaos::MakeSerializable(const TUniquePtr<T> & Unique)
```

AST · строки 66–69

```
68 Возвращает TSerializablePtr<Ret>(Unique)
```

<a id="sym-1411522"></a>

## Chaos::MakeSerializable

Source/Runtime/Experimental/Chaos/Public/Chaos/Serializable.h, строка 72 · function

```
TSerializablePtr<T> Chaos::MakeSerializable(const TSerializablePtr<T> & P)
```

AST · строки 72–75

```
74 Возвращает P
```

<a id="sym-1411523"></a>

## Chaos::MakeSerializable

Source/Runtime/Experimental/Chaos/Public/Chaos/Serializable.h, строка 78 · prototype

```
TSerializablePtr<T> Chaos::MakeSerializable(const TUniquePtr<T> && Unique)
```

Явное объявление · строки 78–78

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1411524"></a>

## Chaos::MakeSerializable

Source/Runtime/Experimental/Chaos/Public/Chaos/Serializable.h, строка 81 · prototype

```
TSerializablePtr<T> Chaos::MakeSerializable(const TUniquePtr<T> && Unique)
```

Явное объявление · строки 81–81

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1411525"></a>

## Chaos::MakeSerializable

Source/Runtime/Experimental/Chaos/Public/Chaos/Serializable.h, строка 84 · function

```
TSerializablePtr<T> Chaos::MakeSerializable(const TSharedPtr<T,TESPMode> & Shared)
```

AST · строки 84–87

```
86 Возвращает TSerializablePtr<T>(Shared)
```

<a id="sym-1411526"></a>

## Chaos::MakeSerializable

Source/Runtime/Experimental/Chaos/Public/Chaos/Serializable.h, строка 90 · function

```
TSerializablePtr<T> Chaos::MakeSerializable(const TRefCountPtr<T> & RefCount)
```

AST · строки 90–93

```
92 Возвращает TSerializablePtr<T>(RefCount)
```

<a id="sym-1411527"></a>

## Chaos::AsAlwaysSerializable

Source/Runtime/Experimental/Chaos/Public/Chaos/Serializable.h, строка 97 · function

```
TEnableIf<T::AlwaysSerializable,TSerializablePtr<T>>::Type & Chaos::AsAlwaysSerializable(T * & Ptr)
```

Границы Ctags · строки 97–100

```
99 Возвращает reinterpret_cast<TSerializablePtr<T>&>(Ptr)
```

<a id="sym-1411528"></a>

## Chaos::AsAlwaysSerializableArray

Source/Runtime/Experimental/Chaos/Public/Chaos/Serializable.h, строка 104 · function

```
TEnableIf<T::AlwaysSerializable,TArray<TSerializablePtr<T>>>::Type & Chaos::AsAlwaysSerializableArray(TArray<T * > & Ptrs)
```

Границы Ctags · строки 104–107

```
106 Возвращает reinterpret_cast<TArray<TSerializablePtr<T>>&>(Ptrs)
```

<a id="sym-1411529"></a>

## Chaos::Serialization::Private::FastStructSerialize

Source/Runtime/Experimental/Chaos/Public/Chaos/Serialization/SerializationUtils.h, строка 17 · prototype

```
UE_INTERNAL void Chaos::Serialization::Private::FastStructSerialize(UScriptStruct * Struct,void * SourceData,FArchive & Ar,void * Defaults=nullptr)
```

Комментарий исходника

```
Lightweight unversioned ustruct serializer
```

<a id="sym-1411530"></a>

## Chaos::Serialization::Private::FastStructSerialize

Source/Runtime/Experimental/Chaos/Public/Chaos/Serialization/SerializationUtils.h, строка 21 · function

```
UE_INTERNAL void Chaos::Serialization::Private::FastStructSerialize(FArchive & Ar,StructType * Data)
```

AST · строки 21–25

```
23 Объявляет — StructType DefaultStruct = StructType();
24 Вызывает FastStructSerialize(StructType::StaticStruct(), reinterpret_cast<void*>(Data), Ar, &DefaultStruct)
```

<a id="sym-1411531"></a>

## Chaos::FSerializedDataBuffer::FSerializedDataBuffer

Source/Runtime/Experimental/Chaos/Public/Chaos/Serialization/SerializedDataBuffer.h, строка 13 · function

```
Chaos::FSerializedDataBuffer::FSerializedDataBuffer(const TConstArrayView<uint8> ConstView)
```

AST · строки 13–15

```
13 Инициализирует — : DataBuffer(ConstView.GetData(), ConstView.Num())
14 Пустое тело функции.
```

<a id="sym-1411532"></a>

## Chaos::FSerializedDataBuffer::FSerializedDataBuffer

Source/Runtime/Experimental/Chaos/Public/Chaos/Serialization/SerializedDataBuffer.h, строка 17 · function

```
Chaos::FSerializedDataBuffer::FSerializedDataBuffer(TArray<uint8> && InByteArray)
```

AST · строки 17–19

```
17 Инициализирует — : DataBuffer(MoveTemp(InByteArray))
18 Пустое тело функции.
```

<a id="sym-1411533"></a>

## Chaos::FSerializedDataBuffer::FSerializedDataBuffer

Source/Runtime/Experimental/Chaos/Public/Chaos/Serialization/SerializedDataBuffer.h, строка 21 · function

```
Chaos::FSerializedDataBuffer::FSerializedDataBuffer(const TArray<uint8> & InByteArray)
```

AST · строки 21–23

```
21 Инициализирует — : DataBuffer(InByteArray)
22 Пустое тело функции.
```

<a id="sym-1411534"></a>

## Chaos::FSerializedDataBuffer::FSerializedDataBuffer

Source/Runtime/Experimental/Chaos/Public/Chaos/Serialization/SerializedDataBuffer.h, строка 25 · function

```
Chaos::FSerializedDataBuffer::FSerializedDataBuffer()
```

AST · строки 25–27

```
26 Пустое тело функции.
```

<a id="sym-1411535"></a>

## Chaos::FSerializedDataBuffer::GetDataAsByteArrayRef

Source/Runtime/Experimental/Chaos/Public/Chaos/Serialization/SerializedDataBuffer.h, строка 29 · function

```
TArray<uint8> & Chaos::FSerializedDataBuffer::GetDataAsByteArrayRef()
```

Границы Ctags · строки 29–32

```
31 Возвращает DataBuffer
```

<a id="sym-1411536"></a>

## Chaos::FSerializedDataBuffer::GetSize

Source/Runtime/Experimental/Chaos/Public/Chaos/Serialization/SerializedDataBuffer.h, строка 34 · function

```
int32 Chaos::FSerializedDataBuffer::GetSize() const
```

Возвращает результат DataBuffer.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–37

```
36 Возвращает DataBuffer.Num()
```

<a id="sym-1411537"></a>

## Chaos::FSerializedDataBuffer::Serialize

Source/Runtime/Experimental/Chaos/Public/Chaos/Serialization/SerializedDataBuffer.h, строка 39 · function

```
void Chaos::FSerializedDataBuffer::Serialize(FArchive & Ar)
```

AST · строки 39–42

```
41 Операция — Ar << DataBuffer
```

<a id="sym-1411538"></a>

## Chaos::operator <<

Source/Runtime/Experimental/Chaos/Public/Chaos/Serialization/SerializedDataBuffer.h, строка 48 · function

```
FArchive & Chaos::operator <<(FArchive & Ar,FSerializedDataBuffer & Data)
```

Границы Ctags · строки 48–52

```
50 Вызывает Data.Serialize(Ar)
51 Возвращает Ar
```

<a id="sym-1411539"></a>

## Chaos::FSerializedMultiPhysicsState::FSerializedMultiPhysicsState

Source/Runtime/Experimental/Chaos/Public/Chaos/Serialization/SerializedMultiPhysicsState.h, строка 12 · function

```
Chaos::FSerializedMultiPhysicsState::FSerializedMultiPhysicsState()
```

AST · строки 12–14

```
13 Пустое тело функции.
```

<a id="sym-1411540"></a>

## Chaos::FSerializedMultiPhysicsState::FSerializedMultiPhysicsState

Source/Runtime/Experimental/Chaos/Public/Chaos/Serialization/SerializedMultiPhysicsState.h, строка 16 · function

```
Chaos::FSerializedMultiPhysicsState::FSerializedMultiPhysicsState(ESerializedDataContext DataContext)
```

Выполняет присваивание Header.DataContext из DataContext. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 16–19

```
18 Записывает в Header.DataContext значение DataContext
```

<a id="sym-1411541"></a>

## Chaos::FSerializedMultiPhysicsState::ReadElementDataIntoBuffer

Source/Runtime/Experimental/Chaos/Public/Chaos/Serialization/SerializedMultiPhysicsState.h, строка 21 · prototype

```
void Chaos::FSerializedMultiPhysicsState::ReadElementDataIntoBuffer(FSerializedDataBuffer & TargetBuffer)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398399)

<a id="sym-1411542"></a>

## Chaos::FSerializedMultiPhysicsState::AppendDataFromElement

Source/Runtime/Experimental/Chaos/Public/Chaos/Serialization/SerializedMultiPhysicsState.h, строка 24 · function

```
void Chaos::FSerializedMultiPhysicsState::AppendDataFromElement(ElementType & InElement)
```

AST · строки 24–34

```
26 Если (Header.DataContext == ESerializedDataContext::Both)
28   Вызывает AppendDataFromElement_Internal(InElement, ESerializedDataContext::Internal)
29   Вызывает AppendDataFromElement_Internal(InElement, ESerializedDataContext::External)
30   Завершает вызов без значения
33 Вызывает AppendDataFromElement_Internal(InElement, Header.DataContext)
```

<a id="sym-1411543"></a>

## Chaos::FSerializedMultiPhysicsState::ApplyDataToElement

Source/Runtime/Experimental/Chaos/Public/Chaos/Serialization/SerializedMultiPhysicsState.h, строка 37 · function

```
void Chaos::FSerializedMultiPhysicsState::ApplyDataToElement(ElementType & InElement)
```

AST · строки 37–47

```
39 Если (Header.DataContext == ESerializedDataContext::Both)
41   Вызывает ApplyDataToElement_Internal(InElement, ESerializedDataContext::Internal)
42   Вызывает ApplyDataToElement_Internal(InElement, ESerializedDataContext::External)
43   Завершает вызов без значения
46 Вызывает ApplyDataToElement_Internal(InElement, Header.DataContext)
```

<a id="sym-1411544"></a>

## Chaos::FSerializedMultiPhysicsState::AppendDataFromElement_Internal

Source/Runtime/Experimental/Chaos/Public/Chaos/Serialization/SerializedMultiPhysicsState.h, строка 51 · function

```
void Chaos::FSerializedMultiPhysicsState::AppendDataFromElement_Internal(ElementType & InElement,ESerializedDataContext DataContext)
```

AST · строки 51–61

```
53 Объявляет — FDataEntryTag DataTag;
54 Записывает в DataTag.DataOffset значение GetSize()
56 Вызывает InElement.SerializeState(MigratedStateAsBytes, DataContext)
58 Записывает в DataTag.DataSize значение GetSize() - DataTag.DataOffset
60 Вызывает Header.DataTagPerElementIndex.Emplace(DataTag)
```

<a id="sym-1411545"></a>

## Chaos::FSerializedMultiPhysicsState::ApplyDataToElement_Internal

Source/Runtime/Experimental/Chaos/Public/Chaos/Serialization/SerializedMultiPhysicsState.h, строка 64 · function

```
void Chaos::FSerializedMultiPhysicsState::ApplyDataToElement_Internal(ElementType & InElement,ESerializedDataContext DataContext)
```

AST · строки 64–69

```
66 Объявляет — FSerializedDataBufferPtr DataBuffer = MakeUnique<FSerializedDataBuffer>();
67 Вызывает ReadElementDataIntoBuffer(*DataBuffer)
68 Вызывает InElement.ApplySerializedState(MoveTemp(DataBuffer), DataContext)
```

<a id="sym-1411546"></a>

## Chaos::FSerializedMultiPhysicsState::Serialize

Source/Runtime/Experimental/Chaos/Public/Chaos/Serialization/SerializedMultiPhysicsState.h, строка 73 · prototype

```
void Chaos::FSerializedMultiPhysicsState::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398400)

<a id="sym-1411547"></a>

## Chaos::FSerializedMultiPhysicsState::GetSize

Source/Runtime/Experimental/Chaos/Public/Chaos/Serialization/SerializedMultiPhysicsState.h, строка 75 · function

```
int32 Chaos::FSerializedMultiPhysicsState::GetSize() const
```

Возвращает результат MigratedStateAsBytes.GetSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–78

```
77 Возвращает MigratedStateAsBytes.GetSize()
```

<a id="sym-1411548"></a>

## Chaos::FSerializedMultiPhysicsState::operator <<

Source/Runtime/Experimental/Chaos/Public/Chaos/Serialization/SerializedMultiPhysicsState.h, строка 89 · function

```
FArchive & Chaos::FSerializedMultiPhysicsState::operator <<(FArchive & Ar,FDataEntryTag & Data)
```

Границы Ctags · строки 89–94

```
91 Операция — Ar << Data.DataOffset
92 Операция — Ar << Data.DataSize
93 Возвращает Ar
```

<a id="sym-1411549"></a>

## Chaos::FSerializedMultiPhysicsState::FDataEntryTag::IsValid

Source/Runtime/Experimental/Chaos/Public/Chaos/Serialization/SerializedMultiPhysicsState.h, строка 96 · function

```
bool Chaos::FSerializedMultiPhysicsState::FDataEntryTag::IsValid() const
```

AST · строки 96–99

```
98 Возвращает DataOffset != INDEX_NONE && DataSize != INDEX_NONE
```

<a id="sym-1411550"></a>

## Chaos::FSerializedMultiPhysicsState::operator <<

Source/Runtime/Experimental/Chaos/Public/Chaos/Serialization/SerializedMultiPhysicsState.h, строка 110 · function

```
FArchive & Chaos::FSerializedMultiPhysicsState::operator <<(FArchive & Ar,FHeader & Data)
```

Границы Ctags · строки 110–118

```
112 Операция — Ar << Data.DataContext
113 Операция — Ar << Data.NumBodies
114 Операция — Ar << Data.NumConstraints
115 Операция — Ar << Data.DataTagPerElementIndex
117 Возвращает Ar
```

<a id="sym-1411551"></a>

## Chaos::FSerializedMultiPhysicsState::FHeader::IsValid

Source/Runtime/Experimental/Chaos/Public/Chaos/Serialization/SerializedMultiPhysicsState.h, строка 120 · function

```
bool Chaos::FSerializedMultiPhysicsState::FHeader::IsValid() const
```

AST · строки 120–126

```
122 Объявляет — const int32 CurrentDataElementsNum = DataTagPerElementIndex.Num();
123 Объявляет — const int32 CurrentBodiesAndConstraintsNum = NumBodies + NumConstraints;
124 Объявляет — const int32 ExpectedDataElementsNum = DataContext == ESerializedDataContext::Both ? CurrentBodiesAndConstraintsNum * 2 : CurrentBodiesAndConstraintsNum;
125 Возвращает DataContext != ESerializedDataContext::Invalid && CurrentDataElementsNum == ExpectedDataElementsNum
```

<a id="sym-1411552"></a>

## Chaos::FSerializedMultiPhysicsState::SetNumOfBodies

Source/Runtime/Experimental/Chaos/Public/Chaos/Serialization/SerializedMultiPhysicsState.h, строка 129 · function

```
void Chaos::FSerializedMultiPhysicsState::SetNumOfBodies(int32 NumBodies)
```

Выполняет присваивание Header.NumBodies из NumBodies. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 129–132

```
131 Записывает в Header.NumBodies значение NumBodies
```

<a id="sym-1411553"></a>

## Chaos::FSerializedMultiPhysicsState::SetNumOfConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Serialization/SerializedMultiPhysicsState.h, строка 134 · function

```
void Chaos::FSerializedMultiPhysicsState::SetNumOfConstraints(int32 NumConstraints)
```

Выполняет присваивание Header.NumConstraints из NumConstraints. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 134–137

```
136 Записывает в Header.NumConstraints значение NumConstraints
```

<a id="sym-1411554"></a>

## Chaos::FSerializedMultiPhysicsState::GetHeader

Source/Runtime/Experimental/Chaos/Public/Chaos/Serialization/SerializedMultiPhysicsState.h, строка 139 · function

```
const FHeader & Chaos::FSerializedMultiPhysicsState::GetHeader() const
```

Границы Ctags · строки 139–142

```
141 Возвращает Header
```

<a id="sym-1411555"></a>

## Chaos::LexToString

Source/Runtime/Experimental/Chaos/Public/Chaos/Serialization/SolverSerializer.h, строка 37 · prototype

```
const TCHAR * Chaos::LexToString(ESerializedDataContext Value)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398404)

<a id="sym-1411556"></a>

## Chaos::FSolverSerializer::FSolverSerializer

Source/Runtime/Experimental/Chaos/Public/Chaos/Serialization/SolverSerializer.h, строка 44 · prototype

```
Chaos::FSolverSerializer::FSolverSerializer(FPBDRigidsSolver * InSolver)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398405)

<a id="sym-1411557"></a>

## Chaos::FSolverSerializer::SerializeToBuffer

Source/Runtime/Experimental/Chaos/Public/Chaos/Serialization/SolverSerializer.h, строка 46 · prototype

```
void Chaos::FSolverSerializer::SerializeToBuffer(FSerializedDataBuffer & OutSerializedData)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398406)

<a id="sym-1411558"></a>

## Chaos::FSolverSerializer::PopulateFromSerializedBuffer

Source/Runtime/Experimental/Chaos/Public/Chaos/Serialization/SolverSerializer.h, строка 47 · prototype

```
void Chaos::FSolverSerializer::PopulateFromSerializedBuffer(const FSerializedDataBuffer & InSerializedData)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398407)

<a id="sym-1411559"></a>

## Chaos::FSolverSerializer::SerializeParticleStateToBuffer

Source/Runtime/Experimental/Chaos/Public/Chaos/Serialization/SolverSerializer.h, строка 49 · prototype

```
void Chaos::FSolverSerializer::SerializeParticleStateToBuffer(FGeometryParticleHandle * InParticleHandle,FSerializedDataBuffer & OutSerializedData)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398408)

<a id="sym-1411560"></a>

## Chaos::FSolverSerializer::SerializeParticleStateToBuffer

Source/Runtime/Experimental/Chaos/Public/Chaos/Serialization/SolverSerializer.h, строка 50 · prototype

```
void Chaos::FSolverSerializer::SerializeParticleStateToBuffer(FGeometryParticle * GTParticle,FSerializedDataBuffer & OutSerializedData)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398409)

<a id="sym-1411561"></a>

## Chaos::FSolverSerializer::SerializeConstraintStateToBuffer

Source/Runtime/Experimental/Chaos/Public/Chaos/Serialization/SolverSerializer.h, строка 52 · prototype

```
void Chaos::FSolverSerializer::SerializeConstraintStateToBuffer(FConstraintHandle * ConstraintHandlePtr,FSerializedDataBuffer & OutSerializedData)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398410)

<a id="sym-1411562"></a>

## Chaos::FSolverSerializer::SerializeConstraintStateToBuffer

Source/Runtime/Experimental/Chaos/Public/Chaos/Serialization/SolverSerializer.h, строка 53 · prototype

```
void Chaos::FSolverSerializer::SerializeConstraintStateToBuffer(FConstraintBase * GTConstraintPtr,FSerializedDataBuffer & OutSerializedData)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398411)

<a id="sym-1411563"></a>

## Chaos::FSolverSerializer::ApplySerializedStateToParticle

Source/Runtime/Experimental/Chaos/Public/Chaos/Serialization/SolverSerializer.h, строка 55 · prototype

```
void Chaos::FSolverSerializer::ApplySerializedStateToParticle(FGeometryParticleHandle * InParticleHandle,FSerializedDataBuffer & InSerializedData)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398412)

<a id="sym-1411564"></a>

## Chaos::FSolverSerializer::ApplySerializedStateToParticle

Source/Runtime/Experimental/Chaos/Public/Chaos/Serialization/SolverSerializer.h, строка 56 · prototype

```
void Chaos::FSolverSerializer::ApplySerializedStateToParticle(FGeometryParticleHandle * InParticleHandle,const FChaosVDParticleDataWrapper & InParticleState)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398415)

<a id="sym-1411565"></a>

## Chaos::FSolverSerializer::ApplySerializedStateToParticle

Source/Runtime/Experimental/Chaos/Public/Chaos/Serialization/SolverSerializer.h, строка 58 · prototype

```
void Chaos::FSolverSerializer::ApplySerializedStateToParticle(FGeometryParticle * GTParticle,FSerializedDataBuffer & InSerializedData)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398413)

<a id="sym-1411566"></a>

## Chaos::FSolverSerializer::ApplySerializedStateToParticle

Source/Runtime/Experimental/Chaos/Public/Chaos/Serialization/SolverSerializer.h, строка 59 · prototype

```
void Chaos::FSolverSerializer::ApplySerializedStateToParticle(FGeometryParticle * GTParticle,const FChaosVDParticleDataWrapper & InParticleState)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398414)

<a id="sym-1411567"></a>

## Chaos::FSolverSerializer::ApplySerializedStateToJointConstraint

Source/Runtime/Experimental/Chaos/Public/Chaos/Serialization/SolverSerializer.h, строка 61 · prototype

```
void Chaos::FSolverSerializer::ApplySerializedStateToJointConstraint(FPBDJointConstraintHandle * ConstraintHandlePtr,FSerializedDataBuffer & InSerializedData)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398416)

<a id="sym-1411568"></a>

## Chaos::FSolverSerializer::ApplySerializedStateToJointConstraint

Source/Runtime/Experimental/Chaos/Public/Chaos/Serialization/SolverSerializer.h, строка 62 · prototype

```
void Chaos::FSolverSerializer::ApplySerializedStateToJointConstraint(FJointConstraint * ConstraintPtr,FSerializedDataBuffer & InSerializedData)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398417)

<a id="sym-1411569"></a>

## Chaos::FSolverSerializer::ApplySerializedStateToConstraint

Source/Runtime/Experimental/Chaos/Public/Chaos/Serialization/SolverSerializer.h, строка 64 · prototype

```
void Chaos::FSolverSerializer::ApplySerializedStateToConstraint(FConstraintHandle * ConstraintHandlePtr,FSerializedDataBuffer & InSerializedData)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398418)

<a id="sym-1411570"></a>

## Chaos::FSolverSerializer::ApplySerializedStateToConstraint

Source/Runtime/Experimental/Chaos/Public/Chaos/Serialization/SolverSerializer.h, строка 65 · prototype

```
void Chaos::FSolverSerializer::ApplySerializedStateToConstraint(FConstraintBase * ConstraintPtr,FSerializedDataBuffer & InSerializedData)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398419)

<a id="sym-1411571"></a>

## Chaos::FSolverSerializer::PushPendingInternalSerializedStateForProxy

Source/Runtime/Experimental/Chaos/Public/Chaos/Serialization/SolverSerializer.h, строка 67 · prototype

```
void Chaos::FSolverSerializer::PushPendingInternalSerializedStateForProxy(IPhysicsProxyBase * Proxy,FSerializedDataBufferPtr && InState)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398420)

<a id="sym-1411572"></a>

## Chaos::FSolverSerializer::PopPendingInternalSerializedStateForProxy

Source/Runtime/Experimental/Chaos/Public/Chaos/Serialization/SolverSerializer.h, строка 68 · prototype

```
FSerializedDataBufferPtr Chaos::FSolverSerializer::PopPendingInternalSerializedStateForProxy(IPhysicsProxyBase * Proxy)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398421)

<a id="sym-1411573"></a>

## Chaos::SaveLoadUtility

Source/Runtime/Experimental/Chaos/Public/Chaos/SerializationTestUtility.h, строка 24 · function

```
bool Chaos::SaveLoadUtility(U & ObjectToSave,TCHAR const * SerializedBinaryDirectory,TCHAR const * BinaryFolderName,bool bSave,TArray<U> & ObjectsToTest)
```

AST · строки 24–128

```
29 Объявляет — TArray<uint8> Data;
31 Объявляет — FMemoryWriter Ar(Data);
32 Объявляет — FChaosArchive Writer(Ar);
34 Операция — Writer << ObjectToSave
38 Объявляет — U ReadFromMemory;
40 Объявляет — FMemoryReader Ar(Data);
41 Объявляет — FChaosArchive Reader(Ar);
44 Операция — Reader << ReadFromMemory
47 Вызывает ObjectsToTest.Emplace(MoveTemp(ReadFromMemory))
50 Ветка препроцессора — #if 0 // TODO: Fix archive level versioning? Remove?
53   Объявляет — TArray<FString> FilesFound;
54   Объявляет — IFileManager &FileManager = IFileManager::Get();
55   Объявляет — FString TestBinaryFolder = FString(SerializedBinaryDirectory) / BinaryFolderName;
56   Вызывает FileManager.FindFiles(FilesFound, *TestBinaryFolder)
60   Перебор — for (FString File : FilesFound)
62     Объявляет — U ReadFromDisk;
64     Записывает в File значение TestBinaryFolder / File
65     Объявляет — FArchive *Ar = FileManager.CreateFileReader(*File, FILEREAD_None);
66     Если (Ar)
68       Объявляет — TArray<uint8> Data;
69       Объявляет — FMemoryReader MemoryAr(Data);
70       Объявляет — FChaosArchive Reader(MemoryAr);
73       Объявляет — FCustomVersionContainer Version;
74       Вызывает Version.Serialize(*Ar)
75       Вызывает Reader.SetCustomVersions(Version)
78       Операция — *Ar << Data
81       Операция — Reader << ReadFromDisk
82       Вызывает Ar->Close()
84     Иначе
87       Возвращает false
90     Вызывает ObjectsToTest.Emplace(MoveTemp(ReadFromDisk))
94   Если (bSave)
96     Объявляет — FString FilePath = TestBinaryFolder / BinaryFolderName;
97     Вызывает FilePath.AppendInt(FilesFound.Num())
98     Вызывает FilePath.Append(TEXT(".bin"))
100     Объявляет — FArchive *Ar = FileManager.CreateFileWriter(*FilePath, FILEWRITE_None);
101     Если (Ar)
103       Объявляет — TArray<uint8> Data;
104       Объявляет — FMemoryWriter MemoryAr(Data);
105       Объявляет — FChaosArchive Writer(MemoryAr);
114       Операция — Writer << ObjectToSave
117       Объявляет — FCustomVersionContainer Version = Writer.GetCustomVersions();
118       Вызывает Version.Serialize(*Ar)
121       Операция — *Ar << Data
122       Вызывает Ar->Close()
127 Возвращает true
```

<a id="sym-1411574"></a>

## Chaos::FPerShapeData::GetType

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 45 · function

```
EPerShapeDataType Chaos::FPerShapeData::GetType() const
```

AST · строки 45–48

```
47 Возвращает Type
```

<a id="sym-1411575"></a>

## Chaos::FPerShapeData::DownCast

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 51 · prototype

```
decltype(auto) Chaos::FPerShapeData::DownCast(const TLambda & Lambda)
```

[Разбор связанной реализации](symbols-1412.md#sym-1411812)

Комментарий исходника

```
Call a function on the concrete type
```

<a id="sym-1411576"></a>

## Chaos::FPerShapeData::DownCast

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 52 · prototype

```
decltype(auto) Chaos::FPerShapeData::DownCast(const TLambda & Lambda) const
```

[Разбор связанной реализации](symbols-1412.md#sym-1411813)

Комментарий исходника

```
Call a function on the concrete type
```

<a id="sym-1411577"></a>

## Chaos::FPerShapeData::AsShapeInstanceExtended

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 54 · prototype

```
Private::FShapeInstanceExtended * Chaos::FPerShapeData::AsShapeInstanceExtended()
```

[Разбор связанной реализации](symbols-1412.md#sym-1411810)

<a id="sym-1411578"></a>

## Chaos::FPerShapeData::AsShapeInstanceExtended

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 55 · prototype

```
const Private::FShapeInstanceExtended * Chaos::FPerShapeData::AsShapeInstanceExtended() const
```

[Разбор связанной реализации](symbols-1412.md#sym-1411811)

<a id="sym-1411579"></a>

## Chaos::FPerShapeData::AsShapeInstanceProxy

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 59 · prototype

```
FShapeInstanceProxy * Chaos::FPerShapeData::AsShapeInstanceProxy()
```

[Разбор связанной реализации](symbols-1412.md#sym-1411806)

Комментарий исходника

```
Downcasts exposed until we deprecate and remove FPerShapeData
```

<a id="sym-1411580"></a>

## Chaos::FPerShapeData::AsShapeInstanceProxy

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 60 · prototype

```
const FShapeInstanceProxy * Chaos::FPerShapeData::AsShapeInstanceProxy() const
```

[Разбор связанной реализации](symbols-1412.md#sym-1411807)

<a id="sym-1411581"></a>

## Chaos::FPerShapeData::AsShapeInstance

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 61 · prototype

```
FShapeInstance * Chaos::FPerShapeData::AsShapeInstance()
```

[Разбор связанной реализации](symbols-1412.md#sym-1411808)

<a id="sym-1411582"></a>

## Chaos::FPerShapeData::AsShapeInstance

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 62 · prototype

```
const FShapeInstance * Chaos::FPerShapeData::AsShapeInstance() const
```

[Разбор связанной реализации](symbols-1412.md#sym-1411809)

<a id="sym-1411583"></a>

## Chaos::FPerShapeData::RequiresCachedLeafInfo

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 68 · function

```
bool Chaos::FPerShapeData::RequiresCachedLeafInfo(const FImplicitObject * Geometry)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 68–68

```
68 Возвращает false
```

<a id="sym-1411584"></a>

## Chaos::FPerShapeData::CreatePerShapeData

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 71 · prototype

```
TUniquePtr<FPerShapeData> Chaos::FPerShapeData::CreatePerShapeData(int32 InShapeIdx,TSerializablePtr<FImplicitObject> InGeometry)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398428)

<a id="sym-1411585"></a>

## Chaos::FPerShapeData::UpdateGeometry

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 74 · prototype

```
void Chaos::FPerShapeData::UpdateGeometry(TUniquePtr<FPerShapeData> & InOutShapePtr,TSerializablePtr<FImplicitObject> InGeometry)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398429)

<a id="sym-1411586"></a>

## Chaos::FPerShapeData::SerializationFactory

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 77 · prototype

```
FPerShapeData * Chaos::FPerShapeData::SerializationFactory(FChaosArchive & Ar,FPerShapeData *)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398457)

<a id="sym-1411587"></a>

## Chaos::FPerShapeData::~FPerShapeData

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 79 · prototype

```
Chaos::FPerShapeData::~FPerShapeData()
```

Явное объявление · строки 79–79

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1411588"></a>

## Chaos::FPerShapeData::Serialize

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 81 · prototype

```
void Chaos::FPerShapeData::Serialize(FChaosArchive & Ar)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398455)

<a id="sym-1411589"></a>

## Chaos::FPerShapeData::UpdateShapeBounds

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 83 · prototype

```
void Chaos::FPerShapeData::UpdateShapeBounds(const FRigidTransform3 & WorldTM)
```

[Разбор связанной реализации](symbols-1412.md#sym-1411814)

<a id="sym-1411590"></a>

## Chaos::FPerShapeData::UpdateShapeBounds

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 86 · function

```
void Chaos::FPerShapeData::UpdateShapeBounds(const FRigidTransform3 & WorldTM,const FVec3 & BoundsExpansion)
```

Передаёт управление UpdateShapeBounds с аргументами WorldTM. Сам вызов записан как отдельная инструкция.

AST · строки 86–86

```
86 Вызывает UpdateShapeBounds(WorldTM)
```

<a id="sym-1411591"></a>

## Chaos::FPerShapeData::GetUserData

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 88 · prototype

```
void * Chaos::FPerShapeData::GetUserData() const
```

[Разбор связанной реализации](symbols-1412.md#sym-1411816)

<a id="sym-1411592"></a>

## Chaos::FPerShapeData::SetUserData

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 89 · prototype

```
void Chaos::FPerShapeData::SetUserData(void * InUserData)
```

[Разбор связанной реализации](symbols-1412.md#sym-1411818)

<a id="sym-1411593"></a>

## Chaos::FPerShapeData::GetQueryData

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 91 · prototype

```
FCollisionFilterData Chaos::FPerShapeData::GetQueryData() const
```

[Разбор связанной реализации](symbols-1412.md#sym-1411820)

<a id="sym-1411594"></a>

## Chaos::FPerShapeData::SetQueryData

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 92 · prototype

```
void Chaos::FPerShapeData::SetQueryData(const FCollisionFilterData & InQueryData)
```

[Разбор связанной реализации](symbols-1412.md#sym-1411822)

<a id="sym-1411595"></a>

## Chaos::FPerShapeData::GetSimData

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 94 · prototype

```
FCollisionFilterData Chaos::FPerShapeData::GetSimData() const
```

[Разбор связанной реализации](symbols-1412.md#sym-1411824)

<a id="sym-1411596"></a>

## Chaos::FPerShapeData::SetSimData

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 95 · prototype

```
void Chaos::FPerShapeData::SetSimData(const FCollisionFilterData & InSimData)
```

[Разбор связанной реализации](symbols-1412.md#sym-1411826)

<a id="sym-1411597"></a>

## Chaos::FPerShapeData::GetShapeFilterData

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 97 · prototype

```
const Filter::FShapeFilterData Chaos::FPerShapeData::GetShapeFilterData() const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398430)

<a id="sym-1411598"></a>

## Chaos::FPerShapeData::SetShapeFilterData

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 98 · prototype

```
void Chaos::FPerShapeData::SetShapeFilterData(const Filter::FShapeFilterData & InShapeFilter)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398432)

<a id="sym-1411599"></a>

## Chaos::FPerShapeData::GetFilterInstanceData

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 99 · prototype

```
const Filter::FInstanceData Chaos::FPerShapeData::GetFilterInstanceData() const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398434)

<a id="sym-1411600"></a>

## Chaos::FPerShapeData::SetFilterInstanceData

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 100 · prototype

```
void Chaos::FPerShapeData::SetFilterInstanceData(const Filter::FInstanceData & InInstanceData)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398436)

<a id="sym-1411601"></a>

## Chaos::FPerShapeData::GetCombinedShapeFilterData

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 101 · prototype

```
const Filter::FCombinedShapeFilterData Chaos::FPerShapeData::GetCombinedShapeFilterData() const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398438)

<a id="sym-1411602"></a>

## Chaos::FPerShapeData::SetCombinedShapeFilterData

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 102 · prototype

```
void Chaos::FPerShapeData::SetCombinedShapeFilterData(const Filter::FCombinedShapeFilterData & InCombinedShapeFilter)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398440)

<a id="sym-1411603"></a>

## Chaos::FPerShapeData::GetGeometry

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 104 · prototype

```
FImplicitObjectRef Chaos::FPerShapeData::GetGeometry() const
```

[Разбор связанной реализации](symbols-1412.md#sym-1411828)

<a id="sym-1411604"></a>

## Chaos::FPerShapeData::GetWorldSpaceShapeBounds

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 106 · prototype

```
const TAABB<FReal,3> & Chaos::FPerShapeData::GetWorldSpaceShapeBounds() const
```

[Разбор связанной реализации](symbols-1412.md#sym-1411829)

<a id="sym-1411605"></a>

## Chaos::FPerShapeData::UpdateWorldSpaceState

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 108 · prototype

```
void Chaos::FPerShapeData::UpdateWorldSpaceState(const FRigidTransform3 & WorldTransform)
```

[Разбор связанной реализации](symbols-1412.md#sym-1411830)

<a id="sym-1411606"></a>

## Chaos::FPerShapeData::GetWorldSpaceInflatedShapeBounds

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 111 · function

```
const TAABB<FReal,3> & Chaos::FPerShapeData::GetWorldSpaceInflatedShapeBounds() const
```

Возвращает результат GetWorldSpaceShapeBounds без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 111–111

```
111 Возвращает GetWorldSpaceShapeBounds()
```

<a id="sym-1411607"></a>

## Chaos::FPerShapeData::UpdateWorldSpaceState

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 114 · function

```
void Chaos::FPerShapeData::UpdateWorldSpaceState(const FRigidTransform3 & WorldTransform,const FVec3 & BoundsExpansion)
```

Передаёт управление UpdateWorldSpaceState с аргументами WorldTransform. Сам вызов записан как отдельная инструкция.

AST · строки 114–114

```
114 Вызывает UpdateWorldSpaceState(WorldTransform)
```

<a id="sym-1411608"></a>

## Chaos::FPerShapeData::GetLeafGeometry

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 117 · prototype

```
const FImplicitObject * Chaos::FPerShapeData::GetLeafGeometry() const
```

[Разбор связанной реализации](symbols-1412.md#sym-1411832)

Комментарий исходника

```
The leaf shape (with transformed and implicit wrapper removed).
```

<a id="sym-1411609"></a>

## Chaos::FPerShapeData::GetLeafRelativeTransform

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 120 · prototype

```
FRigidTransform3 Chaos::FPerShapeData::GetLeafRelativeTransform() const
```

[Разбор связанной реализации](symbols-1412.md#sym-1411834)

Комментарий исходника

```
The actor-relative transform of the leaf geometry.
```

<a id="sym-1411610"></a>

## Chaos::FPerShapeData::GetLeafWorldTransform

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 125 · prototype

```
FRigidTransform3 Chaos::FPerShapeData::GetLeafWorldTransform(const FGeometryParticleHandle * Particle) const
```

[Разбор связанной реализации](symbols-1412.md#sym-1411836)

Комментарий исходника

```
The world-space transform of the leaf geometry.
If we have non-identity leaf relative transform, is cached from the last call to UpdateWorldSpaceState.
If not cahced, is constructed from arguments.
```

<a id="sym-1411611"></a>

## Chaos::FPerShapeData::UpdateLeafWorldTransform

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 127 · prototype

```
void Chaos::FPerShapeData::UpdateLeafWorldTransform(FGeometryParticleHandle * Particle)
```

[Разбор связанной реализации](symbols-1412.md#sym-1411838)

<a id="sym-1411612"></a>

## Chaos::FPerShapeData::NumMaterials

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 129 · prototype

```
int32 Chaos::FPerShapeData::NumMaterials() const
```

[Разбор связанной реализации](symbols-1412.md#sym-1411840)

<a id="sym-1411613"></a>

## Chaos::FPerShapeData::GetMaterial

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 130 · prototype

```
const FMaterialHandle & Chaos::FPerShapeData::GetMaterial(const int32 Index) const
```

[Разбор связанной реализации](symbols-1412.md#sym-1411842)

<a id="sym-1411614"></a>

## Chaos::FPerShapeData::GetMaterials

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 132 · prototype

```
const TArray<FMaterialHandle> & Chaos::FPerShapeData::GetMaterials() const
```

[Разбор связанной реализации](symbols-1412.md#sym-1411844)

<a id="sym-1411615"></a>

## Chaos::FPerShapeData::SetMaterial

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 133 · prototype

```
void Chaos::FPerShapeData::SetMaterial(FMaterialHandle InMaterial)
```

[Разбор связанной реализации](symbols-1412.md#sym-1411854)

<a id="sym-1411616"></a>

## Chaos::FPerShapeData::SetMaterials

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 134 · prototype

```
void Chaos::FPerShapeData::SetMaterials(const TArray<FMaterialHandle> & InMaterials)
```

[Разбор связанной реализации](symbols-1412.md#sym-1411856)

<a id="sym-1411617"></a>

## Chaos::FPerShapeData::SetMaterials

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 135 · prototype

```
void Chaos::FPerShapeData::SetMaterials(TArray<FMaterialHandle> && InMaterials)
```

[Разбор связанной реализации](symbols-1412.md#sym-1411858)

<a id="sym-1411618"></a>

## Chaos::FPerShapeData::GetMaterialMasks

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 137 · prototype

```
const TArray<FMaterialMaskHandle> & Chaos::FPerShapeData::GetMaterialMasks() const
```

[Разбор связанной реализации](symbols-1412.md#sym-1411846)

<a id="sym-1411619"></a>

## Chaos::FPerShapeData::SetMaterialMasks

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 138 · prototype

```
void Chaos::FPerShapeData::SetMaterialMasks(const TArray<FMaterialMaskHandle> & InMaterialMasks)
```

[Разбор связанной реализации](symbols-1412.md#sym-1411860)

<a id="sym-1411620"></a>

## Chaos::FPerShapeData::SetMaterialMasks

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 139 · prototype

```
void Chaos::FPerShapeData::SetMaterialMasks(TArray<FMaterialMaskHandle> && InMaterialMasks)
```

[Разбор связанной реализации](symbols-1412.md#sym-1411862)

<a id="sym-1411621"></a>

## Chaos::FPerShapeData::GetMaterialMaskMaps

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 141 · prototype

```
const TArray<uint32> & Chaos::FPerShapeData::GetMaterialMaskMaps() const
```

[Разбор связанной реализации](symbols-1412.md#sym-1411848)

<a id="sym-1411622"></a>

## Chaos::FPerShapeData::SetMaterialMaskMaps

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 142 · prototype

```
void Chaos::FPerShapeData::SetMaterialMaskMaps(const TArray<uint32> & InMaterialMaskMaps)
```

[Разбор связанной реализации](symbols-1412.md#sym-1411864)

<a id="sym-1411623"></a>

## Chaos::FPerShapeData::SetMaterialMaskMaps

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 143 · prototype

```
void Chaos::FPerShapeData::SetMaterialMaskMaps(TArray<uint32> && InMaterialMaskMaps)
```

[Разбор связанной реализации](symbols-1412.md#sym-1411866)

<a id="sym-1411624"></a>

## Chaos::FPerShapeData::GetMaterialMaskMapMaterials

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 145 · prototype

```
const TArray<FMaterialHandle> & Chaos::FPerShapeData::GetMaterialMaskMapMaterials() const
```

[Разбор связанной реализации](symbols-1412.md#sym-1411850)

<a id="sym-1411625"></a>

## Chaos::FPerShapeData::SetMaterialMaskMapMaterials

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 146 · prototype

```
void Chaos::FPerShapeData::SetMaterialMaskMapMaterials(const TArray<FMaterialHandle> & InMaterialMaskMapMaterials)
```

[Разбор связанной реализации](symbols-1412.md#sym-1411868)

<a id="sym-1411626"></a>

## Chaos::FPerShapeData::SetMaterialMaskMapMaterials

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 147 · prototype

```
void Chaos::FPerShapeData::SetMaterialMaskMapMaterials(TArray<FMaterialHandle> && InMaterialMaskMapMaterials)
```

[Разбор связанной реализации](symbols-1412.md#sym-1411870)

<a id="sym-1411627"></a>

## Chaos::FPerShapeData::GetDirtyFlags

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 149 · prototype

```
const FShapeDirtyFlags Chaos::FPerShapeData::GetDirtyFlags() const
```

[Разбор связанной реализации](symbols-1412.md#sym-1411852)

<a id="sym-1411628"></a>

## Chaos::FPerShapeData::GetQueryEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 151 · prototype

```
bool Chaos::FPerShapeData::GetQueryEnabled() const
```

[Разбор связанной реализации](symbols-1412.md#sym-1411872)

<a id="sym-1411629"></a>

## Chaos::FPerShapeData::SetQueryEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 152 · prototype

```
void Chaos::FPerShapeData::SetQueryEnabled(const bool bEnable)
```

[Разбор связанной реализации](symbols-1412.md#sym-1411874)

<a id="sym-1411630"></a>

## Chaos::FPerShapeData::GetSimEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 154 · prototype

```
bool Chaos::FPerShapeData::GetSimEnabled() const
```

[Разбор связанной реализации](symbols-1412.md#sym-1411876)

<a id="sym-1411631"></a>

## Chaos::FPerShapeData::SetSimEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 155 · prototype

```
void Chaos::FPerShapeData::SetSimEnabled(const bool bEnable)
```

[Разбор связанной реализации](symbols-1412.md#sym-1411878)

<a id="sym-1411632"></a>

## Chaos::FPerShapeData::GetIsProbe

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 157 · prototype

```
bool Chaos::FPerShapeData::GetIsProbe() const
```

[Разбор связанной реализации](symbols-1412.md#sym-1411880)

<a id="sym-1411633"></a>

## Chaos::FPerShapeData::SetIsProbe

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 158 · prototype

```
void Chaos::FPerShapeData::SetIsProbe(const bool bIsProbe)
```

[Разбор связанной реализации](symbols-1412.md#sym-1411882)

<a id="sym-1411634"></a>

## Chaos::FPerShapeData::GetCollisionTraceType

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 160 · prototype

```
EChaosCollisionTraceFlag Chaos::FPerShapeData::GetCollisionTraceType() const
```

[Разбор связанной реализации](symbols-1412.md#sym-1411884)

<a id="sym-1411635"></a>

## Chaos::FPerShapeData::SetCollisionTraceType

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 161 · prototype

```
void Chaos::FPerShapeData::SetCollisionTraceType(const EChaosCollisionTraceFlag InTraceFlag)
```

[Разбор связанной реализации](symbols-1412.md#sym-1411886)

<a id="sym-1411636"></a>

## Chaos::FPerShapeData::GetCollisionData

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 163 · prototype

```
const FCollisionData & Chaos::FPerShapeData::GetCollisionData() const
```

[Разбор связанной реализации](symbols-1412.md#sym-1411888)

<a id="sym-1411637"></a>

## Chaos::FPerShapeData::SetCollisionData

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 164 · prototype

```
void Chaos::FPerShapeData::SetCollisionData(const FCollisionData & Data)
```

[Разбор связанной реализации](symbols-1412.md#sym-1411890)

<a id="sym-1411638"></a>

## Chaos::FPerShapeData::GetMaterialData

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 166 · prototype

```
const FMaterialData & Chaos::FPerShapeData::GetMaterialData() const
```

[Разбор связанной реализации](symbols-1412.md#sym-1411892)

<a id="sym-1411639"></a>

## Chaos::FPerShapeData::SetMaterialData

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 167 · prototype

```
void Chaos::FPerShapeData::SetMaterialData(const FMaterialData & Data)
```

[Разбор связанной реализации](symbols-1412.md#sym-1411894)

<a id="sym-1411640"></a>

## Chaos::FPerShapeData::SyncRemoteData

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 169 · prototype

```
void Chaos::FPerShapeData::SyncRemoteData(FDirtyPropertiesManager & Manager,int32 ShapeDataIdx,FShapeDirtyData & RemoteData)
```

[Разбор связанной реализации](symbols-1412.md#sym-1411896)

<a id="sym-1411641"></a>

## Chaos::FPerShapeData::SetProxy

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 171 · prototype

```
void Chaos::FPerShapeData::SetProxy(IPhysicsProxyBase * InProxy)
```

[Разбор связанной реализации](symbols-1412.md#sym-1411898)

<a id="sym-1411642"></a>

## Chaos::FPerShapeData::GetShapeIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 173 · prototype

```
int32 Chaos::FPerShapeData::GetShapeIndex() const
```

[Разбор связанной реализации](symbols-1412.md#sym-1411900)

<a id="sym-1411643"></a>

## Chaos::FPerShapeData::ModifyShapeIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 174 · prototype

```
void Chaos::FPerShapeData::ModifyShapeIndex(int32 NewShapeIndex)
```

[Разбор связанной реализации](symbols-1412.md#sym-1411901)

<a id="sym-1411644"></a>

## Chaos::FPerShapeData::ModifySimData

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 178 · prototype

```
void Chaos::FPerShapeData::ModifySimData(const Lambda & LambdaFunc)
```

[Разбор связанной реализации](symbols-1412.md#sym-1411902)

<a id="sym-1411645"></a>

## Chaos::FPerShapeData::ModifyMaterials

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 179 · prototype

```
void Chaos::FPerShapeData::ModifyMaterials(const Lambda & LambdaFunc)
```

[Разбор связанной реализации](symbols-1412.md#sym-1411904)

<a id="sym-1411646"></a>

## Chaos::FPerShapeData::ModifyMaterialMasks

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 180 · prototype

```
void Chaos::FPerShapeData::ModifyMaterialMasks(const Lambda & LambdaFunc)
```

[Разбор связанной реализации](symbols-1412.md#sym-1411906)

<a id="sym-1411647"></a>

## Chaos::FPerShapeData::ModifyMaterialMaskMaps

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 181 · prototype

```
void Chaos::FPerShapeData::ModifyMaterialMaskMaps(const Lambda & LambdaFunc)
```

[Разбор связанной реализации](symbols-1412.md#sym-1411908)

<a id="sym-1411648"></a>

## Chaos::FPerShapeData::ModifyMaterialMaskMapMaterials

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 182 · prototype

```
void Chaos::FPerShapeData::ModifyMaterialMaskMapMaterials(const Lambda & LambdaFunc)
```

[Разбор связанной реализации](symbols-1412.md#sym-1411910)

<a id="sym-1411649"></a>

## Chaos::FPerShapeData::FPerShapeData

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 185 · function

```
Chaos::FPerShapeData::FPerShapeData(const EPerShapeDataType InType,int32 InShapeIdx)
```

AST · строки 185–192

```
186 Инициализирует — : Type(InType) , bIsSingleMaterial(false) , ShapeIdx(InShapeIdx) , Geometry() , WorldSpaceShapeBounds(FAABB3(FVec3(0), FVec3(0)))
191 Пустое тело функции.
```

<a id="sym-1411650"></a>

## Chaos::FPerShapeData::FPerShapeData

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 195 · function

```
Chaos::FPerShapeData::FPerShapeData(const EPerShapeDataType InType,int32 InShapeIdx,TSerializablePtr<FImplicitObject> InGeometry)
```

AST · строки 195–203

```
196 Инициализирует — : Type(InType) , bIsSingleMaterial(false) , ShapeIdx(InShapeIdx) , Geometry() , WorldSpaceShapeBounds(FAABB3(FVec3(0), FVec3(0)))
202 Вызывает check(false)
```

<a id="sym-1411651"></a>

## Chaos::FPerShapeData::FPerShapeData

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 205 · function

```
Chaos::FPerShapeData::FPerShapeData(const EPerShapeDataType InType,int32 InShapeIdx,const FImplicitObjectPtr & InGeometry)
```

AST · строки 205–212

```
206 Инициализирует — : Type(InType) , bIsSingleMaterial(false) , ShapeIdx(InShapeIdx) , Geometry(InGeometry) , WorldSpaceShapeBounds(FAABB3(FVec3(0), FVec3(0)))
211 Пустое тело функции.
```

<a id="sym-1411652"></a>

## Chaos::FPerShapeData::FPerShapeData

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 214 · function

```
Chaos::FPerShapeData::FPerShapeData(const EPerShapeDataType InType,const FPerShapeData & Other)
```

AST · строки 214–221

```
215 Инициализирует — : Type(InType) , bIsSingleMaterial(Other.bIsSingleMaterial) , ShapeIdx(Other.ShapeIdx) , Geometry(Other.Geometry) , WorldSpaceShapeBounds(Other.WorldSpaceShapeBounds)
220 Пустое тело функции.
```

<a id="sym-1411653"></a>

## Chaos::FPerShapeData::SerializeMaterials

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 223 · prototype

```
void Chaos::FPerShapeData::SerializeMaterials(FChaosArchive & Ar)
```

Явное объявление · строки 223–223

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1411654"></a>

## Chaos::FShapeInstanceProxy::Make

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 267 · function

```
TUniquePtr<FShapeInstanceProxy> Chaos::FShapeInstanceProxy::Make(int32 InShapeIdx,TSerializablePtr<FImplicitObject> InGeometry)
```

AST · строки 267–271

```
269 Вызывает check(false)
270 Возвращает nullptr
```

<a id="sym-1411655"></a>

## Chaos::FShapeInstanceProxy::UpdateGeometry

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 274 · function

```
void Chaos::FShapeInstanceProxy::UpdateGeometry(TUniquePtr<FShapeInstanceProxy> & InOutShapePtr,TSerializablePtr<FImplicitObject> InGeometry)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 274–277

```
276 Вызывает check(false)
```

<a id="sym-1411656"></a>

## Chaos::FShapeInstanceProxy::Make

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 279 · prototype

```
TUniquePtr<FShapeInstanceProxy> Chaos::FShapeInstanceProxy::Make(int32 InShapeIdx,const FImplicitObjectPtr & InGeometry)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398442)

<a id="sym-1411657"></a>

## Chaos::FShapeInstanceProxy::UpdateGeometry

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 280 · prototype

```
void Chaos::FShapeInstanceProxy::UpdateGeometry(TUniquePtr<FShapeInstanceProxy> & InOutShapePtr,const FImplicitObjectPtr & InGeometry)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398443)

<a id="sym-1411658"></a>

## Chaos::FShapeInstanceProxy::SerializationFactory

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 281 · prototype

```
FShapeInstanceProxy * Chaos::FShapeInstanceProxy::SerializationFactory(FChaosArchive & Ar,FShapeInstanceProxy *)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398458)

<a id="sym-1411659"></a>

## Chaos::FShapeInstanceProxy::UpdateShapeBounds

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 283 · prototype

```
void Chaos::FShapeInstanceProxy::UpdateShapeBounds(const FRigidTransform3 & WorldTM)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398468)

<a id="sym-1411660"></a>

## Chaos::FShapeInstanceProxy::GetUserData

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 285 · function

```
void * Chaos::FShapeInstanceProxy::GetUserData() const
```

AST · строки 285–285

```
285 Возвращает CollisionData.Read().UserData
```

<a id="sym-1411661"></a>

## Chaos::FShapeInstanceProxy::SetUserData

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 286 · function

```
void Chaos::FShapeInstanceProxy::SetUserData(void * InUserData)
```

AST · строки 286–289

```
288 Вызывает CollisionData.Modify(true, DirtyFlags, Proxy, ShapeIdx, [InUserData](FCollisionData& Data) { Data.UserData = InUserData; })
```

<a id="sym-1411662"></a>

## Chaos::FShapeInstanceProxy::SetUserData::__anondd6f98f90102

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 288 · function

```
Chaos::FShapeInstanceProxy::SetUserData::__anondd6f98f90102(FCollisionData& Data)
```

Лямбда AST · строки 288–288

```
288 Захват лямбды — [InUserData]
288 Записывает в Data.UserData значение InUserData
```

<a id="sym-1411663"></a>

## Chaos::FShapeInstanceProxy::GetQueryData

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 292 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FCollisionFilterData Chaos::FShapeInstanceProxy::GetQueryData() const
```

AST · строки 292–292

```
292 Возвращает CollisionData.Read().GetQueryData()
```

<a id="sym-1411664"></a>

## Chaos::FShapeInstanceProxy::SetQueryData

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 293 · function

```
void Chaos::FShapeInstanceProxy::SetQueryData(const FCollisionFilterData & InQueryData)
```

AST · строки 293–296

```
295 Вызывает CollisionData.Modify(true, DirtyFlags, Proxy, ShapeIdx, [InQueryData](FCollisionData& Data) { Data.SetQueryData(InQueryData); })
```

<a id="sym-1411665"></a>

## Chaos::FShapeInstanceProxy::SetQueryData::__anondd6f98f90202

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 295 · function

```
Chaos::FShapeInstanceProxy::SetQueryData::__anondd6f98f90202(FCollisionData& Data)
```

Лямбда AST · строки 295–295

```
295 Захват лямбды — [InQueryData]
295 Вызывает Data.SetQueryData(InQueryData)
```

<a id="sym-1411666"></a>

## Chaos::FShapeInstanceProxy::GetSimData

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 298 · function

```
FCollisionFilterData Chaos::FShapeInstanceProxy::GetSimData() const
```

AST · строки 298–298

```
298 Возвращает CollisionData.Read().GetSimData()
```

<a id="sym-1411667"></a>

## Chaos::FShapeInstanceProxy::SetSimData

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 299 · function

```
void Chaos::FShapeInstanceProxy::SetSimData(const FCollisionFilterData & InSimData)
```

AST · строки 299–302

```
301 Вызывает CollisionData.Modify(true, DirtyFlags, Proxy, ShapeIdx, [InSimData](FCollisionData& Data) { Data.SetSimData(InSimData); })
```

<a id="sym-1411668"></a>

## Chaos::FShapeInstanceProxy::SetSimData::__anondd6f98f90302

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 301 · function

```
Chaos::FShapeInstanceProxy::SetSimData::__anondd6f98f90302(FCollisionData& Data)
```

Лямбда AST · строки 301–301

```
301 Захват лямбды — [InSimData]
301 Вызывает Data.SetSimData(InSimData)
```

<a id="sym-1411669"></a>

## Chaos::FShapeInstanceProxy::GetShapeFilterData

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 305 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS const Filter::FShapeFilterData Chaos::FShapeInstanceProxy::GetShapeFilterData() const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398444)

<a id="sym-1411670"></a>

## Chaos::FShapeInstanceProxy::SetShapeFilterData

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 306 · prototype

```
void Chaos::FShapeInstanceProxy::SetShapeFilterData(const Filter::FShapeFilterData & InShapeFilter)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398445)

<a id="sym-1411671"></a>

## Chaos::FShapeInstanceProxy::GetFilterInstanceData

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 307 · prototype

```
const Filter::FInstanceData Chaos::FShapeInstanceProxy::GetFilterInstanceData() const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398447)

<a id="sym-1411672"></a>

## Chaos::FShapeInstanceProxy::SetFilterInstanceData

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 308 · prototype

```
void Chaos::FShapeInstanceProxy::SetFilterInstanceData(const Filter::FInstanceData & InInstanceData)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398448)

<a id="sym-1411673"></a>

## Chaos::FShapeInstanceProxy::GetCombinedShapeFilterData

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 309 · prototype

```
const Filter::FCombinedShapeFilterData Chaos::FShapeInstanceProxy::GetCombinedShapeFilterData() const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398450)

<a id="sym-1411674"></a>

## Chaos::FShapeInstanceProxy::SetCombinedShapeFilterData

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 310 · prototype

```
void Chaos::FShapeInstanceProxy::SetCombinedShapeFilterData(const Filter::FCombinedShapeFilterData & InCombinedShapeFilter)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398451)

<a id="sym-1411675"></a>

## Chaos::FShapeInstanceProxy::UpdateWorldSpaceState

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 312 · prototype

```
void Chaos::FShapeInstanceProxy::UpdateWorldSpaceState(const FRigidTransform3 & WorldTransform)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398469)

<a id="sym-1411676"></a>

## Chaos::FShapeInstanceProxy::GetLeafGeometry

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 315 · prototype

```
const FImplicitObject * Chaos::FShapeInstanceProxy::GetLeafGeometry() const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398470)

Комментарий исходника

```
The leaf shape (with transformed and implicit wrapper removed).
```

<a id="sym-1411677"></a>

## Chaos::FShapeInstanceProxy::GetLeafRelativeTransform

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 318 · prototype

```
FRigidTransform3 Chaos::FShapeInstanceProxy::GetLeafRelativeTransform() const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398471)

Комментарий исходника

```
The actor-relative transform of the leaf geometry.
```

<a id="sym-1411678"></a>

## Chaos::FShapeInstanceProxy::GetLeafWorldTransform

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 323 · prototype

```
FRigidTransform3 Chaos::FShapeInstanceProxy::GetLeafWorldTransform(const FGeometryParticleHandle * Particle) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398472)

Комментарий исходника

```
The world-space transform of the leaf geometry.
If we have non-identity leaf relative transform, is cached from the last call to UpdateWorldSpaceState.
If not cahced, is constructed from arguments.
```

<a id="sym-1411679"></a>

## Chaos::FShapeInstanceProxy::UpdateLeafWorldTransform

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 324 · prototype

```
void Chaos::FShapeInstanceProxy::UpdateLeafWorldTransform(FGeometryParticleHandle * Particle)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398473)

<a id="sym-1411680"></a>

## Chaos::FShapeInstanceProxy::NumMaterials

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 326 · function

```
int32 Chaos::FShapeInstanceProxy::NumMaterials() const
```

AST · строки 326–326

```
326 Возвращает Materials.Read(). Materials.Num()
```

<a id="sym-1411681"></a>

## Chaos::FShapeInstanceProxy::GetMaterial

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 327 · function

```
const FMaterialHandle & Chaos::FShapeInstanceProxy::GetMaterial(const int32 Index) const
```

Границы Ctags · строки 327–327

```
327 Возвращает Materials.Read().Materials[Index]
```

<a id="sym-1411682"></a>

## Chaos::FShapeInstanceProxy::GetMaterials

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 329 · function

```
const TArray<FMaterialHandle> & Chaos::FShapeInstanceProxy::GetMaterials() const
```

Границы Ctags · строки 329–329

```
329 Возвращает Materials.Read().Materials
```

<a id="sym-1411683"></a>

## Chaos::FShapeInstanceProxy::GetMaterialMasks

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 330 · function

```
const TArray<FMaterialMaskHandle> & Chaos::FShapeInstanceProxy::GetMaterialMasks() const
```

Границы Ctags · строки 330–330

```
330 Возвращает Materials.Read().MaterialMasks
```

<a id="sym-1411684"></a>

## Chaos::FShapeInstanceProxy::GetMaterialMaskMaps

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 331 · function

```
const TArray<uint32> & Chaos::FShapeInstanceProxy::GetMaterialMaskMaps() const
```

Границы Ctags · строки 331–331

```
331 Возвращает Materials.Read().MaterialMaskMaps
```

<a id="sym-1411685"></a>

## Chaos::FShapeInstanceProxy::GetMaterialMaskMapMaterials

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 332 · function

```
const TArray<FMaterialHandle> & Chaos::FShapeInstanceProxy::GetMaterialMaskMapMaterials() const
```

Границы Ctags · строки 332–332

```
332 Возвращает Materials.Read().MaterialMaskMapMaterials
```

<a id="sym-1411686"></a>

## Chaos::FShapeInstanceProxy::GetDirtyFlags

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 334 · function

```
const FShapeDirtyFlags Chaos::FShapeInstanceProxy::GetDirtyFlags() const
```

AST · строки 334–334

```
334 Возвращает DirtyFlags
```

<a id="sym-1411687"></a>

## Chaos::FShapeInstanceProxy::SetMaterial

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 336 · function

```
void Chaos::FShapeInstanceProxy::SetMaterial(FMaterialHandle InMaterial)
```

AST · строки 336–343

```
338 Вызывает Materials.Modify(true, DirtyFlags, Proxy, ShapeIdx, [InMaterial](FMaterialData& Data) { Data.Materials.Reset(1); Data.Materials.Add(InMaterial); })
```

<a id="sym-1411688"></a>

## Chaos::FShapeInstanceProxy::SetMaterial::__anondd6f98f90402

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 339 · function

```
Chaos::FShapeInstanceProxy::SetMaterial::__anondd6f98f90402(FMaterialData& Data)
```

Лямбда AST · строки 339–342

```
338 Захват лямбды — [InMaterial]
340 Вызывает Data.Materials.Reset(1)
341 Вызывает Data.Materials.Add(InMaterial)
```

<a id="sym-1411689"></a>

## Chaos::FShapeInstanceProxy::SetMaterials

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 345 · function

```
void Chaos::FShapeInstanceProxy::SetMaterials(const TArray<FMaterialHandle> & InMaterials)
```

AST · строки 345–351

```
347 Вызывает Materials.Modify(true, DirtyFlags, Proxy, ShapeIdx, [&InMaterials](FMaterialData& Data) { Data.Materials = InMaterials; })
```

<a id="sym-1411690"></a>

## Chaos::FShapeInstanceProxy::SetMaterials::__anondd6f98f90502

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 348 · function

```
Chaos::FShapeInstanceProxy::SetMaterials::__anondd6f98f90502(FMaterialData& Data)
```

Лямбда AST · строки 348–350

```
347 Захват лямбды — [&InMaterials]
349 Записывает в Data.Materials значение InMaterials
```

<a id="sym-1411691"></a>

## Chaos::FShapeInstanceProxy::SetMaterials

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 353 · function

```
void Chaos::FShapeInstanceProxy::SetMaterials(TArray<FMaterialHandle> && InMaterials)
```

AST · строки 353–359

```
355 Вызывает Materials.Modify(true, DirtyFlags, Proxy, ShapeIdx, [&InMaterials](FMaterialData& Data) { Data.Materials = MoveTemp(InMaterials); })
```

<a id="sym-1411692"></a>

## Chaos::FShapeInstanceProxy::SetMaterials::__anondd6f98f90602

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 356 · function

```
Chaos::FShapeInstanceProxy::SetMaterials::__anondd6f98f90602(FMaterialData& Data)
```

Лямбда AST · строки 356–358

```
355 Захват лямбды — [&InMaterials]
357 Записывает в Data.Materials значение MoveTemp(InMaterials)
```

<a id="sym-1411693"></a>

## Chaos::FShapeInstanceProxy::SetMaterialMasks

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 361 · function

```
void Chaos::FShapeInstanceProxy::SetMaterialMasks(const TArray<FMaterialMaskHandle> & InMaterialMasks)
```

AST · строки 361–367

```
363 Вызывает Materials.Modify(true, DirtyFlags, Proxy, ShapeIdx, [&InMaterialMasks](FMaterialData& Data) { Data.MaterialMasks = InMaterialMasks; })
```

<a id="sym-1411694"></a>

## Chaos::FShapeInstanceProxy::SetMaterialMasks::__anondd6f98f90702

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 364 · function

```
Chaos::FShapeInstanceProxy::SetMaterialMasks::__anondd6f98f90702(FMaterialData& Data)
```

Лямбда AST · строки 364–366

```
363 Захват лямбды — [&InMaterialMasks]
365 Записывает в Data.MaterialMasks значение InMaterialMasks
```

<a id="sym-1411695"></a>

## Chaos::FShapeInstanceProxy::SetMaterialMaskMaps

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 369 · function

```
void Chaos::FShapeInstanceProxy::SetMaterialMaskMaps(const TArray<uint32> & InMaterialMaskMaps)
```

AST · строки 369–375

```
371 Вызывает Materials.Modify(true, DirtyFlags, Proxy, ShapeIdx, [&InMaterialMaskMaps](FMaterialData& Data) { Data.MaterialMaskMaps = InMaterialMaskMaps; })
```

<a id="sym-1411696"></a>

## Chaos::FShapeInstanceProxy::SetMaterialMaskMaps::__anondd6f98f90802

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 372 · function

```
Chaos::FShapeInstanceProxy::SetMaterialMaskMaps::__anondd6f98f90802(FMaterialData& Data)
```

Лямбда AST · строки 372–374

```
371 Захват лямбды — [&InMaterialMaskMaps]
373 Записывает в Data.MaterialMaskMaps значение InMaterialMaskMaps
```

<a id="sym-1411697"></a>

## Chaos::FShapeInstanceProxy::SetMaterialMaskMapMaterials

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 377 · function

```
void Chaos::FShapeInstanceProxy::SetMaterialMaskMapMaterials(const TArray<FMaterialHandle> & InMaterialMaskMapMaterials)
```

AST · строки 377–383

```
379 Вызывает Materials.Modify(true, DirtyFlags, Proxy, ShapeIdx, [&InMaterialMaskMapMaterials](FMaterialData& Data) { Data.MaterialMaskMapMaterials = InMaterialMaskMapMaterials; })
```

<a id="sym-1411698"></a>

## Chaos::FShapeInstanceProxy::SetMaterialMaskMapMaterials::__anondd6f98f90902

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 380 · function

```
Chaos::FShapeInstanceProxy::SetMaterialMaskMapMaterials::__anondd6f98f90902(FMaterialData& Data)
```

Лямбда AST · строки 380–382

```
379 Захват лямбды — [&InMaterialMaskMapMaterials]
381 Записывает в Data.MaterialMaskMapMaterials значение InMaterialMaskMapMaterials
```

<a id="sym-1411699"></a>

## Chaos::FShapeInstanceProxy::GetQueryEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 385 · function

```
bool Chaos::FShapeInstanceProxy::GetQueryEnabled() const
```

AST · строки 385–385

```
385 Возвращает CollisionData.Read().bQueryCollision
```

<a id="sym-1411700"></a>

## Chaos::FShapeInstanceProxy::SetQueryEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 386 · function

```
void Chaos::FShapeInstanceProxy::SetQueryEnabled(const bool bEnable)
```

AST · строки 386–389

```
388 Вызывает CollisionData.Modify(true, DirtyFlags, Proxy, ShapeIdx, [bEnable](FCollisionData& Data) { Data.bQueryCollision = bEnable; })
```

<a id="sym-1411701"></a>

## Chaos::FShapeInstanceProxy::SetQueryEnabled::__anondd6f98f90a02

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 388 · function

```
Chaos::FShapeInstanceProxy::SetQueryEnabled::__anondd6f98f90a02(FCollisionData& Data)
```

Лямбда AST · строки 388–388

```
388 Захват лямбды — [bEnable]
388 Записывает в Data.bQueryCollision значение bEnable
```

<a id="sym-1411702"></a>

## Chaos::FShapeInstanceProxy::GetSimEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 391 · function

```
bool Chaos::FShapeInstanceProxy::GetSimEnabled() const
```

AST · строки 391–391

```
391 Возвращает CollisionData.Read().bSimCollision
```

<a id="sym-1411703"></a>

## Chaos::FShapeInstanceProxy::SetSimEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 392 · function

```
void Chaos::FShapeInstanceProxy::SetSimEnabled(const bool bEnable)
```

AST · строки 392–395

```
394 Вызывает CollisionData.Modify(true, DirtyFlags, Proxy, ShapeIdx, [bEnable](FCollisionData& Data) { Data.bSimCollision = bEnable; })
```

<a id="sym-1411704"></a>

## Chaos::FShapeInstanceProxy::SetSimEnabled::__anondd6f98f90b02

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 394 · function

```
Chaos::FShapeInstanceProxy::SetSimEnabled::__anondd6f98f90b02(FCollisionData& Data)
```

Лямбда AST · строки 394–394

```
394 Захват лямбды — [bEnable]
394 Записывает в Data.bSimCollision значение bEnable
```

<a id="sym-1411705"></a>

## Chaos::FShapeInstanceProxy::GetIsProbe

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 397 · function

```
bool Chaos::FShapeInstanceProxy::GetIsProbe() const
```

AST · строки 397–397

```
397 Возвращает CollisionData.Read().bIsProbe
```

<a id="sym-1411706"></a>

## Chaos::FShapeInstanceProxy::SetIsProbe

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 398 · function

```
void Chaos::FShapeInstanceProxy::SetIsProbe(const bool bIsProbe)
```

AST · строки 398–401

```
400 Вызывает CollisionData.Modify(true, DirtyFlags, Proxy, ShapeIdx, [bIsProbe](FCollisionData& Data) { Data.bIsProbe = bIsProbe; })
```

<a id="sym-1411707"></a>

## Chaos::FShapeInstanceProxy::SetIsProbe::__anondd6f98f90c02

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 400 · function

```
Chaos::FShapeInstanceProxy::SetIsProbe::__anondd6f98f90c02(FCollisionData& Data)
```

Лямбда AST · строки 400–400

```
400 Захват лямбды — [bIsProbe]
400 Записывает в Data.bIsProbe значение bIsProbe
```

<a id="sym-1411708"></a>

## Chaos::FShapeInstanceProxy::GetCollisionTraceType

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 403 · function

```
EChaosCollisionTraceFlag Chaos::FShapeInstanceProxy::GetCollisionTraceType() const
```

AST · строки 403–403

```
403 Возвращает CollisionData.Read().CollisionTraceType
```

<a id="sym-1411709"></a>

## Chaos::FShapeInstanceProxy::SetCollisionTraceType

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 404 · function

```
void Chaos::FShapeInstanceProxy::SetCollisionTraceType(const EChaosCollisionTraceFlag InTraceFlag)
```

AST · строки 404–407

```
406 Вызывает CollisionData.Modify(true, DirtyFlags, Proxy, ShapeIdx, [InTraceFlag](FCollisionData& Data) { Data.CollisionTraceType = InTraceFlag; })
```

<a id="sym-1411710"></a>

## Chaos::FShapeInstanceProxy::SetCollisionTraceType::__anondd6f98f90d02

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 406 · function

```
Chaos::FShapeInstanceProxy::SetCollisionTraceType::__anondd6f98f90d02(FCollisionData& Data)
```

Лямбда AST · строки 406–406

```
406 Захват лямбды — [InTraceFlag]
406 Записывает в Data.CollisionTraceType значение InTraceFlag
```

<a id="sym-1411711"></a>

## Chaos::FShapeInstanceProxy::GetCollisionData

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 409 · function

```
const FCollisionData & Chaos::FShapeInstanceProxy::GetCollisionData() const
```

Возвращает результат CollisionData.Read без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 409–409

```
409 Возвращает CollisionData.Read()
```

<a id="sym-1411712"></a>

## Chaos::FShapeInstanceProxy::SetCollisionData

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 411 · function

```
void Chaos::FShapeInstanceProxy::SetCollisionData(const FCollisionData & Data)
```

Передаёт управление CollisionData.Write с аргументами Data, true, DirtyFlags, Proxy, ShapeIdx. Сам вызов записан как отдельная инструкция.

AST · строки 411–414

```
413 Вызывает CollisionData.Write(Data, true, DirtyFlags, Proxy, ShapeIdx)
```

<a id="sym-1411713"></a>

## Chaos::FShapeInstanceProxy::GetMaterialData

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 416 · function

```
const FMaterialData & Chaos::FShapeInstanceProxy::GetMaterialData() const
```

Возвращает результат Materials.Read без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 416–416

```
416 Возвращает Materials.Read()
```

<a id="sym-1411714"></a>

## Chaos::FShapeInstanceProxy::SetMaterialData

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 418 · function

```
void Chaos::FShapeInstanceProxy::SetMaterialData(const FMaterialData & Data)
```

Передаёт управление Materials.Write с аргументами Data, true, DirtyFlags, Proxy, ShapeIdx. Сам вызов записан как отдельная инструкция.

AST · строки 418–421

```
420 Вызывает Materials.Write(Data, true, DirtyFlags, Proxy, ShapeIdx)
```

<a id="sym-1411715"></a>

## Chaos::FShapeInstanceProxy::SyncRemoteData

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 423 · function

```
void Chaos::FShapeInstanceProxy::SyncRemoteData(FDirtyPropertiesManager & Manager,int32 ShapeDataIdx,FShapeDirtyData & RemoteData)
```

AST · строки 423–429

```
425 Вызывает RemoteData.SetFlags(DirtyFlags)
426 Вызывает CollisionData.SyncRemote(Manager, ShapeDataIdx, RemoteData)
427 Вызывает Materials.SyncRemote(Manager, ShapeDataIdx, RemoteData)
428 Вызывает DirtyFlags.Clear()
```

<a id="sym-1411716"></a>

## Chaos::FShapeInstanceProxy::SetProxy

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 431 · function

```
void Chaos::FShapeInstanceProxy::SetProxy(IPhysicsProxyBase * InProxy)
```

AST · строки 431–444

```
433 Записывает в Proxy значение InProxy
434 Если (Proxy)
436   Если (DirtyFlags.IsDirty())
438     Если (FPhysicsSolverBase* PhysicsSolverBase = Proxy->GetSolver<FPhysicsSolverBase>())
440       Вызывает PhysicsSolverBase->AddDirtyProxyShape(Proxy, ShapeIdx)
```

<a id="sym-1411717"></a>

## Chaos::FShapeInstanceProxy::ModifySimData

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 448 · function

```
void Chaos::FShapeInstanceProxy::ModifySimData(const Lambda & LambdaFunc)
```

AST с фрагментами · строки 448–453

```
450 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS CollisionData.Modify(true, DirtyFlags, Proxy, ShapeIdx, [&LambdaFunc](FCollisionData& Data) { LambdaFunc(Data.SimData); });
452 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1411718"></a>

## Chaos::FShapeInstanceProxy::ModifySimData::__anondd6f98f90e02

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 451 · function

```
Chaos::FShapeInstanceProxy::ModifySimData::__anondd6f98f90e02(FCollisionData& Data)
```

Лямбда AST · строки 451–451

```
451 Захват лямбды — [&LambdaFunc]
451 Вызывает LambdaFunc(Data.SimData)
```

<a id="sym-1411719"></a>

## Chaos::FShapeInstanceProxy::ModifyMaterials

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 456 · function

```
void Chaos::FShapeInstanceProxy::ModifyMaterials(const Lambda & LambdaFunc)
```

AST · строки 456–462

```
458 Вызывает Materials.Modify(true, DirtyFlags, Proxy, ShapeIdx, [&LambdaFunc](FMaterialData& Data) { LambdaFunc(Data.Materials); })
```

<a id="sym-1411720"></a>

## Chaos::FShapeInstanceProxy::ModifyMaterials::__anondd6f98f90f02

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 459 · function

```
Chaos::FShapeInstanceProxy::ModifyMaterials::__anondd6f98f90f02(FMaterialData& Data)
```

Лямбда AST · строки 459–461

```
458 Захват лямбды — [&LambdaFunc]
460 Вызывает LambdaFunc(Data.Materials)
```

<a id="sym-1411721"></a>

## Chaos::FShapeInstanceProxy::ModifyMaterialMasks

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 465 · function

```
void Chaos::FShapeInstanceProxy::ModifyMaterialMasks(const Lambda & LambdaFunc)
```

AST · строки 465–471

```
467 Вызывает Materials.Modify(true, DirtyFlags, Proxy, ShapeIdx, [&LambdaFunc](FMaterialData& Data) { LambdaFunc(Data.MaterialMasks); })
```

<a id="sym-1411722"></a>

## Chaos::FShapeInstanceProxy::ModifyMaterialMasks::__anondd6f98f91002

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 468 · function

```
Chaos::FShapeInstanceProxy::ModifyMaterialMasks::__anondd6f98f91002(FMaterialData& Data)
```

Лямбда AST · строки 468–470

```
467 Захват лямбды — [&LambdaFunc]
469 Вызывает LambdaFunc(Data.MaterialMasks)
```

<a id="sym-1411723"></a>

## Chaos::FShapeInstanceProxy::ModifyMaterialMaskMaps

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 474 · function

```
void Chaos::FShapeInstanceProxy::ModifyMaterialMaskMaps(const Lambda & LambdaFunc)
```

AST · строки 474–480

```
476 Вызывает Materials.Modify(true, DirtyFlags, Proxy, ShapeIdx, [&LambdaFunc](FMaterialData& Data) { LambdaFunc(Data.MaterialMaskMaps); })
```

<a id="sym-1411724"></a>

## Chaos::FShapeInstanceProxy::ModifyMaterialMaskMaps::__anondd6f98f91102

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 477 · function

```
Chaos::FShapeInstanceProxy::ModifyMaterialMaskMaps::__anondd6f98f91102(FMaterialData& Data)
```

Лямбда AST · строки 477–479

```
476 Захват лямбды — [&LambdaFunc]
478 Вызывает LambdaFunc(Data.MaterialMaskMaps)
```

<a id="sym-1411725"></a>

## Chaos::FShapeInstanceProxy::ModifyMaterialMaskMapMaterials

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 483 · function

```
void Chaos::FShapeInstanceProxy::ModifyMaterialMaskMapMaterials(const Lambda & LambdaFunc)
```

AST · строки 483–489

```
485 Вызывает Materials.Modify(true, DirtyFlags, Proxy, ShapeIdx, [&LambdaFunc](FMaterialData& Data) { LambdaFunc(Data.MaterialMaskMapMaterials); })
```

<a id="sym-1411726"></a>

## Chaos::FShapeInstanceProxy::ModifyMaterialMaskMapMaterials::__anondd6f98f91202

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 486 · function

```
Chaos::FShapeInstanceProxy::ModifyMaterialMaskMapMaterials::__anondd6f98f91202(FMaterialData& Data)
```

Лямбда AST · строки 486–488

```
485 Захват лямбды — [&LambdaFunc]
487 Вызывает LambdaFunc(Data.MaterialMaskMapMaterials)
```

<a id="sym-1411727"></a>

## Chaos::FShapeInstanceProxy::FShapeInstanceProxy

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 492 · function

```
Chaos::FShapeInstanceProxy::FShapeInstanceProxy(int32 InShapeIdx)
```

AST · строки 492–498

```
493 Инициализирует — : FPerShapeData(EPerShapeDataType::Proxy, InShapeIdx) , Proxy(nullptr) , CollisionData() , Materials()
497 Пустое тело функции.
```

<a id="sym-1411728"></a>

## Chaos::FShapeInstanceProxy::FShapeInstanceProxy

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 501 · function

```
Chaos::FShapeInstanceProxy::FShapeInstanceProxy(int32 InShapeIdx,TSerializablePtr<FImplicitObject> InGeometry)
```

AST · строки 501–508

```
502 Инициализирует — : FPerShapeData(EPerShapeDataType::Proxy, InShapeIdx) , Proxy(nullptr) , CollisionData() , Materials()
507 Вызывает check(false)
```

<a id="sym-1411729"></a>

## Chaos::FShapeInstanceProxy::FShapeInstanceProxy

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 510 · function

```
Chaos::FShapeInstanceProxy::FShapeInstanceProxy(int32 InShapeIdx,const FImplicitObjectPtr & InGeometry)
```

AST · строки 510–516

```
511 Инициализирует — : FPerShapeData(EPerShapeDataType::Proxy, InShapeIdx, InGeometry) , Proxy(nullptr) , CollisionData() , Materials()
515 Пустое тело функции.
```

<a id="sym-1411730"></a>

## Chaos::FShapeInstanceProxy::SerializeMaterials

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 518 · prototype

```
void Chaos::FShapeInstanceProxy::SerializeMaterials(FChaosArchive & Ar)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398459)

<a id="sym-1411731"></a>

## Chaos::FShapeInstance::Make

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 561 · prototype

```
TUniquePtr<FShapeInstance> Chaos::FShapeInstance::Make(int32 InShapeIdx,const FImplicitObjectPtr & InGeometry)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398453)

<a id="sym-1411732"></a>

## Chaos::FShapeInstance::UpdateGeometry

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 562 · prototype

```
void Chaos::FShapeInstance::UpdateGeometry(TUniquePtr<FShapeInstance> & InOutShapePtr,const FImplicitObjectPtr & InGeometry)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398454)

<a id="sym-1411733"></a>

## Chaos::FShapeInstance::SerializationFactory

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 563 · prototype

```
FShapeInstance * Chaos::FShapeInstance::SerializationFactory(FChaosArchive & Ar,FShapeInstance *)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398460)

<a id="sym-1411734"></a>

## Chaos::FShapeInstance::~FShapeInstance

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 565 · function

```
Chaos::FShapeInstance::~FShapeInstance()
```

AST · строки 565–571

```
567 Если (!bIsSingleMaterial && (Material.MaterialData != nullptr))
569   Операция — delete Material.MaterialData
```

<a id="sym-1411735"></a>

## Chaos::FShapeInstance::UpdateShapeBounds

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 573 · prototype

```
void Chaos::FShapeInstance::UpdateShapeBounds(const FRigidTransform3 & WorldTM)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398474)

<a id="sym-1411736"></a>

## Chaos::FShapeInstance::GetUserData

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 575 · function

```
void * Chaos::FShapeInstance::GetUserData() const
```

AST · строки 575–575

```
575 Возвращает CollisionData.UserData
```

<a id="sym-1411737"></a>

## Chaos::FShapeInstance::SetUserData

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 576 · function

```
void Chaos::FShapeInstance::SetUserData(void * InUserData)
```

Выполняет присваивание CollisionData.UserData из InUserData. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 576–576

```
576 Записывает в CollisionData.UserData значение InUserData
```

<a id="sym-1411738"></a>

## Chaos::FShapeInstance::GetQueryData

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 579 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FCollisionFilterData Chaos::FShapeInstance::GetQueryData() const
```

Возвращает результат CollisionData.GetQueryData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 579–579

```
579 Возвращает CollisionData.GetQueryData()
```

<a id="sym-1411739"></a>

## Chaos::FShapeInstance::SetQueryData

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 580 · function

```
void Chaos::FShapeInstance::SetQueryData(const FCollisionFilterData & InQueryData)
```

Передаёт управление CollisionData.SetQueryData с аргументами InQueryData. Сам вызов записан как отдельная инструкция.

AST · строки 580–580

```
580 Вызывает CollisionData.SetQueryData(InQueryData)
```

<a id="sym-1411740"></a>

## Chaos::FShapeInstance::GetSimData

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 582 · function

```
FCollisionFilterData Chaos::FShapeInstance::GetSimData() const
```

Возвращает результат CollisionData.GetSimData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 582–582

```
582 Возвращает CollisionData.GetSimData()
```

<a id="sym-1411741"></a>

## Chaos::FShapeInstance::SetSimData

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 583 · function

```
void Chaos::FShapeInstance::SetSimData(const FCollisionFilterData & InSimData)
```

Передаёт управление CollisionData.SetSimData с аргументами InSimData. Сам вызов записан как отдельная инструкция.

AST · строки 583–583

```
583 Вызывает CollisionData.SetSimData(InSimData)
```

<a id="sym-1411742"></a>

## Chaos::FShapeInstance::GetShapeFilterData

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 586 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS const Filter::FShapeFilterData Chaos::FShapeInstance::GetShapeFilterData() const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398462)

<a id="sym-1411743"></a>

## Chaos::FShapeInstance::SetShapeFilterData

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 587 · prototype

```
void Chaos::FShapeInstance::SetShapeFilterData(const Filter::FShapeFilterData & InShapeFilter)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398463)

<a id="sym-1411744"></a>

## Chaos::FShapeInstance::GetFilterInstanceData

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 588 · prototype

```
const Filter::FInstanceData Chaos::FShapeInstance::GetFilterInstanceData() const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398464)

<a id="sym-1411745"></a>

## Chaos::FShapeInstance::SetFilterInstanceData

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 589 · prototype

```
void Chaos::FShapeInstance::SetFilterInstanceData(const Filter::FInstanceData & InInstanceData)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398465)

<a id="sym-1411746"></a>

## Chaos::FShapeInstance::GetCombinedShapeFilterData

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 590 · prototype

```
const Filter::FCombinedShapeFilterData Chaos::FShapeInstance::GetCombinedShapeFilterData() const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398466)

<a id="sym-1411747"></a>

## Chaos::FShapeInstance::SetCombinedShapeFilterData

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 591 · prototype

```
void Chaos::FShapeInstance::SetCombinedShapeFilterData(const Filter::FCombinedShapeFilterData & InCombinedShapeFilter)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398467)

<a id="sym-1411748"></a>

## Chaos::FShapeInstance::UpdateWorldSpaceState

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 593 · prototype

```
void Chaos::FShapeInstance::UpdateWorldSpaceState(const FRigidTransform3 & WorldTransform)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398475)

<a id="sym-1411749"></a>

## Chaos::FShapeInstance::GetLeafGeometry

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 596 · prototype

```
const FImplicitObject * Chaos::FShapeInstance::GetLeafGeometry() const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398476)

Комментарий исходника

```
The leaf shape (with transformed and implicit wrapper removed).
```

<a id="sym-1411750"></a>

## Chaos::FShapeInstance::GetLeafRelativeTransform

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 599 · prototype

```
FRigidTransform3 Chaos::FShapeInstance::GetLeafRelativeTransform() const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398477)

Комментарий исходника

```
The actor-relative transform of the leaf geometry.
```

<a id="sym-1411751"></a>

## Chaos::FShapeInstance::GetLeafWorldTransform

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 604 · prototype

```
FRigidTransform3 Chaos::FShapeInstance::GetLeafWorldTransform(const FGeometryParticleHandle * Particle) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398478)

Комментарий исходника

```
The world-space transform of the leaf geometry.
If we have non-identity leaf relative transform, is cached from the last call to UpdateWorldSpaceState.
If not cahced, is constructed from arguments.
```

<a id="sym-1411752"></a>

## Chaos::FShapeInstance::UpdateLeafWorldTransform

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 605 · prototype

```
void Chaos::FShapeInstance::UpdateLeafWorldTransform(FGeometryParticleHandle * Particle)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398479)

<a id="sym-1411753"></a>

## Chaos::FShapeInstance::NumMaterials

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 607 · function

```
int32 Chaos::FShapeInstance::NumMaterials() const
```

AST · строки 607–617

```
609 Если (bIsSingleMaterial)
611   Возвращает Material.MaterialHandle.IsValid() ? 1 : 0
613 Иначе
615   Возвращает (Material.MaterialData != nullptr) ? Material.MaterialData->Materials.Num() : 0
```

<a id="sym-1411754"></a>

## Chaos::FShapeInstance::GetMaterial

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 619 · function

```
const FMaterialHandle & Chaos::FShapeInstance::GetMaterial(const int32 Index) const
```

Границы Ctags · строки 619–631

```
621 Если (bIsSingleMaterial)
623   Вызывает check(Index == 0)
624   Вызывает check(Material.MaterialHandle.IsValid())
625   Возвращает Material.MaterialHandle
627 Иначе
629   Возвращает GetMaterialDataImpl().Materials[Index]
```

<a id="sym-1411755"></a>

## Chaos::FShapeInstance::NumMaterialsInternal

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 633 · function

```
int32 Chaos::FShapeInstance::NumMaterialsInternal(const THandleArray<FChaosPhysicsMaterial> * const SimMaterials) const
```

AST · строки 633–643

```
635 Если (bIsSingleMaterial)
637   Возвращает Material.MaterialHandle.IsValidInternal(SimMaterials) ? 1 : 0
639 Иначе
641   Возвращает (Material.MaterialData != nullptr) ? Material.MaterialData->Materials.Num() : 0
```

<a id="sym-1411756"></a>

## Chaos::FShapeInstance::GetMaterialInternal

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 645 · function

```
const FMaterialHandle & Chaos::FShapeInstance::GetMaterialInternal(const int32 Index,const THandleArray<FChaosPhysicsMaterial> * const SimMaterials) const
```

Границы Ctags · строки 645–657

```
647 Если (bIsSingleMaterial)
649   Вызывает check(Index == 0)
650   Вызывает check(Material.MaterialHandle.IsValidInternal(SimMaterials))
651   Возвращает Material.MaterialHandle
653 Иначе
655   Возвращает GetMaterialDataImpl().Materials[Index]
```

<a id="sym-1411757"></a>

## Chaos::FShapeInstance::GetMaterials

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 660 · function

```
const TArray<FMaterialHandle> & Chaos::FShapeInstance::GetMaterials() const
```

Границы Ctags · строки 660–660

```
660 Возвращает GetMaterialDataImpl().Materials
```

<a id="sym-1411758"></a>

## Chaos::FShapeInstance::GetMaterialMasks

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 661 · function

```
const TArray<FMaterialMaskHandle> & Chaos::FShapeInstance::GetMaterialMasks() const
```

Границы Ctags · строки 661–661

```
661 Возвращает GetMaterialDataImpl().MaterialMasks
```

<a id="sym-1411759"></a>

## Chaos::FShapeInstance::GetMaterialMaskMaps

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 662 · function

```
const TArray<uint32> & Chaos::FShapeInstance::GetMaterialMaskMaps() const
```

Границы Ctags · строки 662–662

```
662 Возвращает GetMaterialDataImpl().MaterialMaskMaps
```

<a id="sym-1411760"></a>

## Chaos::FShapeInstance::GetMaterialMaskMapMaterials

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 663 · function

```
const TArray<FMaterialHandle> & Chaos::FShapeInstance::GetMaterialMaskMapMaterials() const
```

Границы Ctags · строки 663–663

```
663 Возвращает GetMaterialDataImpl().MaterialMaskMapMaterials
```

<a id="sym-1411761"></a>

## Chaos::FShapeInstance::SetMaterial

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 665 · function

```
void Chaos::FShapeInstance::SetMaterial(FMaterialHandle InMaterial)
```

Передаёт управление SetMaterialImpl с аргументами InMaterial. Сам вызов записан как отдельная инструкция.

AST · строки 665–665

```
665 Вызывает SetMaterialImpl(InMaterial)
```

<a id="sym-1411762"></a>

## Chaos::FShapeInstance::SetMaterials

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 666 · function

```
void Chaos::FShapeInstance::SetMaterials(const TArray<FMaterialHandle> & InMaterials)
```

AST · строки 666–666

```
666 Записывает в GetMaterialDataImpl().Materials значение InMaterials
```

<a id="sym-1411763"></a>

## Chaos::FShapeInstance::SetMaterials

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 667 · function

```
void Chaos::FShapeInstance::SetMaterials(TArray<FMaterialHandle> && InMaterials)
```

AST · строки 667–667

```
667 Записывает в GetMaterialDataImpl().Materials значение InMaterials
```

<a id="sym-1411764"></a>

## Chaos::FShapeInstance::SetMaterialMasks

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 668 · function

```
void Chaos::FShapeInstance::SetMaterialMasks(const TArray<FMaterialMaskHandle> & InMaterialMasks)
```

AST · строки 668–668

```
668 Записывает в GetMaterialDataImpl().MaterialMasks значение InMaterialMasks
```

<a id="sym-1411765"></a>

## Chaos::FShapeInstance::SetMaterialMaskMaps

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 669 · function

```
void Chaos::FShapeInstance::SetMaterialMaskMaps(const TArray<uint32> & InMaterialMaskMaps)
```

AST · строки 669–669

```
669 Записывает в GetMaterialDataImpl().MaterialMaskMaps значение InMaterialMaskMaps
```

<a id="sym-1411766"></a>

## Chaos::FShapeInstance::SetMaterialMaskMapMaterials

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 670 · function

```
void Chaos::FShapeInstance::SetMaterialMaskMapMaterials(const TArray<FMaterialHandle> & InMaterialMaskMapMaterials)
```

AST · строки 670–670

```
670 Записывает в GetMaterialDataImpl().MaterialMaskMapMaterials значение InMaterialMaskMapMaterials
```

<a id="sym-1411767"></a>

## Chaos::FShapeInstance::GetQueryEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 672 · function

```
bool Chaos::FShapeInstance::GetQueryEnabled() const
```

AST · строки 672–672

```
672 Возвращает CollisionData.bQueryCollision
```

<a id="sym-1411768"></a>

## Chaos::FShapeInstance::SetQueryEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 673 · function

```
void Chaos::FShapeInstance::SetQueryEnabled(const bool bEnable)
```

Выполняет присваивание CollisionData.bQueryCollision из bEnable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 673–673

```
673 Записывает в CollisionData.bQueryCollision значение bEnable
```

<a id="sym-1411769"></a>

## Chaos::FShapeInstance::GetSimEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 675 · function

```
bool Chaos::FShapeInstance::GetSimEnabled() const
```

AST · строки 675–675

```
675 Возвращает CollisionData.bSimCollision
```

<a id="sym-1411770"></a>

## Chaos::FShapeInstance::SetSimEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 676 · function

```
void Chaos::FShapeInstance::SetSimEnabled(const bool bEnable)
```

Выполняет присваивание CollisionData.bSimCollision из bEnable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 676–676

```
676 Записывает в CollisionData.bSimCollision значение bEnable
```

<a id="sym-1411771"></a>

## Chaos::FShapeInstance::GetIsProbe

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 678 · function

```
bool Chaos::FShapeInstance::GetIsProbe() const
```

AST · строки 678–678

```
678 Возвращает CollisionData.bIsProbe
```

<a id="sym-1411772"></a>

## Chaos::FShapeInstance::SetIsProbe

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 679 · function

```
void Chaos::FShapeInstance::SetIsProbe(const bool bIsProbe)
```

Выполняет присваивание CollisionData.bIsProbe из bIsProbe. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 679–679

```
679 Записывает в CollisionData.bIsProbe значение bIsProbe
```

<a id="sym-1411773"></a>

## Chaos::FShapeInstance::GetCollisionTraceType

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 681 · function

```
EChaosCollisionTraceFlag Chaos::FShapeInstance::GetCollisionTraceType() const
```

AST · строки 681–681

```
681 Возвращает CollisionData.CollisionTraceType
```

<a id="sym-1411774"></a>

## Chaos::FShapeInstance::SetCollisionTraceType

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 682 · function

```
void Chaos::FShapeInstance::SetCollisionTraceType(const EChaosCollisionTraceFlag InTraceFlag)
```

Выполняет присваивание CollisionData.CollisionTraceType из InTraceFlag. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 682–682

```
682 Записывает в CollisionData.CollisionTraceType значение InTraceFlag
```

<a id="sym-1411775"></a>

## Chaos::FShapeInstance::GetCollisionData

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 684 · function

```
const FCollisionData & Chaos::FShapeInstance::GetCollisionData() const
```

Границы Ctags · строки 684–684

```
684 Возвращает CollisionData
```

<a id="sym-1411776"></a>

## Chaos::FShapeInstance::SetCollisionData

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 685 · function

```
void Chaos::FShapeInstance::SetCollisionData(const FCollisionData & Data)
```

Выполняет присваивание CollisionData из Data. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 685–685

```
685 Записывает в CollisionData значение Data
```

<a id="sym-1411777"></a>

## Chaos::FShapeInstance::GetMaterialData

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 687 · function

```
const FMaterialData & Chaos::FShapeInstance::GetMaterialData() const
```

Возвращает результат GetMaterialDataImpl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 687–687

```
687 Возвращает GetMaterialDataImpl()
```

<a id="sym-1411778"></a>

## Chaos::FShapeInstance::SetMaterialData

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 688 · function

```
void Chaos::FShapeInstance::SetMaterialData(const FMaterialData & Data)
```

Передаёт управление SetMaterialDataImpl с аргументами Data. Сам вызов записан как отдельная инструкция.

AST · строки 688–688

```
688 Вызывает SetMaterialDataImpl(Data)
```

<a id="sym-1411779"></a>

## Chaos::FShapeInstance::GetDirtyFlags

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 691 · function

```
const FShapeDirtyFlags Chaos::FShapeInstance::GetDirtyFlags() const
```

AST · строки 691–691

```
691 Вызывает check(false)
691 Возвращает FShapeDirtyFlags()
```

<a id="sym-1411780"></a>

## Chaos::FShapeInstance::SyncRemoteData

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 692 · function

```
void Chaos::FShapeInstance::SyncRemoteData(FDirtyPropertiesManager & Manager,int32 ShapeDataIdx,FShapeDirtyData & RemoteData)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 692–692

```
692 Вызывает check(false)
```

<a id="sym-1411781"></a>

## Chaos::FShapeInstance::SetProxy

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 693 · function

```
void Chaos::FShapeInstance::SetProxy(IPhysicsProxyBase * InProxy)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 693–693

```
693 Вызывает check(false)
```

<a id="sym-1411782"></a>

## Chaos::FShapeInstance::ModifySimData

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 698 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void Chaos::FShapeInstance::ModifySimData(const Lambda & LambdaFunc)
```

Передаёт управление LambdaFunc с аргументами CollisionData.SimData. Сам вызов записан как отдельная инструкция.

AST · строки 698–698

```
698 Вызывает LambdaFunc(CollisionData.SimData)
```

<a id="sym-1411783"></a>

## Chaos::FShapeInstance::ModifyMaterials

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 700 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void Chaos::FShapeInstance::ModifyMaterials(const Lambda & LambdaFunc)
```

AST · строки 700–700

```
700 Вызывает LambdaFunc(GetMaterialDataImpl().Materials)
```

<a id="sym-1411784"></a>

## Chaos::FShapeInstance::ModifyMaterialMasks

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 701 · function

```
void Chaos::FShapeInstance::ModifyMaterialMasks(const Lambda & LambdaFunc)
```

AST · строки 701–701

```
701 Вызывает LambdaFunc(GetMaterialDataImpl().MaterialMasks)
```

<a id="sym-1411785"></a>

## Chaos::FShapeInstance::ModifyMaterialMaskMaps

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 702 · function

```
void Chaos::FShapeInstance::ModifyMaterialMaskMaps(const Lambda & LambdaFunc)
```

AST · строки 702–702

```
702 Вызывает LambdaFunc(GetMaterialDataImpl().MaterialMaskMaps)
```

<a id="sym-1411786"></a>

## Chaos::FShapeInstance::ModifyMaterialMaskMapMaterials

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 703 · function

```
void Chaos::FShapeInstance::ModifyMaterialMaskMapMaterials(const Lambda & LambdaFunc)
```

AST · строки 703–703

```
703 Вызывает LambdaFunc(GetMaterialDataImpl().MaterialMaskMapMaterials)
```

<a id="sym-1411787"></a>

## Chaos::FShapeInstance::FShapeInstance

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 706 · function

```
Chaos::FShapeInstance::FShapeInstance(int32 InShapeIdx)
```

AST · строки 706–711

```
707 Инициализирует — : FPerShapeData(EPerShapeDataType::Sim, InShapeIdx) , CollisionData()
710 Записывает в bIsSingleMaterial значение true
```

<a id="sym-1411788"></a>

## Chaos::FShapeInstance::FShapeInstance

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 714 · function

```
Chaos::FShapeInstance::FShapeInstance(int32 InShapeIdx,TSerializablePtr<FImplicitObject> InGeometry)
```

AST · строки 714–719

```
715 Инициализирует — : FPerShapeData(EPerShapeDataType::Sim, InShapeIdx) , CollisionData()
718 Вызывает check(false)
```

<a id="sym-1411789"></a>

## Chaos::FShapeInstance::FShapeInstance

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 721 · function

```
Chaos::FShapeInstance::FShapeInstance(int32 InShapeIdx,const FImplicitObjectPtr & InGeometry)
```

AST · строки 721–726

```
722 Инициализирует — : FPerShapeData(EPerShapeDataType::Sim, InShapeIdx, InGeometry) , CollisionData()
725 Записывает в bIsSingleMaterial значение true
```

<a id="sym-1411790"></a>

## Chaos::FShapeInstance::FShapeInstance

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 728 · function

```
Chaos::FShapeInstance::FShapeInstance(FShapeInstance && Other)
```

AST · строки 728–741

```
729 Инициализирует — : FPerShapeData(EPerShapeDataType::Sim, Other) , CollisionData(MoveTemp(Other.CollisionData))
732 Если (bIsSingleMaterial)
734   Записывает в Material.MaterialHandle значение Other.Material.MaterialHandle
736 Иначе
738   Записывает в Material.MaterialData значение Other.Material.MaterialData
739   Записывает в Other.Material.MaterialData значение nullptr
```

<a id="sym-1411791"></a>

## Chaos::FShapeInstance::FShapeInstance

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 744 · function

```
Chaos::FShapeInstance::FShapeInstance(const EPerShapeDataType InType,int32 InShapeIdx,TSerializablePtr<FImplicitObject> InGeometry)
```

AST · строки 744–749

```
745 Инициализирует — : FPerShapeData(InType, InShapeIdx) , CollisionData()
748 Вызывает check(false)
```

<a id="sym-1411792"></a>

## Chaos::FShapeInstance::FShapeInstance

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 751 · function

```
Chaos::FShapeInstance::FShapeInstance(const EPerShapeDataType InType,int32 InShapeIdx,FImplicitObjectPtr InGeometry)
```

AST · строки 751–756

```
752 Инициализирует — : FPerShapeData(InType, InShapeIdx, InGeometry) , CollisionData()
755 Записывает в bIsSingleMaterial значение true
```

<a id="sym-1411793"></a>

## Chaos::FShapeInstance::FShapeInstance

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 758 · function

```
Chaos::FShapeInstance::FShapeInstance(const EPerShapeDataType InType,FShapeInstance && Other)
```

AST · строки 758–771

```
759 Инициализирует — : FPerShapeData(InType, Other) , CollisionData(MoveTemp(Other.CollisionData))
762 Если (bIsSingleMaterial)
764   Записывает в Material.MaterialHandle значение Other.Material.MaterialHandle
766 Иначе
768   Записывает в Material.MaterialData значение Other.Material.MaterialData
769   Записывает в Other.Material.MaterialData значение nullptr
```

<a id="sym-1411794"></a>

## Chaos::FShapeInstance::GetMaterialDataImpl

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 773 · function

```
FMaterialData & Chaos::FShapeInstance::GetMaterialDataImpl()
```

Границы Ctags · строки 773–794

```
775 Если (bIsSingleMaterial)
777   Объявляет — const FMaterialHandle ExistingMaterial = Material.MaterialHandle;
779   Записывает в Material.MaterialData значение new FMaterialData()
780   Записывает в bIsSingleMaterial значение false
782   Если (ExistingMaterial.IsValid())
788     Вызывает UE_LOGF(LogChaos, Warning, "Perf/memory warning: request for Material Array on single-material ShapeInstance")
790     Вызывает Material.MaterialData->Materials.Add(ExistingMaterial)
793 Возвращает *Material.MaterialData
```

<a id="sym-1411795"></a>

## Chaos::FShapeInstance::GetMaterialDataImpl

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 796 · function

```
const FMaterialData & Chaos::FShapeInstance::GetMaterialDataImpl() const
```

Границы Ctags · строки 796–799

```
798 Возвращает const_cast<FShapeInstance*>(this)->GetMaterialDataImpl()
```

<a id="sym-1411796"></a>

## Chaos::FShapeInstance::SetMaterialImpl

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 801 · function

```
void Chaos::FShapeInstance::SetMaterialImpl(const FMaterialHandle & InMaterial)
```

AST · строки 801–814

```
803 Если (!bIsSingleMaterial)
806   Если (Material.MaterialData != nullptr)
808     Операция — delete Material.MaterialData
810   Записывает в bIsSingleMaterial значение true
813 Записывает в Material.MaterialHandle значение InMaterial
```

<a id="sym-1411797"></a>

## Chaos::FShapeInstance::SetMaterialDataImpl

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 816 · function

```
void Chaos::FShapeInstance::SetMaterialDataImpl(const FMaterialData & Data)
```

AST · строки 816–831

```
819 Если ((Data.Materials.Num() <= 1) && Data.MaterialMasks.IsEmpty() && Data.MaterialMaskMaps.IsEmpty() && Data.MaterialMaskMapMaterials.IsEmpty())
821   Объявляет — const FMaterialHandle MaterialHandle = (Data.Materials.Num() > 0) ? Data.Materials[0] : FMaterialHandle();
822   Вызывает SetMaterialImpl(MaterialHandle)
824 Иначе
829   Записывает в GetMaterialDataImpl() значение Data
```

<a id="sym-1411798"></a>

## Chaos::FShapeInstance::SerializeMaterials

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 833 · prototype

```
void Chaos::FShapeInstance::SerializeMaterials(FChaosArchive & Ar)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398461)

<a id="sym-1411799"></a>

## Chaos::FShapeInstance::FMaterialUnion::FMaterialUnion

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 837 · function

```
Chaos::FShapeInstance::FMaterialUnion::FMaterialUnion()
```

AST · строки 837–837

```
837 Инициализирует — : MaterialHandle()
837 Пустое тело функции.
```

<a id="sym-1411800"></a>

## Chaos::FShapeInstance::FMaterialUnion::~FMaterialUnion

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 838 · function

```
Chaos::FShapeInstance::FMaterialUnion::~FMaterialUnion()
```

AST · строки 838–838

```
838 Пустое тело функции.
```

<a id="sym-1411801"></a>

## Chaos::Private::FShapeInstanceExtended::GetWorldTransform

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 875 · function

```
FRigidTransform3 Chaos::Private::FShapeInstanceExtended::GetWorldTransform() const
```

Возвращает результат FRigidTransform3 с аргументами WorldPosition, WorldRotation. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 875–878

```
877 Возвращает FRigidTransform3(WorldPosition, WorldRotation)
```

<a id="sym-1411802"></a>

## Chaos::Private::FShapeInstanceExtended::SetWorldTransform

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 880 · function

```
void Chaos::Private::FShapeInstanceExtended::SetWorldTransform(const FRigidTransform3 & LeafWorldTransform)
```

AST · строки 880–884

```
882 Записывает в WorldPosition значение LeafWorldTransform.GetTranslation()
883 Записывает в WorldRotation значение LeafWorldTransform.GetRotation()
```

<a id="sym-1411803"></a>

## Chaos::Private::FShapeInstanceExtended::FShapeInstanceExtended

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 887 · function

```
Chaos::Private::FShapeInstanceExtended::FShapeInstanceExtended(int32 InShapeIdx,FImplicitObjectPtr InGeometry)
```

AST · строки 887–890

```
888 Инициализирует — : FShapeInstance(EPerShapeDataType::SimExtended, InShapeIdx, InGeometry)
889 Пустое тело функции.
```

<a id="sym-1411804"></a>

## Chaos::Private::FShapeInstanceExtended::FShapeInstanceExtended

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 893 · function

```
Chaos::Private::FShapeInstanceExtended::FShapeInstanceExtended(int32 InShapeIdx,TSerializablePtr<FImplicitObject> InGeometry)
```

AST · строки 893–897

```
894 Инициализирует — : FShapeInstance(InShapeIdx)
896 Вызывает check(false)
```

<a id="sym-1411805"></a>

## Chaos::Private::FShapeInstanceExtended::FShapeInstanceExtended

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 899 · function

```
Chaos::Private::FShapeInstanceExtended::FShapeInstanceExtended(FShapeInstance && PerShapeData)
```

AST · строки 899–902

```
900 Инициализирует — : FShapeInstance(EPerShapeDataType::SimExtended, MoveTemp(PerShapeData))
901 Пустое тело функции.
```

<a id="sym-1411806"></a>

## Chaos::FPerShapeData::AsShapeInstanceProxy

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 919 · function

```
FShapeInstanceProxy * Chaos::FPerShapeData::AsShapeInstanceProxy()
```

AST · строки 919–926

```
921 Если (Type == EPerShapeDataType::Proxy)
923   Возвращает static_cast<FShapeInstanceProxy*>(this)
925 Возвращает nullptr
```

<a id="sym-1411807"></a>

## Chaos::FPerShapeData::AsShapeInstanceProxy

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 928 · function

```
const FShapeInstanceProxy * Chaos::FPerShapeData::AsShapeInstanceProxy() const
```

AST · строки 928–935

```
930 Если (Type == EPerShapeDataType::Proxy)
932   Возвращает static_cast<const FShapeInstanceProxy*>(this)
934 Возвращает nullptr
```

<a id="sym-1411808"></a>

## Chaos::FPerShapeData::AsShapeInstance

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 937 · function

```
FShapeInstance * Chaos::FPerShapeData::AsShapeInstance()
```

AST · строки 937–944

```
939 Если (Type != EPerShapeDataType::Proxy)
941   Возвращает static_cast<FShapeInstance*>(this)
943 Возвращает nullptr
```

<a id="sym-1411809"></a>

## Chaos::FPerShapeData::AsShapeInstance

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 946 · function

```
const FShapeInstance * Chaos::FPerShapeData::AsShapeInstance() const
```

AST · строки 946–953

```
948 Если (Type != EPerShapeDataType::Proxy)
950   Возвращает static_cast<const FShapeInstance*>(this)
952 Возвращает nullptr
```

<a id="sym-1411810"></a>

## Chaos::FPerShapeData::AsShapeInstanceExtended

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 955 · function

```
Private::FShapeInstanceExtended * Chaos::FPerShapeData::AsShapeInstanceExtended()
```

AST · строки 955–962

```
957 Если (Type == EPerShapeDataType::SimExtended)
959   Возвращает static_cast<Private::FShapeInstanceExtended*>(this)
961 Возвращает nullptr
```

<a id="sym-1411811"></a>

## Chaos::FPerShapeData::AsShapeInstanceExtended

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 964 · function

```
const Private::FShapeInstanceExtended * Chaos::FPerShapeData::AsShapeInstanceExtended() const
```

AST · строки 964–971

```
966 Если (Type == EPerShapeDataType::SimExtended)
968   Возвращает static_cast<const Private::FShapeInstanceExtended*>(this)
970 Возвращает nullptr
```

<a id="sym-1411812"></a>

## Chaos::FPerShapeData::DownCast

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 974 · function

```
decltype(auto) Chaos::FPerShapeData::DownCast(const TLambda & Lambda)
```

AST · строки 974–986

```
978 Если (Type == EPerShapeDataType::Proxy)
980   Возвращает Lambda(*AsShapeInstanceProxy())
982 Иначе
984   Возвращает Lambda(*AsShapeInstance())
```

<a id="sym-1411813"></a>

## Chaos::FPerShapeData::DownCast

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 989 · function

```
decltype(auto) Chaos::FPerShapeData::DownCast(const TLambda & Lambda) const
```

AST · строки 989–1000

```
992 Если (Type == EPerShapeDataType::Proxy)
994   Возвращает Lambda(*AsShapeInstanceProxy())
996 Иначе
998   Возвращает Lambda(*AsShapeInstance())
```

<a id="sym-1411814"></a>

## Chaos::FPerShapeData::UpdateShapeBounds

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 1012 · function

```
void Chaos::FPerShapeData::UpdateShapeBounds(const FRigidTransform3 & WorldTM)
```

AST · строки 1012–1015

```
1014 Вызывает DownCast([&WorldTM](auto& ShapeInstance) { ShapeInstance.UpdateShapeBounds(WorldTM); })
```

<a id="sym-1411815"></a>

## Chaos::FPerShapeData::UpdateShapeBounds::__anondd6f98f91302

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 1014 · function

```
Chaos::FPerShapeData::UpdateShapeBounds::__anondd6f98f91302(auto& ShapeInstance)
```

Лямбда AST · строки 1014–1014

```
1014 Захват лямбды — [&WorldTM]
1014 Вызывает ShapeInstance.UpdateShapeBounds(WorldTM)
```

<a id="sym-1411816"></a>

## Chaos::FPerShapeData::GetUserData

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 1017 · function

```
void * Chaos::FPerShapeData::GetUserData() const
```

AST · строки 1017–1020

```
1019 Возвращает DownCast([](auto& ShapeInstance) { return ShapeInstance.GetUserData(); })
```

<a id="sym-1411817"></a>

## Chaos::FPerShapeData::GetUserData::__anondd6f98f91402

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 1019 · function

```
Chaos::FPerShapeData::GetUserData::__anondd6f98f91402(auto& ShapeInstance)
```

Лямбда AST · строки 1019–1019

```
1019 Захват лямбды — []
1019 Возвращает ShapeInstance.GetUserData()
```

<a id="sym-1411818"></a>

## Chaos::FPerShapeData::SetUserData

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 1022 · function

```
void Chaos::FPerShapeData::SetUserData(void * InUserData)
```

AST · строки 1022–1025

```
1024 Вызывает DownCast([InUserData](auto& ShapeInstance) { ShapeInstance.SetUserData(InUserData); })
```

<a id="sym-1411819"></a>

## Chaos::FPerShapeData::SetUserData::__anondd6f98f91502

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 1024 · function

```
Chaos::FPerShapeData::SetUserData::__anondd6f98f91502(auto& ShapeInstance)
```

Лямбда AST · строки 1024–1024

```
1024 Захват лямбды — [InUserData]
1024 Вызывает ShapeInstance.SetUserData(InUserData)
```

<a id="sym-1411820"></a>

## Chaos::FPerShapeData::GetQueryData

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 1027 · function

```
FCollisionFilterData Chaos::FPerShapeData::GetQueryData() const
```

AST с фрагментами · строки 1027–1032

```
1029 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return DownCast([](const auto& ShapeInstance) -> FCollisionFilterData { return ShapeInstance.GetQueryData(); });
1031 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1411821"></a>

## Chaos::FPerShapeData::GetQueryData::__anondd6f98f91602

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 1030 · function

```
FCollisionFilterData Chaos::FPerShapeData::GetQueryData::__anondd6f98f91602(const auto& ShapeInstance)
```

Лямбда AST · строки 1030–1030

```
1030 Захват лямбды — []
1030 Возвращает ShapeInstance.GetQueryData()
```

<a id="sym-1411822"></a>

## Chaos::FPerShapeData::SetQueryData

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 1034 · function

```
void Chaos::FPerShapeData::SetQueryData(const FCollisionFilterData & InQueryData)
```

AST с фрагментами · строки 1034–1039

```
1036 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS DownCast([&InQueryData](auto& ShapeInstance) { ShapeInstance.SetQueryData(InQueryData); });
1038 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1411823"></a>

## Chaos::FPerShapeData::SetQueryData::__anondd6f98f91702

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 1037 · function

```
Chaos::FPerShapeData::SetQueryData::__anondd6f98f91702(auto& ShapeInstance)
```

Лямбда AST · строки 1037–1037

```
1037 Захват лямбды — [&InQueryData]
1037 Вызывает ShapeInstance.SetQueryData(InQueryData)
```

<a id="sym-1411824"></a>

## Chaos::FPerShapeData::GetSimData

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 1041 · function

```
FCollisionFilterData Chaos::FPerShapeData::GetSimData() const
```

AST с фрагментами · строки 1041–1046

```
1043 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return DownCast([](const auto& ShapeInstance) -> FCollisionFilterData { return ShapeInstance.GetSimData(); });
1045 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1411825"></a>

## Chaos::FPerShapeData::GetSimData::__anondd6f98f91802

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 1044 · function

```
FCollisionFilterData Chaos::FPerShapeData::GetSimData::__anondd6f98f91802(const auto& ShapeInstance)
```

Лямбда AST · строки 1044–1044

```
1044 Захват лямбды — []
1044 Возвращает ShapeInstance.GetSimData()
```

<a id="sym-1411826"></a>

## Chaos::FPerShapeData::SetSimData

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 1048 · function

```
void Chaos::FPerShapeData::SetSimData(const FCollisionFilterData & InSimData)
```

AST с фрагментами · строки 1048–1053

```
1050 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return DownCast([&InSimData](auto& ShapeInstance) { ShapeInstance.SetSimData(InSimData); });
1052 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1411827"></a>

## Chaos::FPerShapeData::SetSimData::__anondd6f98f91902

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 1051 · function

```
Chaos::FPerShapeData::SetSimData::__anondd6f98f91902(auto& ShapeInstance)
```

Лямбда AST · строки 1051–1051

```
1051 Захват лямбды — [&InSimData]
1051 Вызывает ShapeInstance.SetSimData(InSimData)
```

<a id="sym-1411828"></a>

## Chaos::FPerShapeData::GetGeometry

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 1055 · function

```
FImplicitObjectRef Chaos::FPerShapeData::GetGeometry() const
```

Возвращает результат Geometry.GetReference без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1055–1058

```
1057 Возвращает Geometry.GetReference()
```

<a id="sym-1411829"></a>

## Chaos::FPerShapeData::GetWorldSpaceShapeBounds

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 1060 · function

```
const TAABB<FReal,3> & Chaos::FPerShapeData::GetWorldSpaceShapeBounds() const
```

Границы Ctags · строки 1060–1063

```
1062 Возвращает WorldSpaceShapeBounds
```

<a id="sym-1411830"></a>

## Chaos::FPerShapeData::UpdateWorldSpaceState

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 1065 · function

```
void Chaos::FPerShapeData::UpdateWorldSpaceState(const FRigidTransform3 & WorldTransform)
```

AST · строки 1065–1068

```
1067 Вызывает DownCast([&WorldTransform](auto& ShapeInstance) { ShapeInstance.UpdateWorldSpaceState(WorldTransform); })
```

<a id="sym-1411831"></a>

## Chaos::FPerShapeData::UpdateWorldSpaceState::__anondd6f98f91a02

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 1067 · function

```
Chaos::FPerShapeData::UpdateWorldSpaceState::__anondd6f98f91a02(auto& ShapeInstance)
```

Лямбда AST · строки 1067–1067

```
1067 Захват лямбды — [&WorldTransform]
1067 Вызывает ShapeInstance.UpdateWorldSpaceState(WorldTransform)
```

<a id="sym-1411832"></a>

## Chaos::FPerShapeData::GetLeafGeometry

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 1070 · function

```
const FImplicitObject * Chaos::FPerShapeData::GetLeafGeometry() const
```

AST · строки 1070–1073

```
1072 Возвращает DownCast([](auto& ShapeInstance) { return ShapeInstance.GetLeafGeometry(); })
```

<a id="sym-1411833"></a>

## Chaos::FPerShapeData::GetLeafGeometry::__anondd6f98f91b02

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 1072 · function

```
Chaos::FPerShapeData::GetLeafGeometry::__anondd6f98f91b02(auto& ShapeInstance)
```

Лямбда AST · строки 1072–1072

```
1072 Захват лямбды — []
1072 Возвращает ShapeInstance.GetLeafGeometry()
```

<a id="sym-1411834"></a>

## Chaos::FPerShapeData::GetLeafRelativeTransform

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 1075 · function

```
FRigidTransform3 Chaos::FPerShapeData::GetLeafRelativeTransform() const
```

AST · строки 1075–1078

```
1077 Возвращает DownCast([](auto& ShapeInstance) { return ShapeInstance.GetLeafRelativeTransform(); })
```

<a id="sym-1411835"></a>

## Chaos::FPerShapeData::GetLeafRelativeTransform::__anondd6f98f91c02

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 1077 · function

```
Chaos::FPerShapeData::GetLeafRelativeTransform::__anondd6f98f91c02(auto& ShapeInstance)
```

Лямбда AST · строки 1077–1077

```
1077 Захват лямбды — []
1077 Возвращает ShapeInstance.GetLeafRelativeTransform()
```

<a id="sym-1411836"></a>

## Chaos::FPerShapeData::GetLeafWorldTransform

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 1080 · function

```
FRigidTransform3 Chaos::FPerShapeData::GetLeafWorldTransform(const FGeometryParticleHandle * Particle) const
```

AST · строки 1080–1083

```
1082 Возвращает DownCast([Particle](auto& ShapeInstance) { return ShapeInstance.GetLeafWorldTransform(Particle); })
```

<a id="sym-1411837"></a>

## Chaos::FPerShapeData::GetLeafWorldTransform::__anondd6f98f91d02

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 1082 · function

```
Chaos::FPerShapeData::GetLeafWorldTransform::__anondd6f98f91d02(auto& ShapeInstance)
```

Лямбда AST · строки 1082–1082

```
1082 Захват лямбды — [Particle]
1082 Возвращает ShapeInstance.GetLeafWorldTransform(Particle)
```

<a id="sym-1411838"></a>

## Chaos::FPerShapeData::UpdateLeafWorldTransform

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 1085 · function

```
void Chaos::FPerShapeData::UpdateLeafWorldTransform(FGeometryParticleHandle * Particle)
```

AST · строки 1085–1088

```
1087 Вызывает DownCast([Particle](auto& ShapeInstance) { ShapeInstance.UpdateLeafWorldTransform(Particle); })
```

<a id="sym-1411839"></a>

## Chaos::FPerShapeData::UpdateLeafWorldTransform::__anondd6f98f91e02

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 1087 · function

```
Chaos::FPerShapeData::UpdateLeafWorldTransform::__anondd6f98f91e02(auto& ShapeInstance)
```

Лямбда AST · строки 1087–1087

```
1087 Захват лямбды — [Particle]
1087 Вызывает ShapeInstance.UpdateLeafWorldTransform(Particle)
```

<a id="sym-1411840"></a>

## Chaos::FPerShapeData::NumMaterials

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 1090 · function

```
int32 Chaos::FPerShapeData::NumMaterials() const
```

AST · строки 1090–1093

```
1092 Возвращает DownCast([](const auto& ShapeInstance) { return ShapeInstance.NumMaterials(); })
```

<a id="sym-1411841"></a>

## Chaos::FPerShapeData::NumMaterials::__anondd6f98f91f02

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 1092 · function

```
Chaos::FPerShapeData::NumMaterials::__anondd6f98f91f02(const auto& ShapeInstance)
```

Лямбда AST · строки 1092–1092

```
1092 Захват лямбды — []
1092 Возвращает ShapeInstance.NumMaterials()
```

<a id="sym-1411842"></a>

## Chaos::FPerShapeData::GetMaterial

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 1095 · function

```
const FMaterialHandle & Chaos::FPerShapeData::GetMaterial(const int32 Index) const
```

Границы Ctags · строки 1095–1098

```
1097 Возвращает DownCast([Index](const auto& ShapeInstance) -> const auto& { return ShapeInstance.GetMaterial(Index); })
```

<a id="sym-1411843"></a>

## Chaos::FPerShapeData::GetMaterial::__anondd6f98f92002

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 1097 · function

```
const auto & Chaos::FPerShapeData::GetMaterial::__anondd6f98f92002(const auto& ShapeInstance)
```

Лямбда AST · строки 1097–1097

```
1097 Захват лямбды — [Index]
1097 Возвращает ShapeInstance.GetMaterial(Index)
```

<a id="sym-1411844"></a>

## Chaos::FPerShapeData::GetMaterials

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 1100 · function

```
const TArray<FMaterialHandle> & Chaos::FPerShapeData::GetMaterials() const
```

Границы Ctags · строки 1100–1103

```
1102 Возвращает DownCast([](const auto& ShapeInstance) -> const auto& { return ShapeInstance.GetMaterials(); })
```

<a id="sym-1411845"></a>

## Chaos::FPerShapeData::GetMaterials::__anondd6f98f92102

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 1102 · function

```
const auto & Chaos::FPerShapeData::GetMaterials::__anondd6f98f92102(const auto& ShapeInstance)
```

Лямбда AST · строки 1102–1102

```
1102 Захват лямбды — []
1102 Возвращает ShapeInstance.GetMaterials()
```

<a id="sym-1411846"></a>

## Chaos::FPerShapeData::GetMaterialMasks

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 1105 · function

```
const TArray<FMaterialMaskHandle> & Chaos::FPerShapeData::GetMaterialMasks() const
```

Границы Ctags · строки 1105–1108

```
1107 Возвращает DownCast([](const auto& ShapeInstance) -> const auto& { return ShapeInstance.GetMaterialMasks(); })
```

<a id="sym-1411847"></a>

## Chaos::FPerShapeData::GetMaterialMasks::__anondd6f98f92202

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 1107 · function

```
const auto & Chaos::FPerShapeData::GetMaterialMasks::__anondd6f98f92202(const auto& ShapeInstance)
```

Лямбда AST · строки 1107–1107

```
1107 Захват лямбды — []
1107 Возвращает ShapeInstance.GetMaterialMasks()
```

<a id="sym-1411848"></a>

## Chaos::FPerShapeData::GetMaterialMaskMaps

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 1110 · function

```
const TArray<uint32> & Chaos::FPerShapeData::GetMaterialMaskMaps() const
```

Границы Ctags · строки 1110–1113

```
1112 Возвращает DownCast([](const auto& ShapeInstance) -> const auto& { return ShapeInstance.GetMaterialMaskMaps(); })
```

<a id="sym-1411849"></a>

## Chaos::FPerShapeData::GetMaterialMaskMaps::__anondd6f98f92302

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 1112 · function

```
const auto & Chaos::FPerShapeData::GetMaterialMaskMaps::__anondd6f98f92302(const auto& ShapeInstance)
```

Лямбда AST · строки 1112–1112

```
1112 Захват лямбды — []
1112 Возвращает ShapeInstance.GetMaterialMaskMaps()
```

<a id="sym-1411850"></a>

## Chaos::FPerShapeData::GetMaterialMaskMapMaterials

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 1115 · function

```
const TArray<FMaterialHandle> & Chaos::FPerShapeData::GetMaterialMaskMapMaterials() const
```

Границы Ctags · строки 1115–1118

```
1117 Возвращает DownCast([](const auto& ShapeInstance) -> const auto& { return ShapeInstance.GetMaterialMaskMapMaterials(); })
```

<a id="sym-1411851"></a>

## Chaos::FPerShapeData::GetMaterialMaskMapMaterials::__anondd6f98f92402

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 1117 · function

```
const auto & Chaos::FPerShapeData::GetMaterialMaskMapMaterials::__anondd6f98f92402(const auto& ShapeInstance)
```

Лямбда AST · строки 1117–1117

```
1117 Захват лямбды — []
1117 Возвращает ShapeInstance.GetMaterialMaskMapMaterials()
```

<a id="sym-1411852"></a>

## Chaos::FPerShapeData::GetDirtyFlags

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 1120 · function

```
const FShapeDirtyFlags Chaos::FPerShapeData::GetDirtyFlags() const
```

AST · строки 1120–1123

```
1122 Возвращает DownCast([](auto& ShapeInstance) { return ShapeInstance.GetDirtyFlags(); })
```

<a id="sym-1411853"></a>

## Chaos::FPerShapeData::GetDirtyFlags::__anondd6f98f92502

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 1122 · function

```
Chaos::FPerShapeData::GetDirtyFlags::__anondd6f98f92502(auto& ShapeInstance)
```

Лямбда AST · строки 1122–1122

```
1122 Захват лямбды — []
1122 Возвращает ShapeInstance.GetDirtyFlags()
```

<a id="sym-1411854"></a>

## Chaos::FPerShapeData::SetMaterial

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 1125 · function

```
void Chaos::FPerShapeData::SetMaterial(FMaterialHandle InMaterial)
```

AST · строки 1125–1128

```
1127 Вызывает DownCast([&InMaterial](auto& ShapeInstance) { ShapeInstance.SetMaterial(InMaterial); })
```

<a id="sym-1411855"></a>

## Chaos::FPerShapeData::SetMaterial::__anondd6f98f92602

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 1127 · function

```
Chaos::FPerShapeData::SetMaterial::__anondd6f98f92602(auto& ShapeInstance)
```

Лямбда AST · строки 1127–1127

```
1127 Захват лямбды — [&InMaterial]
1127 Вызывает ShapeInstance.SetMaterial(InMaterial)
```

<a id="sym-1411856"></a>

## Chaos::FPerShapeData::SetMaterials

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 1130 · function

```
void Chaos::FPerShapeData::SetMaterials(const TArray<FMaterialHandle> & InMaterials)
```

AST · строки 1130–1133

```
1132 Вызывает DownCast([&InMaterials](auto& ShapeInstance) { ShapeInstance.SetMaterials(InMaterials); })
```

<a id="sym-1411857"></a>

## Chaos::FPerShapeData::SetMaterials::__anondd6f98f92702

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 1132 · function

```
Chaos::FPerShapeData::SetMaterials::__anondd6f98f92702(auto& ShapeInstance)
```

Лямбда AST · строки 1132–1132

```
1132 Захват лямбды — [&InMaterials]
1132 Вызывает ShapeInstance.SetMaterials(InMaterials)
```

<a id="sym-1411858"></a>

## Chaos::FPerShapeData::SetMaterials

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 1135 · function

```
void Chaos::FPerShapeData::SetMaterials(TArray<FMaterialHandle> && InMaterials)
```

AST · строки 1135–1138

```
1137 Вызывает DownCast([&InMaterials](auto& ShapeInstance) { ShapeInstance.SetMaterials(MoveTemp(InMaterials)); })
```

<a id="sym-1411859"></a>

## Chaos::FPerShapeData::SetMaterials::__anondd6f98f92802

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 1137 · function

```
Chaos::FPerShapeData::SetMaterials::__anondd6f98f92802(auto& ShapeInstance)
```

Лямбда AST · строки 1137–1137

```
1137 Захват лямбды — [&InMaterials]
1137 Вызывает ShapeInstance.SetMaterials(MoveTemp(InMaterials))
```

<a id="sym-1411860"></a>

## Chaos::FPerShapeData::SetMaterialMasks

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 1140 · function

```
void Chaos::FPerShapeData::SetMaterialMasks(const TArray<FMaterialMaskHandle> & InMaterialMasks)
```

AST · строки 1140–1143

```
1142 Вызывает DownCast([&InMaterialMasks](auto& ShapeInstance) { ShapeInstance.SetMaterialMasks(InMaterialMasks); })
```

<a id="sym-1411861"></a>

## Chaos::FPerShapeData::SetMaterialMasks::__anondd6f98f92902

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 1142 · function

```
Chaos::FPerShapeData::SetMaterialMasks::__anondd6f98f92902(auto& ShapeInstance)
```

Лямбда AST · строки 1142–1142

```
1142 Захват лямбды — [&InMaterialMasks]
1142 Вызывает ShapeInstance.SetMaterialMasks(InMaterialMasks)
```

<a id="sym-1411862"></a>

## Chaos::FPerShapeData::SetMaterialMasks

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 1145 · function

```
void Chaos::FPerShapeData::SetMaterialMasks(TArray<FMaterialMaskHandle> && InMaterialMasks)
```

AST · строки 1145–1148

```
1147 Вызывает DownCast([&InMaterialMasks](auto& ShapeInstance) { ShapeInstance.SetMaterialMasks(MoveTemp(InMaterialMasks)); })
```

<a id="sym-1411863"></a>

## Chaos::FPerShapeData::SetMaterialMasks::__anondd6f98f92a02

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 1147 · function

```
Chaos::FPerShapeData::SetMaterialMasks::__anondd6f98f92a02(auto& ShapeInstance)
```

Лямбда AST · строки 1147–1147

```
1147 Захват лямбды — [&InMaterialMasks]
1147 Вызывает ShapeInstance.SetMaterialMasks(MoveTemp(InMaterialMasks))
```

<a id="sym-1411864"></a>

## Chaos::FPerShapeData::SetMaterialMaskMaps

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 1150 · function

```
void Chaos::FPerShapeData::SetMaterialMaskMaps(const TArray<uint32> & InMaterialMaskMaps)
```

AST · строки 1150–1153

```
1152 Вызывает DownCast([&InMaterialMaskMaps](auto& ShapeInstance) { ShapeInstance.SetMaterialMaskMaps(InMaterialMaskMaps); })
```

<a id="sym-1411865"></a>

## Chaos::FPerShapeData::SetMaterialMaskMaps::__anondd6f98f92b02

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 1152 · function

```
Chaos::FPerShapeData::SetMaterialMaskMaps::__anondd6f98f92b02(auto& ShapeInstance)
```

Лямбда AST · строки 1152–1152

```
1152 Захват лямбды — [&InMaterialMaskMaps]
1152 Вызывает ShapeInstance.SetMaterialMaskMaps(InMaterialMaskMaps)
```

<a id="sym-1411866"></a>

## Chaos::FPerShapeData::SetMaterialMaskMaps

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 1155 · function

```
void Chaos::FPerShapeData::SetMaterialMaskMaps(TArray<uint32> && InMaterialMaskMaps)
```

AST · строки 1155–1158

```
1157 Вызывает DownCast([&InMaterialMaskMaps](auto& ShapeInstance) { ShapeInstance.SetMaterialMaskMaps(MoveTemp(InMaterialMaskMaps)); })
```

<a id="sym-1411867"></a>

## Chaos::FPerShapeData::SetMaterialMaskMaps::__anondd6f98f92c02

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 1157 · function

```
Chaos::FPerShapeData::SetMaterialMaskMaps::__anondd6f98f92c02(auto& ShapeInstance)
```

Лямбда AST · строки 1157–1157

```
1157 Захват лямбды — [&InMaterialMaskMaps]
1157 Вызывает ShapeInstance.SetMaterialMaskMaps(MoveTemp(InMaterialMaskMaps))
```

<a id="sym-1411868"></a>

## Chaos::FPerShapeData::SetMaterialMaskMapMaterials

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 1160 · function

```
void Chaos::FPerShapeData::SetMaterialMaskMapMaterials(const TArray<FMaterialHandle> & InMaterialMaskMapMaterials)
```

AST · строки 1160–1163

```
1162 Вызывает DownCast([&InMaterialMaskMapMaterials](auto& ShapeInstance) { ShapeInstance.SetMaterialMaskMapMaterials(InMaterialMaskMapMaterials); })
```

<a id="sym-1411869"></a>

## Chaos::FPerShapeData::SetMaterialMaskMapMaterials::__anondd6f98f92d02

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 1162 · function

```
Chaos::FPerShapeData::SetMaterialMaskMapMaterials::__anondd6f98f92d02(auto& ShapeInstance)
```

Лямбда AST · строки 1162–1162

```
1162 Захват лямбды — [&InMaterialMaskMapMaterials]
1162 Вызывает ShapeInstance.SetMaterialMaskMapMaterials(InMaterialMaskMapMaterials)
```

<a id="sym-1411870"></a>

## Chaos::FPerShapeData::SetMaterialMaskMapMaterials

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 1165 · function

```
void Chaos::FPerShapeData::SetMaterialMaskMapMaterials(TArray<FMaterialHandle> && InMaterialMaskMapMaterials)
```

AST · строки 1165–1168

```
1167 Вызывает DownCast([&InMaterialMaskMapMaterials](auto& ShapeInstance) { ShapeInstance.SetMaterialMaskMapMaterials(MoveTemp(InMaterialMaskMapMaterials)); })
```

<a id="sym-1411871"></a>

## Chaos::FPerShapeData::SetMaterialMaskMapMaterials::__anondd6f98f92e02

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 1167 · function

```
Chaos::FPerShapeData::SetMaterialMaskMapMaterials::__anondd6f98f92e02(auto& ShapeInstance)
```

Лямбда AST · строки 1167–1167

```
1167 Захват лямбды — [&InMaterialMaskMapMaterials]
1167 Вызывает ShapeInstance.SetMaterialMaskMapMaterials(MoveTemp(InMaterialMaskMapMaterials))
```

<a id="sym-1411872"></a>

## Chaos::FPerShapeData::GetQueryEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 1170 · function

```
bool Chaos::FPerShapeData::GetQueryEnabled() const
```

AST · строки 1170–1173

```
1172 Возвращает DownCast([](auto& ShapeInstance) { return ShapeInstance.GetQueryEnabled(); })
```

<a id="sym-1411873"></a>

## Chaos::FPerShapeData::GetQueryEnabled::__anondd6f98f92f02

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 1172 · function

```
Chaos::FPerShapeData::GetQueryEnabled::__anondd6f98f92f02(auto& ShapeInstance)
```

Лямбда AST · строки 1172–1172

```
1172 Захват лямбды — []
1172 Возвращает ShapeInstance.GetQueryEnabled()
```

<a id="sym-1411874"></a>

## Chaos::FPerShapeData::SetQueryEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 1175 · function

```
void Chaos::FPerShapeData::SetQueryEnabled(const bool bEnable)
```

AST · строки 1175–1178

```
1177 Вызывает DownCast([bEnable](auto& ShapeInstance) { ShapeInstance.SetQueryEnabled(bEnable); })
```

<a id="sym-1411875"></a>

## Chaos::FPerShapeData::SetQueryEnabled::__anondd6f98f93002

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 1177 · function

```
Chaos::FPerShapeData::SetQueryEnabled::__anondd6f98f93002(auto& ShapeInstance)
```

Лямбда AST · строки 1177–1177

```
1177 Захват лямбды — [bEnable]
1177 Вызывает ShapeInstance.SetQueryEnabled(bEnable)
```

<a id="sym-1411876"></a>

## Chaos::FPerShapeData::GetSimEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 1180 · function

```
bool Chaos::FPerShapeData::GetSimEnabled() const
```

AST · строки 1180–1183

```
1182 Возвращает DownCast([](auto& ShapeInstance) { return ShapeInstance.GetSimEnabled(); })
```

<a id="sym-1411877"></a>

## Chaos::FPerShapeData::GetSimEnabled::__anondd6f98f93102

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 1182 · function

```
Chaos::FPerShapeData::GetSimEnabled::__anondd6f98f93102(auto& ShapeInstance)
```

Лямбда AST · строки 1182–1182

```
1182 Захват лямбды — []
1182 Возвращает ShapeInstance.GetSimEnabled()
```

<a id="sym-1411878"></a>

## Chaos::FPerShapeData::SetSimEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 1185 · function

```
void Chaos::FPerShapeData::SetSimEnabled(const bool bEnable)
```

AST · строки 1185–1188

```
1187 Вызывает DownCast([bEnable](auto& ShapeInstance) { ShapeInstance.SetSimEnabled(bEnable); })
```

<a id="sym-1411879"></a>

## Chaos::FPerShapeData::SetSimEnabled::__anondd6f98f93202

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 1187 · function

```
Chaos::FPerShapeData::SetSimEnabled::__anondd6f98f93202(auto& ShapeInstance)
```

Лямбда AST · строки 1187–1187

```
1187 Захват лямбды — [bEnable]
1187 Вызывает ShapeInstance.SetSimEnabled(bEnable)
```

<a id="sym-1411880"></a>

## Chaos::FPerShapeData::GetIsProbe

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 1190 · function

```
bool Chaos::FPerShapeData::GetIsProbe() const
```

AST · строки 1190–1193

```
1192 Возвращает DownCast([](auto& ShapeInstance) { return ShapeInstance.GetIsProbe(); })
```

<a id="sym-1411881"></a>

## Chaos::FPerShapeData::GetIsProbe::__anondd6f98f93302

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 1192 · function

```
Chaos::FPerShapeData::GetIsProbe::__anondd6f98f93302(auto& ShapeInstance)
```

Лямбда AST · строки 1192–1192

```
1192 Захват лямбды — []
1192 Возвращает ShapeInstance.GetIsProbe()
```

<a id="sym-1411882"></a>

## Chaos::FPerShapeData::SetIsProbe

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 1195 · function

```
void Chaos::FPerShapeData::SetIsProbe(const bool bIsProbe)
```

AST · строки 1195–1198

```
1197 Вызывает DownCast([bIsProbe](auto& ShapeInstance) { ShapeInstance.SetIsProbe(bIsProbe); })
```

<a id="sym-1411883"></a>

## Chaos::FPerShapeData::SetIsProbe::__anondd6f98f93402

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 1197 · function

```
Chaos::FPerShapeData::SetIsProbe::__anondd6f98f93402(auto& ShapeInstance)
```

Лямбда AST · строки 1197–1197

```
1197 Захват лямбды — [bIsProbe]
1197 Вызывает ShapeInstance.SetIsProbe(bIsProbe)
```

<a id="sym-1411884"></a>

## Chaos::FPerShapeData::GetCollisionTraceType

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 1200 · function

```
EChaosCollisionTraceFlag Chaos::FPerShapeData::GetCollisionTraceType() const
```

AST · строки 1200–1203

```
1202 Возвращает DownCast([](auto& ShapeInstance) { return ShapeInstance.GetCollisionTraceType(); })
```

<a id="sym-1411885"></a>

## Chaos::FPerShapeData::GetCollisionTraceType::__anondd6f98f93502

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 1202 · function

```
Chaos::FPerShapeData::GetCollisionTraceType::__anondd6f98f93502(auto& ShapeInstance)
```

Лямбда AST · строки 1202–1202

```
1202 Захват лямбды — []
1202 Возвращает ShapeInstance.GetCollisionTraceType()
```

<a id="sym-1411886"></a>

## Chaos::FPerShapeData::SetCollisionTraceType

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 1205 · function

```
void Chaos::FPerShapeData::SetCollisionTraceType(const EChaosCollisionTraceFlag InTraceFlag)
```

AST · строки 1205–1208

```
1207 Вызывает DownCast([InTraceFlag](auto& ShapeInstance) { ShapeInstance.SetCollisionTraceType(InTraceFlag); })
```

<a id="sym-1411887"></a>

## Chaos::FPerShapeData::SetCollisionTraceType::__anondd6f98f93602

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 1207 · function

```
Chaos::FPerShapeData::SetCollisionTraceType::__anondd6f98f93602(auto& ShapeInstance)
```

Лямбда AST · строки 1207–1207

```
1207 Захват лямбды — [InTraceFlag]
1207 Вызывает ShapeInstance.SetCollisionTraceType(InTraceFlag)
```

<a id="sym-1411888"></a>

## Chaos::FPerShapeData::GetCollisionData

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 1210 · function

```
const FCollisionData & Chaos::FPerShapeData::GetCollisionData() const
```

Границы Ctags · строки 1210–1213

```
1212 Возвращает DownCast([](const auto& ShapeInstance) -> const auto& { return ShapeInstance.GetCollisionData(); })
```

<a id="sym-1411889"></a>

## Chaos::FPerShapeData::GetCollisionData::__anondd6f98f93702

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 1212 · function

```
const auto & Chaos::FPerShapeData::GetCollisionData::__anondd6f98f93702(const auto& ShapeInstance)
```

Лямбда AST · строки 1212–1212

```
1212 Захват лямбды — []
1212 Возвращает ShapeInstance.GetCollisionData()
```

<a id="sym-1411890"></a>

## Chaos::FPerShapeData::SetCollisionData

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 1215 · function

```
void Chaos::FPerShapeData::SetCollisionData(const FCollisionData & Data)
```

AST · строки 1215–1218

```
1217 Вызывает DownCast([&Data](auto& ShapeInstance) { ShapeInstance.SetCollisionData(Data); })
```

<a id="sym-1411891"></a>

## Chaos::FPerShapeData::SetCollisionData::__anondd6f98f93802

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 1217 · function

```
Chaos::FPerShapeData::SetCollisionData::__anondd6f98f93802(auto& ShapeInstance)
```

Лямбда AST · строки 1217–1217

```
1217 Захват лямбды — [&Data]
1217 Вызывает ShapeInstance.SetCollisionData(Data)
```

<a id="sym-1411892"></a>

## Chaos::FPerShapeData::GetMaterialData

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 1220 · function

```
const FMaterialData & Chaos::FPerShapeData::GetMaterialData() const
```

Границы Ctags · строки 1220–1223

```
1222 Возвращает DownCast([](auto& ShapeInstance) -> const auto& { return ShapeInstance.GetMaterialData(); })
```

<a id="sym-1411893"></a>

## Chaos::FPerShapeData::GetMaterialData::__anondd6f98f93902

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 1222 · function

```
const auto & Chaos::FPerShapeData::GetMaterialData::__anondd6f98f93902(auto& ShapeInstance)
```

Лямбда AST · строки 1222–1222

```
1222 Захват лямбды — []
1222 Возвращает ShapeInstance.GetMaterialData()
```

<a id="sym-1411894"></a>

## Chaos::FPerShapeData::SetMaterialData

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 1225 · function

```
void Chaos::FPerShapeData::SetMaterialData(const FMaterialData & Data)
```

AST · строки 1225–1228

```
1227 Вызывает DownCast([&Data](auto& ShapeInstance) { ShapeInstance.SetMaterialData(Data); })
```

<a id="sym-1411895"></a>

## Chaos::FPerShapeData::SetMaterialData::__anondd6f98f93a02

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 1227 · function

```
Chaos::FPerShapeData::SetMaterialData::__anondd6f98f93a02(auto& ShapeInstance)
```

Лямбда AST · строки 1227–1227

```
1227 Захват лямбды — [&Data]
1227 Вызывает ShapeInstance.SetMaterialData(Data)
```

<a id="sym-1411896"></a>

## Chaos::FPerShapeData::SyncRemoteData

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 1230 · function

```
void Chaos::FPerShapeData::SyncRemoteData(FDirtyPropertiesManager & Manager,int32 ShapeDataIdx,FShapeDirtyData & RemoteData)
```

AST · строки 1230–1233

```
1232 Вызывает DownCast([&Manager, ShapeDataIdx, &RemoteData](auto& ShapeInstance) { ShapeInstance.SyncRemoteData(Manager, ShapeDataIdx, RemoteData); })
```

<a id="sym-1411897"></a>

## Chaos::FPerShapeData::SyncRemoteData::__anondd6f98f93b02

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 1232 · function

```
Chaos::FPerShapeData::SyncRemoteData::__anondd6f98f93b02(auto& ShapeInstance)
```

Лямбда AST · строки 1232–1232

```
1232 Захват лямбды — [&Manager, ShapeDataIdx, &RemoteData]
1232 Вызывает ShapeInstance.SyncRemoteData(Manager, ShapeDataIdx, RemoteData)
```

<a id="sym-1411898"></a>

## Chaos::FPerShapeData::SetProxy

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 1235 · function

```
void Chaos::FPerShapeData::SetProxy(IPhysicsProxyBase * InProxy)
```

AST · строки 1235–1238

```
1237 Вызывает DownCast([InProxy](auto& ShapeInstance) { ShapeInstance.SetProxy(InProxy); })
```

<a id="sym-1411899"></a>

## Chaos::FPerShapeData::SetProxy::__anondd6f98f93c02

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 1237 · function

```
Chaos::FPerShapeData::SetProxy::__anondd6f98f93c02(auto& ShapeInstance)
```

Лямбда AST · строки 1237–1237

```
1237 Захват лямбды — [InProxy]
1237 Вызывает ShapeInstance.SetProxy(InProxy)
```

<a id="sym-1411900"></a>

## Chaos::FPerShapeData::GetShapeIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 1240 · function

```
int32 Chaos::FPerShapeData::GetShapeIndex() const
```

AST · строки 1240–1243

```
1242 Возвращает ShapeIdx
```

<a id="sym-1411901"></a>

## Chaos::FPerShapeData::ModifyShapeIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 1245 · function

```
void Chaos::FPerShapeData::ModifyShapeIndex(int32 NewShapeIndex)
```

Выполняет присваивание ShapeIdx из NewShapeIndex. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1245–1248

```
1247 Записывает в ShapeIdx значение NewShapeIndex
```

<a id="sym-1411902"></a>

## Chaos::FPerShapeData::ModifySimData

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 1251 · function

```
void Chaos::FPerShapeData::ModifySimData(const Lambda & LambdaFunc)
```

AST с фрагментами · строки 1251–1256

```
1253 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS DownCast([&LambdaFunc](auto& ShapeInstance) { ShapeInstance.ModifySimData(LambdaFunc); });
1255 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1411903"></a>

## Chaos::FPerShapeData::ModifySimData::__anondd6f98f93d02

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 1254 · function

```
Chaos::FPerShapeData::ModifySimData::__anondd6f98f93d02(auto& ShapeInstance)
```

Лямбда AST · строки 1254–1254

```
1254 Захват лямбды — [&LambdaFunc]
1254 Вызывает ShapeInstance.ModifySimData(LambdaFunc)
```

<a id="sym-1411904"></a>

## Chaos::FPerShapeData::ModifyMaterials

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 1259 · function

```
void Chaos::FPerShapeData::ModifyMaterials(const Lambda & LambdaFunc)
```

AST · строки 1259–1262

```
1261 Вызывает DownCast([&LambdaFunc](auto& ShapeInstance) { ShapeInstance.ModifyMaterials(LambdaFunc); })
```

<a id="sym-1411905"></a>

## Chaos::FPerShapeData::ModifyMaterials::__anondd6f98f93e02

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 1261 · function

```
Chaos::FPerShapeData::ModifyMaterials::__anondd6f98f93e02(auto& ShapeInstance)
```

Лямбда AST · строки 1261–1261

```
1261 Захват лямбды — [&LambdaFunc]
1261 Вызывает ShapeInstance.ModifyMaterials(LambdaFunc)
```

<a id="sym-1411906"></a>

## Chaos::FPerShapeData::ModifyMaterialMasks

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 1265 · function

```
void Chaos::FPerShapeData::ModifyMaterialMasks(const Lambda & LambdaFunc)
```

AST · строки 1265–1268

```
1267 Вызывает DownCast([&LambdaFunc](auto& ShapeInstance) { ShapeInstance.ModifyMaterialMasks(LambdaFunc); })
```

<a id="sym-1411907"></a>

## Chaos::FPerShapeData::ModifyMaterialMasks::__anondd6f98f93f02

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 1267 · function

```
Chaos::FPerShapeData::ModifyMaterialMasks::__anondd6f98f93f02(auto& ShapeInstance)
```

Лямбда AST · строки 1267–1267

```
1267 Захват лямбды — [&LambdaFunc]
1267 Вызывает ShapeInstance.ModifyMaterialMasks(LambdaFunc)
```

<a id="sym-1411908"></a>

## Chaos::FPerShapeData::ModifyMaterialMaskMaps

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 1271 · function

```
void Chaos::FPerShapeData::ModifyMaterialMaskMaps(const Lambda & LambdaFunc)
```

AST · строки 1271–1274

```
1273 Вызывает DownCast([&LambdaFunc](auto& ShapeInstance) { ShapeInstance.ModifyMaterialMaskMaps(LambdaFunc); })
```

<a id="sym-1411909"></a>

## Chaos::FPerShapeData::ModifyMaterialMaskMaps::__anondd6f98f94002

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 1273 · function

```
Chaos::FPerShapeData::ModifyMaterialMaskMaps::__anondd6f98f94002(auto& ShapeInstance)
```

Лямбда AST · строки 1273–1273

```
1273 Захват лямбды — [&LambdaFunc]
1273 Вызывает ShapeInstance.ModifyMaterialMaskMaps(LambdaFunc)
```

<a id="sym-1411910"></a>

## Chaos::FPerShapeData::ModifyMaterialMaskMapMaterials

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 1277 · function

```
void Chaos::FPerShapeData::ModifyMaterialMaskMapMaterials(const Lambda & LambdaFunc)
```

AST · строки 1277–1280

```
1279 Вызывает DownCast([&LambdaFunc](auto& ShapeInstance) { ShapeInstance.ModifyMaterialMaskMapMaterials(LambdaFunc); })
```

<a id="sym-1411911"></a>

## Chaos::FPerShapeData::ModifyMaterialMaskMapMaterials::__anondd6f98f94102

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 1279 · function

```
Chaos::FPerShapeData::ModifyMaterialMaskMapMaterials::__anondd6f98f94102(auto& ShapeInstance)
```

Лямбда AST · строки 1279–1279

```
1279 Захват лямбды — [&LambdaFunc]
1279 Вызывает ShapeInstance.ModifyMaterialMaskMapMaterials(LambdaFunc)
```

<a id="sym-1411912"></a>

## Chaos::operator <<

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 1292 · function

```
FChaosArchive & Chaos::operator <<(FChaosArchive & Ar,FPerShapeData & Shape)
```

Границы Ctags · строки 1292–1296

```
1294 Вызывает Shape.Serialize(Ar)
1295 Возвращает Ar
```

<a id="sym-1411913"></a>

## Chaos::UpdateShapesArrayFromGeometry

Source/Runtime/Experimental/Chaos/Public/Chaos/ShapeInstance.h, строка 1299 · prototype

```
void Chaos::UpdateShapesArrayFromGeometry(FShapesArray & ShapesArray,TSerializablePtr<FImplicitObject> Geometry,const FRigidTransform3 & ActorTM,IPhysicsProxyBase * Proxy)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398425)

<a id="sym-1411914"></a>

## Chaos::FSimCallbackOutput::FSimCallbackOutput

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackInput.h, строка 19 · function

```
Chaos::FSimCallbackOutput::FSimCallbackOutput()
```

AST · строки 19–22

```
20 Инициализирует — : InternalTime(-1)
21 Пустое тело функции.
```

<a id="sym-1411915"></a>

## Chaos::FSimCallbackOutput::~FSimCallbackOutput

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackInput.h, строка 30 · prototype

```
Chaos::FSimCallbackOutput::~FSimCallbackOutput()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1411916"></a>

## Chaos::FSimCallbackInput::FSimCallbackInput

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackInput.h, строка 35 · function

```
Chaos::FSimCallbackInput::FSimCallbackInput()
```

AST · строки 35–38

```
36 Инициализирует — : NumSteps(0)
37 Пустое тело функции.
```

<a id="sym-1411917"></a>

## Chaos::FSimCallbackInput::SetNumSteps_External

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackInput.h, строка 41 · function

```
void Chaos::FSimCallbackInput::SetNumSteps_External(int32 InNumSteps)
```

Выполняет присваивание NumSteps из InNumSteps. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 41–44

```
43 Записывает в NumSteps значение InNumSteps
```

<a id="sym-1411918"></a>

## Chaos::FSimCallbackInput::NetSendInputCmd

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackInput.h, строка 46 · function

```
bool Chaos::FSimCallbackInput::NetSendInputCmd(FNetBitWriter & Ar)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 46–46

```
46 Возвращает false
```

<a id="sym-1411919"></a>

## Chaos::FSimCallbackInput::NetRecvInputCmd

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackInput.h, строка 47 · function

```
bool Chaos::FSimCallbackInput::NetRecvInputCmd(APlayerController * PC,FNetBitReader & Ar)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 47–47

```
47 Возвращает false
```

<a id="sym-1411920"></a>

## Chaos::FSimCallbackInput::~FSimCallbackInput

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackInput.h, строка 51 · prototype

```
Chaos::FSimCallbackInput::~FSimCallbackInput()
```

Явное объявление · строки 51–51

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1411921"></a>

## Chaos::FSimCallbackInput::Release_Internal

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackInput.h, строка 56 · prototype

```
void Chaos::FSimCallbackInput::Release_Internal(ISimCallbackObject & CallbackObj)
```

[Разбор связанной реализации](symbols-1413.md#sym-1412033)

<a id="sym-1411922"></a>

## Chaos::FSimCallbackNoInput::Reset

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackInput.h, строка 63 · function

```
void Chaos::FSimCallbackNoInput::Reset()
```

AST · строки 63–63

```
63 Пустое тело функции.
```

<a id="sym-1411923"></a>

## Chaos::FSimCallbackNoOutput::Reset

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackInput.h, строка 68 · function

```
void Chaos::FSimCallbackNoOutput::Reset()
```

AST · строки 68–68

```
68 Пустое тело функции.
```

<a id="sym-1411924"></a>

## Chaos::FSimCallbackOutputHandle::FSimCallbackOutputHandle

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackInput.h, строка 76 · function

```
Chaos::FSimCallbackOutputHandle::FSimCallbackOutputHandle()
```

AST · строки 76–80

```
77 Инициализирует — : SimCallbackOutput(nullptr) , SimCallbackObject(nullptr)
79 Пустое тело функции.
```

<a id="sym-1411925"></a>

## Chaos::FSimCallbackOutputHandle::FSimCallbackOutputHandle

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackInput.h, строка 82 · function

```
Chaos::FSimCallbackOutputHandle::FSimCallbackOutputHandle(FSimCallbackOutput * Output,ISimCallbackObject * InCallbackObject)
```

AST · строки 82–87

```
83 Инициализирует — : SimCallbackOutput(Output) , SimCallbackObject(InCallbackObject)
86 Вызывает ensure(Output == nullptr || InCallbackObject != nullptr)
```

<a id="sym-1411926"></a>

## Chaos::FSimCallbackOutputHandle::FSimCallbackOutputHandle

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackInput.h, строка 88 · prototype

```
Chaos::FSimCallbackOutputHandle::FSimCallbackOutputHandle(const FSimCallbackOutputHandle & Other)
```

Явное объявление · строки 88–88

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1411927"></a>

## Chaos::FSimCallbackOutputHandle::operator =

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackInput.h, строка 89 · prototype

```
FSimCallbackOutputHandle & Chaos::FSimCallbackOutputHandle::operator =(const FSimCallbackOutputHandle & Other)
```

Явное объявление · строки 89–89

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1411928"></a>

## Chaos::FSimCallbackOutputHandle::operator =

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackInput.h, строка 91 · function

```
FSimCallbackOutputHandle & Chaos::FSimCallbackOutputHandle::operator =(FSimCallbackOutputHandle && Other)
```

Границы Ctags · строки 91–104

```
93 Если (&Other != this)
95   Вызывает Free_External()
96   Записывает в SimCallbackOutput значение Other.SimCallbackOutput
97   Записывает в Other.SimCallbackOutput значение nullptr
99   Записывает в SimCallbackObject значение Other.SimCallbackObject
100   Записывает в Other.SimCallbackObject значение nullptr
103 Возвращает *this
```

<a id="sym-1411929"></a>

## Chaos::FSimCallbackOutputHandle::FSimCallbackOutputHandle

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackInput.h, строка 105 · function

```
Chaos::FSimCallbackOutputHandle::FSimCallbackOutputHandle(FSimCallbackOutputHandle && Other)
```

AST · строки 105–111

```
106 Инициализирует — : SimCallbackOutput(Other.SimCallbackOutput) , SimCallbackObject(Other.SimCallbackObject)
109 Записывает в Other.SimCallbackOutput значение nullptr
110 Записывает в Other.SimCallbackObject значение nullptr
```

<a id="sym-1411930"></a>

## Chaos::FSimCallbackOutputHandle::~FSimCallbackOutputHandle

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackInput.h, строка 113 · function

```
Chaos::FSimCallbackOutputHandle::~FSimCallbackOutputHandle()
```

Передаёт управление Free_External без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 113–116

```
115 Вызывает Free_External()
```

<a id="sym-1411931"></a>

## Chaos::FSimCallbackOutputHandle::operator bool

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackInput.h, строка 118 · function

```
Chaos::FSimCallbackOutputHandle::operator bool() const
```

Результат определяет оператор != для левого операнда SimCallbackOutput и правого операнда nullptr.

Границы Ctags · строки 118–118

```
118 Возвращает SimCallbackOutput != nullptr
```

<a id="sym-1411932"></a>

## Chaos::FSimCallbackOutputHandle::Get

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackInput.h, строка 120 · function

```
FSimCallbackOutput * Chaos::FSimCallbackOutputHandle::Get()
```

AST · строки 120–120

```
120 Возвращает SimCallbackOutput
```

<a id="sym-1411933"></a>

## Chaos::FSimCallbackOutputHandle::Get

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackInput.h, строка 121 · function

```
const FSimCallbackOutput * Chaos::FSimCallbackOutputHandle::Get() const
```

AST · строки 121–121

```
121 Возвращает SimCallbackOutput
```

<a id="sym-1411934"></a>

## Chaos::FSimCallbackOutputHandle::operator ->

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackInput.h, строка 123 · function

```
FSimCallbackOutput * Chaos::FSimCallbackOutputHandle::operator ->()
```

AST · строки 123–123

```
123 Возвращает SimCallbackOutput
```

<a id="sym-1411935"></a>

## Chaos::FSimCallbackOutputHandle::operator ->

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackInput.h, строка 124 · function

```
const FSimCallbackOutput * Chaos::FSimCallbackOutputHandle::operator ->() const
```

AST · строки 124–124

```
124 Возвращает SimCallbackOutput
```

<a id="sym-1411936"></a>

## Chaos::FSimCallbackOutputHandle::operator *

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackInput.h, строка 126 · function

```
FSimCallbackOutput & Chaos::FSimCallbackOutputHandle::operator *()
```

Границы Ctags · строки 126–126

```
126 Возвращает *SimCallbackOutput
```

<a id="sym-1411937"></a>

## Chaos::FSimCallbackOutputHandle::operator *

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackInput.h, строка 127 · function

```
const FSimCallbackOutput & Chaos::FSimCallbackOutputHandle::operator *() const
```

Границы Ctags · строки 127–127

```
127 Возвращает *SimCallbackOutput
```

<a id="sym-1411938"></a>

## Chaos::FSimCallbackOutputHandle::Free_External

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackInput.h, строка 130 · prototype

```
void Chaos::FSimCallbackOutputHandle::Free_External()
```

[Разбор связанной реализации](symbols-1413.md#sym-1412034)

<a id="sym-1411939"></a>

## Chaos::TSimCallbackOutputHandle::TSimCallbackOutputHandle

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackInput.h, строка 144 · function

```
Chaos::TSimCallbackOutputHandle::TSimCallbackOutputHandle()
```

AST · строки 144–144

```
144 Инициализирует — : FSimCallbackOutputHandle()
144 Пустое тело функции.
```

<a id="sym-1411940"></a>

## Chaos::TSimCallbackOutputHandle::TSimCallbackOutputHandle

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackInput.h, строка 146 · function

```
Chaos::TSimCallbackOutputHandle::TSimCallbackOutputHandle(T * Output,ISimCallbackObject * CallbackObject)
```

AST · строки 146–149

```
147 Инициализирует — : FSimCallbackOutputHandle(Output, CallbackObject)
148 Пустое тело функции.
```

<a id="sym-1411941"></a>

## Chaos::TSimCallbackOutputHandle::Get

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackInput.h, строка 151 · function

```
T * Chaos::TSimCallbackOutputHandle::Get()
```

AST · строки 151–151

```
151 Возвращает static_cast<T*>(FSimCallbackOutputHandle::Get())
```

<a id="sym-1411942"></a>

## Chaos::TSimCallbackOutputHandle::Get

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackInput.h, строка 152 · function

```
const T * Chaos::TSimCallbackOutputHandle::Get() const
```

AST · строки 152–152

```
152 Возвращает static_cast<const T*>(FSimCallbackOutputHandle::Get())
```

<a id="sym-1411943"></a>

## Chaos::TSimCallbackOutputHandle::operator ->

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackInput.h, строка 154 · function

```
T * Chaos::TSimCallbackOutputHandle::operator ->()
```

AST · строки 154–154

```
154 Возвращает static_cast<T*>(FSimCallbackOutputHandle::Get())
```

<a id="sym-1411944"></a>

## Chaos::TSimCallbackOutputHandle::operator ->

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackInput.h, строка 155 · function

```
const T * Chaos::TSimCallbackOutputHandle::operator ->() const
```

AST · строки 155–155

```
155 Возвращает static_cast<const T*>(FSimCallbackOutputHandle::Get())
```

<a id="sym-1411945"></a>

## Chaos::TSimCallbackOutputHandle::operator *

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackInput.h, строка 157 · function

```
T & Chaos::TSimCallbackOutputHandle::operator *()
```

Границы Ctags · строки 157–157

```
157 Возвращает static_cast<T&>(FSimCallbackOutputHandle::operator*())
```

<a id="sym-1411946"></a>

## Chaos::TSimCallbackOutputHandle::operator *

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackInput.h, строка 158 · function

```
const T & Chaos::TSimCallbackOutputHandle::operator *() const
```

Границы Ctags · строки 158–158

```
158 Возвращает static_cast<const T&>(FSimCallbackOutputHandle::operator*())
```

<a id="sym-1411947"></a>

## Chaos::Utilities::GetSolverPhysicsResultsTime

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackObject.h, строка 29 · prototype

```
FReal Chaos::Utilities::GetSolverPhysicsResultsTime(const FPhysicsSolverBase *)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398888)

<a id="sym-1411948"></a>

## Chaos::ISimCallbackObject::~ISimCallbackObject

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackObject.h, строка 75 · prototype

```
Chaos::ISimCallbackObject::~ISimCallbackObject()
```

Явное объявление · строки 75–75

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1411949"></a>

## Chaos::ISimCallbackObject::ISimCallbackObject

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackObject.h, строка 76 · prototype

```
Chaos::ISimCallbackObject::ISimCallbackObject(const ISimCallbackObject &)
```

Явное объявление · строки 76–76

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1411950"></a>

## Chaos::ISimCallbackObject::GetSimTime_Internal

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackObject.h, строка 79 · function

```
FReal Chaos::ISimCallbackObject::GetSimTime_Internal() const
```

AST · строки 79–79

```
79 Возвращает SimTime_Internal
```

<a id="sym-1411951"></a>

## Chaos::ISimCallbackObject::GetDeltaTime_Internal

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackObject.h, строка 82 · function

```
FReal Chaos::ISimCallbackObject::GetDeltaTime_Internal() const
```

AST · строки 82–82

```
82 Возвращает DeltaTime_Internal
```

<a id="sym-1411952"></a>

## Chaos::ISimCallbackObject::IsFAsyncObjectManagerCallback

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackObject.h, строка 84 · function

```
bool Chaos::ISimCallbackObject::IsFAsyncObjectManagerCallback() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 84–84

```
84 Возвращает false
```

<a id="sym-1411953"></a>

## Chaos::ISimCallbackObject::InjectInputs_External

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackObject.h, строка 86 · function

```
void Chaos::ISimCallbackObject::InjectInputs_External(int32 PhysicsStep,int32 NumSteps)
```

Передаёт управление OnInjectInputs_External с аргументами PhysicsStep, NumSteps. Сам вызов записан как отдельная инструкция.

AST · строки 86–89

```
88 Вызывает OnInjectInputs_External(PhysicsStep, NumSteps)
```

<a id="sym-1411954"></a>

## Chaos::ISimCallbackObject::ProcessInputs_External

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackObject.h, строка 91 · function

```
void Chaos::ISimCallbackObject::ProcessInputs_External(int32 PhysicsStep)
```

Передаёт управление OnProcessInputs_External с аргументами PhysicsStep. Сам вызов записан как отдельная инструкция.

AST · строки 91–94

```
93 Вызывает OnProcessInputs_External(PhysicsStep)
```

<a id="sym-1411955"></a>

## Chaos::ISimCallbackObject::PostInitialize_Internal

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackObject.h, строка 96 · function

```
void Chaos::ISimCallbackObject::PostInitialize_Internal()
```

Передаёт управление OnPostInitialize_Internal без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 96–99

```
98 Вызывает OnPostInitialize_Internal()
```

<a id="sym-1411956"></a>

## Chaos::ISimCallbackObject::PostInitialize_External

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackObject.h, строка 101 · function

```
void Chaos::ISimCallbackObject::PostInitialize_External()
```

Передаёт управление OnPostInitialize_External без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 101–104

```
103 Вызывает OnPostInitialize_External()
```

<a id="sym-1411957"></a>

## Chaos::ISimCallbackObject::PreShutdown_External

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackObject.h, строка 106 · function

```
void Chaos::ISimCallbackObject::PreShutdown_External()
```

Передаёт управление OnPreShutdown_External без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 106–109

```
108 Вызывает OnPreShutdown_External()
```

<a id="sym-1411958"></a>

## Chaos::ISimCallbackObject::ProcessInputs_Internal

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackObject.h, строка 111 · function

```
void Chaos::ISimCallbackObject::ProcessInputs_Internal(int32 PhysicsStep)
```

Передаёт управление OnProcessInputs_Internal с аргументами PhysicsStep. Сам вызов записан как отдельная инструкция.

AST · строки 111–114

```
113 Вызывает OnProcessInputs_Internal(PhysicsStep)
```

<a id="sym-1411959"></a>

## Chaos::ISimCallbackObject::PreSimulate_Internal

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackObject.h, строка 116 · function

```
void Chaos::ISimCallbackObject::PreSimulate_Internal()
```

Передаёт управление OnPreSimulate_Internal без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 116–119

```
118 Вызывает OnPreSimulate_Internal()
```

<a id="sym-1411960"></a>

## Chaos::ISimCallbackObject::PreIntegrate_Internal

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackObject.h, строка 121 · function

```
void Chaos::ISimCallbackObject::PreIntegrate_Internal()
```

Передаёт управление OnPreIntegrate_Internal без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 121–124

```
123 Вызывает OnPreIntegrate_Internal()
```

<a id="sym-1411961"></a>

## Chaos::ISimCallbackObject::PostIntegrate_Internal

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackObject.h, строка 126 · function

```
void Chaos::ISimCallbackObject::PostIntegrate_Internal()
```

Передаёт управление OnPostIntegrate_Internal без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 126–129

```
128 Вызывает OnPostIntegrate_Internal()
```

<a id="sym-1411962"></a>

## Chaos::ISimCallbackObject::MidPhaseModification_Internal

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackObject.h, строка 131 · function

```
void Chaos::ISimCallbackObject::MidPhaseModification_Internal(FMidPhaseModifierAccessor & Modifier)
```

Передаёт управление OnMidPhaseModification_Internal с аргументами Modifier. Сам вызов записан как отдельная инструкция.

AST · строки 131–134

```
133 Вызывает OnMidPhaseModification_Internal(Modifier)
```

<a id="sym-1411963"></a>

## Chaos::ISimCallbackObject::CCDModification_Internal

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackObject.h, строка 136 · function

```
void Chaos::ISimCallbackObject::CCDModification_Internal(FCCDModifierAccessor & Modifier)
```

Передаёт управление OnCCDModification_Internal с аргументами Modifier. Сам вызов записан как отдельная инструкция.

AST · строки 136–139

```
138 Вызывает OnCCDModification_Internal(Modifier)
```

<a id="sym-1411964"></a>

## Chaos::ISimCallbackObject::StrainModification_Internal

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackObject.h, строка 141 · function

```
void Chaos::ISimCallbackObject::StrainModification_Internal(FStrainModifierAccessor & Modifier)
```

Передаёт управление OnStrainModification_Internal с аргументами Modifier. Сам вызов записан как отдельная инструкция.

AST · строки 141–144

```
143 Вызывает OnStrainModification_Internal(Modifier)
```

<a id="sym-1411965"></a>

## Chaos::ISimCallbackObject::ContactModification_Internal

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackObject.h, строка 146 · function

```
void Chaos::ISimCallbackObject::ContactModification_Internal(FCollisionContactModifier & Modifier)
```

Передаёт управление OnContactModification_Internal с аргументами Modifier. Сам вызов записан как отдельная инструкция.

AST · строки 146–149

```
148 Вызывает OnContactModification_Internal(Modifier)
```

<a id="sym-1411966"></a>

## Chaos::ISimCallbackObject::PreSolve_Internal

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackObject.h, строка 151 · function

```
void Chaos::ISimCallbackObject::PreSolve_Internal()
```

Передаёт управление OnPreSolve_Internal без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 151–154

```
153 Вызывает OnPreSolve_Internal()
```

<a id="sym-1411967"></a>

## Chaos::ISimCallbackObject::PostSolve_Internal

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackObject.h, строка 156 · function

```
void Chaos::ISimCallbackObject::PostSolve_Internal()
```

Передаёт управление OnPostSolve_Internal без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 156–159

```
158 Вызывает OnPostSolve_Internal()
```

<a id="sym-1411968"></a>

## Chaos::ISimCallbackObject::FinalizeOutputData_Internal

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackObject.h, строка 161 · function

```
void Chaos::ISimCallbackObject::FinalizeOutputData_Internal()
```

AST · строки 161–168

```
163 Если (CurrentOutput_Internal)
165   Вызывает OnFinalizeOutputData_Internal(CurrentOutput_Internal)
166   Записывает в CurrentOutput_Internal значение nullptr
```

<a id="sym-1411969"></a>

## Chaos::ISimCallbackObject::FreeOutputData_External

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackObject.h, строка 174 · prototype

```
void Chaos::ISimCallbackObject::FreeOutputData_External(FSimCallbackOutput * Output)
```

Явное объявление · строки 174–174

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1411970"></a>

## Chaos::ISimCallbackObject::FreeInputData_Internal

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackObject.h, строка 180 · prototype

```
void Chaos::ISimCallbackObject::FreeInputData_Internal(FSimCallbackInput * Input)
```

Явное объявление · строки 180–180

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1411971"></a>

## Chaos::ISimCallbackObject::GetStatId

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackObject.h, строка 186 · function

```
TStatId Chaos::ISimCallbackObject::GetStatId() const
```

AST · строки 186–190

```
188 Объявляет — static TStatId StatId = FDynamicStats::CreateStatId<FStatGroup_STATGROUP_Chaos>(GetFNameForStatId());
189 Возвращает StatId
```

<a id="sym-1411972"></a>

## Chaos::ISimCallbackObject::GetFNameForStatId

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackObject.h, строка 197 · prototype

```
FName Chaos::ISimCallbackObject::GetFNameForStatId() const
```

[Разбор связанной реализации](symbols-1412.md#sym-1411973)

<a id="sym-1411973"></a>

## Chaos::ISimCallbackObject::GetFNameForStatId

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackObject.h, строка 199 · function

```
FName Chaos::ISimCallbackObject::GetFNameForStatId() const
```

AST · строки 199–203

```
201 Объявляет — const static FLazyName StaticName("Untracked Physics Callback");
202 Возвращает StaticName
```

<a id="sym-1411974"></a>

## Chaos::ISimCallbackObject::GetSolver

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackObject.h, строка 206 · function

```
FPhysicsSolverBase * Chaos::ISimCallbackObject::GetSolver()
```

AST · строки 206–209

```
208 Возвращает Solver
```

<a id="sym-1411975"></a>

## Chaos::ISimCallbackObject::GetSolver

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackObject.h, строка 211 · function

```
const FPhysicsSolverBase * Chaos::ISimCallbackObject::GetSolver() const
```

AST · строки 211–214

```
213 Возвращает Solver
```

<a id="sym-1411976"></a>

## Chaos::ISimCallbackObject::TriggerRewindIfNeeded_Internal

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackObject.h, строка 216 · function

```
int32 Chaos::ISimCallbackObject::TriggerRewindIfNeeded_Internal(int32 LastCompletedStep)
```

AST · строки 216–219

```
218 Возвращает INDEX_NONE
```

<a id="sym-1411977"></a>

## Chaos::ISimCallbackObject::ApplyCorrections_Internal

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackObject.h, строка 221 · function

```
void Chaos::ISimCallbackObject::ApplyCorrections_Internal(int32 PhysicsStep,FSimCallbackInput * Input)
```

Передаёт управление ensure с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 221–224

```
223 Вызывает ensure(false)
```

<a id="sym-1411978"></a>

## Chaos::ISimCallbackObject::FirstPreResimStep_Internal

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackObject.h, строка 226 · function

```
void Chaos::ISimCallbackObject::FirstPreResimStep_Internal(int32 PhysicsStep)
```

AST · строки 226–227

```
227 Пустое тело функции.
```

<a id="sym-1411979"></a>

## Chaos::ISimCallbackObject::HasOption

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackObject.h, строка 229 · function

```
bool Chaos::ISimCallbackObject::HasOption(const ESimCallbackOptions Option) const
```

AST · строки 229–232

```
231 Возвращает (Options & Option) == Option
```

<a id="sym-1411980"></a>

## Chaos::ISimCallbackObject::RunOnFrozenGameThread

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackObject.h, строка 235 · function

```
bool Chaos::ISimCallbackObject::RunOnFrozenGameThread() const
```

Возвращает результат HasOption с аргументами ESimCallbackOptions::RunOnFrozenGameThread. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 235–238

```
237 Возвращает HasOption(ESimCallbackOptions::RunOnFrozenGameThread)
```

<a id="sym-1411981"></a>

## Chaos::ISimCallbackObject::ISimCallbackObject

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackObject.h, строка 242 · function

```
Chaos::ISimCallbackObject::ISimCallbackObject(const ESimCallbackOptions InOptions=ESimCallbackOptions::Presimulate)
```

AST · строки 242–250

```
243 Инициализирует — : bPendingDelete(false) , bPendingDelete_External(false) , CurrentExternalInput_External(nullptr) , Solver(nullptr) , CurrentOutput_Internal(nullptr) , CurrentInput_Internal(nullptr) , Options(InOptions)
250 Пустое тело функции.
```

<a id="sym-1411982"></a>

## Chaos::ISimCallbackObject::GetProducerInputData_External

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackObject.h, строка 257 · prototype

```
FSimCallbackInput * Chaos::ISimCallbackObject::GetProducerInputData_External()
```

[Разбор связанной реализации](symbols-1395.md#sym-1394820)

Комментарий исходника

```
Gets the current producer input data. This is what the external thread should be writing to
```

<a id="sym-1411983"></a>

## Chaos::ISimCallbackObject::SetCurrentInput_Internal

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackObject.h, строка 259 · function

```
void Chaos::ISimCallbackObject::SetCurrentInput_Internal(FSimCallbackInput * NewInput)
```

Выполняет присваивание CurrentInput_Internal из NewInput. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 259–262

```
261 Записывает в CurrentInput_Internal значение NewInput
```

<a id="sym-1411984"></a>

## Chaos::ISimCallbackObject::SetSimAndDeltaTime_Internal

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackObject.h, строка 264 · function

```
void Chaos::ISimCallbackObject::SetSimAndDeltaTime_Internal(const FReal InSimTime,const FReal InDeltaTime)
```

AST · строки 264–268

```
266 Записывает в SimTime_Internal значение InSimTime
267 Записывает в DeltaTime_Internal значение InDeltaTime
```

<a id="sym-1411985"></a>

## Chaos::ISimCallbackObject::AllocateInputData_External

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackObject.h, строка 277 · prototype

```
FSimCallbackInput * Chaos::ISimCallbackObject::AllocateInputData_External()
```

Явное объявление · строки 277–277

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1411986"></a>

## Chaos::ISimCallbackObject::OnInjectInputs_External

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackObject.h, строка 281 · function

```
void Chaos::ISimCallbackObject::OnInjectInputs_External(int32 PhysicsStep,int32 NumSteps)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 281–284

```
283 Вызывает check(false)
```

<a id="sym-1411987"></a>

## Chaos::ISimCallbackObject::OnProcessInputs_External

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackObject.h, строка 288 · function

```
void Chaos::ISimCallbackObject::OnProcessInputs_External(int32 PhysicsStep)
```

AST · строки 288–291

```
289 Пустое тело функции.
```

<a id="sym-1411988"></a>

## Chaos::ISimCallbackObject::OnPostInitialize_Internal

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackObject.h, строка 296 · function

```
void Chaos::ISimCallbackObject::OnPostInitialize_Internal()
```

AST · строки 296–296

```
296 Пустое тело функции.
```

<a id="sym-1411989"></a>

## Chaos::ISimCallbackObject::OnPostInitialize_External

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackObject.h, строка 303 · function

```
void Chaos::ISimCallbackObject::OnPostInitialize_External()
```

AST · строки 303–303

```
303 Пустое тело функции.
```

<a id="sym-1411990"></a>

## Chaos::ISimCallbackObject::OnPreShutdown_External

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackObject.h, строка 310 · function

```
void Chaos::ISimCallbackObject::OnPreShutdown_External()
```

AST · строки 310–310

```
310 Пустое тело функции.
```

<a id="sym-1411991"></a>

## Chaos::ISimCallbackObject::OnProcessInputs_Internal

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackObject.h, строка 314 · function

```
void Chaos::ISimCallbackObject::OnProcessInputs_Internal(int32 PhysicsStep)
```

AST · строки 314–317

```
315 Пустое тело функции.
```

<a id="sym-1411992"></a>

## Chaos::ISimCallbackObject::OnPreSimulate_Internal

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackObject.h, строка 322 · function

```
void Chaos::ISimCallbackObject::OnPreSimulate_Internal()
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 322–325

```
324 Вызывает check(false)
```

<a id="sym-1411993"></a>

## Chaos::ISimCallbackObject::OnPreIntegrate_Internal

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackObject.h, строка 332 · function

```
void Chaos::ISimCallbackObject::OnPreIntegrate_Internal()
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 332–335

```
334 Вызывает check(false)
```

<a id="sym-1411994"></a>

## Chaos::ISimCallbackObject::OnPostIntegrate_Internal

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackObject.h, строка 342 · function

```
void Chaos::ISimCallbackObject::OnPostIntegrate_Internal()
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 342–345

```
344 Вызывает check(false)
```

<a id="sym-1411995"></a>

## Chaos::ISimCallbackObject::OnMidPhaseModification_Internal

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackObject.h, строка 352 · function

```
void Chaos::ISimCallbackObject::OnMidPhaseModification_Internal(FMidPhaseModifierAccessor & Modifier)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 352–355

```
354 Вызывает check(false)
```

<a id="sym-1411996"></a>

## Chaos::ISimCallbackObject::OnCCDModification_Internal

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackObject.h, строка 362 · function

```
void Chaos::ISimCallbackObject::OnCCDModification_Internal(FCCDModifierAccessor & Modifier)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 362–365

```
364 Вызывает check(false)
```

<a id="sym-1411997"></a>

## Chaos::ISimCallbackObject::OnStrainModification_Internal

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackObject.h, строка 367 · function

```
void Chaos::ISimCallbackObject::OnStrainModification_Internal(FStrainModifierAccessor & Modifier)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 367–370

```
369 Вызывает check(false)
```

<a id="sym-1411998"></a>

## Chaos::ISimCallbackObject::OnContactModification_Internal

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackObject.h, строка 377 · function

```
void Chaos::ISimCallbackObject::OnContactModification_Internal(FCollisionContactModifier & Modifier)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 377–381

```
380 Вызывает check(false)
```

<a id="sym-1411999"></a>

## Chaos::ISimCallbackObject::OnPreSolve_Internal

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackObject.h, строка 388 · function

```
void Chaos::ISimCallbackObject::OnPreSolve_Internal()
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 388–391

```
390 Вызывает check(false)
```

<a id="sym-1412000"></a>

## Chaos::ISimCallbackObject::OnPostSolve_Internal

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackObject.h, строка 398 · function

```
void Chaos::ISimCallbackObject::OnPostSolve_Internal()
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 398–401

```
400 Вызывает check(false)
```

