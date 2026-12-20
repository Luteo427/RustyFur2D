# Записи 113001–114000

[По модулям](README.md) · [Предыдущий том](symbols-0113.md) · [Следующий том](symbols-0115.md)

<a id="sym-113001"></a>

## Chaos::FClothingSimulationSolver::RemoveCloth

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 97 · prototype

```
void Chaos::FClothingSimulationSolver::RemoveCloth(FClothingSimulationCloth * InCloth)
```

[Разбор связанной реализации](symbols-0113.md#sym-112162)

<a id="sym-113002"></a>

## Chaos::FClothingSimulationSolver::RemoveCloths

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 98 · prototype

```
void Chaos::FClothingSimulationSolver::RemoveCloths()
```

[Разбор связанной реализации](symbols-0113.md#sym-112163)

<a id="sym-113003"></a>

## Chaos::FClothingSimulationSolver::RefreshCloth

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 100 · prototype

```
void Chaos::FClothingSimulationSolver::RefreshCloth(FClothingSimulationCloth * InCloth)
```

[Разбор связанной реализации](symbols-0113.md#sym-112164)

<a id="sym-113004"></a>

## Chaos::FClothingSimulationSolver::RefreshCloths

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 101 · prototype

```
void Chaos::FClothingSimulationSolver::RefreshCloths()
```

[Разбор связанной реализации](symbols-0113.md#sym-112165)

<a id="sym-113005"></a>

## Chaos::FClothingSimulationSolver::GetCloths

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 103 · function

```
TConstArrayView<const FClothingSimulationCloth * > Chaos::FClothingSimulationSolver::GetCloths() const
```

AST · строки 103–103

```
103 Возвращает Cloths
```

<a id="sym-113006"></a>

## Chaos::FClothingSimulationSolver::GetConfig

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 106 · function

```
FClothingSimulationConfig * Chaos::FClothingSimulationSolver::GetConfig() const
```

AST · строки 106–106

```
106 Возвращает Config
```

<a id="sym-113007"></a>

## Chaos::FClothingSimulationSolver::SetConfig

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 112 · prototype

```
void Chaos::FClothingSimulationSolver::SetConfig(FClothingSimulationConfig * InConfig)
```

[Разбор связанной реализации](symbols-0113.md#sym-112166)

Комментарий исходника

```
Set the solver configuration.
Can use a cloth config if a single cloth is being simulated.
```

<a id="sym-113008"></a>

## Chaos::FClothingSimulationSolver::SetSolverLOD

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 114 · prototype

```
void Chaos::FClothingSimulationSolver::SetSolverLOD(int32 LODIndex)
```

[Разбор связанной реализации](symbols-0113.md#sym-112167)

<a id="sym-113009"></a>

## Chaos::FClothingSimulationSolver::GetSolverLOD

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 115 · function

```
int32 Chaos::FClothingSimulationSolver::GetSolverLOD() const
```

AST · строки 115–115

```
115 Возвращает SolverLOD
```

<a id="sym-113010"></a>

## Chaos::FClothingSimulationSolver::Update

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 118 · prototype

```
void Chaos::FClothingSimulationSolver::Update(FSolverReal InDeltaTime)
```

Комментарий исходника

```
Advance the simulation.
```

<a id="sym-113011"></a>

## Chaos::FClothingSimulationSolver::ExtremeDeformationReset

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 120 · prototype

```
void Chaos::FClothingSimulationSolver::ExtremeDeformationReset()
```

[Разбор связанной реализации](symbols-0113.md#sym-112268)

<a id="sym-113012"></a>

## Chaos::FClothingSimulationSolver::GetDeltaTime

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 123 · function

```
FSolverReal Chaos::FClothingSimulationSolver::GetDeltaTime() const
```

AST · строки 123–123

```
123 Возвращает DeltaTime
```

<a id="sym-113013"></a>

## Chaos::FClothingSimulationSolver::UpdateFromCache

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 126 · prototype

```
void Chaos::FClothingSimulationSolver::UpdateFromCache(const FClothingSimulationCacheData & CacheData)
```

[Разбор связанной реализации](symbols-0113.md#sym-112271)

Комментарий исходника

```
Set the cached positions onto the particles
```

<a id="sym-113014"></a>

## Chaos::FClothingSimulationSolver::GetNumUsedIterations

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 129 · prototype

```
int32 Chaos::FClothingSimulationSolver::GetNumUsedIterations() const
```

[Разбор связанной реализации](symbols-0113.md#sym-112273)

Комментарий исходника

```
Return the actual of number of iterations used by the Evolution solver after the update (different from the number of iterations, depends on frame rate)
```

<a id="sym-113015"></a>

## Chaos::FClothingSimulationSolver::GetNumUsedSubsteps

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 130 · function

```
int32 Chaos::FClothingSimulationSolver::GetNumUsedSubsteps() const
```

AST · строки 130–130

```
130 Возвращает NumUsedSubsteps
```

<a id="sym-113016"></a>

## Chaos::FClothingSimulationSolver::GetNumLinearSolverIterations

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 132 · prototype

```
int32 Chaos::FClothingSimulationSolver::GetNumLinearSolverIterations(int32 ParticleRangeId) const
```

[Разбор связанной реализации](symbols-0113.md#sym-112274)

Комментарий исходника

```
Return the actual number of linear solver iterations used by the Evolution solver after the update (force-based solver only)
```

<a id="sym-113017"></a>

## Chaos::FClothingSimulationSolver::GetLinearSolverError

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 134 · prototype

```
FRealSingle Chaos::FClothingSimulationSolver::GetLinearSolverError(int32 ParticleRangeId) const
```

[Разбор связанной реализации](symbols-0113.md#sym-112275)

Комментарий исходника

```
Return the final error of the linear solver after the update (force-based solver only)
```

<a id="sym-113018"></a>

## Chaos::FClothingSimulationSolver::CalculateBounds

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 136 · prototype

```
FBoxSphereBounds Chaos::FClothingSimulationSolver::CalculateBounds() const
```

[Разбор связанной реализации](symbols-0113.md#sym-112276)

<a id="sym-113019"></a>

## Chaos::FClothingSimulationSolver::AddParticles

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 140 · prototype

```
int32 Chaos::FClothingSimulationSolver::AddParticles(int32 NumParticles,uint32 GroupId)
```

[Разбор связанной реализации](symbols-0113.md#sym-112171)

Комментарий исходника

```
---- Cloth interface ----
```

<a id="sym-113020"></a>

## Chaos::FClothingSimulationSolver::EnableParticles

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 141 · prototype

```
void Chaos::FClothingSimulationSolver::EnableParticles(int32 ParticleRangeId,bool bEnable)
```

[Разбор связанной реализации](symbols-0113.md#sym-112172)

<a id="sym-113021"></a>

## Chaos::FClothingSimulationSolver::ResetStartPose

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 143 · prototype

```
void Chaos::FClothingSimulationSolver::ResetStartPose(int32 ParticleRangeId,int32 NumParticles)
```

[Разбор связанной реализации](symbols-0113.md#sym-112173)

<a id="sym-113022"></a>

## Chaos::FClothingSimulationSolver::GetTime

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 146 · function

```
FSolverReal Chaos::FClothingSimulationSolver::GetTime() const
```

AST · строки 146–146

```
146 Возвращает Time
```

<a id="sym-113023"></a>

## Chaos::FClothingSimulationSolver::SetParticleMassUniform

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 147 · prototype

```
void Chaos::FClothingSimulationSolver::SetParticleMassUniform(int32 ParticleRangeId,const FVector2f & UniformMass,const TConstArrayView<FRealSingle> & UniformMassMultipliers,FRealSingle MinPerParticleMass,const FTriangleMesh & Mesh,const TFunctionRef<bool (int32)> & KinematicPredicate)
```

[Разбор связанной реализации](symbols-0113.md#sym-112225)

<a id="sym-113024"></a>

## Chaos::FClothingSimulationSolver::SetParticleMassFromTotalMass

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 148 · prototype

```
void Chaos::FClothingSimulationSolver::SetParticleMassFromTotalMass(int32 ParticleRangeId,FRealSingle TotalMass,FRealSingle MinPerParticleMass,const FTriangleMesh & Mesh,const TFunctionRef<bool (int32)> & KinematicPredicate)
```

[Разбор связанной реализации](symbols-0113.md#sym-112226)

<a id="sym-113025"></a>

## Chaos::FClothingSimulationSolver::SetParticleMassFromDensity

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 149 · prototype

```
void Chaos::FClothingSimulationSolver::SetParticleMassFromDensity(int32 ParticleRangeId,const FVector2f & Density,const TConstArrayView<FRealSingle> & DensityMultipliers,FRealSingle MinPerParticleMass,const FTriangleMesh & Mesh,const TFunctionRef<bool (int32)> & KinematicPredicate)
```

Реализация для этой записи пока не установлена.

<a id="sym-113026"></a>

## Chaos::FClothingSimulationSolver::SetParticleMassUniform

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 150 · function

```
void Chaos::FClothingSimulationSolver::SetParticleMassUniform(int32 ParticleRangeId,FRealSingle UniformMass,FRealSingle MinPerParticleMass,const FTriangleMesh & Mesh,const TFunctionRef<bool (int32)> & KinematicPredicate)
```

AST · строки 150–153

```
152 Вызывает SetParticleMassUniform(ParticleRangeId, FVector2f(UniformMass), TConstArrayView<FRealSingle>(), MinPerParticleMass, Mesh, KinematicPredicate)
```

<a id="sym-113027"></a>

## Chaos::FClothingSimulationSolver::SetParticleMassFromDensity

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 154 · function

```
void Chaos::FClothingSimulationSolver::SetParticleMassFromDensity(int32 ParticleRangeId,FRealSingle Density,FRealSingle MinPerParticleMass,const FTriangleMesh & Mesh,const TFunctionRef<bool (int32)> & KinematicPredicate)
```

AST · строки 154–157

```
156 Вызывает SetParticleMassFromDensity(ParticleRangeId, FVector2f(Density), TConstArrayView<FRealSingle>(), MinPerParticleMass, Mesh, KinematicPredicate)
```

<a id="sym-113028"></a>

## Chaos::FClothingSimulationSolver::SetReferenceVelocityScale

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 161 · prototype

```
void Chaos::FClothingSimulationSolver::SetReferenceVelocityScale(uint32 GroupId,const FRigidTransform3 & OldReferenceSpaceTransform,const FRigidTransform3 & ReferenceSpaceTransform,TVec3<FReal> & InOutAppliedReferenceVelocity,TVec3<FReal> & InOutAppliedReferenceAngularVelocity,const EChaosSoftsSimulationSpace VelocityScaleSpace,const TVec3<FRealSingle> & LinearVelocityScale,const TVec3<FRealSingle> & MaxLinearVelocity,const TVec3<FRealSingle> & MaxLinearAcceleration,FRealSingle AngularVelocityScale,FRealSingle MaxAngularVelocity,FRealSingle MaxAngularAcceleration,FRealSingle FictitiousAngularScale,FRealSingle MaxVelocityScale,EFictitiousForcesModel FictitiousForcesModel)
```

[Разбор связанной реализации](symbols-0113.md#sym-112228)

Комментарий исходника

```
Set the amount of velocity allowed to filter from the given change in reference space transform, including local simulation space.
NOTE: Force-based solver does not apply FictitiousAngularScale here. It's applied directly via the PropertyCollection.
```

<a id="sym-113029"></a>

## Chaos::FClothingSimulationSolver::SetReferenceVelocityScale

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 179 · function

```
void Chaos::FClothingSimulationSolver::SetReferenceVelocityScale(uint32 GroupId,const FRigidTransform3 & OldReferenceSpaceTransform,const FRigidTransform3 & ReferenceSpaceTransform,TVec3<FReal> & InOutAppliedReferenceVelocity,TVec3<FReal> & InOutAppliedReferenceAngularVelocity,const EChaosSoftsSimulationSpace VelocityScaleSpace,const TVec3<FRealSingle> & LinearVelocityScale,const TVec3<FRealSingle> & MaxLinearVelocity,const TVec3<FRealSingle> & MaxLinearAcceleration,FRealSingle AngularVelocityScale,FRealSingle MaxAngularVelocity,FRealSingle MaxAngularAcceleration,FRealSingle FictitiousAngularScale,FRealSingle MaxVelocityScale,bool bDisableFictitiousForces)
```

Передаёт управление SetReferenceVelocityScale с аргументами  GroupId, OldReferenceSpaceTransform, ReferenceSpaceTransform, InOutAppliedReferenceVelocity, InOutAppliedReferenceAngularVelocity, VelocityScaleSpace, LinearVelocityScale, MaxLinearVelocity, MaxLinearAcceleration, AngularVelocityScale, MaxAngularVelocity, MaxAngularAcceleration, FictitiousAngularScale, MaxVelocityScale, bDisableFictitiousForces ? EFictitiousForcesModel::None : EFictitiousForcesModel::Legacy. Сам вызов записан как отдельная инструкция.

AST · строки 179–212

```
196 Вызывает SetReferenceVelocityScale( GroupId, OldReferenceSpaceTransform, ReferenceSpaceTransform, InOutAppliedReferenceVelocity, InOutAppliedReferenceAngularVelocity, VelocityScaleSpace, LinearVelocityScale, MaxLinearVelocity, MaxLinearAcceleration, AngularVelocityScale, MaxAngularVelocity, MaxAngularAcceleration, FictitiousAngularScale, MaxVelocityScale, bDisableFictitiousForces ? EFictitiousForcesModel::None : EFictitiousForcesModel::Legacy)
```

<a id="sym-113030"></a>

## Chaos::FClothingSimulationSolver::SetReferenceVelocityScale

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 215 · function

```
void Chaos::FClothingSimulationSolver::SetReferenceVelocityScale(uint32 GroupId,const FRigidTransform3 & OldReferenceSpaceTransform,const FRigidTransform3 & ReferenceSpaceTransform,const TVec3<FRealSingle> & LinearVelocityScale,FRealSingle AngularVelocityScale,FRealSingle FictitiousAngularScale,FRealSingle MaxVelocityScale=1.f,bool bDisableFictitiousForces=false)
```

AST · строки 215–244

```
226 Объявляет — TVec3<FReal> ReferenceVelocity(0.);
227 Объявляет — TVec3<FReal> ReferenceAngularVelocity(0.);
228 Вызывает SetReferenceVelocityScale( GroupId, OldReferenceSpaceTransform, ReferenceSpaceTransform, ReferenceVelocity, ReferenceAngularVelocity, EChaosSoftsSimulationSpace::ReferenceBoneSpace, LinearVelocityScale, TVec3<FRealSingle>(TNumericLimits<FRealSingle>::Max()), TVec3<FRealSingle>(TNumericLimits<FRealSingle>::Max()), AngularVelocityScale, TNumericLimits<FRealSingle>::Max(), TNumericLimits<FRealSingle>::Max(), FictitiousAngularScale, MaxVelocityScale, bDisableFictitiousForces ? EFictitiousForcesModel::None : EFictitiousForcesModel::Legacy)
```

<a id="sym-113031"></a>

## Chaos::FClothingSimulationSolver::SetProperties

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 247 · prototype

```
void Chaos::FClothingSimulationSolver::SetProperties(uint32 GroupId,FRealSingle DampingCoefficient,FRealSingle MotionDampingCoefficient,FRealSingle CollisionThickness,FRealSingle FrictionCoefficient)
```

[Разбор связанной реализации](symbols-0113.md#sym-112237)

Комментарий исходника

```
PBDSolver version
```

<a id="sym-113032"></a>

## Chaos::FClothingSimulationSolver::SetProperties

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 255 · prototype

```
void Chaos::FClothingSimulationSolver::SetProperties(int32 ParticleRangeId,const Softs::FCollectionPropertyConstFacade & PropertyCollection,const TMap<FString,TConstArrayView<FRealSingle>> & WeightMaps)
```

[Разбор связанной реализации](symbols-0113.md#sym-112236)

Комментарий исходника

```
Force based solver version
```

<a id="sym-113033"></a>

## Chaos::FClothingSimulationSolver::SetUseCCD

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 260 · prototype

```
void Chaos::FClothingSimulationSolver::SetUseCCD(uint32 GroupId,bool bUseCCD)
```

[Разбор связанной реализации](symbols-0113.md#sym-112238)

Комментарий исходника

```
Set whether to use continuous collision detection.
```

<a id="sym-113034"></a>

## Chaos::FClothingSimulationSolver::SetGravity

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 263 · prototype

```
void Chaos::FClothingSimulationSolver::SetGravity(uint32 GroupId,const TVec3<FRealSingle> & Gravity)
```

[Разбор связанной реализации](symbols-0113.md#sym-112239)

Комментарий исходника

```
Set per group gravity, used to override solver's gravity. Must be called during cloth update.
```

<a id="sym-113035"></a>

## Chaos::FClothingSimulationSolver::SetWindVelocity

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 266 · prototype

```
void Chaos::FClothingSimulationSolver::SetWindVelocity(uint32 GroupId,const TVec3<FRealSingle> & InWindVelocity)
```

[Разбор связанной реализации](symbols-0113.md#sym-112244)

Комментарий исходника

```
Set per group wind velocity, used to override solver's wind velocity. Must be called during cloth update.
```

<a id="sym-113036"></a>

## Chaos::FClothingSimulationSolver::SetWindAndPressureGeometry

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 269 · prototype

```
void Chaos::FClothingSimulationSolver::SetWindAndPressureGeometry(uint32 GroupId,const FTriangleMesh & TriangleMesh,const Softs::FCollectionPropertyConstFacade & PropertyCollection,const TMap<FString,TConstArrayView<FRealSingle>> & WeightMaps)
```

[Разбор связанной реализации](symbols-0113.md#sym-112245)

Комментарий исходника

```
Set the geometry affected by the wind and pressure
```

<a id="sym-113037"></a>

## Chaos::FClothingSimulationSolver::SetWindAndPressureGeometry

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 275 · prototype

```
void Chaos::FClothingSimulationSolver::SetWindAndPressureGeometry(uint32 GroupId,const FTriangleMesh & TriangleMesh,const TConstArrayView<FRealSingle> & DragMultipliers,const TConstArrayView<FRealSingle> & OuterDragMultipliers,const TConstArrayView<FRealSingle> & LiftMultipliers,const TConstArrayView<FRealSingle> & OuterLiftMultipliers,const TConstArrayView<FRealSingle> & PressureMultipliers)
```

[Разбор связанной реализации](symbols-0113.md#sym-112246)

<a id="sym-113038"></a>

## Chaos::FClothingSimulationSolver::SetWindAndPressureGeometry

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 285 · function

```
void Chaos::FClothingSimulationSolver::SetWindAndPressureGeometry(uint32 GroupId,const FTriangleMesh & TriangleMesh,const TConstArrayView<FRealSingle> & DragMultipliers,const TConstArrayView<FRealSingle> & LiftMultipliers,const TConstArrayView<FRealSingle> & PressureMultipliers)
```

Передаёт управление SetWindAndPressureGeometry с аргументами GroupId, TriangleMesh, DragMultipliers, DragMultipliers, LiftMultipliers, LiftMultipliers, PressureMultipliers. Сам вызов записан как отдельная инструкция.

AST · строки 285–293

```
292 Вызывает SetWindAndPressureGeometry(GroupId, TriangleMesh, DragMultipliers, DragMultipliers, LiftMultipliers, LiftMultipliers, PressureMultipliers)
```

<a id="sym-113039"></a>

## Chaos::FClothingSimulationSolver::SetWindAndPressureProperties

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 296 · prototype

```
void Chaos::FClothingSimulationSolver::SetWindAndPressureProperties(uint32 GroupId,const Softs::FCollectionPropertyConstFacade & PropertyCollection,const TMap<FString,TConstArrayView<FRealSingle>> & WeightMaps,bool bEnableAerodynamics)
```

[Разбор связанной реализации](symbols-0113.md#sym-112247)

Комментарий исходника

```
Set the wind and pressure properties.
```

<a id="sym-113040"></a>

## Chaos::FClothingSimulationSolver::SetWindAndPressureProperties

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 302 · prototype

```
void Chaos::FClothingSimulationSolver::SetWindAndPressureProperties(uint32 GroupId,const TVec2<FRealSingle> & Drag,const TVec2<FRealSingle> & OuterDrag,const TVec2<FRealSingle> & Lift,const TVec2<FRealSingle> & OuterLift,FRealSingle FluidDensity,const TVec2<FRealSingle> & Pressure)
```

[Разбор связанной реализации](symbols-0113.md#sym-112248)

<a id="sym-113041"></a>

## Chaos::FClothingSimulationSolver::SetWindAndPressureProperties

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 312 · function

```
void Chaos::FClothingSimulationSolver::SetWindAndPressureProperties(uint32 GroupId,const TVec2<FRealSingle> & Drag,const TVec2<FRealSingle> & Lift,FRealSingle FluidDensity=1.225f,const TVec2<FRealSingle> & Pressure=TVec2<FRealSingle>::ZeroVector)
```

Передаёт управление SetWindAndPressureProperties с аргументами GroupId, Drag, Drag, Lift, Lift, FluidDensity, Pressure. Сам вызов записан как отдельная инструкция.

AST · строки 312–320

```
319 Вызывает SetWindAndPressureProperties(GroupId, Drag, Drag, Lift, Lift, FluidDensity, Pressure)
```

<a id="sym-113042"></a>

## Chaos::FClothingSimulationSolver::GetWindVelocityAndPressureField

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 323 · prototype

```
const Softs::FVelocityAndPressureField & Chaos::FClothingSimulationSolver::GetWindVelocityAndPressureField(uint32 GroupId) const
```

[Разбор связанной реализации](symbols-0113.md#sym-112249)

Комментарий исходника

```
Return the wind velocity and pressure field associated with a given group id.
```

<a id="sym-113043"></a>

## Chaos::FClothingSimulationSolver::AddExternalForces

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 326 · prototype

```
void Chaos::FClothingSimulationSolver::AddExternalForces(uint32 GroupId,bool bUseLegacyWind)
```

[Разбор связанной реализации](symbols-0113.md#sym-112250)

Комментарий исходника

```
Add external forces to the particles
```

<a id="sym-113044"></a>

## Chaos::FClothingSimulationSolver::GetOldAnimationPositions

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 329 · function

```
const TArray<Softs::FSolverVec3> & Chaos::FClothingSimulationSolver::GetOldAnimationPositions() const
```

Границы Ctags · строки 329–329

```
329 Возвращает OldAnimationPositions
```

<a id="sym-113045"></a>

## Chaos::FClothingSimulationSolver::GetAnimationPositions

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 330 · function

```
const TArray<Softs::FSolverVec3> & Chaos::FClothingSimulationSolver::GetAnimationPositions() const
```

Границы Ctags · строки 330–330

```
330 Возвращает AnimationPositions
```

<a id="sym-113046"></a>

## Chaos::FClothingSimulationSolver::GetInterpolatedAnimationPositions

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 331 · function

```
const TArray<Softs::FSolverVec3> & Chaos::FClothingSimulationSolver::GetInterpolatedAnimationPositions() const
```

Границы Ctags · строки 331–331

```
331 Возвращает InterpolatedAnimationPositions
```

<a id="sym-113047"></a>

## Chaos::FClothingSimulationSolver::GetOldAnimationNormals

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 332 · function

```
const TArray<Softs::FSolverVec3> & Chaos::FClothingSimulationSolver::GetOldAnimationNormals() const
```

Границы Ctags · строки 332–332

```
332 Возвращает OldAnimationNormals
```

<a id="sym-113048"></a>

## Chaos::FClothingSimulationSolver::GetAnimationNormals

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 333 · function

```
const TArray<Softs::FSolverVec3> & Chaos::FClothingSimulationSolver::GetAnimationNormals() const
```

Границы Ctags · строки 333–333

```
333 Возвращает AnimationNormals
```

<a id="sym-113049"></a>

## Chaos::FClothingSimulationSolver::GetInterpolatedAnimationNormals

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 334 · function

```
const TArray<Softs::FSolverVec3> & Chaos::FClothingSimulationSolver::GetInterpolatedAnimationNormals() const
```

Границы Ctags · строки 334–334

```
334 Возвращает InterpolatedAnimationNormals
```

<a id="sym-113050"></a>

## Chaos::FClothingSimulationSolver::GetNormals

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 335 · function

```
const TArray<Softs::FSolverVec3> & Chaos::FClothingSimulationSolver::GetNormals() const
```

Границы Ctags · строки 335–335

```
335 Возвращает Normals
```

<a id="sym-113051"></a>

## Chaos::FClothingSimulationSolver::GetAnimationVelocities

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 336 · function

```
const TArray<Softs::FSolverVec3> & Chaos::FClothingSimulationSolver::GetAnimationVelocities() const
```

Границы Ctags · строки 336–336

```
336 Возвращает AnimationVelocities
```

<a id="sym-113052"></a>

## Chaos::FClothingSimulationSolver::GetOldAnimationPositionsView

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 338 · prototype

```
TConstArrayView<Softs::FSolverVec3> Chaos::FClothingSimulationSolver::GetOldAnimationPositionsView(int32 ParticleRangeId) const
```

[Разбор связанной реализации](symbols-0113.md#sym-112186)

<a id="sym-113053"></a>

## Chaos::FClothingSimulationSolver::GetOldAnimationPositionsView

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 339 · prototype

```
TArrayView<Softs::FSolverVec3> Chaos::FClothingSimulationSolver::GetOldAnimationPositionsView(int32 ParticleRangeId)
```

[Разбор связанной реализации](symbols-0113.md#sym-112187)

<a id="sym-113054"></a>

## Chaos::FClothingSimulationSolver::GetAnimationPositionsView

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 340 · prototype

```
TConstArrayView<Softs::FSolverVec3> Chaos::FClothingSimulationSolver::GetAnimationPositionsView(int32 ParticleRangeId) const
```

[Разбор связанной реализации](symbols-0113.md#sym-112188)

<a id="sym-113055"></a>

## Chaos::FClothingSimulationSolver::GetAnimationPositionsView

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 341 · prototype

```
TArrayView<Softs::FSolverVec3> Chaos::FClothingSimulationSolver::GetAnimationPositionsView(int32 ParticleRangeId)
```

[Разбор связанной реализации](symbols-0113.md#sym-112189)

<a id="sym-113056"></a>

## Chaos::FClothingSimulationSolver::GetInterpolatedAnimationPositionsView

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 342 · prototype

```
TConstArrayView<Softs::FSolverVec3> Chaos::FClothingSimulationSolver::GetInterpolatedAnimationPositionsView(int32 ParticleRangeId) const
```

[Разбор связанной реализации](symbols-0113.md#sym-112190)

<a id="sym-113057"></a>

## Chaos::FClothingSimulationSolver::GetInterpolatedAnimationPositionsView

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 343 · prototype

```
TArrayView<Softs::FSolverVec3> Chaos::FClothingSimulationSolver::GetInterpolatedAnimationPositionsView(int32 ParticleRangeId)
```

[Разбор связанной реализации](symbols-0113.md#sym-112191)

<a id="sym-113058"></a>

## Chaos::FClothingSimulationSolver::GetOldAnimationNormalsView

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 344 · prototype

```
TConstArrayView<Softs::FSolverVec3> Chaos::FClothingSimulationSolver::GetOldAnimationNormalsView(int32 ParticleRangeId) const
```

[Разбор связанной реализации](symbols-0113.md#sym-112192)

<a id="sym-113059"></a>

## Chaos::FClothingSimulationSolver::GetOldAnimationNormalsView

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 345 · prototype

```
TArrayView<Softs::FSolverVec3> Chaos::FClothingSimulationSolver::GetOldAnimationNormalsView(int32 ParticleRangeId)
```

[Разбор связанной реализации](symbols-0113.md#sym-112193)

<a id="sym-113060"></a>

## Chaos::FClothingSimulationSolver::GetAnimationNormalsView

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 346 · prototype

```
TConstArrayView<Softs::FSolverVec3> Chaos::FClothingSimulationSolver::GetAnimationNormalsView(int32 ParticleRangeId) const
```

[Разбор связанной реализации](symbols-0113.md#sym-112194)

<a id="sym-113061"></a>

## Chaos::FClothingSimulationSolver::GetAnimationNormalsView

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 347 · prototype

```
TArrayView<Softs::FSolverVec3> Chaos::FClothingSimulationSolver::GetAnimationNormalsView(int32 ParticleRangeId)
```

[Разбор связанной реализации](symbols-0113.md#sym-112195)

<a id="sym-113062"></a>

## Chaos::FClothingSimulationSolver::GetInterpolatedAnimationNormalsView

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 348 · prototype

```
TConstArrayView<Softs::FSolverVec3> Chaos::FClothingSimulationSolver::GetInterpolatedAnimationNormalsView(int32 ParticleRangeId) const
```

[Разбор связанной реализации](symbols-0113.md#sym-112196)

<a id="sym-113063"></a>

## Chaos::FClothingSimulationSolver::GetInterpolatedAnimationNormalsView

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 349 · prototype

```
TArrayView<Softs::FSolverVec3> Chaos::FClothingSimulationSolver::GetInterpolatedAnimationNormalsView(int32 ParticleRangeId)
```

[Разбор связанной реализации](symbols-0113.md#sym-112197)

<a id="sym-113064"></a>

## Chaos::FClothingSimulationSolver::GetNormalsView

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 350 · prototype

```
TConstArrayView<Softs::FSolverVec3> Chaos::FClothingSimulationSolver::GetNormalsView(int32 ParticleRangeId) const
```

[Разбор связанной реализации](symbols-0113.md#sym-112198)

<a id="sym-113065"></a>

## Chaos::FClothingSimulationSolver::GetNormalsView

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 351 · prototype

```
TArrayView<Softs::FSolverVec3> Chaos::FClothingSimulationSolver::GetNormalsView(int32 ParticleRangeId)
```

[Разбор связанной реализации](symbols-0113.md#sym-112199)

<a id="sym-113066"></a>

## Chaos::FClothingSimulationSolver::GetAnimationVelocitiesView

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 352 · prototype

```
TConstArrayView<Softs::FSolverVec3> Chaos::FClothingSimulationSolver::GetAnimationVelocitiesView(int32 ParticleRangeId) const
```

[Разбор связанной реализации](symbols-0113.md#sym-112200)

<a id="sym-113067"></a>

## Chaos::FClothingSimulationSolver::GetAnimationVelocitiesView

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 353 · prototype

```
TArrayView<Softs::FSolverVec3> Chaos::FClothingSimulationSolver::GetAnimationVelocitiesView(int32 ParticleRangeId)
```

[Разбор связанной реализации](symbols-0113.md#sym-112201)

<a id="sym-113068"></a>

## Chaos::FClothingSimulationSolver::GetOldAnimationPositions

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 355 · function

```
const Softs::FSolverVec3 * Chaos::FClothingSimulationSolver::GetOldAnimationPositions(int32 ParticleRangeId) const
```

AST · строки 355–355

```
355 Возвращает GetOldAnimationPositionsView(ParticleRangeId).GetData()
```

<a id="sym-113069"></a>

## Chaos::FClothingSimulationSolver::GetOldAnimationPositions

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 356 · function

```
Softs::FSolverVec3 * Chaos::FClothingSimulationSolver::GetOldAnimationPositions(int32 ParticleRangeId)
```

AST · строки 356–356

```
356 Возвращает GetOldAnimationPositionsView(ParticleRangeId).GetData()
```

<a id="sym-113070"></a>

## Chaos::FClothingSimulationSolver::GetAnimationPositions

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 357 · function

```
const Softs::FSolverVec3 * Chaos::FClothingSimulationSolver::GetAnimationPositions(int32 ParticleRangeId) const
```

AST · строки 357–357

```
357 Возвращает GetAnimationPositionsView(ParticleRangeId).GetData()
```

<a id="sym-113071"></a>

## Chaos::FClothingSimulationSolver::GetAnimationPositions

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 358 · function

```
Softs::FSolverVec3 * Chaos::FClothingSimulationSolver::GetAnimationPositions(int32 ParticleRangeId)
```

AST · строки 358–358

```
358 Возвращает GetAnimationPositionsView(ParticleRangeId).GetData()
```

<a id="sym-113072"></a>

## Chaos::FClothingSimulationSolver::GetInterpolatedAnimationPositions

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 359 · function

```
const Softs::FSolverVec3 * Chaos::FClothingSimulationSolver::GetInterpolatedAnimationPositions(int32 ParticleRangeId) const
```

AST · строки 359–359

```
359 Возвращает GetInterpolatedAnimationPositionsView(ParticleRangeId).GetData()
```

<a id="sym-113073"></a>

## Chaos::FClothingSimulationSolver::GetInterpolatedAnimationPositions

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 360 · function

```
Softs::FSolverVec3 * Chaos::FClothingSimulationSolver::GetInterpolatedAnimationPositions(int32 ParticleRangeId)
```

AST · строки 360–360

```
360 Возвращает GetInterpolatedAnimationPositionsView(ParticleRangeId).GetData()
```

<a id="sym-113074"></a>

## Chaos::FClothingSimulationSolver::GetOldAnimationNormals

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 361 · function

```
const Softs::FSolverVec3 * Chaos::FClothingSimulationSolver::GetOldAnimationNormals(int32 ParticleRangeId) const
```

AST · строки 361–361

```
361 Возвращает GetOldAnimationNormalsView(ParticleRangeId).GetData()
```

<a id="sym-113075"></a>

## Chaos::FClothingSimulationSolver::GetOldAnimationNormals

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 362 · function

```
Softs::FSolverVec3 * Chaos::FClothingSimulationSolver::GetOldAnimationNormals(int32 ParticleRangeId)
```

AST · строки 362–362

```
362 Возвращает GetOldAnimationNormalsView(ParticleRangeId).GetData()
```

<a id="sym-113076"></a>

## Chaos::FClothingSimulationSolver::GetAnimationNormals

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 363 · function

```
const Softs::FSolverVec3 * Chaos::FClothingSimulationSolver::GetAnimationNormals(int32 ParticleRangeId) const
```

AST · строки 363–363

```
363 Возвращает GetAnimationNormalsView(ParticleRangeId).GetData()
```

<a id="sym-113077"></a>

## Chaos::FClothingSimulationSolver::GetAnimationNormals

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 364 · function

```
Softs::FSolverVec3 * Chaos::FClothingSimulationSolver::GetAnimationNormals(int32 ParticleRangeId)
```

AST · строки 364–365

```
364 Возвращает GetAnimationNormalsView(ParticleRangeId).GetData()
```

<a id="sym-113078"></a>

## Chaos::FClothingSimulationSolver::GetInterpolatedAnimationNormals

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 366 · function

```
const Softs::FSolverVec3 * Chaos::FClothingSimulationSolver::GetInterpolatedAnimationNormals(int32 ParticleRangeId) const
```

AST · строки 366–366

```
366 Возвращает GetInterpolatedAnimationNormalsView(ParticleRangeId).GetData()
```

<a id="sym-113079"></a>

## Chaos::FClothingSimulationSolver::GetInterpolatedAnimationNormals

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 367 · function

```
Softs::FSolverVec3 * Chaos::FClothingSimulationSolver::GetInterpolatedAnimationNormals(int32 ParticleRangeId)
```

AST · строки 367–367

```
367 Возвращает GetInterpolatedAnimationNormalsView(ParticleRangeId).GetData()
```

<a id="sym-113080"></a>

## Chaos::FClothingSimulationSolver::GetNormals

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 368 · function

```
const Softs::FSolverVec3 * Chaos::FClothingSimulationSolver::GetNormals(int32 ParticleRangeId) const
```

AST · строки 368–368

```
368 Возвращает GetNormalsView(ParticleRangeId).GetData()
```

<a id="sym-113081"></a>

## Chaos::FClothingSimulationSolver::GetNormals

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 369 · function

```
Softs::FSolverVec3 * Chaos::FClothingSimulationSolver::GetNormals(int32 ParticleRangeId)
```

AST · строки 369–369

```
369 Возвращает GetNormalsView(ParticleRangeId).GetData()
```

<a id="sym-113082"></a>

## Chaos::FClothingSimulationSolver::GetAnimationVelocities

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 370 · function

```
const Softs::FSolverVec3 * Chaos::FClothingSimulationSolver::GetAnimationVelocities(int32 ParticleRangeId) const
```

AST · строки 370–370

```
370 Возвращает GetAnimationVelocitiesView(ParticleRangeId).GetData()
```

<a id="sym-113083"></a>

## Chaos::FClothingSimulationSolver::GetAnimationVelocities

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 371 · function

```
Softs::FSolverVec3 * Chaos::FClothingSimulationSolver::GetAnimationVelocities(int32 ParticleRangeId)
```

AST · строки 371–371

```
371 Возвращает GetAnimationVelocitiesView(ParticleRangeId).GetData()
```

<a id="sym-113084"></a>

## Chaos::FClothingSimulationSolver::GetParticlePandInvMs

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 373 · prototype

```
const TArray<Softs::FPAndInvM> & Chaos::FClothingSimulationSolver::GetParticlePandInvMs() const
```

[Разбор связанной реализации](symbols-0113.md#sym-112174)

<a id="sym-113085"></a>

## Chaos::FClothingSimulationSolver::GetParticleXs

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 374 · prototype

```
const TArray<Softs::FSolverVec3> & Chaos::FClothingSimulationSolver::GetParticleXs() const
```

[Разбор связанной реализации](symbols-0113.md#sym-112175)

<a id="sym-113086"></a>

## Chaos::FClothingSimulationSolver::GetParticleVs

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 375 · prototype

```
const TArray<Softs::FSolverVec3> & Chaos::FClothingSimulationSolver::GetParticleVs() const
```

[Разбор связанной реализации](symbols-0113.md#sym-112176)

<a id="sym-113087"></a>

## Chaos::FClothingSimulationSolver::GetParticleInvMasses

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 376 · prototype

```
const TArray<Softs::FSolverReal> & Chaos::FClothingSimulationSolver::GetParticleInvMasses() const
```

[Разбор связанной реализации](symbols-0113.md#sym-112177)

<a id="sym-113088"></a>

## Chaos::FClothingSimulationSolver::GetParticlePandInvMsView

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 378 · prototype

```
TConstArrayView<Softs::FPAndInvM> Chaos::FClothingSimulationSolver::GetParticlePandInvMsView(int32 ParticleRangeId) const
```

[Разбор связанной реализации](symbols-0113.md#sym-112178)

<a id="sym-113089"></a>

## Chaos::FClothingSimulationSolver::GetParticlePandInvMsView

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 379 · prototype

```
TArrayView<Softs::FPAndInvM> Chaos::FClothingSimulationSolver::GetParticlePandInvMsView(int32 ParticleRangeId)
```

[Разбор связанной реализации](symbols-0113.md#sym-112179)

<a id="sym-113090"></a>

## Chaos::FClothingSimulationSolver::GetParticleXsView

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 380 · prototype

```
TConstArrayView<Softs::FSolverVec3> Chaos::FClothingSimulationSolver::GetParticleXsView(int32 ParticleRangeId) const
```

[Разбор связанной реализации](symbols-0113.md#sym-112180)

<a id="sym-113091"></a>

## Chaos::FClothingSimulationSolver::GetParticleXsView

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 381 · prototype

```
TArrayView<Softs::FSolverVec3> Chaos::FClothingSimulationSolver::GetParticleXsView(int32 ParticleRangeId)
```

[Разбор связанной реализации](symbols-0113.md#sym-112181)

<a id="sym-113092"></a>

## Chaos::FClothingSimulationSolver::GetParticleVsView

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 382 · prototype

```
TConstArrayView<Softs::FSolverVec3> Chaos::FClothingSimulationSolver::GetParticleVsView(int32 ParticleRangeId) const
```

[Разбор связанной реализации](symbols-0113.md#sym-112182)

<a id="sym-113093"></a>

## Chaos::FClothingSimulationSolver::GetParticleVsView

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 383 · prototype

```
TArrayView<Softs::FSolverVec3> Chaos::FClothingSimulationSolver::GetParticleVsView(int32 ParticleRangeId)
```

[Разбор связанной реализации](symbols-0113.md#sym-112183)

<a id="sym-113094"></a>

## Chaos::FClothingSimulationSolver::GetParticleInvMassesView

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 384 · prototype

```
TConstArrayView<Softs::FSolverReal> Chaos::FClothingSimulationSolver::GetParticleInvMassesView(int32 ParticleRangeId) const
```

[Разбор связанной реализации](symbols-0113.md#sym-112184)

<a id="sym-113095"></a>

## Chaos::FClothingSimulationSolver::GetParticleInvMassesView

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 385 · prototype

```
TArrayView<Softs::FSolverReal> Chaos::FClothingSimulationSolver::GetParticleInvMassesView(int32 ParticleRangeId)
```

[Разбор связанной реализации](symbols-0113.md#sym-112185)

<a id="sym-113096"></a>

## Chaos::FClothingSimulationSolver::GetParticlePandInvMs

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 387 · function

```
const Softs::FPAndInvM * Chaos::FClothingSimulationSolver::GetParticlePandInvMs(int32 ParticleRangeId) const
```

AST · строки 387–390

```
389 Возвращает GetParticlePandInvMsView(ParticleRangeId).GetData()
```

<a id="sym-113097"></a>

## Chaos::FClothingSimulationSolver::GetParticlePandInvMs

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 391 · function

```
Softs::FPAndInvM * Chaos::FClothingSimulationSolver::GetParticlePandInvMs(int32 ParticleRangeId)
```

AST · строки 391–394

```
393 Возвращает GetParticlePandInvMsView(ParticleRangeId).GetData()
```

<a id="sym-113098"></a>

## Chaos::FClothingSimulationSolver::GetParticleXs

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 395 · function

```
const Softs::FSolverVec3 * Chaos::FClothingSimulationSolver::GetParticleXs(int32 ParticleRangeId) const
```

AST · строки 395–398

```
397 Возвращает GetParticleXsView(ParticleRangeId).GetData()
```

<a id="sym-113099"></a>

## Chaos::FClothingSimulationSolver::GetParticleXs

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 399 · function

```
Softs::FSolverVec3 * Chaos::FClothingSimulationSolver::GetParticleXs(int32 ParticleRangeId)
```

AST · строки 399–402

```
401 Возвращает GetParticleXsView(ParticleRangeId).GetData()
```

<a id="sym-113100"></a>

## Chaos::FClothingSimulationSolver::GetParticleVs

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 403 · function

```
const Softs::FSolverVec3 * Chaos::FClothingSimulationSolver::GetParticleVs(int32 ParticleRangeId) const
```

AST · строки 403–406

```
405 Возвращает GetParticleVsView(ParticleRangeId).GetData()
```

<a id="sym-113101"></a>

## Chaos::FClothingSimulationSolver::GetParticleVs

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 407 · function

```
Softs::FSolverVec3 * Chaos::FClothingSimulationSolver::GetParticleVs(int32 ParticleRangeId)
```

AST · строки 407–410

```
409 Возвращает GetParticleVsView(ParticleRangeId).GetData()
```

<a id="sym-113102"></a>

## Chaos::FClothingSimulationSolver::GetParticleInvMasses

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 411 · function

```
const Softs::FSolverReal * Chaos::FClothingSimulationSolver::GetParticleInvMasses(int32 ParticleRangeId) const
```

AST · строки 411–414

```
413 Возвращает GetParticleInvMassesView(ParticleRangeId).GetData()
```

<a id="sym-113103"></a>

## Chaos::FClothingSimulationSolver::GetClothConstraints

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 416 · function

```
const FClothConstraints & Chaos::FClothingSimulationSolver::GetClothConstraints(int32 ParticleRangeId) const
```

Границы Ctags · строки 416–416

```
416 Возвращает *ClothsConstraints.FindChecked(ParticleRangeId)
```

<a id="sym-113104"></a>

## Chaos::FClothingSimulationSolver::GetClothConstraints

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 417 · function

```
FClothConstraints & Chaos::FClothingSimulationSolver::GetClothConstraints(int32 ParticleRangeId)
```

Границы Ctags · строки 417–417

```
417 Возвращает *ClothsConstraints.FindChecked(ParticleRangeId)
```

<a id="sym-113105"></a>

## Chaos::FClothingSimulationSolver::UsesBuoyancy

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 419 · prototype

```
bool Chaos::FClothingSimulationSolver::UsesBuoyancy()
```

[Разбор связанной реализации](symbols-0113.md#sym-112281)

<a id="sym-113106"></a>

## Chaos::FClothingSimulationSolver::PreSimulateBuoyancyField_GameThread

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 420 · prototype

```
void Chaos::FClothingSimulationSolver::PreSimulateBuoyancyField_GameThread(float dt,const UWorld * World,const FBox BoundingBox)
```

[Разбор связанной реализации](symbols-0113.md#sym-112282)

<a id="sym-113107"></a>

## Chaos::FClothingSimulationSolver::GetNumParticles

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 422 · prototype

```
uint32 Chaos::FClothingSimulationSolver::GetNumParticles() const
```

[Разбор связанной реализации](symbols-0113.md#sym-112283)

<a id="sym-113108"></a>

## Chaos::FClothingSimulationSolver::GetNumActiveParticles

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 423 · prototype

```
int32 Chaos::FClothingSimulationSolver::GetNumActiveParticles() const
```

[Разбор связанной реализации](symbols-0113.md#sym-112284)

<a id="sym-113109"></a>

## Chaos::FClothingSimulationSolver::GetGlobalParticleOffset

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 424 · prototype

```
int32 Chaos::FClothingSimulationSolver::GetGlobalParticleOffset(int32 ParticleRangeId) const
```

[Разбор связанной реализации](symbols-0113.md#sym-112285)

<a id="sym-113110"></a>

## Chaos::FClothingSimulationSolver::GetAppliedReferenceSpaceVelocity

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 426 · function

```
const Softs::FSolverVec3 & Chaos::FClothingSimulationSolver::GetAppliedReferenceSpaceVelocity(uint32 GroupId) const
```

Возвращает результат индексирования AppliedReferenceSpaceVelocities значением GroupId. Проверка допустимости индекса внутри оператора [] зависит от типа AppliedReferenceSpaceVelocities.

Границы Ctags · строки 426–426

```
426 Возвращает AppliedReferenceSpaceVelocities[GroupId]
```

<a id="sym-113111"></a>

## Chaos::FClothingSimulationSolver::GetAppliedReferenceSpaceAngularVelocity

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 427 · function

```
const Softs::FSolverVec3 & Chaos::FClothingSimulationSolver::GetAppliedReferenceSpaceAngularVelocity(uint32 GroupId) const
```

Возвращает результат индексирования AppliedReferenceSpaceAngularVelocities значением GroupId. Проверка допустимости индекса внутри оператора [] зависит от типа AppliedReferenceSpaceAngularVelocities.

Границы Ctags · строки 427–427

```
427 Возвращает AppliedReferenceSpaceAngularVelocities[GroupId]
```

<a id="sym-113112"></a>

## Chaos::FClothingSimulationSolver::GetOriginalReferenceSpaceVelocity

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 429 · function

```
const Softs::FSolverVec3 & Chaos::FClothingSimulationSolver::GetOriginalReferenceSpaceVelocity(uint32 GroupId) const
```

Возвращает результат индексирования OriginalReferenceSpaceVelocities значением GroupId. Проверка допустимости индекса внутри оператора [] зависит от типа OriginalReferenceSpaceVelocities.

Границы Ctags · строки 429–429

```
429 Возвращает OriginalReferenceSpaceVelocities[GroupId]
```

<a id="sym-113113"></a>

## Chaos::FClothingSimulationSolver::GetOriginalReferenceSpaceAngularVelocity

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 430 · function

```
const Softs::FSolverVec3 & Chaos::FClothingSimulationSolver::GetOriginalReferenceSpaceAngularVelocity(uint32 GroupId) const
```

Возвращает результат индексирования OriginalReferenceSpaceAngularVelocities значением GroupId. Проверка допустимости индекса внутри оператора [] зависит от типа OriginalReferenceSpaceAngularVelocities.

Границы Ctags · строки 430–430

```
430 Возвращает OriginalReferenceSpaceAngularVelocities[GroupId]
```

<a id="sym-113114"></a>

## Chaos::FClothingSimulationSolver::AddCollisionParticles

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 435 · prototype

```
int32 Chaos::FClothingSimulationSolver::AddCollisionParticles(int32 NumCollisionParticles,uint32 GroupId,int32 RecycledCollisionRangeId=0)
```

[Разбор связанной реализации](symbols-0113.md#sym-112202)

Комментарий исходника

```
---- Collider interface ----
```

<a id="sym-113115"></a>

## Chaos::FClothingSimulationSolver::EnableCollisionParticles

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 436 · prototype

```
void Chaos::FClothingSimulationSolver::EnableCollisionParticles(int32 CollisionRangeId,bool bEnable)
```

[Разбор связанной реализации](symbols-0113.md#sym-112203)

<a id="sym-113116"></a>

## Chaos::FClothingSimulationSolver::GetComplexColliders

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 438 · function

```
const FClothComplexColliders * Chaos::FClothingSimulationSolver::GetComplexColliders(int32 CollisionRangeId) const
```

AST · строки 438–445

```
440 Если (const TUniquePtr<FClothComplexColliders>* const Found = ComplexColliders.Find(CollisionRangeId))
442   Возвращает Found->Get()
444 Возвращает nullptr
```

<a id="sym-113117"></a>

## Chaos::FClothingSimulationSolver::GetComplexColliders

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 446 · function

```
FClothComplexColliders * Chaos::FClothingSimulationSolver::GetComplexColliders(int32 CollisionRangeId)
```

AST · строки 446–453

```
448 Если (TUniquePtr<FClothComplexColliders> const* Found = ComplexColliders.Find(CollisionRangeId))
450   Возвращает Found->Get()
452 Возвращает nullptr
```

<a id="sym-113118"></a>

## Chaos::FClothingSimulationSolver::ResetCollisionStartPose

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 455 · prototype

```
void Chaos::FClothingSimulationSolver::ResetCollisionStartPose(int32 CollisionRangeId,int32 NumCollisionParticles)
```

[Разбор связанной реализации](symbols-0113.md#sym-112204)

<a id="sym-113119"></a>

## Chaos::FClothingSimulationSolver::GetCollisionBoneIndicesView

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 457 · prototype

```
TConstArrayView<int32> Chaos::FClothingSimulationSolver::GetCollisionBoneIndicesView(int32 CollisionRangeId) const
```

[Разбор связанной реализации](symbols-0113.md#sym-112205)

<a id="sym-113120"></a>

## Chaos::FClothingSimulationSolver::GetCollisionBoneIndicesView

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 458 · prototype

```
TArrayView<int32> Chaos::FClothingSimulationSolver::GetCollisionBoneIndicesView(int32 CollisionRangeId)
```

[Разбор связанной реализации](symbols-0113.md#sym-112206)

<a id="sym-113121"></a>

## Chaos::FClothingSimulationSolver::GetCollisionBaseTransformsView

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 459 · prototype

```
TConstArrayView<Softs::FSolverRigidTransform3> Chaos::FClothingSimulationSolver::GetCollisionBaseTransformsView(int32 CollisionRangeId) const
```

[Разбор связанной реализации](symbols-0113.md#sym-112207)

<a id="sym-113122"></a>

## Chaos::FClothingSimulationSolver::GetCollisionBaseTransformsView

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 460 · prototype

```
TArrayView<Softs::FSolverRigidTransform3> Chaos::FClothingSimulationSolver::GetCollisionBaseTransformsView(int32 CollisionRangeId)
```

[Разбор связанной реализации](symbols-0113.md#sym-112208)

<a id="sym-113123"></a>

## Chaos::FClothingSimulationSolver::GetOldCollisionTransformsView

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 461 · prototype

```
TConstArrayView<Softs::FSolverRigidTransform3> Chaos::FClothingSimulationSolver::GetOldCollisionTransformsView(int32 CollisionRangeId) const
```

[Разбор связанной реализации](symbols-0113.md#sym-112209)

<a id="sym-113124"></a>

## Chaos::FClothingSimulationSolver::GetOldCollisionTransformsView

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 462 · prototype

```
TArrayView<Softs::FSolverRigidTransform3> Chaos::FClothingSimulationSolver::GetOldCollisionTransformsView(int32 CollisionRangeId)
```

[Разбор связанной реализации](symbols-0113.md#sym-112210)

<a id="sym-113125"></a>

## Chaos::FClothingSimulationSolver::GetCollisionTransformsView

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 463 · prototype

```
TConstArrayView<Softs::FSolverRigidTransform3> Chaos::FClothingSimulationSolver::GetCollisionTransformsView(int32 CollisionRangeId) const
```

[Разбор связанной реализации](symbols-0113.md#sym-112211)

<a id="sym-113126"></a>

## Chaos::FClothingSimulationSolver::GetCollisionTransformsView

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 464 · prototype

```
TArrayView<Softs::FSolverRigidTransform3> Chaos::FClothingSimulationSolver::GetCollisionTransformsView(int32 CollisionRangeId)
```

[Разбор связанной реализации](symbols-0113.md#sym-112212)

<a id="sym-113127"></a>

## Chaos::FClothingSimulationSolver::GetCollisionParticleXsView

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 465 · prototype

```
TConstArrayView<Softs::FSolverVec3> Chaos::FClothingSimulationSolver::GetCollisionParticleXsView(int32 CollisionRangeId) const
```

[Разбор связанной реализации](symbols-0113.md#sym-112213)

<a id="sym-113128"></a>

## Chaos::FClothingSimulationSolver::GetCollisionParticleXsView

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 466 · prototype

```
TArrayView<Softs::FSolverVec3> Chaos::FClothingSimulationSolver::GetCollisionParticleXsView(int32 CollisionRangeId)
```

[Разбор связанной реализации](symbols-0113.md#sym-112214)

<a id="sym-113129"></a>

## Chaos::FClothingSimulationSolver::GetCollisionParticleRsView

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 467 · prototype

```
TConstArrayView<Softs::FSolverRotation3> Chaos::FClothingSimulationSolver::GetCollisionParticleRsView(int32 CollisionRangeId) const
```

[Разбор связанной реализации](symbols-0113.md#sym-112215)

<a id="sym-113130"></a>

## Chaos::FClothingSimulationSolver::GetCollisionParticleRsView

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 468 · prototype

```
TArrayView<Softs::FSolverRotation3> Chaos::FClothingSimulationSolver::GetCollisionParticleRsView(int32 CollisionRangeId)
```

[Разбор связанной реализации](symbols-0113.md#sym-112216)

<a id="sym-113131"></a>

## Chaos::FClothingSimulationSolver::GetCollisionGeometryView

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 469 · prototype

```
TConstArrayView<FImplicitObjectPtr> Chaos::FClothingSimulationSolver::GetCollisionGeometryView(int32 CollisionRangeId) const
```

[Разбор связанной реализации](symbols-0113.md#sym-112217)

<a id="sym-113132"></a>

## Chaos::FClothingSimulationSolver::GetCollisionStatusView

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 470 · prototype

```
TConstArrayView<bool> Chaos::FClothingSimulationSolver::GetCollisionStatusView(int32 CollisionRangeId) const
```

[Разбор связанной реализации](symbols-0113.md#sym-112218)

<a id="sym-113133"></a>

## Chaos::FClothingSimulationSolver::GetLastSubframeCollisionTransformsCCDView

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 471 · prototype

```
TConstArrayView<Softs::FSolverRigidTransform3> Chaos::FClothingSimulationSolver::GetLastSubframeCollisionTransformsCCDView(int32 CollisionRangeId) const
```

[Разбор связанной реализации](symbols-0113.md#sym-112219)

<a id="sym-113134"></a>

## Chaos::FClothingSimulationSolver::GetLastSubframeCollisionTransformsCCDView

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 472 · prototype

```
TArrayView<Softs::FSolverRigidTransform3> Chaos::FClothingSimulationSolver::GetLastSubframeCollisionTransformsCCDView(int32 CollisionRangeId)
```

[Разбор связанной реализации](symbols-0113.md#sym-112220)

<a id="sym-113135"></a>

## Chaos::FClothingSimulationSolver::SetCollisionGeometry

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 474 · prototype

```
void Chaos::FClothingSimulationSolver::SetCollisionGeometry(int32 CollisionRangeId,int32 Index,FImplicitObjectPtr && Geometry)
```

[Разбор связанной реализации](symbols-0113.md#sym-112221)

<a id="sym-113136"></a>

## Chaos::FClothingSimulationSolver::GetCollisionContacts

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 476 · prototype

```
const TArray<Softs::FSolverVec3> & Chaos::FClothingSimulationSolver::GetCollisionContacts() const
```

[Разбор связанной реализации](symbols-0113.md#sym-112222)

<a id="sym-113137"></a>

## Chaos::FClothingSimulationSolver::GetCollisionNormals

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 477 · prototype

```
const TArray<Softs::FSolverVec3> & Chaos::FClothingSimulationSolver::GetCollisionNormals() const
```

[Разбор связанной реализации](symbols-0113.md#sym-112224)

<a id="sym-113138"></a>

## Chaos::FClothingSimulationSolver::GetCollisionPhis

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 478 · prototype

```
const TArray<Softs::FSolverReal> & Chaos::FClothingSimulationSolver::GetCollisionPhis() const
```

[Разбор связанной реализации](symbols-0113.md#sym-112223)

<a id="sym-113139"></a>

## Chaos::FClothingSimulationSolver::GetCollisionBoneIndices

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 480 · function

```
const int32 * Chaos::FClothingSimulationSolver::GetCollisionBoneIndices(int32 CollisionRangeId) const
```

AST · строки 480–480

```
480 Возвращает GetCollisionBoneIndicesView(CollisionRangeId).GetData()
```

<a id="sym-113140"></a>

## Chaos::FClothingSimulationSolver::GetCollisionBoneIndices

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 481 · function

```
int32 * Chaos::FClothingSimulationSolver::GetCollisionBoneIndices(int32 CollisionRangeId)
```

AST · строки 481–481

```
481 Возвращает GetCollisionBoneIndicesView(CollisionRangeId).GetData()
```

<a id="sym-113141"></a>

## Chaos::FClothingSimulationSolver::GetCollisionBaseTransforms

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 482 · function

```
const Softs::FSolverRigidTransform3 * Chaos::FClothingSimulationSolver::GetCollisionBaseTransforms(int32 CollisionRangeId) const
```

AST · строки 482–482

```
482 Возвращает GetCollisionBaseTransformsView(CollisionRangeId).GetData()
```

<a id="sym-113142"></a>

## Chaos::FClothingSimulationSolver::GetCollisionBaseTransforms

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 483 · function

```
Softs::FSolverRigidTransform3 * Chaos::FClothingSimulationSolver::GetCollisionBaseTransforms(int32 CollisionRangeId)
```

AST · строки 483–483

```
483 Возвращает GetCollisionBaseTransformsView(CollisionRangeId).GetData()
```

<a id="sym-113143"></a>

## Chaos::FClothingSimulationSolver::GetOldCollisionTransforms

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 484 · function

```
const Softs::FSolverRigidTransform3 * Chaos::FClothingSimulationSolver::GetOldCollisionTransforms(int32 CollisionRangeId) const
```

AST · строки 484–484

```
484 Возвращает GetOldCollisionTransformsView(CollisionRangeId).GetData()
```

<a id="sym-113144"></a>

## Chaos::FClothingSimulationSolver::GetOldCollisionTransforms

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 485 · function

```
Softs::FSolverRigidTransform3 * Chaos::FClothingSimulationSolver::GetOldCollisionTransforms(int32 CollisionRangeId)
```

AST · строки 485–485

```
485 Возвращает GetOldCollisionTransformsView(CollisionRangeId).GetData()
```

<a id="sym-113145"></a>

## Chaos::FClothingSimulationSolver::GetCollisionTransforms

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 486 · function

```
const Softs::FSolverRigidTransform3 * Chaos::FClothingSimulationSolver::GetCollisionTransforms(int32 CollisionRangeId) const
```

AST · строки 486–486

```
486 Возвращает GetCollisionTransformsView(CollisionRangeId).GetData()
```

<a id="sym-113146"></a>

## Chaos::FClothingSimulationSolver::GetCollisionTransforms

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 487 · function

```
Softs::FSolverRigidTransform3 * Chaos::FClothingSimulationSolver::GetCollisionTransforms(int32 CollisionRangeId)
```

AST · строки 487–487

```
487 Возвращает GetCollisionTransformsView(CollisionRangeId).GetData()
```

<a id="sym-113147"></a>

## Chaos::FClothingSimulationSolver::GetCollisionParticleXs

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 488 · function

```
const Softs::FSolverVec3 * Chaos::FClothingSimulationSolver::GetCollisionParticleXs(int32 CollisionRangeId) const
```

AST · строки 488–488

```
488 Возвращает GetCollisionParticleXsView(CollisionRangeId).GetData()
```

<a id="sym-113148"></a>

## Chaos::FClothingSimulationSolver::GetCollisionParticleXs

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 489 · function

```
Softs::FSolverVec3 * Chaos::FClothingSimulationSolver::GetCollisionParticleXs(int32 CollisionRangeId)
```

AST · строки 489–489

```
489 Возвращает GetCollisionParticleXsView(CollisionRangeId).GetData()
```

<a id="sym-113149"></a>

## Chaos::FClothingSimulationSolver::GetCollisionParticleRs

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 490 · function

```
const Softs::FSolverRotation3 * Chaos::FClothingSimulationSolver::GetCollisionParticleRs(int32 CollisionRangeId) const
```

AST · строки 490–490

```
490 Возвращает GetCollisionParticleRsView(CollisionRangeId).GetData()
```

<a id="sym-113150"></a>

## Chaos::FClothingSimulationSolver::GetCollisionParticleRs

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 491 · function

```
Softs::FSolverRotation3 * Chaos::FClothingSimulationSolver::GetCollisionParticleRs(int32 CollisionRangeId)
```

AST · строки 491–491

```
491 Возвращает GetCollisionParticleRsView(CollisionRangeId).GetData()
```

<a id="sym-113151"></a>

## Chaos::FClothingSimulationSolver::GetCollisionGeometry

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 492 · function

```
const FImplicitObjectPtr * Chaos::FClothingSimulationSolver::GetCollisionGeometry(int32 CollisionRangeId) const
```

AST · строки 492–492

```
492 Возвращает GetCollisionGeometryView(CollisionRangeId).GetData()
```

<a id="sym-113152"></a>

## Chaos::FClothingSimulationSolver::GetCollisionStatus

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 493 · function

```
const bool * Chaos::FClothingSimulationSolver::GetCollisionStatus(int32 CollisionRangeId) const
```

AST · строки 493–493

```
493 Возвращает GetCollisionStatusView(CollisionRangeId).GetData()
```

<a id="sym-113153"></a>

## Chaos::FClothingSimulationSolver::GetLastSubframeCollisionTransformsCCD

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 494 · function

```
const Softs::FSolverRigidTransform3 * Chaos::FClothingSimulationSolver::GetLastSubframeCollisionTransformsCCD(int32 CollisionRangeId) const
```

AST · строки 494–497

```
496 Возвращает GetLastSubframeCollisionTransformsCCDView(CollisionRangeId).GetData()
```

<a id="sym-113154"></a>

## Chaos::FClothingSimulationSolver::GetLastSubframeCollisionTransformsCCD

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 498 · function

```
Softs::FSolverRigidTransform3 * Chaos::FClothingSimulationSolver::GetLastSubframeCollisionTransformsCCD(int32 CollisionRangeId)
```

AST · строки 498–501

```
500 Возвращает GetLastSubframeCollisionTransformsCCDView(CollisionRangeId).GetData()
```

<a id="sym-113155"></a>

## Chaos::FClothingSimulationSolver::SetCollisionGeometry

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 506 · function

```
void Chaos::FClothingSimulationSolver::SetCollisionGeometry(int32 Offset,int32 Index,TUniquePtr<Chaos::FImplicitObject> && Geometry)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 506–506

```
506 Вызывает check(false)
```

<a id="sym-113156"></a>

## Chaos::FClothingSimulationSolver::GetCollisionGeometries

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 509 · function

```
const TUniquePtr<Chaos::FImplicitObject> * Chaos::FClothingSimulationSolver::GetCollisionGeometries(int32 Offset) const
```

AST · строки 509–509

```
509 Вызывает check(false)
509 Возвращает nullptr
```

<a id="sym-113157"></a>

## Chaos::FClothingSimulationSolver::GetPerSolverField

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 512 · function

```
FPerSolverFieldSystem & Chaos::FClothingSimulationSolver::GetPerSolverField()
```

Границы Ctags · строки 512–512

```
512 Возвращает PerSolverField
```

<a id="sym-113158"></a>

## Chaos::FClothingSimulationSolver::GetPerSolverField

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 513 · function

```
const FPerSolverFieldSystem & Chaos::FClothingSimulationSolver::GetPerSolverField() const
```

Границы Ctags · строки 513–513

```
513 Возвращает PerSolverField
```

<a id="sym-113159"></a>

## Chaos::FClothingSimulationSolver::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 517 · prototype

```
Chaos::FClothingSimulationSolver::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME(NumIterations,int32)
```

[Одноимённые определения макроса](macros.md#macro-1908)

Комментарий исходника

```
Solver Properties
```

<a id="sym-113160"></a>

## Chaos::FClothingSimulationSolver::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 518 · prototype

```
Chaos::FClothingSimulationSolver::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME(MaxNumIterations,int32)
```

[Одноимённые определения макроса](macros.md#macro-1908)

<a id="sym-113161"></a>

## Chaos::FClothingSimulationSolver::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 519 · prototype

```
Chaos::FClothingSimulationSolver::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME(NumSubsteps,int32)
```

[Одноимённые определения макроса](macros.md#macro-1908)

<a id="sym-113162"></a>

## Chaos::FClothingSimulationSolver::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 520 · prototype

```
Chaos::FClothingSimulationSolver::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME(DynamicSubstepDeltaTime,float)
```

[Одноимённые определения макроса](macros.md#macro-1908)

<a id="sym-113163"></a>

## Chaos::FClothingSimulationSolver::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 521 · prototype

```
Chaos::FClothingSimulationSolver::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME(EnableNumSelfCollisionSubsteps,bool)
```

[Одноимённые определения макроса](macros.md#macro-1908)

<a id="sym-113164"></a>

## Chaos::FClothingSimulationSolver::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 522 · prototype

```
Chaos::FClothingSimulationSolver::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME(NumSelfCollisionSubsteps,int32)
```

[Одноимённые определения макроса](macros.md#macro-1908)

<a id="sym-113165"></a>

## Chaos::FClothingSimulationSolver::Reset

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 525 · prototype

```
void Chaos::FClothingSimulationSolver::Reset()
```

[Разбор связанной реализации](symbols-0113.md#sym-112168)

<a id="sym-113166"></a>

## Chaos::FClothingSimulationSolver::ParticleMassClampAndKinematicStateUpdate

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 528 · prototype

```
void Chaos::FClothingSimulationSolver::ParticleMassClampAndKinematicStateUpdate(Softs::FSolverParticlesRange & Particles,Softs::FSolverReal MinPerParticleMass,const TFunctionRef<bool (int32)> & KinematicPredicate)
```

[Разбор связанной реализации](symbols-0113.md#sym-112232)

Комментарий исходника

```
Begin Force-only methods
```

<a id="sym-113167"></a>

## Chaos::FClothingSimulationSolver::SetParticleMassPerArea

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 529 · prototype

```
Softs::FSolverReal Chaos::FClothingSimulationSolver::SetParticleMassPerArea(Softs::FSolverParticlesRange & Particles,const FTriangleMesh & Mesh)
```

[Разбор связанной реализации](symbols-0113.md#sym-112230)

<a id="sym-113168"></a>

## Chaos::FClothingSimulationSolver::ParticleMassUpdateDensity

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 530 · prototype

```
void Chaos::FClothingSimulationSolver::ParticleMassUpdateDensity(Softs::FSolverParticlesRange & Particles,const FTriangleMesh & Mesh,const Softs::FSolverVec2 & Density,const TConstArrayView<FRealSingle> & DensityMultipliers)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1072](symbols-0113.md#sym-112226) · [строка 1107](symbols-0113.md#sym-112227)

<a id="sym-113169"></a>

## Chaos::FClothingSimulationSolver::ResetParticles

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 534 · prototype

```
void Chaos::FClothingSimulationSolver::ResetParticles()
```

[Разбор связанной реализации](symbols-0113.md#sym-112169)

Комментарий исходника

```
Begin PBD-only methods
```

<a id="sym-113170"></a>

## Chaos::FClothingSimulationSolver::ResetCollisionParticles

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 535 · prototype

```
void Chaos::FClothingSimulationSolver::ResetCollisionParticles(int32 InCollisionParticlesOffset=0)
```

[Разбор связанной реализации](symbols-0113.md#sym-112170)

<a id="sym-113171"></a>

## Chaos::FClothingSimulationSolver::ParticleMassClampAndKinematicStateUpdate

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 536 · prototype

```
void Chaos::FClothingSimulationSolver::ParticleMassClampAndKinematicStateUpdate(int32 Offset,int32 Size,Softs::FSolverReal MinPerParticleMass,const TFunctionRef<bool (int32)> & KinematicPredicate)
```

[Разбор связанной реализации](symbols-0113.md#sym-112235)

<a id="sym-113172"></a>

## Chaos::FClothingSimulationSolver::SetParticleMassPerArea

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 537 · prototype

```
Softs::FSolverReal Chaos::FClothingSimulationSolver::SetParticleMassPerArea(int32 Offset,int32 Size,const FTriangleMesh & Mesh)
```

[Разбор связанной реализации](symbols-0113.md#sym-112233)

<a id="sym-113173"></a>

## Chaos::FClothingSimulationSolver::ParticleMassUpdateDensity

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 538 · prototype

```
void Chaos::FClothingSimulationSolver::ParticleMassUpdateDensity(const FTriangleMesh & Mesh,int32 Offset,int32 Size,const Softs::FSolverVec2 & Density,const TConstArrayView<FRealSingle> & DensityMultipliers)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1072](symbols-0113.md#sym-112226) · [строка 1107](symbols-0113.md#sym-112227)

<a id="sym-113174"></a>

## Chaos::FClothingSimulationSolver::ApplyPreSimulationTransforms

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 541 · prototype

```
void Chaos::FClothingSimulationSolver::ApplyPreSimulationTransforms()
```

[Разбор связанной реализации](symbols-0113.md#sym-112252)

<a id="sym-113175"></a>

## Chaos::FClothingSimulationSolver::PreSubstep

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 542 · prototype

```
void Chaos::FClothingSimulationSolver::PreSubstep(const Softs::FSolverReal InterpolationAlpha,bool bDetectSelfCollisions)
```

[Разбор связанной реализации](symbols-0113.md#sym-112258)

<a id="sym-113176"></a>

## Chaos::FClothingSimulationSolver::UpdateSolverField

Plugins/ChaosCloth/Source/ChaosCloth/Public/ChaosCloth/ChaosClothingSimulationSolver.h, строка 545 · prototype

```
void Chaos::FClothingSimulationSolver::UpdateSolverField()
```

[Разбор связанной реализации](symbols-0113.md#sym-112263)

Комментарий исходника

```
Update the solver field forces/velocities at the particles location
```

<a id="sym-113177"></a>

## IMPLEMENT_MODULE

Plugins/ChaosCloth/Source/ChaosClothEditor/Private/ChaosClothEditor/ChaosClothEditorModule.cpp, строка 11 · prototype

```
IMPLEMENT_MODULE(FChaosClothEditorModule,ChaosClothEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-113178"></a>

## DEFINE_LOG_CATEGORY

Plugins/ChaosCloth/Source/ChaosClothEditor/Private/ChaosClothEditor/ChaosClothEditorModule.cpp, строка 12 · prototype

```
DEFINE_LOG_CATEGORY(LogChaosClothEditor)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-113179"></a>

## FChaosClothEditorModule::StartupModule

Plugins/ChaosCloth/Source/ChaosClothEditor/Private/ChaosClothEditor/ChaosClothEditorModule.cpp, строка 14 · function

```
void FChaosClothEditorModule::StartupModule()
```

AST · строки 14–25

```
16 Вызывает IModularFeatures::Get().RegisterModularFeature(FClothingSystemEditorInterfaceModule::ExtenderFeatureName, &ChaosEditorExtender)
19 Объявляет — FPropertyEditorModule* const PropertyModule = FModuleManager::GetModulePtr<FPropertyEditorModule>("PropertyEditor");
20 Если (PropertyModule)
23   Вызывает PropertyModule->RegisterCustomPropertyTypeLayout("ChaosClothWeightedValue", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FChaosClothWeightedValueCustomization::MakeInstance))
```

<a id="sym-113180"></a>

## FChaosClothEditorModule::ShutdownModule

Plugins/ChaosCloth/Source/ChaosClothEditor/Private/ChaosClothEditor/ChaosClothEditorModule.cpp, строка 27 · function

```
void FChaosClothEditorModule::ShutdownModule()
```

AST · строки 27–37

```
29 Вызывает IModularFeatures::Get().RegisterModularFeature(FClothingSystemEditorInterfaceModule::ExtenderFeatureName, &ChaosEditorExtender)
32 Объявляет — FPropertyEditorModule* const PropertyModule = FModuleManager::GetModulePtr<FPropertyEditorModule>("PropertyEditor");
33 Если (PropertyModule)
35   Вызывает PropertyModule->UnregisterCustomPropertyTypeLayout("ChaosClothWeightedValue")
```

<a id="sym-113181"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/ChaosCloth/Source/ChaosClothEditor/Private/ChaosClothEditor/ChaosClothEditorPrivate.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogChaosClothEditor,Verbose,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-113182"></a>

## FChaosClothWeightedValueCustomization::MakeInstance

Plugins/ChaosCloth/Source/ChaosClothEditor/Private/ChaosClothEditor/ChaosClothWeightedValueCustomization.cpp, строка 11 · function

```
TSharedRef<IPropertyTypeCustomization> FChaosClothWeightedValueCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FChaosClothWeightedValueCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11–14

```
13 Возвращает MakeShareable(new FChaosClothWeightedValueCustomization)
```

<a id="sym-113183"></a>

## FChaosClothWeightedValueCustomization::FChaosClothWeightedValueCustomization

Plugins/ChaosCloth/Source/ChaosClothEditor/Private/ChaosClothEditor/ChaosClothWeightedValueCustomization.cpp, строка 16 · function

```
FChaosClothWeightedValueCustomization::FChaosClothWeightedValueCustomization()
```

AST · строки 16–18

```
17 Пустое тело функции.
```

<a id="sym-113184"></a>

## FChaosClothWeightedValueCustomization::~FChaosClothWeightedValueCustomization

Plugins/ChaosCloth/Source/ChaosClothEditor/Private/ChaosClothEditor/ChaosClothWeightedValueCustomization.cpp, строка 20 · function

```
FChaosClothWeightedValueCustomization::~FChaosClothWeightedValueCustomization()
```

AST · строки 20–22

```
21 Пустое тело функции.
```

<a id="sym-113185"></a>

## FChaosClothWeightedValueCustomization::MakeChildWidget

Plugins/ChaosCloth/Source/ChaosClothEditor/Private/ChaosClothEditor/ChaosClothWeightedValueCustomization.cpp, строка 24 · function

```
TSharedRef<SWidget> FChaosClothWeightedValueCustomization::MakeChildWidget(TSharedRef<IPropertyHandle> & StructurePropertyHandle,TSharedRef<IPropertyHandle> & PropertyHandle)
```

AST · строки 24–37

```
28 Объявляет — const FFieldClass* PropertyClass = PropertyHandle->GetPropertyClass();
30 Если (PropertyClass == FFloatProperty::StaticClass())
32   Возвращает MakeNumericWidget<float>(StructurePropertyHandle, PropertyHandle)
35 Вызывает UE_LOGF(LogChaosClothEditor, Fatal, "Weighted values part of this customization must be floating point values in the unit interval.")
36 Возвращает SNullWidget::NullWidget
```

<a id="sym-113186"></a>

## FChaosClothWeightedValueCustomization::MakeNumericWidget

Plugins/ChaosCloth/Source/ChaosClothEditor/Private/ChaosClothEditor/ChaosClothWeightedValueCustomization.cpp, строка 40 · function

```
TSharedRef<SWidget> FChaosClothWeightedValueCustomization::MakeNumericWidget(TSharedRef<IPropertyHandle> & StructurePropertyHandle,TSharedRef<IPropertyHandle> & PropertyHandle)
```

AST · строки 40–86

```
44 Объявляет — TOptional<NumericType> MinValue, MaxValue, SliderMinValue, SliderMaxValue;
45 Объявляет — NumericType SliderExponent, Delta;
46 Объявляет — float ShiftMultiplier = 10.f;
47 Объявляет — float CtrlMultiplier = 0.1f;
48 Объявляет — bool SupportDynamicSliderMaxValue = false;
49 Объявляет — bool SupportDynamicSliderMinValue = false;
51 Вызывает ExtractNumericMetadata(StructurePropertyHandle, MinValue, MaxValue, SliderMinValue, SliderMaxValue, SliderExponent, Delta, ShiftMultiplier, CtrlMultiplier, SupportDynamicSliderMaxValue, SupportDynamicSliderMinValue)
53 Объявляет — TWeakPtr<IPropertyHandle> WeakHandlePtr = PropertyHandle;
55 Возвращает SNew(SNumericEntryBox<NumericType>) .IsEnabled(this, &FMathStructCustomization::IsValueEnabled, WeakHandlePtr) .EditableTextBoxStyle(&FCoreStyle::Get().GetWidgetStyle<FEditableTextBoxStyle>("NormalEditableTextBox")) .Value(this, &FChaosClothWeightedValueCustomization::OnGetValue, WeakHandlePtr) .Font(IDetailLayoutBuilder::GetDetailFont()) .UndeterminedString(NSLOCTEXT("PropertyEditor", "MultipleValues", "Multiple Values")) .OnValueCommitted(this, &FChaosClothWeightedValueCustomization::OnValueCommitted<NumericType>, WeakHandlePtr) .OnValueChanged(this, &FChaosClothWeightedValueCustomization::OnValueChanged<NumericType>, WeakHandlePtr) .OnBeginSliderMovement(this, &FChaosClothWeightedValueCustomization::OnBeginSliderMovement) .OnEndSliderMovement(this, &FChaosClothWeightedValueCustomization::OnEndSliderMovement<NumericType>) .LabelVAlign(VAlign_Center) // Only allow spin on handles with one object. Otherwise it is not clear what value to spin .AllowSpin(PropertyHandle->GetNumOuterObjects() < 2) .ShiftMultiplier(ShiftMultiplier) .CtrlMultiplier(CtrlMultiplier) .SupportDynamicSliderMaxValue(SupportDynamicSliderMaxValue) .SupportDynamicSliderMinValue(SupportDynamicSliderMinValue) .OnDynamicSliderMaxValueChanged(this, &FChaosClothWeightedValueCustomization::OnDynamicSliderMaxValueChanged<NumericType>) .OnDynamicSliderMinValueChanged(this, &FChaosClothWeightedValueCustomization::OnDynamicSliderMinValueChanged<NumericType>) .MinValue(MinValue) .MaxValue(MaxValue) .MinSliderValue(SliderMinValue) .MaxSliderValue(SliderMaxValue) .SliderExponent(SliderExponent) .Delta(Delta) .Label() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(FText::FromString(PropertyHandle->GetMetaData(TEXT("ChaosClothShortName")))) // Case specific metadata, uses ChaosCloth prefix to avoid conflict with future engine extensions ]
```

<a id="sym-113187"></a>

## FChaosClothWeightedValueCustomization::ExtractNumericMetadata

Plugins/ChaosCloth/Source/ChaosClothEditor/Private/ChaosClothEditor/ChaosClothWeightedValueCustomization.cpp, строка 91 · function

```
void FChaosClothWeightedValueCustomization::ExtractNumericMetadata(TSharedRef<IPropertyHandle> & PropertyHandle,TOptional<NumericType> & MinValue,TOptional<NumericType> & MaxValue,TOptional<NumericType> & SliderMinValue,TOptional<NumericType> & SliderMaxValue,NumericType & SliderExponent,NumericType & Delta,float & ShiftMultiplier,float & CtrlMultiplier,bool & SupportDynamicSliderMaxValue,bool & SupportDynamicSliderMinValue)
```

AST · строки 91–164

```
93 Объявляет — FProperty* Property = PropertyHandle->GetProperty();
95 Объявляет — const FString& MetaUIMinString = Property->GetMetaData(TEXT("UIMin"));
96 Объявляет — const FString& MetaUIMaxString = Property->GetMetaData(TEXT("UIMax"));
97 Объявляет — const FString& SliderExponentString = Property->GetMetaData(TEXT("SliderExponent"));
98 Объявляет — const FString& DeltaString = Property->GetMetaData(TEXT("Delta"));
99 Объявляет — const FString& ShiftMultiplierString = Property->GetMetaData(TEXT("ShiftMultiplier"));
100 Объявляет — const FString& CtrlMultiplierString = Property->GetMetaData(TEXT("CtrlMultiplier"));
101 Объявляет — const FString& SupportDynamicSliderMaxValueString = Property->GetMetaData(TEXT("SupportDynamicSliderMaxValue"));
102 Объявляет — const FString& SupportDynamicSliderMinValueString = Property->GetMetaData(TEXT("SupportDynamicSliderMinValue"));
103 Объявляет — const FString& ClampMinString = Property->GetMetaData(TEXT("ClampMin"));
104 Объявляет — const FString& ClampMaxString = Property->GetMetaData(TEXT("ClampMax"));
107 Объявляет — const FString& UIMinString = MetaUIMinString.Len() ? MetaUIMinString : ClampMinString;
108 Объявляет — const FString& UIMaxString = MetaUIMaxString.Len() ? MetaUIMaxString : ClampMaxString;
110 Объявляет — NumericType ClampMin = TNumericLimits<NumericType>::Lowest();
111 Объявляет — NumericType ClampMax = TNumericLimits<NumericType>::Max();
113 Если (!ClampMinString.IsEmpty())
115   Вызывает TTypeFromString<NumericType>::FromString(ClampMin, *ClampMinString)
118 Если (!ClampMaxString.IsEmpty())
120   Вызывает TTypeFromString<NumericType>::FromString(ClampMax, *ClampMaxString)
123 Объявляет — NumericType UIMin = TNumericLimits<NumericType>::Lowest();
124 Объявляет — NumericType UIMax = TNumericLimits<NumericType>::Max();
125 Вызывает TTypeFromString<NumericType>::FromString(UIMin, *UIMinString)
126 Вызывает TTypeFromString<NumericType>::FromString(UIMax, *UIMaxString)
128 Записывает в SliderExponent значение NumericType(1)
130 Если (SliderExponentString.Len())
132   Вызывает TTypeFromString<NumericType>::FromString(SliderExponent, *SliderExponentString)
135 Записывает в Delta значение NumericType(0)
137 Если (DeltaString.Len())
139   Вызывает TTypeFromString<NumericType>::FromString(Delta, *DeltaString)
142 Записывает в ShiftMultiplier значение 10.f
143 Если (ShiftMultiplierString.Len())
145   Вызывает TTypeFromString<float>::FromString(ShiftMultiplier, *ShiftMultiplierString)
148 Записывает в CtrlMultiplier значение 0.1f
149 Если (CtrlMultiplierString.Len())
151   Вызывает TTypeFromString<float>::FromString(CtrlMultiplier, *CtrlMultiplierString)
154 Объявляет — const NumericType ActualUIMin = FMath::Max(UIMin, ClampMin);
155 Объявляет — const NumericType ActualUIMax = FMath::Min(UIMax, ClampMax);
157 Записывает в MinValue значение ClampMinString.Len() ? ClampMin : TOptional<NumericType>()
158 Записывает в MaxValue значение ClampMaxString.Len() ? ClampMax : TOptional<NumericType>()
159 Записывает в SliderMinValue значение (UIMinString.Len()) ? ActualUIMin : TOptional<NumericType>()
160 Записывает в SliderMaxValue значение (UIMaxString.Len()) ? ActualUIMax : TOptional<NumericType>()
162 Записывает в SupportDynamicSliderMaxValue значение SupportDynamicSliderMaxValueString.Len() > 0 && SupportDynamicSliderMaxValueString.ToBool()
163 Записывает в SupportDynamicSliderMinValue значение SupportDynamicSliderMinValueString.Len() > 0 && SupportDynamicSliderMinValueString.ToBool()
```

<a id="sym-113188"></a>

## FChaosClothWeightedValueCustomization::OnGetValue

Plugins/ChaosCloth/Source/ChaosClothEditor/Private/ChaosClothEditor/ChaosClothWeightedValueCustomization.cpp, строка 167 · function

```
TOptional<NumericType> FChaosClothWeightedValueCustomization::OnGetValue(TWeakPtr<IPropertyHandle> WeakHandlePtr) const
```

AST · строки 167–177

```
169 Объявляет — NumericType NumericVal = 0;
170 Если (WeakHandlePtr.Pin()->GetValue(NumericVal) == FPropertyAccess::Success)
172   Возвращает TOptional<NumericType>(NumericVal)
176 Возвращает TOptional<NumericType>()
```

<a id="sym-113189"></a>

## FChaosClothWeightedValueCustomization::OnValueCommitted

Plugins/ChaosCloth/Source/ChaosClothEditor/Private/ChaosClothEditor/ChaosClothWeightedValueCustomization.cpp, строка 180 · function

```
void FChaosClothWeightedValueCustomization::OnValueCommitted(NumericType NewValue,ETextCommit::Type CommitType,TWeakPtr<IPropertyHandle> WeakHandlePtr)
```

AST · строки 180–184

```
182 Объявляет — EPropertyValueSetFlags::Type Flags = EPropertyValueSetFlags::DefaultFlags;
183 Вызывает SetValue(NewValue, Flags, WeakHandlePtr)
```

<a id="sym-113190"></a>

## FChaosClothWeightedValueCustomization::OnValueChanged

Plugins/ChaosCloth/Source/ChaosClothEditor/Private/ChaosClothEditor/ChaosClothWeightedValueCustomization.cpp, строка 188 · function

```
void FChaosClothWeightedValueCustomization::OnValueChanged(NumericType NewValue,TWeakPtr<IPropertyHandle> WeakHandlePtr)
```

AST · строки 188–195

```
190 Если (bIsUsingSlider)
192   Объявляет — EPropertyValueSetFlags::Type Flags = EPropertyValueSetFlags::InteractiveChange;
193   Вызывает SetValue(NewValue, Flags, WeakHandlePtr)
```

<a id="sym-113191"></a>

## FChaosClothWeightedValueCustomization::SetValue

Plugins/ChaosCloth/Source/ChaosClothEditor/Private/ChaosClothEditor/ChaosClothWeightedValueCustomization.cpp, строка 198 · function

```
void FChaosClothWeightedValueCustomization::SetValue(NumericType NewValue,EPropertyValueSetFlags::Type Flags,TWeakPtr<IPropertyHandle> WeakHandlePtr)
```

AST · строки 198–249

```
200 Если (bPreserveScaleRatio)
203   Объявляет — TArray<FString> OldValues;
204   Если (WeakHandlePtr.Pin()->GetPerObjectValues(OldValues) == FPropertyAccess::Success)
207     Цикл — for (int32 OutputIndex = 0; OutputIndex < OldValues.Num(); ++OutputIndex)
209       Объявляет — NumericType OldValue;
210       Вызывает TTypeFromString<NumericType>::FromString(OldValue, *OldValues[OutputIndex])
213       Объявляет — NumericType Ratio = OldValue == 0 ? NewValue : NewValue / OldValue;
214       Если (Ratio == 0)
216         Записывает в Ratio значение NewValue
220       Цикл — for (int32 ChildIndex = 0; ChildIndex < SortedChildHandles.Num(); ++ChildIndex)
223         Объявляет — TSharedRef<IPropertyHandle> ChildHandle = SortedChildHandles[ChildIndex];
224         Если (ChildHandle != WeakHandlePtr.Pin())
227           Объявляет — TArray<FString> ObjectChildValues;
228           Если (ChildHandle->GetPerObjectValues(ObjectChildValues) == FPropertyAccess::Success)
231             Цикл — for (int32 ChildOutputIndex = 0; ChildOutputIndex < ObjectChildValues.Num(); ++ChildOutputIndex)
233               Объявляет — NumericType ChildOldValue;
234               Вызывает TTypeFromString<NumericType>::FromString(ChildOldValue, *ObjectChildValues[ChildOutputIndex])
236               Объявляет — NumericType ChildNewValue = ChildOldValue * Ratio;
237               Записывает в ObjectChildValues[ChildOutputIndex] значение TTypeToString<NumericType>::ToSanitizedString(ChildNewValue)
240             Вызывает ChildHandle->SetPerObjectValues(ObjectChildValues)
248 Вызывает WeakHandlePtr.Pin()->SetValue(NewValue, Flags)
```

<a id="sym-113192"></a>

## FChaosClothWeightedValueCustomization::OnBeginSliderMovement

Plugins/ChaosCloth/Source/ChaosClothEditor/Private/ChaosClothEditor/ChaosClothWeightedValueCustomization.cpp, строка 251 · function

```
void FChaosClothWeightedValueCustomization::OnBeginSliderMovement()
```

AST · строки 251–256

```
253 Записывает в bIsUsingSlider значение true
255 Вызывает GEditor->BeginTransaction(LOCTEXT("SetVectorProperty", "Set Vector Property"))
```

<a id="sym-113193"></a>

## FChaosClothWeightedValueCustomization::OnEndSliderMovement

Plugins/ChaosCloth/Source/ChaosClothEditor/Private/ChaosClothEditor/ChaosClothWeightedValueCustomization.cpp, строка 260 · function

```
void FChaosClothWeightedValueCustomization::OnEndSliderMovement(NumericType NewValue)
```

AST · строки 260–265

```
262 Записывает в bIsUsingSlider значение false
264 Вызывает GEditor->EndTransaction()
```

<a id="sym-113194"></a>

## FChaosClothWeightedValueCustomization::OnDynamicSliderMaxValueChanged

Plugins/ChaosCloth/Source/ChaosClothEditor/Private/ChaosClothEditor/ChaosClothWeightedValueCustomization.cpp, строка 268 · function

```
void FChaosClothWeightedValueCustomization::OnDynamicSliderMaxValueChanged(NumericType NewMaxSliderValue,TWeakPtr<SWidget> InValueChangedSourceWidget,bool IsOriginator,bool UpdateOnlyIfHigher)
```

AST · строки 268–297

```
270 Перебор — for (TWeakPtr<SWidget>& Widget : NumericEntryBoxWidgetList)
272   Объявляет — TSharedPtr<SNumericEntryBox<NumericType>> NumericBox = StaticCastSharedPtr<SNumericEntryBox<NumericType>>(Widget.Pin());
274   Если (NumericBox.IsValid())
276     Объявляет — TSharedPtr<SSpinBox<NumericType>> SpinBox = StaticCastSharedPtr<SSpinBox<NumericType>>(NumericBox->GetSpinBox());
278     Если (SpinBox.IsValid())
280       Если (SpinBox != InValueChangedSourceWidget)
282         Если ((NewMaxSliderValue > SpinBox->GetMaxSliderValue() && UpdateOnlyIfHigher) || !UpdateOnlyIfHigher)
285           Вызывает verifySlow(!SpinBox->IsMaxSliderValueBound())
286           Вызывает SpinBox->SetMaxSliderValue(NewMaxSliderValue)
293 Если (IsOriginator)
295   Вызывает OnNumericEntryBoxDynamicSliderMaxValueChanged.Broadcast((float)NewMaxSliderValue, InValueChangedSourceWidget, false, UpdateOnlyIfHigher)
```

<a id="sym-113195"></a>

## FChaosClothWeightedValueCustomization::OnDynamicSliderMinValueChanged

Plugins/ChaosCloth/Source/ChaosClothEditor/Private/ChaosClothEditor/ChaosClothWeightedValueCustomization.cpp, строка 300 · function

```
void FChaosClothWeightedValueCustomization::OnDynamicSliderMinValueChanged(NumericType NewMinSliderValue,TWeakPtr<SWidget> InValueChangedSourceWidget,bool IsOriginator,bool UpdateOnlyIfLower)
```

AST · строки 300–329

```
302 Перебор — for (TWeakPtr<SWidget>& Widget : NumericEntryBoxWidgetList)
304   Объявляет — TSharedPtr<SNumericEntryBox<NumericType>> NumericBox = StaticCastSharedPtr<SNumericEntryBox<NumericType>>(Widget.Pin());
306   Если (NumericBox.IsValid())
308     Объявляет — TSharedPtr<SSpinBox<NumericType>> SpinBox = StaticCastSharedPtr<SSpinBox<NumericType>>(NumericBox->GetSpinBox());
310     Если (SpinBox.IsValid())
312       Если (SpinBox != InValueChangedSourceWidget)
314         Если ((NewMinSliderValue < SpinBox->GetMinSliderValue() && UpdateOnlyIfLower) || !UpdateOnlyIfLower)
317           Вызывает verifySlow(!SpinBox->IsMinSliderValueBound())
318           Вызывает SpinBox->SetMinSliderValue(NewMinSliderValue)
325 Если (IsOriginator)
327   Вызывает OnNumericEntryBoxDynamicSliderMinValueChanged.Broadcast((float)NewMinSliderValue, InValueChangedSourceWidget, false, UpdateOnlyIfLower)
```

<a id="sym-113196"></a>

## FChaosClothWeightedValueCustomization::MakeInstance

Plugins/ChaosCloth/Source/ChaosClothEditor/Private/ChaosClothEditor/ChaosClothWeightedValueCustomization.h, строка 18 · prototype

```
TSharedRef<IPropertyTypeCustomization> FChaosClothWeightedValueCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0114.md#sym-113182)

<a id="sym-113197"></a>

## FChaosClothWeightedValueCustomization::FChaosClothWeightedValueCustomization

Plugins/ChaosCloth/Source/ChaosClothEditor/Private/ChaosClothEditor/ChaosClothWeightedValueCustomization.h, строка 20 · prototype

```
FChaosClothWeightedValueCustomization::FChaosClothWeightedValueCustomization()
```

[Разбор связанной реализации](symbols-0114.md#sym-113183)

<a id="sym-113198"></a>

## FChaosClothWeightedValueCustomization::MakeChildWidget

Plugins/ChaosCloth/Source/ChaosClothEditor/Private/ChaosClothEditor/ChaosClothWeightedValueCustomization.h, строка 24 · prototype

```
TSharedRef<SWidget> FChaosClothWeightedValueCustomization::MakeChildWidget(TSharedRef<IPropertyHandle> & StructurePropertyHandle,TSharedRef<IPropertyHandle> & PropertyHandle)
```

[Разбор связанной реализации](symbols-0114.md#sym-113185)

<a id="sym-113199"></a>

## FChaosClothWeightedValueCustomization::ExtractNumericMetadata

Plugins/ChaosCloth/Source/ChaosClothEditor/Private/ChaosClothEditor/ChaosClothWeightedValueCustomization.h, строка 29 · prototype

```
void FChaosClothWeightedValueCustomization::ExtractNumericMetadata(TSharedRef<IPropertyHandle> & PropertyHandle,TOptional<NumericType> & MinValue,TOptional<NumericType> & MaxValue,TOptional<NumericType> & SliderMinValue,TOptional<NumericType> & SliderMaxValue,NumericType & SliderExponent,NumericType & Delta,float & ShiftMultiplier,float & CtrlMultiplier,bool & SupportDynamicSliderMaxValue,bool & SupportDynamicSliderMinValue)
```

[Разбор связанной реализации](symbols-0114.md#sym-113187)

Комментарий исходника

```
Have to duplicate all protected templates from FMathStructCustomization, since they are not correctly exported
```

<a id="sym-113200"></a>

## FChaosClothWeightedValueCustomization::MakeNumericWidget

Plugins/ChaosCloth/Source/ChaosClothEditor/Private/ChaosClothEditor/ChaosClothWeightedValueCustomization.h, строка 32 · prototype

```
TSharedRef<SWidget> FChaosClothWeightedValueCustomization::MakeNumericWidget(TSharedRef<IPropertyHandle> & StructurePropertyHandle,TSharedRef<IPropertyHandle> & PropertyHandle)
```

[Разбор связанной реализации](symbols-0114.md#sym-113186)

<a id="sym-113201"></a>

## FChaosClothWeightedValueCustomization::OnGetValue

Plugins/ChaosCloth/Source/ChaosClothEditor/Private/ChaosClothEditor/ChaosClothWeightedValueCustomization.h, строка 35 · prototype

```
TOptional<NumericType> FChaosClothWeightedValueCustomization::OnGetValue(TWeakPtr<IPropertyHandle> WeakHandlePtr) const
```

[Разбор связанной реализации](symbols-0114.md#sym-113188)

<a id="sym-113202"></a>

## FChaosClothWeightedValueCustomization::OnValueCommitted

Plugins/ChaosCloth/Source/ChaosClothEditor/Private/ChaosClothEditor/ChaosClothWeightedValueCustomization.h, строка 38 · prototype

```
void FChaosClothWeightedValueCustomization::OnValueCommitted(NumericType NewValue,ETextCommit::Type CommitType,TWeakPtr<IPropertyHandle> WeakHandlePtr)
```

[Разбор связанной реализации](symbols-0114.md#sym-113189)

<a id="sym-113203"></a>

## FChaosClothWeightedValueCustomization::OnValueChanged

Plugins/ChaosCloth/Source/ChaosClothEditor/Private/ChaosClothEditor/ChaosClothWeightedValueCustomization.h, строка 41 · prototype

```
void FChaosClothWeightedValueCustomization::OnValueChanged(NumericType NewValue,TWeakPtr<IPropertyHandle> WeakHandlePtr)
```

[Разбор связанной реализации](symbols-0114.md#sym-113190)

<a id="sym-113204"></a>

## FChaosClothWeightedValueCustomization::SetValue

Plugins/ChaosCloth/Source/ChaosClothEditor/Private/ChaosClothEditor/ChaosClothWeightedValueCustomization.h, строка 44 · prototype

```
void FChaosClothWeightedValueCustomization::SetValue(NumericType NewValue,EPropertyValueSetFlags::Type Flags,TWeakPtr<IPropertyHandle> WeakHandlePtr)
```

[Разбор связанной реализации](symbols-0114.md#sym-113191)

<a id="sym-113205"></a>

## FChaosClothWeightedValueCustomization::OnBeginSliderMovement

Plugins/ChaosCloth/Source/ChaosClothEditor/Private/ChaosClothEditor/ChaosClothWeightedValueCustomization.h, строка 46 · prototype

```
void FChaosClothWeightedValueCustomization::OnBeginSliderMovement()
```

[Разбор связанной реализации](symbols-0114.md#sym-113192)

<a id="sym-113206"></a>

## FChaosClothWeightedValueCustomization::OnEndSliderMovement

Plugins/ChaosCloth/Source/ChaosClothEditor/Private/ChaosClothEditor/ChaosClothWeightedValueCustomization.h, строка 49 · prototype

```
void FChaosClothWeightedValueCustomization::OnEndSliderMovement(NumericType NewValue)
```

[Разбор связанной реализации](symbols-0114.md#sym-113193)

<a id="sym-113207"></a>

## FChaosClothWeightedValueCustomization::OnDynamicSliderMaxValueChanged

Plugins/ChaosCloth/Source/ChaosClothEditor/Private/ChaosClothEditor/ChaosClothWeightedValueCustomization.h, строка 52 · prototype

```
void FChaosClothWeightedValueCustomization::OnDynamicSliderMaxValueChanged(NumericType NewMaxSliderValue,TWeakPtr<SWidget> InValueChangedSourceWidget,bool IsOriginator,bool UpdateOnlyIfHigher)
```

[Разбор связанной реализации](symbols-0114.md#sym-113194)

<a id="sym-113208"></a>

## FChaosClothWeightedValueCustomization::OnDynamicSliderMinValueChanged

Plugins/ChaosCloth/Source/ChaosClothEditor/Private/ChaosClothEditor/ChaosClothWeightedValueCustomization.h, строка 55 · prototype

```
void FChaosClothWeightedValueCustomization::OnDynamicSliderMinValueChanged(NumericType NewMinSliderValue,TWeakPtr<SWidget> InValueChangedSourceWidget,bool IsOriginator,bool UpdateOnlyIfLower)
```

[Разбор связанной реализации](symbols-0114.md#sym-113195)

<a id="sym-113209"></a>

## Chaos::DECLARE_DELEGATE_TwoParams

Plugins/ChaosCloth/Source/ChaosClothEditor/Private/ChaosClothEditor/ChaosSimulationEditorExtender.cpp, строка 19 · prototype

```
Chaos::DECLARE_DELEGATE_TwoParams(FClothVisualizationDebugDraw,const::Chaos::FClothVisualizationNoGC &,const::Chaos::FClothVisualizationNoGC::FDrawContext &)
```

Явное объявление · строки 19–19

```
Объявляет одноадресный делегат. Аргументы объявления — (FClothVisualizationDebugDraw,const::Chaos::FClothVisualizationNoGC &,const::Chaos::FClothVisualizationNoGC::FDrawContext &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-113210"></a>

## Chaos::DECLARE_DELEGATE_TwoParams

Plugins/ChaosCloth/Source/ChaosClothEditor/Private/ChaosClothEditor/ChaosSimulationEditorExtender.cpp, строка 20 · prototype

```
Chaos::DECLARE_DELEGATE_TwoParams(FClothVisualizationDebugDrawTexts,const::Chaos::FClothVisualizationNoGC &,const::Chaos::FClothVisualizationNoGC::FDrawTextsContext &)
```

Явное объявление · строки 20–20

```
Объявляет одноадресный делегат. Аргументы объявления — (FClothVisualizationDebugDrawTexts,const::Chaos::FClothVisualizationNoGC &,const::Chaos::FClothVisualizationNoGC::FDrawTextsContext &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-113211"></a>

## Chaos::FVisualizationOption::FVisualizationOption

Plugins/ChaosCloth/Source/ChaosClothEditor/Private/ChaosClothEditor/ChaosSimulationEditorExtender.cpp, строка 40 · function

```
Chaos::FVisualizationOption::FVisualizationOption(const FClothVisualizationDebugDraw & InDebugDrawFunction,const TCHAR * ConsoleName,const FText & InDisplayName,const FText & InToolTip,bool bInDisablesSimulation=false,bool bInHidesClothSections=false)
```

AST · строки 40–48

```
41 Инициализирует — : DebugDrawFunction(InDebugDrawFunction) , DebugDrawTextsFunction(nullptr) , DisplayName(InDisplayName) , ToolTip(InToolTip) , bDisablesSimulation(bInDisablesSimulation) , bHidesClothSections(bInHidesClothSections) , ConsoleVariable(IConsoleManager::Get().RegisterConsoleVariable(ConsoleName, false, *InToolTip.ToString(), 0))
48 Пустое тело функции.
```

<a id="sym-113212"></a>

## Chaos::FVisualizationOption::FVisualizationOption

Plugins/ChaosCloth/Source/ChaosClothEditor/Private/ChaosClothEditor/ChaosSimulationEditorExtender.cpp, строка 50 · function

```
Chaos::FVisualizationOption::FVisualizationOption(const FClothVisualizationDebugDrawTexts & InDebugDrawTextsFunction,const TCHAR * ConsoleName,const FText & InDisplayName,const FText & InToolTip,bool bInDisablesSimulation=false,bool bInHidesClothSections=false)
```

AST · строки 50–58

```
51 Инициализирует — : DebugDrawFunction(nullptr) , DebugDrawTextsFunction(InDebugDrawTextsFunction) , DisplayName(InDisplayName) , ToolTip(InToolTip) , bDisablesSimulation(bInDisablesSimulation) , bHidesClothSections(bInHidesClothSections) , ConsoleVariable(IConsoleManager::Get().RegisterConsoleVariable(ConsoleName, false, *InToolTip.ToString(), 0))
58 Пустое тело функции.
```

<a id="sym-113213"></a>

## Chaos::FVisualizationOption::~FVisualizationOption

Plugins/ChaosCloth/Source/ChaosClothEditor/Private/ChaosClothEditor/ChaosSimulationEditorExtender.cpp, строка 60 · function

```
Chaos::FVisualizationOption::~FVisualizationOption()
```

AST · строки 60–63

```
62 Вызывает IConsoleManager::Get().UnregisterConsoleObject(ConsoleVariable)
```

<a id="sym-113214"></a>

## Chaos::FVisualizationOption::IsConsoleVariableEnabled

Plugins/ChaosCloth/Source/ChaosClothEditor/Private/ChaosClothEditor/ChaosSimulationEditorExtender.cpp, строка 65 · function

```
bool Chaos::FVisualizationOption::IsConsoleVariableEnabled() const
```

AST · строки 65–65

```
65 Возвращает ConsoleVariable->AsVariableBool()->GetValueOnGameThread()
```

<a id="sym-113215"></a>

## Chaos::__anon7797f97d0102

Plugins/ChaosCloth/Source/ChaosClothEditor/Private/ChaosClothEditor/ChaosSimulationEditorExtender.cpp, строка 72 · function

```
Chaos::__anon7797f97d0102()
```

Лямбда AST · строки 72–74

```
71 Захват лямбды — []
73 Вызывает Visualization.DrawPhysMeshShaded(Context)
```

<a id="sym-113216"></a>

## Chaos::__anon7797f97d0202

Plugins/ChaosCloth/Source/ChaosClothEditor/Private/ChaosClothEditor/ChaosSimulationEditorExtender.cpp, строка 82 · function

```
Chaos::__anon7797f97d0202()
```

Лямбда AST · строки 82–84

```
81 Захват лямбды — []
83 Вызывает Visualization.DrawPhysMeshWired(Context)
```

<a id="sym-113217"></a>

## Chaos::__anon7797f97d0302

Plugins/ChaosCloth/Source/ChaosClothEditor/Private/ChaosClothEditor/ChaosSimulationEditorExtender.cpp, строка 90 · function

```
Chaos::__anon7797f97d0302()
```

Лямбда AST · строки 90–92

```
89 Захват лямбды — []
91 Вызывает Visualization.DrawAnimMeshWired(Context)
```

<a id="sym-113218"></a>

## Chaos::__anon7797f97d0402

Plugins/ChaosCloth/Source/ChaosClothEditor/Private/ChaosClothEditor/ChaosSimulationEditorExtender.cpp, строка 98 · function

```
Chaos::__anon7797f97d0402()
```

Лямбда AST · строки 98–100

```
97 Захват лямбды — []
99 Вызывает Visualization.DrawParticleIndices(Context)
```

<a id="sym-113219"></a>

## Chaos::__anon7797f97d0502

Plugins/ChaosCloth/Source/ChaosClothEditor/Private/ChaosClothEditor/ChaosSimulationEditorExtender.cpp, строка 106 · function

```
Chaos::__anon7797f97d0502()
```

Лямбда AST · строки 106–108

```
105 Захват лямбды — []
107 Вызывает Visualization.DrawElementIndices(Context)
```

<a id="sym-113220"></a>

## Chaos::__anon7797f97d0602

Plugins/ChaosCloth/Source/ChaosClothEditor/Private/ChaosClothEditor/ChaosSimulationEditorExtender.cpp, строка 114 · function

```
Chaos::__anon7797f97d0602()
```

Лямбда AST · строки 114–116

```
113 Захват лямбды — []
115 Вызывает Visualization.DrawPointNormals(Context)
```

<a id="sym-113221"></a>

## Chaos::__anon7797f97d0702

Plugins/ChaosCloth/Source/ChaosClothEditor/Private/ChaosClothEditor/ChaosSimulationEditorExtender.cpp, строка 122 · function

```
Chaos::__anon7797f97d0702()
```

Лямбда AST · строки 122–124

```
121 Захват лямбды — []
123 Вызывает Visualization.DrawPointVelocities(Context)
```

<a id="sym-113222"></a>

## Chaos::__anon7797f97d0802

Plugins/ChaosCloth/Source/ChaosClothEditor/Private/ChaosClothEditor/ChaosSimulationEditorExtender.cpp, строка 130 · function

```
Chaos::__anon7797f97d0802()
```

Лямбда AST · строки 130–132

```
129 Захват лямбды — []
131 Вызывает Visualization.DrawAnimNormals(Context)
```

<a id="sym-113223"></a>

## Chaos::__anon7797f97d0902

Plugins/ChaosCloth/Source/ChaosClothEditor/Private/ChaosClothEditor/ChaosSimulationEditorExtender.cpp, строка 138 · function

```
Chaos::__anon7797f97d0902()
```

Лямбда AST · строки 138–140

```
137 Захват лямбды — []
139 Вызывает Visualization.DrawCollision(Context)
```

<a id="sym-113224"></a>

## Chaos::__anon7797f97d0a02

Plugins/ChaosCloth/Source/ChaosClothEditor/Private/ChaosClothEditor/ChaosSimulationEditorExtender.cpp, строка 146 · function

```
Chaos::__anon7797f97d0a02()
```

Лямбда AST · строки 146–148

```
145 Захват лямбды — []
147 Вызывает Visualization.DrawBackstops(Context)
```

<a id="sym-113225"></a>

## Chaos::__anon7797f97d0b02

Plugins/ChaosCloth/Source/ChaosClothEditor/Private/ChaosClothEditor/ChaosSimulationEditorExtender.cpp, строка 154 · function

```
Chaos::__anon7797f97d0b02()
```

Лямбда AST · строки 154–156

```
153 Захват лямбды — []
155 Вызывает Visualization.DrawBackstopDistances(Context)
```

<a id="sym-113226"></a>

## Chaos::__anon7797f97d0c02

Plugins/ChaosCloth/Source/ChaosClothEditor/Private/ChaosClothEditor/ChaosSimulationEditorExtender.cpp, строка 163 · function

```
Chaos::__anon7797f97d0c02()
```

Лямбда AST · строки 163–165

```
162 Захват лямбды — []
164 Вызывает Visualization.DrawMaxDistances(Context)
```

<a id="sym-113227"></a>

## Chaos::__anon7797f97d0d02

Plugins/ChaosCloth/Source/ChaosClothEditor/Private/ChaosClothEditor/ChaosSimulationEditorExtender.cpp, строка 172 · function

```
Chaos::__anon7797f97d0d02()
```

Лямбда AST · строки 172–174

```
171 Захват лямбды — []
173 Вызывает Visualization.DrawMaxDistanceValues(Context)
```

<a id="sym-113228"></a>

## Chaos::__anon7797f97d0e02

Plugins/ChaosCloth/Source/ChaosClothEditor/Private/ChaosClothEditor/ChaosSimulationEditorExtender.cpp, строка 180 · function

```
Chaos::__anon7797f97d0e02()
```

Лямбда AST · строки 180–182

```
179 Захват лямбды — []
181 Вызывает Visualization.DrawAnimDrive(Context)
```

<a id="sym-113229"></a>

## Chaos::__anon7797f97d0f02

Plugins/ChaosCloth/Source/ChaosClothEditor/Private/ChaosClothEditor/ChaosSimulationEditorExtender.cpp, строка 188 · function

```
Chaos::__anon7797f97d0f02()
```

Лямбда AST · строки 188–190

```
187 Захват лямбды — []
189 Вызывает Visualization.DrawEdgeConstraint(Context)
```

<a id="sym-113230"></a>

## Chaos::__anon7797f97d1002

Plugins/ChaosCloth/Source/ChaosClothEditor/Private/ChaosClothEditor/ChaosSimulationEditorExtender.cpp, строка 196 · function

```
Chaos::__anon7797f97d1002()
```

Лямбда AST · строки 196–198

```
195 Захват лямбды — []
197 Вызывает Visualization.DrawBendingConstraint(Context)
```

<a id="sym-113231"></a>

## Chaos::__anon7797f97d1102

Plugins/ChaosCloth/Source/ChaosClothEditor/Private/ChaosClothEditor/ChaosSimulationEditorExtender.cpp, строка 204 · function

```
Chaos::__anon7797f97d1102()
```

Лямбда AST · строки 204–206

```
203 Захват лямбды — []
205 Вызывает Visualization.DrawLongRangeConstraint(Context)
```

<a id="sym-113232"></a>

## Chaos::__anon7797f97d1202

Plugins/ChaosCloth/Source/ChaosClothEditor/Private/ChaosClothEditor/ChaosSimulationEditorExtender.cpp, строка 212 · function

```
Chaos::__anon7797f97d1202()
```

Лямбда AST · строки 212–214

```
211 Захват лямбды — []
213 Вызывает Visualization.DrawWindAndPressureForces(Context)
```

<a id="sym-113233"></a>

## Chaos::__anon7797f97d1302

Plugins/ChaosCloth/Source/ChaosClothEditor/Private/ChaosClothEditor/ChaosSimulationEditorExtender.cpp, строка 220 · function

```
Chaos::__anon7797f97d1302()
```

Лямбда AST · строки 220–222

```
219 Захват лямбды — []
221 Вызывает Visualization.DrawWindVelocity(Context)
```

<a id="sym-113234"></a>

## Chaos::__anon7797f97d1402

Plugins/ChaosCloth/Source/ChaosClothEditor/Private/ChaosClothEditor/ChaosSimulationEditorExtender.cpp, строка 228 · function

```
Chaos::__anon7797f97d1402()
```

Лямбда AST · строки 228–230

```
227 Захват лямбды — []
229 Вызывает Visualization.DrawLocalSpace(Context)
```

<a id="sym-113235"></a>

## Chaos::__anon7797f97d1502

Plugins/ChaosCloth/Source/ChaosClothEditor/Private/ChaosClothEditor/ChaosSimulationEditorExtender.cpp, строка 236 · function

```
Chaos::__anon7797f97d1502()
```

Лямбда AST · строки 236–238

```
235 Захват лямбды — []
237 Вызывает Visualization.DrawLocalSpaceBoneNames(Context)
```

<a id="sym-113236"></a>

## Chaos::__anon7797f97d1602

Plugins/ChaosCloth/Source/ChaosClothEditor/Private/ChaosClothEditor/ChaosSimulationEditorExtender.cpp, строка 244 · function

```
Chaos::__anon7797f97d1602()
```

Лямбда AST · строки 244–246

```
243 Захват лямбды — []
245 Вызывает Visualization.DrawVelocityScale(Context)
```

<a id="sym-113237"></a>

## Chaos::__anon7797f97d1702

Plugins/ChaosCloth/Source/ChaosClothEditor/Private/ChaosClothEditor/ChaosSimulationEditorExtender.cpp, строка 252 · function

```
Chaos::__anon7797f97d1702()
```

Лямбда AST · строки 252–254

```
251 Захват лямбды — []
253 Вызывает Visualization.DrawSelfCollision(Context)
```

<a id="sym-113238"></a>

## Chaos::__anon7797f97d1802

Plugins/ChaosCloth/Source/ChaosClothEditor/Private/ChaosClothEditor/ChaosSimulationEditorExtender.cpp, строка 260 · function

```
Chaos::__anon7797f97d1802()
```

Лямбда AST · строки 260–262

```
259 Захват лямбды — []
261 Вызывает Visualization.DrawSelfIntersection(Context)
```

<a id="sym-113239"></a>

## Chaos::FSimulationEditorExtender::FSimulationEditorExtender

Plugins/ChaosCloth/Source/ChaosClothEditor/Private/ChaosClothEditor/ChaosSimulationEditorExtender.cpp, строка 279 · function

```
Chaos::FSimulationEditorExtender::FSimulationEditorExtender()
```

AST · строки 279–282

```
280 Инициализирует — : Flags(false, FVisualizationOption::Count)
281 Пустое тело функции.
```

<a id="sym-113240"></a>

## Chaos::FSimulationEditorExtender::~FSimulationEditorExtender

Plugins/ChaosCloth/Source/ChaosClothEditor/Private/ChaosClothEditor/ChaosSimulationEditorExtender.cpp, строка 284 · prototype

```
Chaos::FSimulationEditorExtender::~FSimulationEditorExtender()
```

Явное объявление · строки 284–284

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-113241"></a>

## Chaos::FSimulationEditorExtender::GetSupportedSimulationFactoryClass

Plugins/ChaosCloth/Source/ChaosClothEditor/Private/ChaosClothEditor/ChaosSimulationEditorExtender.cpp, строка 286 · function

```
UClass * Chaos::FSimulationEditorExtender::GetSupportedSimulationFactoryClass()
```

Возвращает результат UChaosClothingSimulationFactory::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 286–289

```
288 Возвращает UChaosClothingSimulationFactory::StaticClass()
```

<a id="sym-113242"></a>

## Chaos::FSimulationEditorExtender::ExtendViewportShowMenu

Plugins/ChaosCloth/Source/ChaosClothEditor/Private/ChaosClothEditor/ChaosSimulationEditorExtender.cpp, строка 291 · function

```
void Chaos::FSimulationEditorExtender::ExtendViewportShowMenu(FMenuBuilder & MenuBuilder,TSharedRef<IPersonaPreviewScene> PreviewScene)
```

AST · строки 291–332

```
293 Вызывает MenuBuilder.BeginSection(GetSectionName(), GetSectionHeadingText())
295 Цикл — for (uint32 OptionIndex = 0; OptionIndex < FVisualizationOption::Count; ++OptionIndex)
298   Объявляет — const FExecuteAction ExecuteAction = FExecuteAction::CreateLambda([this, OptionIndex, PreviewScene]() { Flags[OptionIndex] = !Flags[OptionIndex]; // If we need to toggle the disabled or visibility states, handle it if (UDebugSkelMeshComponent* const MeshComponent = PreviewScene->GetPreviewMeshComponent()) { // Disable simulation const bool bShouldDisableSimulation = ShouldDisableSimulation(); if (bShouldDisableSimulation && MeshComponent->bDisableClothSimulation != bShouldDisableSimulation) { MeshComponent->bDisableClothSimulation = !MeshComponent->bDisableClothSimulation; } // Hide cloth section if (FVisualizationOption::OptionData[OptionIndex].bHidesClothSections) { const bool bIsClothSectionsVisible = !Flags[OptionIndex]; ShowClothSections(MeshComponent, bIsClothSectionsVisible); } } });
321   Объявляет — const FIsActionChecked IsActionChecked = FIsActionChecked::CreateLambda([this, OptionIndex]() { return Flags[OptionIndex]; });
326   Объявляет — const FUIAction Action(ExecuteAction, FCanExecuteAction(), IsActionChecked);
328   Вызывает MenuBuilder.AddMenuEntry(FVisualizationOption::OptionData[OptionIndex].DisplayName, FVisualizationOption::OptionData[OptionIndex].ToolTip, FSlateIcon(), Action, NAME_None, EUserInterfaceActionType::ToggleButton)
331 Вызывает MenuBuilder.EndSection()
```

<a id="sym-113243"></a>

## Chaos::FSimulationEditorExtender::ExtendViewportShowMenu::__anon7797f97d1902

Plugins/ChaosCloth/Source/ChaosClothEditor/Private/ChaosClothEditor/ChaosSimulationEditorExtender.cpp, строка 299 · function

```
Chaos::FSimulationEditorExtender::ExtendViewportShowMenu::__anon7797f97d1902()
```

Лямбда AST · строки 299–318

```
298 Захват лямбды — [this, OptionIndex, PreviewScene]
300 Записывает в Flags[OptionIndex] значение !Flags[OptionIndex]
303 Если (UDebugSkelMeshComponent* const MeshComponent = PreviewScene->GetPreviewMeshComponent())
306   Объявляет — const bool bShouldDisableSimulation = ShouldDisableSimulation();
307   Если (bShouldDisableSimulation && MeshComponent->bDisableClothSimulation != bShouldDisableSimulation)
309     Записывает в MeshComponent->bDisableClothSimulation значение !MeshComponent->bDisableClothSimulation
312   Если (FVisualizationOption::OptionData[OptionIndex].bHidesClothSections)
314     Объявляет — const bool bIsClothSectionsVisible = !Flags[OptionIndex];
315     Вызывает ShowClothSections(MeshComponent, bIsClothSectionsVisible)
```

<a id="sym-113244"></a>

## Chaos::FSimulationEditorExtender::ExtendViewportShowMenu::__anon7797f97d1a02

Plugins/ChaosCloth/Source/ChaosClothEditor/Private/ChaosClothEditor/ChaosSimulationEditorExtender.cpp, строка 322 · function

```
Chaos::FSimulationEditorExtender::ExtendViewportShowMenu::__anon7797f97d1a02()
```

Лямбда AST · строки 322–324

```
321 Захват лямбды — [this, OptionIndex]
323 Возвращает Flags[OptionIndex]
```

<a id="sym-113245"></a>

## Chaos::FSimulationEditorExtender::DebugDrawSimulation

Plugins/ChaosCloth/Source/ChaosClothEditor/Private/ChaosClothEditor/ChaosSimulationEditorExtender.cpp, строка 334 · function

```
void Chaos::FSimulationEditorExtender::DebugDrawSimulation(const IClothingSimulationInterface * Simulation,USkeletalMeshComponent * OwnerComponent,FPrimitiveDrawInterface * PDI)
```

AST · строки 334–355

```
336 Если (!ensure(Simulation) || (OwnerComponent && OwnerComponent->bDisableClothSimulation))
338   Завершает вызов без значения
341 Если (const FClothVisualizationNoGC* const ClothVisualization = GetClothVisualization(Simulation))
343   Объявляет — FClothVisualizationNoGC::FDrawContext Context(PDI);
344   Записывает в Context.Filter.SingleVertex значение ClothEditorCVar::Private::DebugDrawSingleVertex.GetValueOnAnyThread()
345   Записывает в Context.Filter.VertexSet значение ClothEditorCVar::Private::DebugDrawFilterSet.GetValueOnAnyThread()
346   Цикл — for (int32 OptionIndex = 0; OptionIndex < FVisualizationOption::Count; ++OptionIndex)
348     Если (FVisualizationOption::OptionData[OptionIndex].DebugDrawFunction.IsBound() && (FVisualizationOption::OptionData[OptionIndex].IsConsoleVariableEnabled() || Flags[OptionIndex]))
351       Вызывает FVisualizationOption::OptionData[OptionIndex].DebugDrawFunction.Execute(*ClothVisualization, Context)
```

<a id="sym-113246"></a>

## Chaos::FSimulationEditorExtender::DebugDrawSimulationTexts

Plugins/ChaosCloth/Source/ChaosClothEditor/Private/ChaosClothEditor/ChaosSimulationEditorExtender.cpp, строка 357 · function

```
void Chaos::FSimulationEditorExtender::DebugDrawSimulationTexts(const IClothingSimulationInterface * Simulation,USkeletalMeshComponent * OwnerComponent,FCanvas * Canvas,const FSceneView * SceneView)
```

AST · строки 357–378

```
359 Если (!ensure(Simulation) || (OwnerComponent && OwnerComponent->bDisableClothSimulation))
361   Завершает вызов без значения
364 Если (const FClothVisualizationNoGC* const ClothVisualization = GetClothVisualization(Simulation))
366   Объявляет — FClothVisualizationNoGC::FDrawTextsContext Context(Canvas, SceneView);
367   Записывает в Context.Filter.SingleVertex значение ClothEditorCVar::Private::DebugDrawSingleVertex.GetValueOnAnyThread()
368   Записывает в Context.Filter.VertexSet значение ClothEditorCVar::Private::DebugDrawFilterSet.GetValueOnAnyThread()
369   Цикл — for (int32 OptionIndex = 0; OptionIndex < FVisualizationOption::Count; ++OptionIndex)
371     Если (FVisualizationOption::OptionData[OptionIndex].DebugDrawTextsFunction.IsBound() && (FVisualizationOption::OptionData[OptionIndex].IsConsoleVariableEnabled() || Flags[OptionIndex]))
374       Вызывает FVisualizationOption::OptionData[OptionIndex].DebugDrawTextsFunction.Execute(*ClothVisualization, Context)
```

<a id="sym-113247"></a>

## Chaos::FSimulationEditorExtender::GetSectionName

Plugins/ChaosCloth/Source/ChaosClothEditor/Private/ChaosClothEditor/ChaosSimulationEditorExtender.cpp, строка 380 · function

```
FName Chaos::FSimulationEditorExtender::GetSectionName() const
```

Возвращает результат FName с аргументами "ChaosSimulation_Visualizations". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 380–383

```
382 Возвращает FName("ChaosSimulation_Visualizations")
```

<a id="sym-113248"></a>

## Chaos::FSimulationEditorExtender::GetSectionHeadingText

Plugins/ChaosCloth/Source/ChaosClothEditor/Private/ChaosClothEditor/ChaosSimulationEditorExtender.cpp, строка 385 · function

```
FText Chaos::FSimulationEditorExtender::GetSectionHeadingText() const
```

AST · строки 385–388

```
387 Возвращает FText(LOCTEXT("VisualizationSection", "Skeletal Mesh Clothing Visualization"))
```

<a id="sym-113249"></a>

## Chaos::FSimulationEditorExtender::GetClothVisualization

Plugins/ChaosCloth/Source/ChaosClothEditor/Private/ChaosClothEditor/ChaosSimulationEditorExtender.cpp, строка 390 · function

```
const FClothVisualizationNoGC * Chaos::FSimulationEditorExtender::GetClothVisualization(const IClothingSimulationInterface * Simulation) const
```

AST с фрагментами · строки 390–395

```
392 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // UE_DEPRECATED(5.7, "Use IClothingSimulationInterface instead.") return Simulation ? static_cast<const FClothingSimulation*>(Simulation)->GetClothVisualization() : nullptr;
394 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-113250"></a>

## Chaos::FSimulationEditorExtender::ShouldDisableSimulation

Plugins/ChaosCloth/Source/ChaosClothEditor/Private/ChaosClothEditor/ChaosSimulationEditorExtender.cpp, строка 397 · function

```
bool Chaos::FSimulationEditorExtender::ShouldDisableSimulation() const
```

AST · строки 397–412

```
399 Цикл — for (uint32 OptionIndex = 0; OptionIndex < FVisualizationOption::Count; ++OptionIndex)
401   Если (Flags[OptionIndex])
403     Объявляет — const FVisualizationOption& Data = FVisualizationOption::OptionData[OptionIndex];
405     Если (Data.bDisablesSimulation)
407       Возвращает true
411 Возвращает false
```

<a id="sym-113251"></a>

## Chaos::FSimulationEditorExtender::ShowClothSections

Plugins/ChaosCloth/Source/ChaosClothEditor/Private/ChaosClothEditor/ChaosSimulationEditorExtender.cpp, строка 414 · function

```
void Chaos::FSimulationEditorExtender::ShowClothSections(USkeletalMeshComponent * MeshComponent,bool bIsClothSectionsVisible) const
```

AST · строки 414–433

```
416 Если (FSkeletalMeshRenderData* const SkeletalMeshRenderData = MeshComponent->GetSkeletalMeshRenderData())
418   Цикл — for (int32 LODIndex = 0; LODIndex < SkeletalMeshRenderData->LODRenderData.Num(); ++LODIndex)
420     Объявляет — FSkeletalMeshLODRenderData& SkeletalMeshLODRenderData = SkeletalMeshRenderData->LODRenderData[LODIndex];
422     Цикл — for (int32 SectionIndex = 0; SectionIndex < SkeletalMeshLODRenderData.RenderSections.Num(); ++SectionIndex)
424       Объявляет — FSkelMeshRenderSection& SkelMeshRenderSection = SkeletalMeshLODRenderData.RenderSections[SectionIndex];
426       Если (SkelMeshRenderSection.HasClothingData())
428         Вызывает MeshComponent->ShowMaterialSection(SkelMeshRenderSection.MaterialIndex, SectionIndex, bIsClothSectionsVisible, LODIndex)
```

<a id="sym-113252"></a>

## FChaosClothEditorModule::StartupModule

Plugins/ChaosCloth/Source/ChaosClothEditor/Public/ChaosClothEditor/ChaosClothEditorModule.h, строка 11 · prototype

```
void FChaosClothEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0114.md#sym-113179)

<a id="sym-113253"></a>

## FChaosClothEditorModule::ShutdownModule

Plugins/ChaosCloth/Source/ChaosClothEditor/Public/ChaosClothEditor/ChaosClothEditorModule.h, строка 12 · prototype

```
void FChaosClothEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0114.md#sym-113180)

<a id="sym-113254"></a>

## Chaos::FSimulationEditorExtender::FSimulationEditorExtender

Plugins/ChaosCloth/Source/ChaosClothEditor/Public/ChaosClothEditor/ChaosSimulationEditorExtender.h, строка 15 · prototype

```
Chaos::FSimulationEditorExtender::FSimulationEditorExtender()
```

[Разбор связанной реализации](symbols-0114.md#sym-113239)

<a id="sym-113255"></a>

## Chaos::FSimulationEditorExtender::GetSupportedSimulationFactoryClass

Plugins/ChaosCloth/Source/ChaosClothEditor/Public/ChaosClothEditor/ChaosSimulationEditorExtender.h, строка 19 · prototype

```
UClass * Chaos::FSimulationEditorExtender::GetSupportedSimulationFactoryClass()
```

[Разбор связанной реализации](symbols-0114.md#sym-113241)

Комментарий исходника

```
ISimulationEditorExtender Interface
```

<a id="sym-113256"></a>

## Chaos::FSimulationEditorExtender::ExtendViewportShowMenu

Plugins/ChaosCloth/Source/ChaosClothEditor/Public/ChaosClothEditor/ChaosSimulationEditorExtender.h, строка 20 · prototype

```
void Chaos::FSimulationEditorExtender::ExtendViewportShowMenu(FMenuBuilder & MenuBuilder,TSharedRef<IPersonaPreviewScene> PreviewScene)
```

[Разбор связанной реализации](symbols-0114.md#sym-113242)

<a id="sym-113257"></a>

## Chaos::FSimulationEditorExtender::DebugDrawSimulation

Plugins/ChaosCloth/Source/ChaosClothEditor/Public/ChaosClothEditor/ChaosSimulationEditorExtender.h, строка 21 · prototype

```
void Chaos::FSimulationEditorExtender::DebugDrawSimulation(const IClothingSimulationInterface * Simulation,USkeletalMeshComponent * OwnerComponent,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-0114.md#sym-113245)

<a id="sym-113258"></a>

## Chaos::FSimulationEditorExtender::DebugDrawSimulationTexts

Plugins/ChaosCloth/Source/ChaosClothEditor/Public/ChaosClothEditor/ChaosSimulationEditorExtender.h, строка 22 · prototype

```
void Chaos::FSimulationEditorExtender::DebugDrawSimulationTexts(const IClothingSimulationInterface * Simulation,USkeletalMeshComponent * OwnerComponent,FCanvas * Canvas,const FSceneView * SceneView)
```

[Разбор связанной реализации](symbols-0114.md#sym-113246)

<a id="sym-113259"></a>

## Chaos::FSimulationEditorExtender::GetSectionName

Plugins/ChaosCloth/Source/ChaosClothEditor/Public/ChaosClothEditor/ChaosSimulationEditorExtender.h, строка 27 · prototype

```
FName Chaos::FSimulationEditorExtender::GetSectionName() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113247)

Комментарий исходника

```
Return the name of the menu section.
```

<a id="sym-113260"></a>

## Chaos::FSimulationEditorExtender::GetSectionHeadingText

Plugins/ChaosCloth/Source/ChaosClothEditor/Public/ChaosClothEditor/ChaosSimulationEditorExtender.h, строка 30 · prototype

```
FText Chaos::FSimulationEditorExtender::GetSectionHeadingText() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113248)

Комментарий исходника

```
Return the heading text of the menu section.
```

<a id="sym-113261"></a>

## Chaos::FSimulationEditorExtender::GetClothVisualization

Plugins/ChaosCloth/Source/ChaosClothEditor/Public/ChaosClothEditor/ChaosSimulationEditorExtender.h, строка 33 · prototype

```
const FClothVisualizationNoGC * Chaos::FSimulationEditorExtender::GetClothVisualization(const IClothingSimulationInterface * Simulation) const
```

[Разбор связанной реализации](symbols-0114.md#sym-113249)

Комментарий исходника

```
Return the visualization object for the specified simulation.
```

<a id="sym-113262"></a>

## Chaos::FSimulationEditorExtender::ShouldDisableSimulation

Plugins/ChaosCloth/Source/ChaosClothEditor/Public/ChaosClothEditor/ChaosSimulationEditorExtender.h, строка 36 · prototype

```
bool Chaos::FSimulationEditorExtender::ShouldDisableSimulation() const
```

[Разбор связанной реализации](symbols-0114.md#sym-113250)

Комментарий исходника

```
Return whether or not - given the current enabled options - the simulation should be disabled.
```

<a id="sym-113263"></a>

## Chaos::FSimulationEditorExtender::ShowClothSections

Plugins/ChaosCloth/Source/ChaosClothEditor/Public/ChaosClothEditor/ChaosSimulationEditorExtender.h, строка 38 · prototype

```
void Chaos::FSimulationEditorExtender::ShowClothSections(USkeletalMeshComponent * MeshComponent,bool bIsClothSectionsVisible) const
```

[Разбор связанной реализации](symbols-0114.md#sym-113251)

Комментарий исходника

```
Show/hide all cloth sections for the specified mesh compoment.
```

<a id="sym-113264"></a>

## UE::Chaos::ClothAsset::FClothAssetModule::StartupModule

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ChaosClothAssetModule.cpp, строка 10 · function

```
void UE::Chaos::ClothAsset::FClothAssetModule::StartupModule()
```

AST · строки 10–12

```
11 Пустое тело функции.
```

<a id="sym-113265"></a>

## UE::Chaos::ClothAsset::FClothAssetModule::ShutdownModule

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ChaosClothAssetModule.cpp, строка 14 · function

```
void UE::Chaos::ClothAsset::FClothAssetModule::ShutdownModule()
```

AST · строки 14–16

```
15 Пустое тело функции.
```

<a id="sym-113266"></a>

## IMPLEMENT_MODULE

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ChaosClothAssetModule.cpp, строка 20 · prototype

```
IMPLEMENT_MODULE(UE::Chaos::ClothAsset::FClothAssetModule,ChaosClothAsset)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-113267"></a>

## UE::Chaos::ClothAsset::Private::GetLodsGroupAttributes

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.cpp, строка 14 · function

```
const TArray<FName> & UE::Chaos::ClothAsset::Private::GetLodsGroupAttributes()
```

Границы Ctags · строки 14–24

```
16 Объявляет — static const TArray<FName> LodsGroupAttributes = { ClothCollectionAttribute::PhysicsAssetSoftObjectPathName, ClothCollectionAttribute::SkeletalMeshSoftObjectPathName, ClothCollectionAttribute::ReferenceBoneName, ClothCollectionAttribute::CopyAllUserAttributesToSimModel, };
23 Возвращает LodsGroupAttributes
```

<a id="sym-113268"></a>

## UE::Chaos::ClothAsset::Private::GetSolverGroupAttributes

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.cpp, строка 27 · function

```
const TArray<FName> & UE::Chaos::ClothAsset::Private::GetSolverGroupAttributes()
```

Границы Ctags · строки 27–37

```
29 Объявляет — static const TArray<FName> SolverGroupAttributes = { ClothCollectionAttribute::SolverGravity, ClothCollectionAttribute::SolverAirDamping, ClothCollectionAttribute::SolverSubSteps, ClothCollectionAttribute::SolverTimeStep, };
36 Возвращает SolverGroupAttributes
```

<a id="sym-113269"></a>

## UE::Chaos::ClothAsset::Private::GetSimFabricGroupAttributes

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.cpp, строка 40 · function

```
const TArray<FName> & UE::Chaos::ClothAsset::Private::GetSimFabricGroupAttributes()
```

Границы Ctags · строки 40–56

```
42 Объявляет — static const TArray<FName> SimFabricGroupAttributes = { ClothCollectionAttribute::FabricBendingStiffness, ClothCollectionAttribute::FabricBucklingStiffness, ClothCollectionAttribute::FabricStretchStiffness, ClothCollectionAttribute::FabricBucklingRatio, ClothCollectionAttribute::FabricDensity, ClothCollectionAttribute::FabricFriction, ClothCollectionAttribute::FabricDamping, ClothCollectionAttribute::FabricPressure, ClothCollectionAttribute::FabricLayer, ClothCollectionAttribute::FabricCollisionThickness, };
55 Возвращает SimFabricGroupAttributes
```

<a id="sym-113270"></a>

## UE::Chaos::ClothAsset::Private::GetSeamsGroupAttributes

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.cpp, строка 59 · function

```
const TArray<FName> & UE::Chaos::ClothAsset::Private::GetSeamsGroupAttributes()
```

Границы Ctags · строки 59–67

```
61 Объявляет — static const TArray<FName> SeamsGroupAttributes = { ClothCollectionAttribute::SeamStitchStart, ClothCollectionAttribute::SeamStitchEnd };
66 Возвращает SeamsGroupAttributes
```

<a id="sym-113271"></a>

## UE::Chaos::ClothAsset::Private::GetSeamStitchesGroupAttributes

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.cpp, строка 70 · function

```
const TArray<FName> & UE::Chaos::ClothAsset::Private::GetSeamStitchesGroupAttributes()
```

Границы Ctags · строки 70–78

```
72 Объявляет — static const TArray<FName> SeamStitchesGroupAttributes = { ClothCollectionAttribute::SeamStitch2DEndIndices, ClothCollectionAttribute::SeamStitch3DIndex };
77 Возвращает SeamStitchesGroupAttributes
```

<a id="sym-113272"></a>

## UE::Chaos::ClothAsset::Private::GetSimPatternsGroupAttributes

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.cpp, строка 81 · function

```
const TArray<FName> & UE::Chaos::ClothAsset::Private::GetSimPatternsGroupAttributes()
```

Границы Ctags · строки 81–92

```
83 Объявляет — static const TArray<FName> SimPatternsGroupAttributes = { ClothCollectionAttribute::SimVertices2DStart, ClothCollectionAttribute::SimVertices2DEnd, ClothCollectionAttribute::SimFacesStart, ClothCollectionAttribute::SimFacesEnd, ClothCollectionAttribute::SimPatternFabric, };
91 Возвращает SimPatternsGroupAttributes
```

<a id="sym-113273"></a>

## UE::Chaos::ClothAsset::Private::GetRenderPatternsGroupAttributes

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.cpp, строка 95 · function

```
const TArray<FName> & UE::Chaos::ClothAsset::Private::GetRenderPatternsGroupAttributes()
```

Границы Ctags · строки 95–107

```
97 Объявляет — static const TArray<FName> RenderPatternsGroupAttributes = { ClothCollectionAttribute::RenderVerticesStart, ClothCollectionAttribute::RenderVerticesEnd, ClothCollectionAttribute::RenderFacesStart, ClothCollectionAttribute::RenderFacesEnd, ClothCollectionAttribute::RenderDeformerNumInfluences, ClothCollectionAttribute::RenderMaterialSoftObjectPathName };
106 Возвращает RenderPatternsGroupAttributes
```

<a id="sym-113274"></a>

## UE::Chaos::ClothAsset::Private::GetSimFacesGroupAttributes

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.cpp, строка 110 · function

```
const TArray<FName> & UE::Chaos::ClothAsset::Private::GetSimFacesGroupAttributes()
```

Границы Ctags · строки 110–118

```
112 Объявляет — static const TArray<FName> SimFacesGroupAttributes = { ClothCollectionAttribute::SimIndices2D, ClothCollectionAttribute::SimIndices3D };
117 Возвращает SimFacesGroupAttributes
```

<a id="sym-113275"></a>

## UE::Chaos::ClothAsset::Private::GetSimVertices2DGroupAttributes

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.cpp, строка 121 · function

```
const TArray<FName> & UE::Chaos::ClothAsset::Private::GetSimVertices2DGroupAttributes()
```

Границы Ctags · строки 121–130

```
123 Объявляет — static const TArray<FName> SimVertices2DGroupAttributes = { ClothCollectionAttribute::SimPosition2D, ClothCollectionAttribute::SimVertex3DLookup, ClothCollectionAttribute::SimImportVertexID, };
129 Возвращает SimVertices2DGroupAttributes
```

<a id="sym-113276"></a>

## UE::Chaos::ClothAsset::Private::GetSimVertices3DGroupAttributes

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.cpp, строка 136 · function

```
const TArray<FName> & UE::Chaos::ClothAsset::Private::GetSimVertices3DGroupAttributes()
```

Границы Ctags · строки 136–150

```
138 Объявляет — static const TArray<FName> SimVertices3DGroupAttributes = { ClothCollectionAttribute::SimPosition3D, ClothCollectionAttribute::PreResizedSimPosition3D, ClothCollectionAttribute::SimNormal, ClothCollectionAttribute::SimBoneIndices, ClothCollectionAttribute::SimBoneWeights, ClothCollectionAttribute::SimVertex2DLookup, ClothCollectionAttribute::SeamStitchLookup, ClothCollectionAttribute::SimCustomResizingBlend, };
149 Возвращает SimVertices3DGroupAttributes
```

<a id="sym-113277"></a>

## UE::Chaos::ClothAsset::Private::GetSimAccessoryMeshVertices3DGroupAttributePrefixes

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.cpp, строка 152 · function

```
const TArray<FName> & UE::Chaos::ClothAsset::Private::GetSimAccessoryMeshVertices3DGroupAttributePrefixes()
```

Границы Ctags · строки 152–162

```
154 Объявляет — static const TArray<FName> SimAccessoryMeshVertices3DGroupAttributePrefixes = { ClothCollectionAttribute::SimAccessoryMeshPosition3DPrefix, ClothCollectionAttribute::SimAccessoryMeshNormalPrefix, ClothCollectionAttribute::SimAccessoryMeshBoneIndicesPrefix, ClothCollectionAttribute::SimAccessoryMeshBoneWeightsPrefix, };
161 Возвращает SimAccessoryMeshVertices3DGroupAttributePrefixes
```

<a id="sym-113278"></a>

## UE::Chaos::ClothAsset::Private::GetSimMorphTargetsGroupAttributes

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.cpp, строка 165 · function

```
const TArray<FName> & UE::Chaos::ClothAsset::Private::GetSimMorphTargetsGroupAttributes()
```

Границы Ctags · строки 165–174

```
167 Объявляет — static const TArray<FName> SimMorphTargetsGroupAttributes = { ClothCollectionAttribute::SimMorphTargetName, ClothCollectionAttribute::SimMorphTargetVerticesStart, ClothCollectionAttribute::SimMorphTargetVerticesEnd, };
173 Возвращает SimMorphTargetsGroupAttributes
```

<a id="sym-113279"></a>

## UE::Chaos::ClothAsset::Private::GetSimMorphTargetVerticesGroupAttributes

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.cpp, строка 177 · function

```
const TArray<FName> & UE::Chaos::ClothAsset::Private::GetSimMorphTargetVerticesGroupAttributes()
```

Границы Ctags · строки 177–186

```
179 Объявляет — static const TArray<FName> SimMorphTargetVerticesGroupAttributes = { ClothCollectionAttribute::SimMorphTargetPositionDelta, ClothCollectionAttribute::SimMorphTargetTangentZDelta, ClothCollectionAttribute::SimMorphTargetSimVertex3DIndex, };
185 Возвращает SimMorphTargetVerticesGroupAttributes
```

<a id="sym-113280"></a>

## UE::Chaos::ClothAsset::Private::GetRenderFacesGroupAttributes

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.cpp, строка 189 · function

```
const TArray<FName> & UE::Chaos::ClothAsset::Private::GetRenderFacesGroupAttributes()
```

Границы Ctags · строки 189–196

```
191 Объявляет — static const TArray<FName> RenderFacesGroupAttributes = { ClothCollectionAttribute::RenderIndices, };
195 Возвращает RenderFacesGroupAttributes
```

<a id="sym-113281"></a>

## UE::Chaos::ClothAsset::Private::GetRenderVerticesGroupAttributes

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.cpp, строка 199 · function

```
const TArray<FName> & UE::Chaos::ClothAsset::Private::GetRenderVerticesGroupAttributes()
```

Границы Ctags · строки 199–220

```
201 Объявляет — static const TArray<FName> RenderVerticesGroupAttributes = { ClothCollectionAttribute::RenderPosition, ClothCollectionAttribute::RenderNormal, ClothCollectionAttribute::RenderTangentU, ClothCollectionAttribute::RenderTangentV, ClothCollectionAttribute::RenderUVs, ClothCollectionAttribute::RenderColor, ClothCollectionAttribute::RenderBoneIndices, ClothCollectionAttribute::RenderBoneWeights, ClothCollectionAttribute::RenderDeformerPositionBaryCoordsAndDist, ClothCollectionAttribute::RenderDeformerNormalBaryCoordsAndDist, ClothCollectionAttribute::RenderDeformerTangentBaryCoordsAndDist, ClothCollectionAttribute::RenderDeformerSimIndices3D, ClothCollectionAttribute::RenderDeformerWeight, ClothCollectionAttribute::RenderDeformerSkinningBlend, ClothCollectionAttribute::RenderCustomResizingBlend, };
219 Возвращает RenderVerticesGroupAttributes
```

<a id="sym-113282"></a>

## UE::Chaos::ClothAsset::Private::GetGroupResizingGroupAttributes

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.cpp, строка 223 · function

```
const TArray<FName> & UE::Chaos::ClothAsset::Private::GetGroupResizingGroupAttributes()
```

Границы Ctags · строки 223–231

```
225 Объявляет — static const TArray<FName> GroupResizingGroupAttributes = { ClothCollectionAttribute::CustomResizingRegionSet, ClothCollectionAttribute::CustomResizingRegionType };
230 Возвращает GroupResizingGroupAttributes
```

<a id="sym-113283"></a>

## UE::Chaos::ClothAsset::Private::GetSimAccessoryMeshesGroupAttributes

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.cpp, строка 234 · function

```
const TArray<FName> & UE::Chaos::ClothAsset::Private::GetSimAccessoryMeshesGroupAttributes()
```

Границы Ctags · строки 234–245

```
236 Объявляет — static const TArray<FName> SimAccessoryMeshesGroupAttributes = { ClothCollectionAttribute::SimAccessoryMeshName, ClothCollectionAttribute::SimAccessoryMeshPosition3DAttribute, ClothCollectionAttribute::SimAccessoryMeshNormalAttribute, ClothCollectionAttribute::SimAccessoryMeshBoneIndicesAttribute, ClothCollectionAttribute::SimAccessoryMeshBoneWeightsAttribute, };
244 Возвращает SimAccessoryMeshesGroupAttributes
```

<a id="sym-113284"></a>

## UE::Chaos::ClothAsset::Private::GetFixedAttributeNamesMap

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.cpp, строка 248 · function

```
const TMap<FName,TArray<FName>> & UE::Chaos::ClothAsset::Private::GetFixedAttributeNamesMap()
```

Границы Ctags · строки 248–270

```
250 Объявляет — static const TMap<FName, TArray<FName>> FixedAttributeNamesMap = { { ClothCollectionGroup::Lods, GetLodsGroupAttributes() }, { ClothCollectionGroup::Seams, GetSeamsGroupAttributes() }, { ClothCollectionGroup::SeamStitches, GetSeamStitchesGroupAttributes() }, { ClothCollectionGroup::SimPatterns, GetSimPatternsGroupAttributes() }, { ClothCollectionGroup::RenderPatterns, GetRenderPatternsGroupAttributes() }, { ClothCollectionGroup::SimFaces, GetSimFacesGroupAttributes() }, { ClothCollectionGroup::SimVertices2D, GetSimVertices2DGroupAttributes() }, { ClothCollectionGroup::SimVertices3D, GetSimVertices3DGroupAttributes() }, { ClothCollectionGroup::SimMorphTargets, GetSimMorphTargetsGroupAttributes() }, { ClothCollectionGroup::SimMorphTargetVertices, GetSimMorphTargetVerticesGroupAttributes() }, { ClothCollectionGroup::RenderFaces, GetRenderFacesGroupAttributes() }, { ClothCollectionGroup::RenderVertices, GetRenderVerticesGroupAttributes() }, { ClothCollectionGroup::Fabrics, GetSimFabricGroupAttributes() }, { ClothCollectionGroup::Solvers, GetSolverGroupAttributes() }, { ClothCollectionGroup::CustomResizingRegions, GetGroupResizingGroupAttributes() }, { ClothCollectionGroup::SimAccessoryMeshes, GetSimAccessoryMeshesGroupAttributes() }, };
269 Возвращает FixedAttributeNamesMap
```

<a id="sym-113285"></a>

## UE::Chaos::ClothAsset::Private::GetFixedAttributePrefixNamesMap

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.cpp, строка 273 · function

```
const TMap<FName,TArray<FName>> & UE::Chaos::ClothAsset::Private::GetFixedAttributePrefixNamesMap()
```

Границы Ctags · строки 273–279

```
275 Объявляет — static const TMap<FName, TArray<FName>> FixedAttributePrefixNamesMap = { { ClothCollectionGroup::SimVertices3D, GetSimAccessoryMeshVertices3DGroupAttributePrefixes() }, };
278 Возвращает FixedAttributePrefixNamesMap
```

<a id="sym-113286"></a>

## UE::Chaos::ClothAsset::Private::GetUserAccessibleAttributeNamesMap

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.cpp, строка 282 · function

```
const TMap<FName,TArray<FName>> & UE::Chaos::ClothAsset::Private::GetUserAccessibleAttributeNamesMap()
```

Границы Ctags · строки 282–290

```
284 Объявляет — static const TMap<FName, TArray<FName>> UserAccessibleAttributeNamesMap = { { ClothCollectionGroup::SimVertices3D, { ClothCollectionAttribute::SimCustomResizingBlend } }, // Can be painted if required { ClothCollectionGroup::RenderVertices, { ClothCollectionAttribute::RenderDeformerSkinningBlend, ClothCollectionAttribute::RenderCustomResizingBlend } }, // Can be painted if required };
289 Возвращает UserAccessibleAttributeNamesMap
```

<a id="sym-113287"></a>

## UE::Chaos::ClothAsset::Private::NamesHaveMatchingPrefix

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.cpp, строка 292 · function

```
bool UE::Chaos::ClothAsset::Private::NamesHaveMatchingPrefix(const FName & Name,const FName & Prefix)
```

AST · строки 292–303

```
294 Ветка препроцессора — #if UE_FNAME_OUTLINE_NUMBER
296   Объявляет — FName NumberlessName(Name);
297   Вызывает NumberlessName.SetNumber(NAME_NO_NUMBER_INTERNAL)
298   Возвращает NumberlessName == Prefix
299   Ветка препроцессора — #else
301     Возвращает Name.GetComparisonIndex() == Prefix.GetComparisonIndex()
```

<a id="sym-113288"></a>

## UE::Chaos::ClothAsset::Private::AddUniquePrefixedAttribute

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.cpp, строка 306 · function

```
FName UE::Chaos::ClothAsset::Private::AddUniquePrefixedAttribute(const FName & Group,const FName & AttributePrefix,const TManagedArray<FName> * ExistingAttributes,TSharedRef<FManagedArrayCollection> Collection)
```

AST · строки 306–329

```
308 Объявляет — int32 MaxExistingNumber = 0;
309 Если (ExistingAttributes)
311   Перебор — for (const FName& ExistingAttr : *ExistingAttributes)
313     Если (ExistingAttr == NAME_None)
315       Переходит к следующей итерации — continue;
317     Если (ensure(NamesHaveMatchingPrefix(ExistingAttr, AttributePrefix)))
319       Записывает в MaxExistingNumber значение FMath::Max(MaxExistingNumber, ExistingAttr.GetNumber())
324 Объявляет — const FName NewAttributeName(AttributePrefix, MaxExistingNumber + 1);
325 Вызывает check(!Collection->HasAttribute(NewAttributeName, Group))
327 Вызывает Collection->AddAttribute<T>(NewAttributeName, Group)
328 Возвращает NewAttributeName
```

<a id="sym-113289"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::FConstClothCollection

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.cpp, строка 335 · function

```
UE::Chaos::ClothAsset::FConstClothCollection::FConstClothCollection(const TSharedRef<T> & InManagedArrayCollection,TProtectedInit)
```

AST · строки 335–446

```
336 Инициализирует — : ManagedArrayCollection(InManagedArrayCollection)
339 Записывает в PhysicsAssetSoftObjectPathName значение ManagedArrayCollection->FindAttribute<FSoftObjectPath>(ClothCollectionAttribute::PhysicsAssetSoftObjectPathName, ClothCollectionGroup::Lods)
340 Записывает в SkeletalMeshSoftObjectPathName значение ManagedArrayCollection->FindAttribute<FSoftObjectPath>(ClothCollectionAttribute::SkeletalMeshSoftObjectPathName, ClothCollectionGroup::Lods)
341 Записывает в ReferenceBoneName значение ManagedArrayCollection->FindAttribute<FName>(ClothCollectionAttribute::ReferenceBoneName, ClothCollectionGroup::Lods)
342 Записывает в CopyAllUserAttributesToSimModel значение ManagedArrayCollection->FindAttribute<bool>(ClothCollectionAttribute::CopyAllUserAttributesToSimModel, ClothCollectionGroup::Lods)
345 Записывает в SolverGravity значение ManagedArrayCollection->FindAttribute<FVector3f>(ClothCollectionAttribute::SolverGravity, ClothCollectionGroup::Solvers)
346 Записывает в SolverAirDamping значение ManagedArrayCollection->FindAttribute<float>(ClothCollectionAttribute::SolverAirDamping, ClothCollectionGroup::Solvers)
347 Записывает в SolverSubSteps значение ManagedArrayCollection->FindAttribute<int32>(ClothCollectionAttribute::SolverSubSteps, ClothCollectionGroup::Solvers)
348 Записывает в SolverTimeStep значение ManagedArrayCollection->FindAttribute<float>(ClothCollectionAttribute::SolverTimeStep, ClothCollectionGroup::Solvers)
351 Записывает в SeamStitchStart значение ManagedArrayCollection->FindAttribute<int32>(ClothCollectionAttribute::SeamStitchStart, ClothCollectionGroup::Seams)
352 Записывает в SeamStitchEnd значение ManagedArrayCollection->FindAttribute<int32>(ClothCollectionAttribute::SeamStitchEnd, ClothCollectionGroup::Seams)
355 Записывает в SeamStitch2DEndIndices значение ManagedArrayCollection->FindAttribute<FIntVector2>(ClothCollectionAttribute::SeamStitch2DEndIndices, ClothCollectionGroup::SeamStitches)
356 Записывает в SeamStitch3DIndex значение ManagedArrayCollection->FindAttribute<int32>(ClothCollectionAttribute::SeamStitch3DIndex, ClothCollectionGroup::SeamStitches)
359 Записывает в SimVertices2DStart значение ManagedArrayCollection->FindAttribute<int32>(ClothCollectionAttribute::SimVertices2DStart, ClothCollectionGroup::SimPatterns)
360 Записывает в SimVertices2DEnd значение ManagedArrayCollection->FindAttribute<int32>(ClothCollectionAttribute::SimVertices2DEnd, ClothCollectionGroup::SimPatterns)
361 Записывает в SimFacesStart значение ManagedArrayCollection->FindAttribute<int32>(ClothCollectionAttribute::SimFacesStart, ClothCollectionGroup::SimPatterns)
362 Записывает в SimFacesEnd значение ManagedArrayCollection->FindAttribute<int32>(ClothCollectionAttribute::SimFacesEnd, ClothCollectionGroup::SimPatterns)
363 Записывает в SimPatternFabric значение ManagedArrayCollection->FindAttribute<int32>(ClothCollectionAttribute::SimPatternFabric, ClothCollectionGroup::SimPatterns)
366 Записывает в RenderVerticesStart значение ManagedArrayCollection->FindAttribute<int32>(ClothCollectionAttribute::RenderVerticesStart, ClothCollectionGroup::RenderPatterns)
367 Записывает в RenderVerticesEnd значение ManagedArrayCollection->FindAttribute<int32>(ClothCollectionAttribute::RenderVerticesEnd, ClothCollectionGroup::RenderPatterns)
368 Записывает в RenderFacesStart значение ManagedArrayCollection->FindAttribute<int32>(ClothCollectionAttribute::RenderFacesStart, ClothCollectionGroup::RenderPatterns)
369 Записывает в RenderFacesEnd значение ManagedArrayCollection->FindAttribute<int32>(ClothCollectionAttribute::RenderFacesEnd, ClothCollectionGroup::RenderPatterns)
370 Записывает в RenderDeformerNumInfluences значение ManagedArrayCollection->FindAttribute<int32>(ClothCollectionAttribute::RenderDeformerNumInfluences, ClothCollectionGroup::RenderPatterns)
371 Записывает в RenderMaterialSoftObjectPathName значение ManagedArrayCollection->FindAttribute<FSoftObjectPath>(ClothCollectionAttribute::RenderMaterialSoftObjectPathName, ClothCollectionGroup::RenderPatterns)
374 Записывает в FabricBendingStiffness значение ManagedArrayCollection->FindAttribute<FVector3f>(ClothCollectionAttribute::FabricBendingStiffness, ClothCollectionGroup::Fabrics)
375 Записывает в FabricBucklingStiffness значение ManagedArrayCollection->FindAttribute<FVector3f>(ClothCollectionAttribute::FabricBucklingStiffness, ClothCollectionGroup::Fabrics)
376 Записывает в FabricStretchStiffness значение ManagedArrayCollection->FindAttribute<FVector3f>(ClothCollectionAttribute::FabricStretchStiffness, ClothCollectionGroup::Fabrics)
377 Записывает в FabricBucklingRatio значение ManagedArrayCollection->FindAttribute<float>(ClothCollectionAttribute::FabricBucklingRatio, ClothCollectionGroup::Fabrics)
378 Записывает в FabricDensity значение ManagedArrayCollection->FindAttribute<float>(ClothCollectionAttribute::FabricDensity, ClothCollectionGroup::Fabrics)
379 Записывает в FabricFriction значение ManagedArrayCollection->FindAttribute<float>(ClothCollectionAttribute::FabricFriction, ClothCollectionGroup::Fabrics)
380 Записывает в FabricDamping значение ManagedArrayCollection->FindAttribute<float>(ClothCollectionAttribute::FabricDamping, ClothCollectionGroup::Fabrics)
381 Записывает в FabricPressure значение ManagedArrayCollection->FindAttribute<float>(ClothCollectionAttribute::FabricPressure, ClothCollectionGroup::Fabrics)
382 Записывает в FabricLayer значение ManagedArrayCollection->FindAttribute<int32>(ClothCollectionAttribute::FabricLayer, ClothCollectionGroup::Fabrics)
383 Записывает в FabricCollisionThickness значение ManagedArrayCollection->FindAttribute<float>(ClothCollectionAttribute::FabricCollisionThickness, ClothCollectionGroup::Fabrics)
386 Записывает в SimIndices2D значение ManagedArrayCollection->FindAttribute<FIntVector3>(ClothCollectionAttribute::SimIndices2D, ClothCollectionGroup::SimFaces)
387 Записывает в SimIndices3D значение ManagedArrayCollection->FindAttribute<FIntVector3>(ClothCollectionAttribute::SimIndices3D, ClothCollectionGroup::SimFaces)
390 Записывает в SimPosition2D значение ManagedArrayCollection->FindAttribute<FVector2f>(ClothCollectionAttribute::SimPosition2D, ClothCollectionGroup::SimVertices2D)
391 Записывает в SimVertex3DLookup значение ManagedArrayCollection->FindAttribute<int32>(ClothCollectionAttribute::SimVertex3DLookup, ClothCollectionGroup::SimVertices2D)
392 Записывает в SimImportVertexID значение ManagedArrayCollection->FindAttribute<int32>(ClothCollectionAttribute::SimImportVertexID, ClothCollectionGroup::SimVertices2D)
395 Записывает в SimPosition3D значение ManagedArrayCollection->FindAttribute<FVector3f>(ClothCollectionAttribute::SimPosition3D, ClothCollectionGroup::SimVertices3D)
396 Записывает в PreResizedSimPosition3D значение ManagedArrayCollection->FindAttribute<FVector3f>(ClothCollectionAttribute::PreResizedSimPosition3D, ClothCollectionGroup::SimVertices3D)
397 Записывает в SimNormal значение ManagedArrayCollection->FindAttribute<FVector3f>(ClothCollectionAttribute::SimNormal, ClothCollectionGroup::SimVertices3D)
398 Записывает в SimBoneIndices значение ManagedArrayCollection->FindAttribute<TArray<int32>>(ClothCollectionAttribute::SimBoneIndices, ClothCollectionGroup::SimVertices3D)
399 Записывает в SimBoneWeights значение ManagedArrayCollection->FindAttribute<TArray<float>>(ClothCollectionAttribute::SimBoneWeights, ClothCollectionGroup::SimVertices3D)
400 Записывает в TetherKinematicIndex значение ManagedArrayCollection->FindAttribute<TArray<int32>>(ClothCollectionAttribute::TetherKinematicIndex, ClothCollectionGroup::SimVertices3D)
401 Записывает в TetherReferenceLength значение ManagedArrayCollection->FindAttribute<TArray<float>>(ClothCollectionAttribute::TetherReferenceLength, ClothCollectionGroup::SimVertices3D)
402 Записывает в SimVertex2DLookup значение ManagedArrayCollection->FindAttribute<TArray<int32>>(ClothCollectionAttribute::SimVertex2DLookup, ClothCollectionGroup::SimVertices3D)
403 Записывает в SeamStitchLookup значение ManagedArrayCollection->FindAttribute<TArray<int32>>(ClothCollectionAttribute::SeamStitchLookup, ClothCollectionGroup::SimVertices3D)
404 Записывает в SimCustomResizingBlend значение ManagedArrayCollection->FindAttribute<float>(ClothCollectionAttribute::SimCustomResizingBlend, ClothCollectionGroup::SimVertices3D)
407 Записывает в SimMorphTargetName значение ManagedArrayCollection->FindAttribute<FString>(ClothCollectionAttribute::SimMorphTargetName, ClothCollectionGroup::SimMorphTargets)
408 Записывает в SimMorphTargetVerticesStart значение ManagedArrayCollection->FindAttribute<int32>(ClothCollectionAttribute::SimMorphTargetVerticesStart, ClothCollectionGroup::SimMorphTargets)
409 Записывает в SimMorphTargetVerticesEnd значение ManagedArrayCollection->FindAttribute<int32>(ClothCollectionAttribute::SimMorphTargetVerticesEnd, ClothCollectionGroup::SimMorphTargets)
412 Записывает в SimMorphTargetPositionDelta значение ManagedArrayCollection->FindAttribute<FVector3f>(ClothCollectionAttribute::SimMorphTargetPositionDelta, ClothCollectionGroup::SimMorphTargetVertices)
413 Записывает в SimMorphTargetTangentZDelta значение ManagedArrayCollection->FindAttribute<FVector3f>(ClothCollectionAttribute::SimMorphTargetTangentZDelta, ClothCollectionGroup::SimMorphTargetVertices)
414 Записывает в SimMorphTargetSimVertex3DIndex значение ManagedArrayCollection->FindAttribute<int32>(ClothCollectionAttribute::SimMorphTargetSimVertex3DIndex, ClothCollectionGroup::SimMorphTargetVertices)
417 Записывает в RenderIndices значение ManagedArrayCollection->FindAttribute<FIntVector3>(ClothCollectionAttribute::RenderIndices, ClothCollectionGroup::RenderFaces)
420 Записывает в RenderPosition значение ManagedArrayCollection->FindAttribute<FVector3f>(ClothCollectionAttribute::RenderPosition, ClothCollectionGroup::RenderVertices)
421 Записывает в RenderNormal значение ManagedArrayCollection->FindAttribute<FVector3f>(ClothCollectionAttribute::RenderNormal, ClothCollectionGroup::RenderVertices)
422 Записывает в RenderTangentU значение ManagedArrayCollection->FindAttribute<FVector3f>(ClothCollectionAttribute::RenderTangentU, ClothCollectionGroup::RenderVertices)
423 Записывает в RenderTangentV значение ManagedArrayCollection->FindAttribute<FVector3f>(ClothCollectionAttribute::RenderTangentV, ClothCollectionGroup::RenderVertices)
424 Записывает в RenderUVs значение ManagedArrayCollection->FindAttribute<TArray<FVector2f>>(ClothCollectionAttribute::RenderUVs, ClothCollectionGroup::RenderVertices)
425 Записывает в RenderColor значение ManagedArrayCollection->FindAttribute<FLinearColor>(ClothCollectionAttribute::RenderColor, ClothCollectionGroup::RenderVertices)
426 Записывает в RenderBoneIndices значение ManagedArrayCollection->FindAttribute<TArray<int32>>(ClothCollectionAttribute::RenderBoneIndices, ClothCollectionGroup::RenderVertices)
427 Записывает в RenderBoneWeights значение ManagedArrayCollection->FindAttribute<TArray<float>>(ClothCollectionAttribute::RenderBoneWeights, ClothCollectionGroup::RenderVertices)
428 Записывает в RenderDeformerPositionBaryCoordsAndDist значение ManagedArrayCollection->FindAttribute<TArray<FVector4f>>(ClothCollectionAttribute::RenderDeformerPositionBaryCoordsAndDist, ClothCollectionGroup::RenderVertices)
429 Записывает в RenderDeformerNormalBaryCoordsAndDist значение ManagedArrayCollection->FindAttribute<TArray<FVector4f>>(ClothCollectionAttribute::RenderDeformerNormalBaryCoordsAndDist, ClothCollectionGroup::RenderVertices)
430 Записывает в RenderDeformerTangentBaryCoordsAndDist значение ManagedArrayCollection->FindAttribute<TArray<FVector4f>>(ClothCollectionAttribute::RenderDeformerTangentBaryCoordsAndDist, ClothCollectionGroup::RenderVertices)
431 Записывает в RenderDeformerSimIndices3D значение ManagedArrayCollection->FindAttribute<TArray<FIntVector3>>(ClothCollectionAttribute::RenderDeformerSimIndices3D, ClothCollectionGroup::RenderVertices)
432 Записывает в RenderDeformerWeight значение ManagedArrayCollection->FindAttribute<TArray<float>>(ClothCollectionAttribute::RenderDeformerWeight, ClothCollectionGroup::RenderVertices)
433 Записывает в RenderDeformerSkinningBlend значение ManagedArrayCollection->FindAttribute<float>(ClothCollectionAttribute::RenderDeformerSkinningBlend, ClothCollectionGroup::RenderVertices)
434 Записывает в RenderCustomResizingBlend значение ManagedArrayCollection->FindAttribute<float>(ClothCollectionAttribute::RenderCustomResizingBlend, ClothCollectionGroup::RenderVertices)
437 Записывает в CustomResizingRegionSet значение ManagedArrayCollection->FindAttribute<FString>(ClothCollectionAttribute::CustomResizingRegionSet, ClothCollectionGroup::CustomResizingRegions)
438 Записывает в CustomResizingRegionType значение ManagedArrayCollection->FindAttribute<int32>(ClothCollectionAttribute::CustomResizingRegionType, ClothCollectionGroup::CustomResizingRegions)
441 Записывает в SimAccessoryMeshName значение ManagedArrayCollection->FindAttribute<FName>(ClothCollectionAttribute::SimAccessoryMeshName, ClothCollectionGroup::SimAccessoryMeshes)
442 Записывает в SimAccessoryMeshPosition3DAttribute значение ManagedArrayCollection->FindAttribute<FName>(ClothCollectionAttribute::SimAccessoryMeshPosition3DAttribute, ClothCollectionGroup::SimAccessoryMeshes)
443 Записывает в SimAccessoryMeshNormalAttribute значение ManagedArrayCollection->FindAttribute<FName>(ClothCollectionAttribute::SimAccessoryMeshNormalAttribute, ClothCollectionGroup::SimAccessoryMeshes)
444 Записывает в SimAccessoryMeshBoneIndicesAttribute значение ManagedArrayCollection->FindAttribute<FName>(ClothCollectionAttribute::SimAccessoryMeshBoneIndicesAttribute, ClothCollectionGroup::SimAccessoryMeshes)
445 Записывает в SimAccessoryMeshBoneWeightsAttribute значение ManagedArrayCollection->FindAttribute<FName>(ClothCollectionAttribute::SimAccessoryMeshBoneWeightsAttribute, ClothCollectionGroup::SimAccessoryMeshes)
```

<a id="sym-113290"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::FConstClothCollection

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.cpp, строка 448 · function

```
UE::Chaos::ClothAsset::FConstClothCollection::FConstClothCollection(const TSharedRef<const FManagedArrayCollection> & InManagedArrayCollection)
```

AST · строки 448–451

```
449 Инициализирует — : FConstClothCollection(InManagedArrayCollection, TProtectedInit{})
450 Пустое тело функции.
```

<a id="sym-113291"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::IsValid

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.cpp, строка 453 · function

```
bool UE::Chaos::ClothAsset::FConstClothCollection::IsValid(EClothCollectionExtendedSchemas OptionalSchemas) const
```

AST · строки 453–598

```
455 Если (EnumHasAnyFlags(OptionalSchemas, EClothCollectionExtendedSchemas::CookedOnly))
458   Возвращает SimMorphTargetName && SimMorphTargetVerticesStart && SimMorphTargetVerticesEnd && // Sim Morph Target Vertices Group SimMorphTargetPositionDelta && SimMorphTargetTangentZDelta && SimMorphTargetSimVertex3DIndex && // Sim Vertices 3D Group PreResizedSimPosition3D && // Sim Accessory Meshes Group SimAccessoryMeshName && SimAccessoryMeshPosition3DAttribute && SimAccessoryMeshNormalAttribute && SimAccessoryMeshBoneIndicesAttribute && SimAccessoryMeshBoneWeightsAttribute
479 Возвращает // LODs Group PhysicsAssetSoftObjectPathName && SkeletalMeshSoftObjectPathName && ReferenceBoneName && CopyAllUserAttributesToSimModel && // Solvers Group (!EnumHasAnyFlags(OptionalSchemas, EClothCollectionExtendedSchemas::Solvers) || (SolverGravity && SolverAirDamping && SolverSubSteps && SolverTimeStep)) && // Seam Group SeamStitchStart && SeamStitchEnd && // Seam Stitches Group SeamStitch2DEndIndices && SeamStitch3DIndex && // Sim Patterns Group SimVertices2DStart && SimVertices2DEnd && SimFacesStart && SimFacesEnd && SimPatternFabric && // Render Patterns Group RenderVerticesStart && RenderVerticesEnd && RenderFacesStart && RenderFacesEnd && RenderMaterialSoftObjectPathName && (!EnumHasAnyFlags(OptionalSchemas, EClothCollectionExtendedSchemas::RenderDeformer) || RenderDeformerNumInfluences) && // Sim Faces Group SimIndices2D && SimIndices3D && // Fabrics Group (!EnumHasAnyFlags(OptionalSchemas, EClothCollectionExtendedSchemas::Fabrics) || (FabricBendingStiffness && FabricBucklingStiffness && FabricStretchStiffness && FabricBucklingRatio && FabricDensity && FabricFriction && FabricDamping && FabricPressure && FabricLayer && FabricCollisionThickness)) && // Sim Vertices 2D Group SimPosition2D && SimVertex3DLookup && (!EnumHasAnyFlags(OptionalSchemas, EClothCollectionExtendedSchemas::Import) || (SimImportVertexID)) && // Sim Vertices 3D Group SimPosition3D && SimNormal && SimBoneIndices && SimBoneWeights && TetherKinematicIndex && TetherReferenceLength && SimVertex2DLookup && SeamStitchLookup && (!EnumHasAnyFlags(OptionalSchemas, EClothCollectionExtendedSchemas::Resizing) || (SimCustomResizingBlend && PreResizedSimPosition3D)) && // Sim Morph Targets Group (!EnumHasAnyFlags(OptionalSchemas, EClothCollectionExtendedSchemas::SimMorphTargets) || (SimMorphTargetName && SimMorphTargetVerticesStart && SimMorphTargetVerticesEnd)) && // Sim Morph Target Vertices Group (!EnumHasAnyFlags(OptionalSchemas, EClothCollectionExtendedSchemas::SimMorphTargets) || (SimMorphTargetPositionDelta && SimMorphTargetTangentZDelta && SimMorphTargetSimVertex3DIndex)) && // Render Faces Group RenderIndices && // Render Vertices Group RenderPosition && RenderNormal && RenderTangentU && RenderTangentV && RenderUVs && RenderColor && RenderBoneIndices && RenderBoneWeights && (!EnumHasAnyFlags(OptionalSchemas, EClothCollectionExtendedSchemas::RenderDeformer) || (RenderDeformerPositionBaryCoordsAndDist && RenderDeformerNormalBaryCoordsAndDist && RenderDeformerTangentBaryCoordsAndDist && RenderDeformerSimIndices3D && RenderDeformerWeight && RenderDeformerSkinningBlend)) && (!EnumHasAnyFlags(OptionalSchemas, EClothCollectionExtendedSchemas::Resizing) || RenderCustomResizingBlend) && // Group Resizing Group (!EnumHasAnyFlags(OptionalSchemas, EClothCollectionExtendedSchemas::Resizing) || (CustomResizingRegionSet && CustomResizingRegionType)) && // Sim Accessory Meshes Group (!EnumHasAnyFlags(OptionalSchemas, EClothCollectionExtendedSchemas::SimAccessoryMeshes) || (SimAccessoryMeshName && SimAccessoryMeshPosition3DAttribute && SimAccessoryMeshNormalAttribute && SimAccessoryMeshBoneIndicesAttribute && SimAccessoryMeshBoneWeightsAttribute))
```

<a id="sym-113292"></a>

## UE::Chaos::ClothAsset::FClothCollection::FClothCollection

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.cpp, строка 600 · function

```
UE::Chaos::ClothAsset::FClothCollection::FClothCollection(const TSharedRef<FManagedArrayCollection> & InManagedArrayCollection)
```

AST · строки 600–603

```
601 Инициализирует — : FConstClothCollection(InManagedArrayCollection, TProtectedInit{})
602 Пустое тело функции.
```

<a id="sym-113293"></a>

## UE::Chaos::ClothAsset::FClothCollection::DefineSchema

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.cpp, строка 605 · function

```
void UE::Chaos::ClothAsset::FClothCollection::DefineSchema(EClothCollectionExtendedSchemas OptionalSchemas)
```

AST · строки 605–785

```
607 Объявляет — using namespace UE::Chaos::ClothAsset::Private;
610 Объявляет — constexpr bool bSaved = true;
611 Объявляет — constexpr bool bAllowCircularDependency = true;
612 Объявляет — FManagedArrayCollection::FConstructionParameters SeamStitchesDependency(ClothCollectionGroup::SeamStitches, bSaved, bAllowCircularDependency);
613 Объявляет — FManagedArrayCollection::FConstructionParameters RenderFacesDependency(ClothCollectionGroup::RenderFaces, bSaved, bAllowCircularDependency);
614 Объявляет — FManagedArrayCollection::FConstructionParameters RenderVerticesDependency(ClothCollectionGroup::RenderVertices, bSaved, bAllowCircularDependency);
615 Объявляет — FManagedArrayCollection::FConstructionParameters SimFacesDependency(ClothCollectionGroup::SimFaces, bSaved, bAllowCircularDependency);
616 Объявляет — FManagedArrayCollection::FConstructionParameters SimFabricsDependency(ClothCollectionGroup::Fabrics, bSaved, bAllowCircularDependency);
617 Объявляет — FManagedArrayCollection::FConstructionParameters SimVertices2DDependency(ClothCollectionGroup::SimVertices2D, bSaved, bAllowCircularDependency);
618 Объявляет — FManagedArrayCollection::FConstructionParameters SimVertices3DDependency(ClothCollectionGroup::SimVertices3D, bSaved, bAllowCircularDependency);
619 Объявляет — FManagedArrayCollection::FConstructionParameters SimMorphTargetVerticesDependency(ClothCollectionGroup::SimMorphTargetVertices, bSaved, bAllowCircularDependency);
621 Если (EnumHasAnyFlags(OptionalSchemas, EClothCollectionExtendedSchemas::CookedOnly))
626   Записывает в SimMorphTargetName значение &GetManagedArrayCollection()->AddAttribute<FString>(ClothCollectionAttribute::SimMorphTargetName, ClothCollectionGroup::SimMorphTargets)
627   Записывает в SimMorphTargetVerticesStart значение &GetManagedArrayCollection()->AddAttribute<int32>(ClothCollectionAttribute::SimMorphTargetVerticesStart, ClothCollectionGroup::SimMorphTargets)
628   Записывает в SimMorphTargetVerticesEnd значение &GetManagedArrayCollection()->AddAttribute<int32>(ClothCollectionAttribute::SimMorphTargetVerticesEnd, ClothCollectionGroup::SimMorphTargets)
631   Записывает в SimMorphTargetPositionDelta значение &GetManagedArrayCollection()->AddAttribute<FVector3f>(ClothCollectionAttribute::SimMorphTargetPositionDelta, ClothCollectionGroup::SimMorphTargetVertices)
632   Записывает в SimMorphTargetTangentZDelta значение &GetManagedArrayCollection()->AddAttribute<FVector3f>(ClothCollectionAttribute::SimMorphTargetTangentZDelta, ClothCollectionGroup::SimMorphTargetVertices)
633   Записывает в SimMorphTargetSimVertex3DIndex значение &GetManagedArrayCollection()->AddAttribute<int32>(ClothCollectionAttribute::SimMorphTargetSimVertex3DIndex, ClothCollectionGroup::SimMorphTargetVertices)
636   Записывает в PreResizedSimPosition3D значение &GetManagedArrayCollection()->AddAttribute<FVector3f>(ClothCollectionAttribute::PreResizedSimPosition3D, ClothCollectionGroup::SimVertices3D)
639   Записывает в SimAccessoryMeshName значение &GetManagedArrayCollection()->AddAttribute<FName>(ClothCollectionAttribute::SimAccessoryMeshName, ClothCollectionGroup::SimAccessoryMeshes)
640   Записывает в SimAccessoryMeshPosition3DAttribute значение &GetManagedArrayCollection()->AddAttribute<FName>(ClothCollectionAttribute::SimAccessoryMeshPosition3DAttribute, ClothCollectionGroup::SimAccessoryMeshes)
641   Записывает в SimAccessoryMeshNormalAttribute значение &GetManagedArrayCollection()->AddAttribute<FName>(ClothCollectionAttribute::SimAccessoryMeshNormalAttribute, ClothCollectionGroup::SimAccessoryMeshes)
642   Записывает в SimAccessoryMeshBoneIndicesAttribute значение &GetManagedArrayCollection()->AddAttribute<FName>(ClothCollectionAttribute::SimAccessoryMeshBoneIndicesAttribute, ClothCollectionGroup::SimAccessoryMeshes)
643   Записывает в SimAccessoryMeshBoneWeightsAttribute значение &GetManagedArrayCollection()->AddAttribute<FName>(ClothCollectionAttribute::SimAccessoryMeshBoneWeightsAttribute, ClothCollectionGroup::SimAccessoryMeshes)
645   Завершает вызов без значения
649 Записывает в PhysicsAssetSoftObjectPathName значение &GetManagedArrayCollection()->AddAttribute<FSoftObjectPath>(ClothCollectionAttribute::PhysicsAssetSoftObjectPathName, ClothCollectionGroup::Lods)
650 Записывает в SkeletalMeshSoftObjectPathName значение &GetManagedArrayCollection()->AddAttribute<FSoftObjectPath>(ClothCollectionAttribute::SkeletalMeshSoftObjectPathName, ClothCollectionGroup::Lods)
651 Записывает в ReferenceBoneName значение &GetManagedArrayCollection()->AddAttribute<FName>(ClothCollectionAttribute::ReferenceBoneName, ClothCollectionGroup::Lods)
652 Записывает в CopyAllUserAttributesToSimModel значение &GetManagedArrayCollection()->AddAttribute<bool>(ClothCollectionAttribute::CopyAllUserAttributesToSimModel, ClothCollectionGroup::Lods)
655 Если (EnumHasAnyFlags(OptionalSchemas, EClothCollectionExtendedSchemas::Solvers))
657   Записывает в SolverGravity значение &GetManagedArrayCollection()->AddAttribute<FVector3f>(ClothCollectionAttribute::SolverGravity, ClothCollectionGroup::Solvers)
658   Записывает в SolverAirDamping значение &GetManagedArrayCollection()->AddAttribute<float>(ClothCollectionAttribute::SolverAirDamping, ClothCollectionGroup::Solvers)
659   Записывает в SolverSubSteps значение &GetManagedArrayCollection()->AddAttribute<int32>(ClothCollectionAttribute::SolverSubSteps, ClothCollectionGroup::Solvers)
660   Записывает в SolverTimeStep значение &GetManagedArrayCollection()->AddAttribute<float>(ClothCollectionAttribute::SolverTimeStep, ClothCollectionGroup::Solvers)
664 Записывает в SeamStitchStart значение &GetManagedArrayCollection()->AddAttribute<int32>(ClothCollectionAttribute::SeamStitchStart, ClothCollectionGroup::Seams, SeamStitchesDependency)
665 Записывает в SeamStitchEnd значение &GetManagedArrayCollection()->AddAttribute<int32>(ClothCollectionAttribute::SeamStitchEnd, ClothCollectionGroup::Seams, SeamStitchesDependency)
668 Записывает в SeamStitch2DEndIndices значение &GetManagedArrayCollection()->AddAttribute<FIntVector2>(ClothCollectionAttribute::SeamStitch2DEndIndices, ClothCollectionGroup::SeamStitches, SimVertices2DDependency)
669 Записывает в SeamStitch3DIndex значение &GetManagedArrayCollection()->AddAttribute<int32>(ClothCollectionAttribute::SeamStitch3DIndex, ClothCollectionGroup::SeamStitches, SimVertices3DDependency)
672 Записывает в SimVertices2DStart значение &GetManagedArrayCollection()->AddAttribute<int32>(ClothCollectionAttribute::SimVertices2DStart, ClothCollectionGroup::SimPatterns, SimVertices2DDependency)
673 Записывает в SimVertices2DEnd значение &GetManagedArrayCollection()->AddAttribute<int32>(ClothCollectionAttribute::SimVertices2DEnd, ClothCollectionGroup::SimPatterns, SimVertices2DDependency)
674 Записывает в SimFacesStart значение &GetManagedArrayCollection()->AddAttribute<int32>(ClothCollectionAttribute::SimFacesStart, ClothCollectionGroup::SimPatterns, SimFacesDependency)
675 Записывает в SimFacesEnd значение &GetManagedArrayCollection()->AddAttribute<int32>(ClothCollectionAttribute::SimFacesEnd, ClothCollectionGroup::SimPatterns, SimFacesDependency)
676 Записывает в SimPatternFabric значение &GetManagedArrayCollection()->AddAttribute<int32>(ClothCollectionAttribute::SimPatternFabric, ClothCollectionGroup::SimPatterns, SimFabricsDependency)
679 Записывает в RenderVerticesStart значение &GetManagedArrayCollection()->AddAttribute<int32>(ClothCollectionAttribute::RenderVerticesStart, ClothCollectionGroup::RenderPatterns, RenderVerticesDependency)
680 Записывает в RenderVerticesEnd значение &GetManagedArrayCollection()->AddAttribute<int32>(ClothCollectionAttribute::RenderVerticesEnd, ClothCollectionGroup::RenderPatterns, RenderVerticesDependency)
681 Записывает в RenderFacesStart значение &GetManagedArrayCollection()->AddAttribute<int32>(ClothCollectionAttribute::RenderFacesStart, ClothCollectionGroup::RenderPatterns, RenderFacesDependency)
682 Записывает в RenderFacesEnd значение &GetManagedArrayCollection()->AddAttribute<int32>(ClothCollectionAttribute::RenderFacesEnd, ClothCollectionGroup::RenderPatterns, RenderFacesDependency)
683 Записывает в RenderMaterialSoftObjectPathName значение &GetManagedArrayCollection()->AddAttribute<FSoftObjectPath>(ClothCollectionAttribute::RenderMaterialSoftObjectPathName, ClothCollectionGroup::RenderPatterns)
686 Если (EnumHasAnyFlags(OptionalSchemas, EClothCollectionExtendedSchemas::Fabrics))
688   Записывает в FabricBendingStiffness значение &GetManagedArrayCollection()->AddAttribute<FVector3f>(ClothCollectionAttribute::FabricBendingStiffness, ClothCollectionGroup::Fabrics)
689   Записывает в FabricBucklingStiffness значение &GetManagedArrayCollection()->AddAttribute<FVector3f>(ClothCollectionAttribute::FabricBucklingStiffness, ClothCollectionGroup::Fabrics)
690   Записывает в FabricStretchStiffness значение &GetManagedArrayCollection()->AddAttribute<FVector3f>(ClothCollectionAttribute::FabricStretchStiffness, ClothCollectionGroup::Fabrics)
691   Записывает в FabricBucklingRatio значение &GetManagedArrayCollection()->AddAttribute<float>(ClothCollectionAttribute::FabricBucklingRatio, ClothCollectionGroup::Fabrics)
692   Записывает в FabricDensity значение &GetManagedArrayCollection()->AddAttribute<float>(ClothCollectionAttribute::FabricDensity, ClothCollectionGroup::Fabrics)
693   Записывает в FabricFriction значение &GetManagedArrayCollection()->AddAttribute<float>(ClothCollectionAttribute::FabricFriction, ClothCollectionGroup::Fabrics)
694   Записывает в FabricDamping значение &GetManagedArrayCollection()->AddAttribute<float>(ClothCollectionAttribute::FabricDamping, ClothCollectionGroup::Fabrics)
695   Записывает в FabricPressure значение &GetManagedArrayCollection()->AddAttribute<float>(ClothCollectionAttribute::FabricPressure, ClothCollectionGroup::Fabrics)
696   Записывает в FabricLayer значение &GetManagedArrayCollection()->AddAttribute<int32>(ClothCollectionAttribute::FabricLayer, ClothCollectionGroup::Fabrics)
697   Записывает в FabricCollisionThickness значение &GetManagedArrayCollection()->AddAttribute<float>(ClothCollectionAttribute::FabricCollisionThickness, ClothCollectionGroup::Fabrics)
701 Записывает в SimIndices2D значение &GetManagedArrayCollection()->AddAttribute<FIntVector3>(ClothCollectionAttribute::SimIndices2D, ClothCollectionGroup::SimFaces, SimVertices2DDependency)
702 Записывает в SimIndices3D значение &GetManagedArrayCollection()->AddAttribute<FIntVector3>(ClothCollectionAttribute::SimIndices3D, ClothCollectionGroup::SimFaces, SimVertices3DDependency)
705 Записывает в SimPosition2D значение &GetManagedArrayCollection()->AddAttribute<FVector2f>(ClothCollectionAttribute::SimPosition2D, ClothCollectionGroup::SimVertices2D)
706 Записывает в SimVertex3DLookup значение &GetManagedArrayCollection()->AddAttribute<int32>(ClothCollectionAttribute::SimVertex3DLookup, ClothCollectionGroup::SimVertices2D, SimVertices3DDependency)
707 Если (EnumHasAnyFlags(OptionalSchemas, EClothCollectionExtendedSchemas::Import))
709   Записывает в SimImportVertexID значение &GetManagedArrayCollection()->AddAttribute<int32>(ClothCollectionAttribute::SimImportVertexID, ClothCollectionGroup::SimVertices2D)
713 Записывает в SimPosition3D значение &GetManagedArrayCollection()->AddAttribute<FVector3f>(ClothCollectionAttribute::SimPosition3D, ClothCollectionGroup::SimVertices3D)
714 Записывает в SimNormal значение &GetManagedArrayCollection()->AddAttribute<FVector3f>(ClothCollectionAttribute::SimNormal, ClothCollectionGroup::SimVertices3D)
715 Записывает в SimBoneIndices значение &GetManagedArrayCollection()->AddAttribute<TArray<int32>>(ClothCollectionAttribute::SimBoneIndices, ClothCollectionGroup::SimVertices3D)
716 Записывает в SimBoneWeights значение &GetManagedArrayCollection()->AddAttribute<TArray<float>>(ClothCollectionAttribute::SimBoneWeights, ClothCollectionGroup::SimVertices3D)
717 Записывает в TetherKinematicIndex значение &GetManagedArrayCollection()->AddAttribute<TArray<int32>>(ClothCollectionAttribute::TetherKinematicIndex, ClothCollectionGroup::SimVertices3D, SimVertices3DDependency)
718 Записывает в TetherReferenceLength значение &GetManagedArrayCollection()->AddAttribute<TArray<float>>(ClothCollectionAttribute::TetherReferenceLength, ClothCollectionGroup::SimVertices3D)
719 Записывает в SimVertex2DLookup значение &GetManagedArrayCollection()->AddAttribute<TArray<int32>>(ClothCollectionAttribute::SimVertex2DLookup, ClothCollectionGroup::SimVertices3D, SimVertices2DDependency)
720 Записывает в SeamStitchLookup значение &GetManagedArrayCollection()->AddAttribute<TArray<int32>>(ClothCollectionAttribute::SeamStitchLookup, ClothCollectionGroup::SimVertices3D, SeamStitchesDependency)
722 Если (EnumHasAnyFlags(OptionalSchemas, EClothCollectionExtendedSchemas::SimMorphTargets))
725   Записывает в SimMorphTargetName значение &GetManagedArrayCollection()->AddAttribute<FString>(ClothCollectionAttribute::SimMorphTargetName, ClothCollectionGroup::SimMorphTargets)
726   Записывает в SimMorphTargetVerticesStart значение &GetManagedArrayCollection()->AddAttribute<int32>(ClothCollectionAttribute::SimMorphTargetVerticesStart, ClothCollectionGroup::SimMorphTargets, SimMorphTargetVerticesDependency)
727   Записывает в SimMorphTargetVerticesEnd значение &GetManagedArrayCollection()->AddAttribute<int32>(ClothCollectionAttribute::SimMorphTargetVerticesEnd, ClothCollectionGroup::SimMorphTargets, SimMorphTargetVerticesDependency)
730   Записывает в SimMorphTargetPositionDelta значение &GetManagedArrayCollection()->AddAttribute<FVector3f>(ClothCollectionAttribute::SimMorphTargetPositionDelta, ClothCollectionGroup::SimMorphTargetVertices)
731   Записывает в SimMorphTargetTangentZDelta значение &GetManagedArrayCollection()->AddAttribute<FVector3f>(ClothCollectionAttribute::SimMorphTargetTangentZDelta, ClothCollectionGroup::SimMorphTargetVertices)
732   Записывает в SimMorphTargetSimVertex3DIndex значение &GetManagedArrayCollection()->AddAttribute<int32>(ClothCollectionAttribute::SimMorphTargetSimVertex3DIndex, ClothCollectionGroup::SimMorphTargetVertices, SimVertices3DDependency)
736 Записывает в RenderIndices значение &GetManagedArrayCollection()->AddAttribute<FIntVector3>(ClothCollectionAttribute::RenderIndices, ClothCollectionGroup::RenderFaces, RenderVerticesDependency)
739 Записывает в RenderPosition значение &GetManagedArrayCollection()->AddAttribute<FVector3f>(ClothCollectionAttribute::RenderPosition, ClothCollectionGroup::RenderVertices)
740 Записывает в RenderNormal значение &GetManagedArrayCollection()->AddAttribute<FVector3f>(ClothCollectionAttribute::RenderNormal, ClothCollectionGroup::RenderVertices)
741 Записывает в RenderTangentU значение &GetManagedArrayCollection()->AddAttribute<FVector3f>(ClothCollectionAttribute::RenderTangentU, ClothCollectionGroup::RenderVertices)
742 Записывает в RenderTangentV значение &GetManagedArrayCollection()->AddAttribute<FVector3f>(ClothCollectionAttribute::RenderTangentV, ClothCollectionGroup::RenderVertices)
743 Записывает в RenderUVs значение &GetManagedArrayCollection()->AddAttribute<TArray<FVector2f>>(ClothCollectionAttribute::RenderUVs, ClothCollectionGroup::RenderVertices)
744 Записывает в RenderColor значение &GetManagedArrayCollection()->AddAttribute<FLinearColor>(ClothCollectionAttribute::RenderColor, ClothCollectionGroup::RenderVertices)
745 Записывает в RenderBoneIndices значение &GetManagedArrayCollection()->AddAttribute<TArray<int32>>(ClothCollectionAttribute::RenderBoneIndices, ClothCollectionGroup::RenderVertices)
746 Записывает в RenderBoneWeights значение &GetManagedArrayCollection()->AddAttribute<TArray<float>>(ClothCollectionAttribute::RenderBoneWeights, ClothCollectionGroup::RenderVertices)
748 Если (EnumHasAnyFlags(OptionalSchemas, EClothCollectionExtendedSchemas::RenderDeformer))
751   Записывает в RenderDeformerNumInfluences значение &GetManagedArrayCollection()->AddAttribute<int32>(ClothCollectionAttribute::RenderDeformerNumInfluences, ClothCollectionGroup::RenderPatterns)
754   Записывает в RenderDeformerPositionBaryCoordsAndDist значение &GetManagedArrayCollection()->AddAttribute<TArray<FVector4f>>(ClothCollectionAttribute::RenderDeformerPositionBaryCoordsAndDist, ClothCollectionGroup::RenderVertices)
755   Записывает в RenderDeformerNormalBaryCoordsAndDist значение &GetManagedArrayCollection()->AddAttribute<TArray<FVector4f>>(ClothCollectionAttribute::RenderDeformerNormalBaryCoordsAndDist, ClothCollectionGroup::RenderVertices)
756   Записывает в RenderDeformerTangentBaryCoordsAndDist значение &GetManagedArrayCollection()->AddAttribute<TArray<FVector4f>>(ClothCollectionAttribute::RenderDeformerTangentBaryCoordsAndDist, ClothCollectionGroup::RenderVertices)
757   Записывает в RenderDeformerSimIndices3D значение &GetManagedArrayCollection()->AddAttribute<TArray<FIntVector3>>(ClothCollectionAttribute::RenderDeformerSimIndices3D, ClothCollectionGroup::RenderVertices, SimVertices3DDependency)
758   Записывает в RenderDeformerWeight значение &GetManagedArrayCollection()->AddAttribute<TArray<float>>(ClothCollectionAttribute::RenderDeformerWeight, ClothCollectionGroup::RenderVertices)
759   Записывает в RenderDeformerSkinningBlend значение &GetManagedArrayCollection()->AddAttribute<float>(ClothCollectionAttribute::RenderDeformerSkinningBlend, ClothCollectionGroup::RenderVertices)
762 Если (EnumHasAnyFlags(OptionalSchemas, EClothCollectionExtendedSchemas::Resizing))
765   Записывает в SimCustomResizingBlend значение &GetManagedArrayCollection()->AddAttribute<float>(ClothCollectionAttribute::SimCustomResizingBlend, ClothCollectionGroup::SimVertices3D)
766   Записывает в PreResizedSimPosition3D значение &GetManagedArrayCollection()->AddAttribute<FVector3f>(ClothCollectionAttribute::PreResizedSimPosition3D, ClothCollectionGroup::SimVertices3D)
769   Записывает в RenderCustomResizingBlend значение &GetManagedArrayCollection()->AddAttribute<float>(ClothCollectionAttribute::RenderCustomResizingBlend, ClothCollectionGroup::RenderVertices)
772   Записывает в CustomResizingRegionSet значение &GetManagedArrayCollection()->AddAttribute<FString>(ClothCollectionAttribute::CustomResizingRegionSet, ClothCollectionGroup::CustomResizingRegions)
773   Записывает в CustomResizingRegionType значение &GetManagedArrayCollection()->AddAttribute<int32>(ClothCollectionAttribute::CustomResizingRegionType, ClothCollectionGroup::CustomResizingRegions)
776 Если (EnumHasAnyFlags(OptionalSchemas, EClothCollectionExtendedSchemas::SimAccessoryMeshes))
779   Записывает в SimAccessoryMeshName значение &GetManagedArrayCollection()->AddAttribute<FName>(ClothCollectionAttribute::SimAccessoryMeshName, ClothCollectionGroup::SimAccessoryMeshes)
780   Записывает в SimAccessoryMeshPosition3DAttribute значение &GetManagedArrayCollection()->AddAttribute<FName>(ClothCollectionAttribute::SimAccessoryMeshPosition3DAttribute, ClothCollectionGroup::SimAccessoryMeshes)
781   Записывает в SimAccessoryMeshNormalAttribute значение &GetManagedArrayCollection()->AddAttribute<FName>(ClothCollectionAttribute::SimAccessoryMeshNormalAttribute, ClothCollectionGroup::SimAccessoryMeshes)
782   Записывает в SimAccessoryMeshBoneIndicesAttribute значение &GetManagedArrayCollection()->AddAttribute<FName>(ClothCollectionAttribute::SimAccessoryMeshBoneIndicesAttribute, ClothCollectionGroup::SimAccessoryMeshes)
783   Записывает в SimAccessoryMeshBoneWeightsAttribute значение &GetManagedArrayCollection()->AddAttribute<FName>(ClothCollectionAttribute::SimAccessoryMeshBoneWeightsAttribute, ClothCollectionGroup::SimAccessoryMeshes)
```

<a id="sym-113294"></a>

## UE::Chaos::ClothAsset::FClothCollection::PostSerialize

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.cpp, строка 787 · function

```
void UE::Chaos::ClothAsset::FClothCollection::PostSerialize(const FArchive & Ar)
```

AST · строки 787–846

```
789 Если (Ar.IsLoading())
791   Объявляет — auto ConvertStringToSoftObjectPath = [](const TManagedArray<FString>& StringArray, TManagedArray<FSoftObjectPath>& SoftObjectPathArray) { check(StringArray.Num() == SoftObjectPathArray.Num()); for (int32 Index = 0; Index < StringArray.Num(); ++Index) { SoftObjectPathArray[Index] = FSoftObjectPath(StringArray[Index]); SoftObjectPathArray[Index].PreSavePath(); // This will fixup the path with redirects. } };
802   Если (const TManagedArray<FString>* const InPhysicsAssetPathArray = ManagedArrayCollection->FindAttributeTyped<FString>(ClothCollectionAttribute::PhysicsAssetPathName, ClothCollectionGroup::Lods))
804     Если (!PhysicsAssetSoftObjectPathName)
806       Записывает в PhysicsAssetSoftObjectPathName значение &GetManagedArrayCollection()->AddAttribute<FSoftObjectPath>(ClothCollectionAttribute::PhysicsAssetSoftObjectPathName, ClothCollectionGroup::Lods)
808     Вызывает ConvertStringToSoftObjectPath(*InPhysicsAssetPathArray, *GetPhysicsAssetSoftObjectPathName())
809     Вызывает GetManagedArrayCollection()->RemoveAttribute(ClothCollectionAttribute::PhysicsAssetPathName, ClothCollectionGroup::Lods)
813   Если (const TManagedArray<FString>* const InSkeletalMeshPathName = ManagedArrayCollection->FindAttributeTyped<FString>(ClothCollectionAttribute::SkeletalMeshPathName, ClothCollectionGroup::Lods))
815     Если (!SkeletalMeshSoftObjectPathName)
817       Записывает в SkeletalMeshSoftObjectPathName значение &GetManagedArrayCollection()->AddAttribute<FSoftObjectPath>(ClothCollectionAttribute::SkeletalMeshSoftObjectPathName, ClothCollectionGroup::Lods)
819     Вызывает ConvertStringToSoftObjectPath(*InSkeletalMeshPathName, *GetSkeletalMeshSoftObjectPathName())
820     Вызывает GetManagedArrayCollection()->RemoveAttribute(ClothCollectionAttribute::SkeletalMeshPathName, ClothCollectionGroup::Lods)
824   Если (const TManagedArray<FString>* const InRenderMaterialPathName = ManagedArrayCollection->FindAttributeTyped<FString>(ClothCollectionAttribute::RenderMaterialPathName, ClothCollectionGroup::RenderPatterns))
826     Если (!RenderMaterialSoftObjectPathName)
828       Записывает в RenderMaterialSoftObjectPathName значение &GetManagedArrayCollection()->AddAttribute<FSoftObjectPath>(ClothCollectionAttribute::RenderMaterialSoftObjectPathName, ClothCollectionGroup::RenderPatterns)
830     Вызывает ConvertStringToSoftObjectPath(*InRenderMaterialPathName, *GetRenderMaterialSoftObjectPathName())
831     Вызывает GetManagedArrayCollection()->RemoveAttribute(ClothCollectionAttribute::RenderMaterialPathName, ClothCollectionGroup::RenderPatterns)
835   Если (PhysicsAssetSoftObjectPathName && SkeletalMeshSoftObjectPathName && !ReferenceBoneName)
837     Записывает в ReferenceBoneName значение &GetManagedArrayCollection()->AddAttribute<FName>(ClothCollectionAttribute::ReferenceBoneName, ClothCollectionGroup::Lods)
841   Если (PhysicsAssetSoftObjectPathName && SkeletalMeshSoftObjectPathName && ReferenceBoneName && !CopyAllUserAttributesToSimModel)
843     Записывает в CopyAllUserAttributesToSimModel значение &GetManagedArrayCollection()->AddAttribute<bool>(ClothCollectionAttribute::CopyAllUserAttributesToSimModel, ClothCollectionGroup::Lods)
```

<a id="sym-113295"></a>

## UE::Chaos::ClothAsset::FClothCollection::PostSerialize::__anon6cff1cbc0102

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.cpp, строка 792 · function

```
UE::Chaos::ClothAsset::FClothCollection::PostSerialize::__anon6cff1cbc0102(const TManagedArray<FString>& StringArray, TManagedArray<FSoftObjectPath>& SoftObjectPathArray)
```

Лямбда AST · строки 792–799

```
791 Захват лямбды — []
793 Вызывает check(StringArray.Num() == SoftObjectPathArray.Num())
794 Цикл — for (int32 Index = 0; Index < StringArray.Num(); ++Index)
796   Записывает в SoftObjectPathArray[Index] значение FSoftObjectPath(StringArray[Index])
797   Вызывает SoftObjectPathArray[Index].PreSavePath()
```

<a id="sym-113296"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetNumElements

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.cpp, строка 848 · function

```
int32 UE::Chaos::ClothAsset::FConstClothCollection::GetNumElements(const FName & GroupName) const
```

Возвращает результат ManagedArrayCollection->NumElements с аргументами GroupName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 848–851

```
850 Возвращает ManagedArrayCollection->NumElements(GroupName)
```

<a id="sym-113297"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetNumElements

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.cpp, строка 853 · function

```
int32 UE::Chaos::ClothAsset::FConstClothCollection::GetNumElements(const TManagedArray<int32> * StartArray,const TManagedArray<int32> * EndArray,int32 ArrayIndex) const
```

AST · строки 853–867

```
855 Если (StartArray && StartArray->GetConstArray().IsValidIndex(ArrayIndex) && EndArray && EndArray->GetConstArray().IsValidIndex(ArrayIndex))
858   Объявляет — const int32 Start = (*StartArray)[ArrayIndex];
859   Объявляет — const int32 End = (*EndArray)[ArrayIndex];
860   Если (Start != INDEX_NONE && End != INDEX_NONE)
862     Возвращает End - Start + 1
864   Вызывает checkf(Start == End, TEXT("Only one boundary of the range is set to INDEX_NONE, when both should."))
866 Возвращает 0
```

<a id="sym-113298"></a>

## UE::Chaos::ClothAsset::FClothCollection::SetNumElements

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.cpp, строка 869 · function

```
void UE::Chaos::ClothAsset::FClothCollection::SetNumElements(int32 InNumElements,const FName & GroupName)
```

AST · строки 869–886

```
871 Вызывает check(InNumElements >= 0)
873 Объявляет — const int32 NumElements = GetManagedArrayCollection()->NumElements(GroupName);
875 Если (const int32 Delta = InNumElements - NumElements)
877   Если (Delta > 0)
879     Вызывает GetManagedArrayCollection()->AddElements(Delta, GroupName)
881   Иначе
883     Вызывает GetManagedArrayCollection()->RemoveElements(GroupName, -Delta, InNumElements)
```

<a id="sym-113299"></a>

## UE::Chaos::ClothAsset::FClothCollection::SetNumElements

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.cpp, строка 888 · function

```
int32 UE::Chaos::ClothAsset::FClothCollection::SetNumElements(int32 InNumElements,const FName & GroupName,TManagedArray<int32> * StartArray,TManagedArray<int32> * EndArray,int32 ArrayIndex)
```

AST · строки 888–947

```
890 Вызывает check(InNumElements >= 0)
892 Вызывает check(StartArray && StartArray->GetConstArray().IsValidIndex(ArrayIndex))
893 Вызывает check(EndArray && EndArray->GetConstArray().IsValidIndex(ArrayIndex))
895 Объявляет — int32& Start = (*StartArray)[ArrayIndex];
896 Объявляет — int32& End = (*EndArray)[ArrayIndex];
897 Вызывает check(Start != INDEX_NONE || End == INDEX_NONE)
899 Объявляет — const int32 NumElements = (Start == INDEX_NONE) ? 0 : End - Start + 1;
901 Если (const int32 Delta = InNumElements - NumElements)
903   Если (Delta > 0)
906     Объявляет — auto ComputeEnd = [&EndArray, ArrayIndex]()->int32 { for (int32 Index = ArrayIndex; Index >= 0; --Index) { if ((*EndArray)[Index] != INDEX_NONE) { return (*EndArray)[Index]; } } return INDEX_NONE; };
919     Объявляет — const int32 Position = ComputeEnd() + 1;
920     Вызывает GetManagedArrayCollection()->InsertElements(Delta, Position, GroupName)
923     Если (!NumElements)
925       Записывает в Start значение Position
927     Записывает в End значение Start + InNumElements - 1
929   Иначе
932     Объявляет — const int32 Position = Start + InNumElements;
933     Вызывает GetManagedArrayCollection()->RemoveElements(GroupName, -Delta, Position)
936     Если (InNumElements)
938       Записывает в End значение Position - 1
940     Иначе
942       Записывает в End значение Start = INDEX_NONE
946 Возвращает Start
```

<a id="sym-113300"></a>

## UE::Chaos::ClothAsset::FClothCollection::SetNumElements::__anon6cff1cbc0202

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.cpp, строка 907 · function

```
int32 UE::Chaos::ClothAsset::FClothCollection::SetNumElements::__anon6cff1cbc0202()
```

Лямбда AST · строки 907–916

```
906 Захват лямбды — [&EndArray, ArrayIndex]
908 Цикл — for (int32 Index = ArrayIndex; Index >= 0; --Index)
910   Если ((*EndArray)[Index] != INDEX_NONE)
912     Возвращает (*EndArray)[Index]
915 Возвращает INDEX_NONE
```

<a id="sym-113301"></a>

## UE::Chaos::ClothAsset::FClothCollection::RemoveElements

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.cpp, строка 949 · function

```
void UE::Chaos::ClothAsset::FClothCollection::RemoveElements(const FName & Group,const TArray<int32> & SortedDeletionList)
```

AST · строки 949–952

```
951 Вызывает GetManagedArrayCollection()->RemoveElements(Group, SortedDeletionList)
```

<a id="sym-113302"></a>

## UE::Chaos::ClothAsset::FClothCollection::RemoveElements

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.cpp, строка 954 · function

```
void UE::Chaos::ClothAsset::FClothCollection::RemoveElements(const FName & GroupName,const TArray<int32> & SortedDeletionList,TManagedArray<int32> * StartArray,TManagedArray<int32> * EndArray,int32 ArrayIndex)
```

AST · строки 954–990

```
956 Если (SortedDeletionList.IsEmpty())
958   Завершает вызов без значения
961 Вызывает check(StartArray && StartArray->GetConstArray().IsValidIndex(ArrayIndex))
962 Вызывает check(EndArray && EndArray->GetConstArray().IsValidIndex(ArrayIndex))
964 Объявляет — int32& Start = (*StartArray)[ArrayIndex];
965 Объявляет — int32& End = (*EndArray)[ArrayIndex];
966 Вызывает check(Start != INDEX_NONE && End != INDEX_NONE)
968 Объявляет — const int32 OrigStart = Start;
969 Объявляет — const int32 OrigNumElements = End - Start + 1;
971 Вызывает check(SortedDeletionList[0] >= Start)
972 Вызывает check(SortedDeletionList.Last() <= End)
973 Вызывает check(OrigNumElements >= SortedDeletionList.Num())
975 Вызывает GetManagedArrayCollection()->RemoveElements(GroupName, SortedDeletionList)
977 Если (SortedDeletionList.Num() == OrigNumElements)
979   Записывает в Start значение End = INDEX_NONE
981 Иначе
983   Объявляет — const int32 NewNumElements = OrigNumElements - SortedDeletionList.Num();
984   Объявляет — const int32 NewEnd = OrigStart + NewNumElements - 1;
985   Вызывает check(Start == OrigStart || Start == INDEX_NONE)
986   Вызывает check(End == NewEnd || End == INDEX_NONE)
987   Записывает в Start значение OrigStart
988   Записывает в End значение NewEnd
```

<a id="sym-113303"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetElementsOffset

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.cpp, строка 992 · function

```
int32 UE::Chaos::ClothAsset::FConstClothCollection::GetElementsOffset(const TManagedArray<int32> * StartArray,int32 BaseElementIndex,int32 ElementIndex)
```

AST · строки 992–999

```
994 Цикл с условием — while (BaseElementIndex < ElementIndex && (*StartArray)[BaseElementIndex] == INDEX_NONE)
996   Операция — ++BaseElementIndex
998 Возвращает (*StartArray)[ElementIndex] - (*StartArray)[BaseElementIndex]
```

<a id="sym-113304"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetArrayIndexForContainedElement

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.cpp, строка 1001 · function

```
int32 UE::Chaos::ClothAsset::FConstClothCollection::GetArrayIndexForContainedElement(const TManagedArray<int32> * StartArray,const TManagedArray<int32> * EndArray,int32 ElementIndex)
```

AST · строки 1001–1014

```
1006 Цикл — for (int32 ArrayIndex = 0; ArrayIndex < StartArray->Num(); ++ArrayIndex)
1008   Если (ElementIndex >= (*StartArray)[ArrayIndex] && ElementIndex <= (*EndArray)[ArrayIndex])
1010     Возвращает ArrayIndex
1013 Возвращает INDEX_NONE
```

<a id="sym-113305"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetNumSubElements

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.cpp, строка 1016 · function

```
int32 UE::Chaos::ClothAsset::FConstClothCollection::GetNumSubElements(const TManagedArray<int32> * StartArray,const TManagedArray<int32> * EndArray,const TManagedArray<int32> * StartSubArray,const TManagedArray<int32> * EndSubArray,int32 ArrayIndex)
```

AST · строки 1016–1032

```
1023 Объявляет — const TTuple<int32, int32> StartEnd = GetSubElementsStartEnd(StartArray, EndArray, StartSubArray, EndSubArray, ArrayIndex);
1024 Объявляет — const int32 Start = StartEnd.Get<0>();
1025 Объявляет — const int32 End = StartEnd.Get<1>();
1026 Если (Start != INDEX_NONE && End != INDEX_NONE)
1028   Возвращает End - Start + 1
1030 Вызывает checkf(Start == End, TEXT("Only one boundary of the range is set to INDEX_NONE, when both should."))
1031 Возвращает 0
```

<a id="sym-113306"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetSubElementsStartEnd

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.cpp, строка 1035 · function

```
TTuple<int32,int32> UE::Chaos::ClothAsset::FConstClothCollection::GetSubElementsStartEnd(const TManagedArray<int32> * StartArray,const TManagedArray<int32> * EndArray,const TManagedArray<int32> * StartSubArray,const TManagedArray<int32> * EndSubArray,int32 ArrayIndex)
```

AST · строки 1035–1071

```
1042 Объявляет — int32 Start = INDEX_NONE;
1043 Объявляет — int32 End = INDEX_NONE;
1045 Если (StartArray && StartArray->GetConstArray().IsValidIndex(ArrayIndex) && EndArray && EndArray->GetConstArray().IsValidIndex(ArrayIndex))
1048   Объявляет — const int32 SubStart = (*StartArray)[ArrayIndex];
1049   Объявляет — const int32 SubEnd = (*EndArray)[ArrayIndex];
1051   Если (SubStart != INDEX_NONE && SubEnd != INDEX_NONE)
1053     Цикл — for (int32 SubIndex = SubStart; SubIndex <= SubEnd; ++SubIndex)
1055       Если (bStart && (*StartSubArray)[SubIndex] != INDEX_NONE)
1057         Записывает в Start значение (Start == INDEX_NONE) ? (*StartSubArray)[SubIndex] : FMath::Min(Start, (*StartSubArray)[SubIndex])
1059       Если (bEnd && (*EndSubArray)[SubIndex] != INDEX_NONE)
1061         Записывает в End значение (End == INDEX_NONE) ? (*EndSubArray)[SubIndex] : FMath::Max(End, (*EndSubArray)[SubIndex])
1065   Иначе
1067     Вызывает checkf(SubStart == SubEnd, TEXT("Only one boundary of the range is set to INDEX_NONE, when both should."))
1070 Возвращает TTuple<int32, int32>(Start, End)
```

<a id="sym-113307"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetSubElementsStartEnd

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.cpp, строка 1072 · prototype

```
TTuple UE::Chaos::ClothAsset::FConstClothCollection::GetSubElementsStartEnd(const TManagedArray<int32> * StartArray,const TManagedArray<int32> * EndArray,const TManagedArray<int32> * StartSubArray,const TManagedArray<int32> * EndSubArray,int32 ArrayIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-113308"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetSubElementsStartEnd

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.cpp, строка 1073 · prototype

```
TTuple UE::Chaos::ClothAsset::FConstClothCollection::GetSubElementsStartEnd(const TManagedArray<int32> * StartArray,const TManagedArray<int32> * EndArray,const TManagedArray<int32> * StartSubArray,const TManagedArray<int32> * EndSubArray,int32 ArrayIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-113309"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetSubElementsStartEnd

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.cpp, строка 1074 · prototype

```
TTuple UE::Chaos::ClothAsset::FConstClothCollection::GetSubElementsStartEnd(const TManagedArray<int32> * StartArray,const TManagedArray<int32> * EndArray,const TManagedArray<int32> * StartSubArray,const TManagedArray<int32> * EndSubArray,int32 ArrayIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-113310"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetUserDefinedAttributeNames

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.cpp, строка 1077 · function

```
TArray<FName> UE::Chaos::ClothAsset::FConstClothCollection::GetUserDefinedAttributeNames(const FName & GroupName) const
```

AST · строки 1077–1103

```
1079 Объявляет — using namespace UE::Chaos::ClothAsset::Private;
1081 Объявляет — TArray<FName> UserDefinedAttributeNames;
1083 Если (const TArray<FName>* const FixedAttributeNames = GetFixedAttributeNamesMap().Find(GroupName))
1085   Объявляет — const TArray<FName>* const FixedAttributePrefixNames = GetFixedAttributePrefixNamesMap().Find(GroupName);
1087   Объявляет — const TArray<FName> AttributeNames = ManagedArrayCollection->AttributeNames(GroupName);
1089   Перебор — for (const FName& AttributeName : AttributeNames)
1091     Если (!FixedAttributeNames->Contains(AttributeName) && ManagedArrayCollection->FindAttributeTyped<T>(AttributeName, GroupName) && (!FixedAttributePrefixNames || !FixedAttributePrefixNames->ContainsByPredicate([&AttributeName](const FName& Prefix) { return Private::NamesHaveMatchingPrefix(AttributeName, Prefix); })))
1097       Вызывает UserDefinedAttributeNames.Add(AttributeName)
1102 Возвращает UserDefinedAttributeNames
```

<a id="sym-113311"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetUserDefinedAttributeNames::__anon6cff1cbc0302

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.cpp, строка 1093 · function

```
UE::Chaos::ClothAsset::FConstClothCollection::GetUserDefinedAttributeNames::__anon6cff1cbc0302(const FName& Prefix)
```

Лямбда AST · строки 1093–1095

```
1092 Захват лямбды — [&AttributeName]
1094 Возвращает Private::NamesHaveMatchingPrefix(AttributeName, Prefix)
```

<a id="sym-113312"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetUserDefinedAttributeNames

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.cpp, строка 1104 · prototype

```
TArray UE::Chaos::ClothAsset::FConstClothCollection::GetUserDefinedAttributeNames(const FName & GroupName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-113313"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetUserDefinedAttributeNames

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.cpp, строка 1105 · prototype

```
TArray UE::Chaos::ClothAsset::FConstClothCollection::GetUserDefinedAttributeNames(const FName & GroupName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-113314"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetUserDefinedAttributeNames

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.cpp, строка 1106 · prototype

```
TArray UE::Chaos::ClothAsset::FConstClothCollection::GetUserDefinedAttributeNames(const FName & GroupName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-113315"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetUserDefinedAttributeNames

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.cpp, строка 1107 · prototype

```
TArray UE::Chaos::ClothAsset::FConstClothCollection::GetUserDefinedAttributeNames(const FName & GroupName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-113316"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetUserDefinedAttributeNames

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.cpp, строка 1108 · prototype

```
TArray UE::Chaos::ClothAsset::FConstClothCollection::GetUserDefinedAttributeNames(const FName & GroupName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-113317"></a>

## UE::Chaos::ClothAsset::FClothCollection::FindOrAddUserDefinedAttribute

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.cpp, строка 1111 · function

```
TManagedArray<T> * UE::Chaos::ClothAsset::FClothCollection::FindOrAddUserDefinedAttribute(const FName & Name,const FName & GroupName,const FName & GroupDependency)
```

AST · строки 1111–1142

```
1113 Объявляет — using namespace UE::Chaos::ClothAsset::Private;
1114 Если (const TArray<FName>* const FixedAttributePrefixes = GetFixedAttributePrefixNamesMap().Find(GroupName))
1117   Если (FixedAttributePrefixes->ContainsByPredicate([&Name](const FName& Prefix) { return NamesHaveMatchingPrefix(Name, Prefix); }))
1122     Возвращает nullptr
1125 Если (const TArray<FName>* const FixedAttributeNames = GetFixedAttributeNamesMap().Find(GroupName))
1128   Если (!FixedAttributeNames->Contains(Name))
1130     Возвращает GetManagedArrayCollection()->FindOrAddAttributeTyped<T>(Name, GroupName, FManagedArrayCollection::FConstructionParameters(GroupDependency))
1133 Если (const TArray<FName>* const UserAccessibleAttributeNames = GetUserAccessibleAttributeNamesMap().Find(GroupName))
1136   Если (UserAccessibleAttributeNames->Contains(Name))
1138     Возвращает GetManagedArrayCollection()->FindAttributeTyped<T>(Name, GroupName)
1141 Возвращает nullptr
```

<a id="sym-113318"></a>

## UE::Chaos::ClothAsset::FClothCollection::FindOrAddUserDefinedAttribute::__anon6cff1cbc0402

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.cpp, строка 1118 · function

```
UE::Chaos::ClothAsset::FClothCollection::FindOrAddUserDefinedAttribute::__anon6cff1cbc0402(const FName& Prefix)
```

Лямбда AST · строки 1118–1120

```
1117 Захват лямбды — [&Name]
1119 Возвращает NamesHaveMatchingPrefix(Name, Prefix)
```

<a id="sym-113319"></a>

## UE::Chaos::ClothAsset::FClothCollection::FindOrAddUserDefinedAttribute

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.cpp, строка 1143 · prototype

```
TManagedArray * UE::Chaos::ClothAsset::FClothCollection::FindOrAddUserDefinedAttribute(const FName & Name,const FName & GroupName,const FName & GroupDependency)
```

Реализация для этой записи пока не установлена.

<a id="sym-113320"></a>

## UE::Chaos::ClothAsset::FClothCollection::FindOrAddUserDefinedAttribute

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.cpp, строка 1144 · prototype

```
TManagedArray * UE::Chaos::ClothAsset::FClothCollection::FindOrAddUserDefinedAttribute(const FName & Name,const FName & GroupName,const FName & GroupDependency)
```

Реализация для этой записи пока не установлена.

<a id="sym-113321"></a>

## UE::Chaos::ClothAsset::FClothCollection::FindOrAddUserDefinedAttribute

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.cpp, строка 1145 · prototype

```
TManagedArray * UE::Chaos::ClothAsset::FClothCollection::FindOrAddUserDefinedAttribute(const FName & Name,const FName & GroupName,const FName & GroupDependency)
```

Реализация для этой записи пока не установлена.

<a id="sym-113322"></a>

## UE::Chaos::ClothAsset::FClothCollection::FindOrAddUserDefinedAttribute

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.cpp, строка 1146 · prototype

```
TManagedArray * UE::Chaos::ClothAsset::FClothCollection::FindOrAddUserDefinedAttribute(const FName & Name,const FName & GroupName,const FName & GroupDependency)
```

Реализация для этой записи пока не установлена.

<a id="sym-113323"></a>

## UE::Chaos::ClothAsset::FClothCollection::FindOrAddUserDefinedAttribute

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.cpp, строка 1147 · prototype

```
TManagedArray * UE::Chaos::ClothAsset::FClothCollection::FindOrAddUserDefinedAttribute(const FName & Name,const FName & GroupName,const FName & GroupDependency)
```

Реализация для этой записи пока не установлена.

<a id="sym-113324"></a>

## UE::Chaos::ClothAsset::FClothCollection::RemoveUserDefinedAttribute

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.cpp, строка 1149 · function

```
void UE::Chaos::ClothAsset::FClothCollection::RemoveUserDefinedAttribute(const FName & Name,const FName & GroupName)
```

AST · строки 1149–1171

```
1151 Объявляет — using namespace UE::Chaos::ClothAsset::Private;
1152 Если (const TArray<FName>* const FixedAttributeNames = GetFixedAttributeNamesMap().Find(GroupName))
1154   Если (const TArray<FName>* const FixedAttributePrefixes = GetFixedAttributePrefixNamesMap().Find(GroupName))
1157     Если (FixedAttributePrefixes->ContainsByPredicate([&Name](const FName& Prefix) { return NamesHaveMatchingPrefix(Name, Prefix); }))
1162       Завершает вызов без значения
1166   Если (!FixedAttributeNames->Contains(Name))
1168     Вызывает GetManagedArrayCollection()->RemoveAttribute(Name, GroupName)
```

<a id="sym-113325"></a>

## UE::Chaos::ClothAsset::FClothCollection::RemoveUserDefinedAttribute::__anon6cff1cbc0502

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.cpp, строка 1158 · function

```
UE::Chaos::ClothAsset::FClothCollection::RemoveUserDefinedAttribute::__anon6cff1cbc0502(const FName& Prefix)
```

Лямбда AST · строки 1158–1160

```
1157 Захват лямбды — [&Name]
1159 Возвращает NamesHaveMatchingPrefix(Name, Prefix)
```

<a id="sym-113326"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::HasUserDefinedAttribute

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.cpp, строка 1174 · function

```
bool UE::Chaos::ClothAsset::FConstClothCollection::HasUserDefinedAttribute(const FName & Name,const FName & GroupName) const
```

AST · строки 1174–1205

```
1176 Объявляет — using namespace UE::Chaos::ClothAsset::Private;
1177 Если (const TArray<FName>* const FixedAttributePrefixes = GetFixedAttributePrefixNamesMap().Find(GroupName))
1180   Если (FixedAttributePrefixes->ContainsByPredicate([&Name](const FName& Prefix) { return NamesHaveMatchingPrefix(Name, Prefix); }))
1185     Возвращает false
1188 Если (const TArray<FName>* const FixedAttributeNames = GetFixedAttributeNamesMap().Find(GroupName))
1191   Если (!FixedAttributeNames->Contains(Name))
1193     Возвращает ManagedArrayCollection->FindAttributeTyped<T>(Name, GroupName) != nullptr
1196 Если (const TArray<FName>* const UserAccessibleAttributeNames = GetUserAccessibleAttributeNamesMap().Find(GroupName))
1199   Если (UserAccessibleAttributeNames->Contains(Name))
1201     Возвращает ManagedArrayCollection->FindAttributeTyped<T>(Name, GroupName) != nullptr
1204 Возвращает false
```

<a id="sym-113327"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::HasUserDefinedAttribute::__anon6cff1cbc0602

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.cpp, строка 1181 · function

```
UE::Chaos::ClothAsset::FConstClothCollection::HasUserDefinedAttribute::__anon6cff1cbc0602(const FName& Prefix)
```

Лямбда AST · строки 1181–1183

```
1180 Захват лямбды — [&Name]
1182 Возвращает NamesHaveMatchingPrefix(Name, Prefix)
```

<a id="sym-113328"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::HasUserDefinedAttribute

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.cpp, строка 1206 · prototype

```
bool UE::Chaos::ClothAsset::FConstClothCollection::HasUserDefinedAttribute(const FName & Name,const FName & GroupName) const
```

[Разбор связанной реализации](symbols-0114.md#sym-113326)

<a id="sym-113329"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::HasUserDefinedAttribute

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.cpp, строка 1207 · prototype

```
bool UE::Chaos::ClothAsset::FConstClothCollection::HasUserDefinedAttribute(const FName & Name,const FName & GroupName) const
```

[Разбор связанной реализации](symbols-0114.md#sym-113326)

<a id="sym-113330"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::HasUserDefinedAttribute

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.cpp, строка 1208 · prototype

```
bool UE::Chaos::ClothAsset::FConstClothCollection::HasUserDefinedAttribute(const FName & Name,const FName & GroupName) const
```

[Разбор связанной реализации](symbols-0114.md#sym-113326)

<a id="sym-113331"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::HasUserDefinedAttribute

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.cpp, строка 1209 · prototype

```
bool UE::Chaos::ClothAsset::FConstClothCollection::HasUserDefinedAttribute(const FName & Name,const FName & GroupName) const
```

[Разбор связанной реализации](symbols-0114.md#sym-113326)

<a id="sym-113332"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetUserDefinedAttribute

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.cpp, строка 1213 · function

```
bool FConstClothCollection::HasUserDefinedAttribute const TManagedArray<T> * UE::Chaos::ClothAsset::FConstClothCollection::GetUserDefinedAttribute(const FName & Name,const FName & GroupName) const
```

AST · строки 1213–1244

```
1215 Объявляет — using namespace UE::Chaos::ClothAsset::Private;
1216 Если (const TArray<FName>* const FixedAttributePrefixes = GetFixedAttributePrefixNamesMap().Find(GroupName))
1219   Если (FixedAttributePrefixes->ContainsByPredicate([&Name](const FName& Prefix) { return NamesHaveMatchingPrefix(Name, Prefix); }))
1224     Возвращает nullptr
1227 Если (const TArray<FName>* const FixedAttributeNames = GetFixedAttributeNamesMap().Find(GroupName))
1230   Если (!FixedAttributeNames->Contains(Name))
1232     Возвращает ManagedArrayCollection->FindAttributeTyped<T>(Name, GroupName)
1235 Если (const TArray<FName>* const UserAccessibleAttributeNames = GetUserAccessibleAttributeNamesMap().Find(GroupName))
1238   Если (UserAccessibleAttributeNames->Contains(Name))
1240     Возвращает ManagedArrayCollection->FindAttributeTyped<T>(Name, GroupName)
1243 Возвращает nullptr
```

<a id="sym-113333"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetUserDefinedAttribute::__anon6cff1cbc0702

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.cpp, строка 1220 · function

```
UE::Chaos::ClothAsset::FConstClothCollection::GetUserDefinedAttribute::__anon6cff1cbc0702(const FName& Prefix)
```

Лямбда AST · строки 1220–1222

```
1219 Захват лямбды — [&Name]
1221 Возвращает NamesHaveMatchingPrefix(Name, Prefix)
```

<a id="sym-113334"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetUserDefinedAttribute

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.cpp, строка 1245 · prototype

```
const TManagedArray * UE::Chaos::ClothAsset::FConstClothCollection::GetUserDefinedAttribute(const FName & Name,const FName & GroupName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-113335"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetUserDefinedAttribute

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.cpp, строка 1246 · prototype

```
const TManagedArray * UE::Chaos::ClothAsset::FConstClothCollection::GetUserDefinedAttribute(const FName & Name,const FName & GroupName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-113336"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetUserDefinedAttribute

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.cpp, строка 1247 · prototype

```
const TManagedArray * UE::Chaos::ClothAsset::FConstClothCollection::GetUserDefinedAttribute(const FName & Name,const FName & GroupName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-113337"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetUserDefinedAttribute

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.cpp, строка 1248 · prototype

```
const TManagedArray * UE::Chaos::ClothAsset::FConstClothCollection::GetUserDefinedAttribute(const FName & Name,const FName & GroupName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-113338"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetUserDefinedAttribute

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.cpp, строка 1249 · prototype

```
const TManagedArray * UE::Chaos::ClothAsset::FConstClothCollection::GetUserDefinedAttribute(const FName & Name,const FName & GroupName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-113339"></a>

## UE::Chaos::ClothAsset::FClothCollection::GetUserDefinedAttribute

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.cpp, строка 1252 · function

```
TManagedArray<T> * UE::Chaos::ClothAsset::FClothCollection::GetUserDefinedAttribute(const FName & Name,const FName & GroupName)
```

AST · строки 1252–1283

```
1254 Объявляет — using namespace UE::Chaos::ClothAsset::Private;
1255 Если (const TArray<FName>* const FixedAttributePrefixes = GetFixedAttributePrefixNamesMap().Find(GroupName))
1258   Если (FixedAttributePrefixes->ContainsByPredicate([&Name](const FName& Prefix) { return NamesHaveMatchingPrefix(Name, Prefix); }))
1263     Возвращает nullptr
1266 Если (const TArray<FName>* const FixedAttributeNames = GetFixedAttributeNamesMap().Find(GroupName))
1269   Если (!FixedAttributeNames->Contains(Name))
1271     Возвращает GetManagedArrayCollection()->FindAttributeTyped<T>(Name, GroupName)
1274 Если (const TArray<FName>* const UserAccessibleAttributeNames = GetUserAccessibleAttributeNamesMap().Find(GroupName))
1277   Если (UserAccessibleAttributeNames->Contains(Name))
1279     Возвращает GetManagedArrayCollection()->FindAttributeTyped<T>(Name, GroupName)
1282 Возвращает nullptr
```

<a id="sym-113340"></a>

## UE::Chaos::ClothAsset::FClothCollection::GetUserDefinedAttribute::__anon6cff1cbc0802

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.cpp, строка 1259 · function

```
UE::Chaos::ClothAsset::FClothCollection::GetUserDefinedAttribute::__anon6cff1cbc0802(const FName& Prefix)
```

Лямбда AST · строки 1259–1261

```
1258 Захват лямбды — [&Name]
1260 Возвращает NamesHaveMatchingPrefix(Name, Prefix)
```

<a id="sym-113341"></a>

## UE::Chaos::ClothAsset::FClothCollection::GetUserDefinedAttribute

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.cpp, строка 1284 · prototype

```
TManagedArray * UE::Chaos::ClothAsset::FClothCollection::GetUserDefinedAttribute(const FName & Name,const FName & GroupName)
```

Реализация для этой записи пока не установлена.

<a id="sym-113342"></a>

## UE::Chaos::ClothAsset::FClothCollection::GetUserDefinedAttribute

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.cpp, строка 1285 · prototype

```
TManagedArray * UE::Chaos::ClothAsset::FClothCollection::GetUserDefinedAttribute(const FName & Name,const FName & GroupName)
```

Реализация для этой записи пока не установлена.

<a id="sym-113343"></a>

## UE::Chaos::ClothAsset::FClothCollection::GetUserDefinedAttribute

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.cpp, строка 1286 · prototype

```
TManagedArray * UE::Chaos::ClothAsset::FClothCollection::GetUserDefinedAttribute(const FName & Name,const FName & GroupName)
```

Реализация для этой записи пока не установлена.

<a id="sym-113344"></a>

## UE::Chaos::ClothAsset::FClothCollection::GetUserDefinedAttribute

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.cpp, строка 1287 · prototype

```
TManagedArray * UE::Chaos::ClothAsset::FClothCollection::GetUserDefinedAttribute(const FName & Name,const FName & GroupName)
```

Реализация для этой записи пока не установлена.

<a id="sym-113345"></a>

## UE::Chaos::ClothAsset::FClothCollection::GetUserDefinedAttribute

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.cpp, строка 1288 · prototype

```
TManagedArray * UE::Chaos::ClothAsset::FClothCollection::GetUserDefinedAttribute(const FName & Name,const FName & GroupName)
```

Реализация для этой записи пока не установлена.

<a id="sym-113346"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetValidClothCollectionGroupName

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.cpp, строка 1290 · function

```
TArray<FName> UE::Chaos::ClothAsset::FConstClothCollection::GetValidClothCollectionGroupName()
```

AST · строки 1290–1296

```
1292 Объявляет — using namespace UE::Chaos::ClothAsset::Private;
1293 Объявляет — TArray<FName> ValidClothCollectionGroupName;
1294 Вызывает GetFixedAttributeNamesMap().GetKeys(ValidClothCollectionGroupName)
1295 Возвращает ValidClothCollectionGroupName
```

<a id="sym-113347"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::IsValidClothCollectionGroupName

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.cpp, строка 1298 · function

```
bool UE::Chaos::ClothAsset::FConstClothCollection::IsValidClothCollectionGroupName(const FName & GroupName)
```

AST · строки 1298–1302

```
1300 Объявляет — using namespace UE::Chaos::ClothAsset::Private;
1301 Возвращает GetFixedAttributeNamesMap().Contains(GroupName)
```

<a id="sym-113348"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::IsValidUserDefinedAttributeName

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.cpp, строка 1304 · function

```
bool UE::Chaos::ClothAsset::FConstClothCollection::IsValidUserDefinedAttributeName(const FName & Name,const FName & GroupName) const
```

AST · строки 1304–1335

```
1306 Объявляет — using namespace UE::Chaos::ClothAsset::Private;
1307 Если (const TArray<FName>* const FixedAttributePrefixes = GetFixedAttributePrefixNamesMap().Find(GroupName))
1310   Если (FixedAttributePrefixes->ContainsByPredicate([&Name](const FName& Prefix) { return NamesHaveMatchingPrefix(Name, Prefix); }))
1315     Возвращает false
1318 Если (const TArray<FName>* const FixedAttributeNames = GetFixedAttributeNamesMap().Find(GroupName))
1321   Если (!FixedAttributeNames->Contains(Name))
1323     Возвращает true
1326 Если (const TArray<FName>* const UserAccessibleAttributeNames = GetUserAccessibleAttributeNamesMap().Find(GroupName))
1329   Если (UserAccessibleAttributeNames->Contains(Name) && ManagedArrayCollection->HasAttribute(Name, GroupName))
1331     Возвращает true
1334 Возвращает false
```

<a id="sym-113349"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::IsValidUserDefinedAttributeName::__anon6cff1cbc0902

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.cpp, строка 1311 · function

```
UE::Chaos::ClothAsset::FConstClothCollection::IsValidUserDefinedAttributeName::__anon6cff1cbc0902(const FName& Prefix)
```

Лямбда AST · строки 1311–1313

```
1310 Захват лямбды — [&Name]
1312 Возвращает NamesHaveMatchingPrefix(Name, Prefix)
```

<a id="sym-113350"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetSimAccessoryMeshPosition3D

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.cpp, строка 1337 · function

```
const TManagedArray<FVector3f> * UE::Chaos::ClothAsset::FConstClothCollection::GetSimAccessoryMeshPosition3D(const FName & AttributeName) const
```

AST · строки 1337–1345

```
1339 Если (AttributeName == NAME_None)
1341   Возвращает nullptr
1343 Вызывает check(Private::NamesHaveMatchingPrefix(AttributeName, ClothCollectionAttribute::SimAccessoryMeshPosition3DPrefix))
1344 Возвращает ManagedArrayCollection->FindAttribute<FVector3f>(AttributeName, ClothCollectionGroup::SimVertices3D)
```

<a id="sym-113351"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetSimAccessoryMeshNormal

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.cpp, строка 1347 · function

```
const TManagedArray<FVector3f> * UE::Chaos::ClothAsset::FConstClothCollection::GetSimAccessoryMeshNormal(const FName & AttributeName) const
```

AST · строки 1347–1355

```
1349 Если (AttributeName == NAME_None)
1351   Возвращает nullptr
1353 Вызывает check(Private::NamesHaveMatchingPrefix(AttributeName, ClothCollectionAttribute::SimAccessoryMeshNormalPrefix))
1354 Возвращает ManagedArrayCollection->FindAttribute<FVector3f>(AttributeName, ClothCollectionGroup::SimVertices3D)
```

<a id="sym-113352"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetSimAccessoryMeshBoneIndices

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.cpp, строка 1357 · function

```
const TManagedArray<TArray<int32>> * UE::Chaos::ClothAsset::FConstClothCollection::GetSimAccessoryMeshBoneIndices(const FName & AttributeName) const
```

AST · строки 1357–1365

```
1359 Если (AttributeName == NAME_None)
1361   Возвращает nullptr
1363 Вызывает check(Private::NamesHaveMatchingPrefix(AttributeName, ClothCollectionAttribute::SimAccessoryMeshBoneIndicesPrefix))
1364 Возвращает ManagedArrayCollection->FindAttribute<TArray<int32>>(AttributeName, ClothCollectionGroup::SimVertices3D)
```

<a id="sym-113353"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetSimAccessoryMeshBoneWeights

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.cpp, строка 1367 · function

```
const TManagedArray<TArray<float>> * UE::Chaos::ClothAsset::FConstClothCollection::GetSimAccessoryMeshBoneWeights(const FName & AttributeName) const
```

AST · строки 1367–1375

```
1369 Если (AttributeName == NAME_None)
1371   Возвращает nullptr
1373 Вызывает check(Private::NamesHaveMatchingPrefix(AttributeName, ClothCollectionAttribute::SimAccessoryMeshBoneWeightsPrefix))
1374 Возвращает ManagedArrayCollection->FindAttribute<TArray<float>>(AttributeName, ClothCollectionGroup::SimVertices3D)
```

<a id="sym-113354"></a>

## UE::Chaos::ClothAsset::FClothCollection::AddSimAccessoryMeshPosition3D

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.cpp, строка 1377 · function

```
FName UE::Chaos::ClothAsset::FClothCollection::AddSimAccessoryMeshPosition3D()
```

AST · строки 1377–1380

```
1379 Возвращает Private::AddUniquePrefixedAttribute<FVector3f>(ClothCollectionGroup::SimVertices3D, ClothCollectionAttribute::SimAccessoryMeshPosition3DPrefix, GetSimAccessoryMeshPosition3DAttribute(), GetManagedArrayCollection())
```

<a id="sym-113355"></a>

## UE::Chaos::ClothAsset::FClothCollection::AddSimAccessoryMeshNormal

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.cpp, строка 1382 · function

```
FName UE::Chaos::ClothAsset::FClothCollection::AddSimAccessoryMeshNormal()
```

AST · строки 1382–1385

```
1384 Возвращает Private::AddUniquePrefixedAttribute<FVector3f>(ClothCollectionGroup::SimVertices3D, ClothCollectionAttribute::SimAccessoryMeshNormalPrefix, GetSimAccessoryMeshNormalAttribute(), GetManagedArrayCollection())
```

<a id="sym-113356"></a>

## UE::Chaos::ClothAsset::FClothCollection::AddSimAccessoryMeshBoneIndices

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.cpp, строка 1387 · function

```
FName UE::Chaos::ClothAsset::FClothCollection::AddSimAccessoryMeshBoneIndices()
```

AST · строки 1387–1390

```
1389 Возвращает Private::AddUniquePrefixedAttribute<TArray<int32>>(ClothCollectionGroup::SimVertices3D, ClothCollectionAttribute::SimAccessoryMeshBoneIndicesPrefix, GetSimAccessoryMeshBoneIndicesAttribute(), GetManagedArrayCollection())
```

<a id="sym-113357"></a>

## UE::Chaos::ClothAsset::FClothCollection::AddSimAccessoryMeshBoneWeights

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.cpp, строка 1392 · function

```
FName UE::Chaos::ClothAsset::FClothCollection::AddSimAccessoryMeshBoneWeights()
```

AST · строки 1392–1395

```
1394 Возвращает Private::AddUniquePrefixedAttribute<TArray<float>>(ClothCollectionGroup::SimVertices3D, ClothCollectionAttribute::SimAccessoryMeshBoneWeightsPrefix, GetSimAccessoryMeshBoneWeightsAttribute(), GetManagedArrayCollection())
```

<a id="sym-113358"></a>

## UE::Chaos::ClothAsset::FClothCollection::RemoveSimAccessoryMeshPosition3D

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.cpp, строка 1397 · function

```
void UE::Chaos::ClothAsset::FClothCollection::RemoveSimAccessoryMeshPosition3D(const FName & AttributeName)
```

AST · строки 1397–1401

```
1399 Вызывает check(Private::NamesHaveMatchingPrefix(AttributeName, ClothCollectionAttribute::SimAccessoryMeshPosition3DPrefix))
1400 Вызывает GetManagedArrayCollection()->RemoveAttribute(AttributeName, ClothCollectionGroup::SimVertices3D)
```

<a id="sym-113359"></a>

## UE::Chaos::ClothAsset::FClothCollection::RemoveSimAccessoryMeshNormal

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.cpp, строка 1403 · function

```
void UE::Chaos::ClothAsset::FClothCollection::RemoveSimAccessoryMeshNormal(const FName & AttributeName)
```

AST · строки 1403–1407

```
1405 Вызывает check(Private::NamesHaveMatchingPrefix(AttributeName, ClothCollectionAttribute::SimAccessoryMeshNormalPrefix))
1406 Вызывает GetManagedArrayCollection()->RemoveAttribute(AttributeName, ClothCollectionGroup::SimVertices3D)
```

<a id="sym-113360"></a>

## UE::Chaos::ClothAsset::FClothCollection::RemoveSimAccessoryMeshBoneIndices

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.cpp, строка 1409 · function

```
void UE::Chaos::ClothAsset::FClothCollection::RemoveSimAccessoryMeshBoneIndices(const FName & AttributeName)
```

AST · строки 1409–1413

```
1411 Вызывает check(Private::NamesHaveMatchingPrefix(AttributeName, ClothCollectionAttribute::SimAccessoryMeshBoneIndicesPrefix))
1412 Вызывает GetManagedArrayCollection()->RemoveAttribute(AttributeName, ClothCollectionGroup::SimVertices3D)
```

<a id="sym-113361"></a>

## UE::Chaos::ClothAsset::FClothCollection::RemoveSimAccessoryMeshBoneWeights

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.cpp, строка 1415 · function

```
void UE::Chaos::ClothAsset::FClothCollection::RemoveSimAccessoryMeshBoneWeights(const FName & AttributeName)
```

AST · строки 1415–1419

```
1417 Вызывает check(Private::NamesHaveMatchingPrefix(AttributeName, ClothCollectionAttribute::SimAccessoryMeshBoneWeightsPrefix))
1418 Вызывает GetManagedArrayCollection()->RemoveAttribute(AttributeName, ClothCollectionGroup::SimVertices3D)
```

<a id="sym-113362"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::FConstClothCollection

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 25 · prototype

```
UE::Chaos::ClothAsset::FConstClothCollection::FConstClothCollection(const TSharedRef<const FManagedArrayCollection> & InManagedArrayCollection)
```

[Разбор связанной реализации](symbols-0114.md#sym-113290)

<a id="sym-113363"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::~FConstClothCollection

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 26 · prototype

```
UE::Chaos::ClothAsset::FConstClothCollection::~FConstClothCollection()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-113364"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::FConstClothCollection

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 28 · prototype

```
UE::Chaos::ClothAsset::FConstClothCollection::FConstClothCollection(const FConstClothCollection &)
```

Явное объявление · строки 28–28

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-113365"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::operator =

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 29 · prototype

```
FConstClothCollection & UE::Chaos::ClothAsset::FConstClothCollection::operator =(const FConstClothCollection &)
```

Явное объявление · строки 29–29

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-113366"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::FConstClothCollection

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 30 · prototype

```
UE::Chaos::ClothAsset::FConstClothCollection::FConstClothCollection(FConstClothCollection &&)
```

Явное объявление · строки 30–30

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-113367"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::operator =

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 31 · prototype

```
FConstClothCollection & UE::Chaos::ClothAsset::FConstClothCollection::operator =(FConstClothCollection &&)
```

Явное объявление · строки 31–31

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-113368"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::IsValid

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 34 · prototype

```
bool UE::Chaos::ClothAsset::FConstClothCollection::IsValid(EClothCollectionExtendedSchemas OptionalSchemas=EClothCollectionExtendedSchemas::None) const
```

[Разбор связанной реализации](symbols-0114.md#sym-113291)

Комментарий исходника

```
Return whether the underlying collection is a valid cloth collection.
```

<a id="sym-113369"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetNumElements

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 37 · prototype

```
int32 UE::Chaos::ClothAsset::FConstClothCollection::GetNumElements(const FName & GroupName) const
```

[Разбор связанной реализации](symbols-0114.md#sym-113296)

Комментарий исходника

```
Get the number of elements of a group.
```

<a id="sym-113370"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetNumElements

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 40 · prototype

```
int32 UE::Chaos::ClothAsset::FConstClothCollection::GetNumElements(const TManagedArray<int32> * StartArray,const TManagedArray<int32> * EndArray,int32 Index) const
```

[Разбор связанной реализации](symbols-0114.md#sym-113297)

Комментарий исходника

```
Get the number of elements of one of the sub groups that have start/end indices.
```

<a id="sym-113371"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetElements

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 43 · prototype

```
TConstArrayView<T> UE::Chaos::ClothAsset::FConstClothCollection::GetElements(const TManagedArray<T> * ElementArray,const TManagedArray<int32> * StartArray,const TManagedArray<int32> * EndArray,int32 ArrayIndex)
```

[Разбор связанной реализации](symbols-0114.md#sym-113585)

<a id="sym-113372"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetElements

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 46 · prototype

```
TArrayView<T> UE::Chaos::ClothAsset::FConstClothCollection::GetElements(TManagedArray<T> * ElementArray,const TManagedArray<int32> * StartArray,const TManagedArray<int32> * EndArray,int32 ArrayIndex)
```

[Разбор связанной реализации](symbols-0114.md#sym-113586)

<a id="sym-113373"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetElements

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 49 · prototype

```
TConstArrayView<T> UE::Chaos::ClothAsset::FConstClothCollection::GetElements(const TManagedArray<T> * ElementArray)
```

[Разбор связанной реализации](symbols-0114.md#sym-113587)

<a id="sym-113374"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetElements

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 52 · prototype

```
TArrayView<T> UE::Chaos::ClothAsset::FConstClothCollection::GetElements(TManagedArray<T> * ElementArray)
```

[Разбор связанной реализации](symbols-0114.md#sym-113588)

<a id="sym-113375"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetElementsOffset

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 58 · prototype

```
int32 UE::Chaos::ClothAsset::FConstClothCollection::GetElementsOffset(const TManagedArray<int32> * StartArray,int32 BaseElementIndex,int32 ElementIndex)
```

[Разбор связанной реализации](symbols-0114.md#sym-113303)

Комментарий исходника

```
Return the difference between the start index of an element to the start index of the first sub-element in the group (base).
Usefull for getting back and forth between LOD/pattern indexation modes.
```

<a id="sym-113376"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetArrayIndexForContainedElement

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 66 · prototype

```
int32 UE::Chaos::ClothAsset::FConstClothCollection::GetArrayIndexForContainedElement(const TManagedArray<int32> * StartArray,const TManagedArray<int32> * EndArray,int32 ElementIndex)
```

[Разбор связанной реализации](symbols-0114.md#sym-113304)

Комментарий исходника

```
Return the ArrayIndex (into StartArray/EndArray) which corresponds with the subarray that contains ElementIndex.
Useful for finding which pattern contains a vertex or face index. Returns INDEX_NONE if not found.
NOTE: typically we have a small number of patterns (case where this is used), so just doing a linear search since
a bisection search would get confused by the empty patterns.
```

<a id="sym-113377"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetNumSubElements

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 71 · prototype

```
int32 UE::Chaos::ClothAsset::FConstClothCollection::GetNumSubElements(const TManagedArray<int32> * StartArray,const TManagedArray<int32> * EndArray,const TManagedArray<int32> * StartSubArray,const TManagedArray<int32> * EndSubArray,int32 LodIndex)
```

[Разбор связанной реализации](symbols-0114.md#sym-113305)

<a id="sym-113378"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetSubElements

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 79 · prototype

```
TConstArrayView<T> UE::Chaos::ClothAsset::FConstClothCollection::GetSubElements(const TManagedArray<T> * SubElementArray,const TManagedArray<int32> * StartArray,const TManagedArray<int32> * EndArray,const TManagedArray<int32> * StartSubArray,const TManagedArray<int32> * EndSubArray,int32 ArrayIndex)
```

[Разбор связанной реализации](symbols-0114.md#sym-113589)

<a id="sym-113379"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetSubElements

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 88 · prototype

```
TArrayView<T> UE::Chaos::ClothAsset::FConstClothCollection::GetSubElements(TManagedArray<T> * SubElementArray,const TManagedArray<int32> * StartArray,const TManagedArray<int32> * EndArray,const TManagedArray<int32> * StartSubArray,const TManagedArray<int32> * EndSubArray,int32 ArrayIndex)
```

[Разбор связанной реализации](symbols-0114.md#sym-113590)

<a id="sym-113380"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetSubElementsStartEnd

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 97 · prototype

```
TTuple<int32,int32> UE::Chaos::ClothAsset::FConstClothCollection::GetSubElementsStartEnd(const TManagedArray<int32> * StartArray,const TManagedArray<int32> * EndArray,const TManagedArray<int32> * StartSubArray,const TManagedArray<int32> * EndSubArray,int32 ArrayIndex)
```

[Разбор связанной реализации](symbols-0114.md#sym-113306)

<a id="sym-113381"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::CopyArrayViewData

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 107 · prototype

```
void UE::Chaos::ClothAsset::FConstClothCollection::CopyArrayViewData(const TArrayView<T> & To,const TConstArrayView<T> & From)
```

[Разбор связанной реализации](symbols-0114.md#sym-113591)

Комментарий исходника

```
Useful method for copying data between ArrayViews. Putting here for now.
```

<a id="sym-113382"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::CopyArrayViewDataAndApplyOffset

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 110 · prototype

```
void UE::Chaos::ClothAsset::FConstClothCollection::CopyArrayViewDataAndApplyOffset(const TArrayView<T> & To,const TConstArrayView<T> & From,const T Offset)
```

[Разбор связанной реализации](symbols-0114.md#sym-113592)

<a id="sym-113383"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::CopyArrayViewDataAndApplyOffset

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 113 · prototype

```
void UE::Chaos::ClothAsset::FConstClothCollection::CopyArrayViewDataAndApplyOffset(const TArrayView<TArray<T>> & To,const TConstArrayView<TArray<T>> & From,const T Offset)
```

[Разбор связанной реализации](symbols-0114.md#sym-113593)

<a id="sym-113384"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetElementsTypeHash

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 116 · prototype

```
uint32 UE::Chaos::ClothAsset::FConstClothCollection::GetElementsTypeHash(const TManagedArray<T> * ElementArray)
```

[Разбор связанной реализации](symbols-0114.md#sym-113594)

<a id="sym-113385"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetUserDefinedAttributeNames

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 120 · prototype

```
TArray<FName> UE::Chaos::ClothAsset::FConstClothCollection::GetUserDefinedAttributeNames(const FName & GroupName) const
```

[Разбор связанной реализации](symbols-0114.md#sym-113310)

Комментарий исходника

```
~ Weight maps
```

<a id="sym-113386"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::HasUserDefinedAttribute

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 123 · prototype

```
bool UE::Chaos::ClothAsset::FConstClothCollection::HasUserDefinedAttribute(const FName & Name,const FName & GroupName) const
```

[Разбор связанной реализации](symbols-0114.md#sym-113326)

<a id="sym-113387"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetUserDefinedAttribute

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 126 · prototype

```
const TManagedArray<T> * UE::Chaos::ClothAsset::FConstClothCollection::GetUserDefinedAttribute(const FName & Name,const FName & GroupName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-113388"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetValidClothCollectionGroupName

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 128 · prototype

```
TArray<FName> UE::Chaos::ClothAsset::FConstClothCollection::GetValidClothCollectionGroupName()
```

[Разбор связанной реализации](symbols-0114.md#sym-113346)

<a id="sym-113389"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::IsValidClothCollectionGroupName

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 129 · prototype

```
bool UE::Chaos::ClothAsset::FConstClothCollection::IsValidClothCollectionGroupName(const FName & GroupName)
```

[Разбор связанной реализации](symbols-0114.md#sym-113347)

<a id="sym-113390"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::IsValidUserDefinedAttributeName

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 130 · prototype

```
bool UE::Chaos::ClothAsset::FConstClothCollection::IsValidUserDefinedAttributeName(const FName & Name,const FName & GroupName) const
```

[Разбор связанной реализации](symbols-0114.md#sym-113348)

<a id="sym-113391"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetPhysicsAssetSoftObjectPathName

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 133 · function

```
const TManagedArray<FSoftObjectPath> * UE::Chaos::ClothAsset::FConstClothCollection::GetPhysicsAssetSoftObjectPathName() const
```

AST · строки 133–133

```
133 Возвращает PhysicsAssetSoftObjectPathName
```

<a id="sym-113392"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetSkeletalMeshSoftObjectPathName

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 134 · function

```
const TManagedArray<FSoftObjectPath> * UE::Chaos::ClothAsset::FConstClothCollection::GetSkeletalMeshSoftObjectPathName() const
```

AST · строки 134–134

```
134 Возвращает SkeletalMeshSoftObjectPathName
```

<a id="sym-113393"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetPhysicsAssetPathName

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 136 · function

```
const TManagedArray<FString> * UE::Chaos::ClothAsset::FConstClothCollection::GetPhysicsAssetPathName() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 136–136

```
136 Возвращает nullptr
```

<a id="sym-113394"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetSkeletalMeshPathName

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 138 · function

```
const TManagedArray<FString> * UE::Chaos::ClothAsset::FConstClothCollection::GetSkeletalMeshPathName() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 138–138

```
138 Возвращает nullptr
```

<a id="sym-113395"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetReferenceBoneName

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 139 · function

```
const TManagedArray<FName> * UE::Chaos::ClothAsset::FConstClothCollection::GetReferenceBoneName() const
```

AST · строки 139–139

```
139 Возвращает ReferenceBoneName
```

<a id="sym-113396"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetCopyAllUserAttributesToSimModel

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 140 · function

```
const TManagedArray<bool> * UE::Chaos::ClothAsset::FConstClothCollection::GetCopyAllUserAttributesToSimModel() const
```

AST · строки 140–140

```
140 Возвращает CopyAllUserAttributesToSimModel
```

<a id="sym-113397"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetSolverGravity

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 143 · function

```
const TManagedArray<FVector3f> * UE::Chaos::ClothAsset::FConstClothCollection::GetSolverGravity() const
```

AST · строки 143–143

```
143 Возвращает SolverGravity
```

<a id="sym-113398"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetSolverAirDamping

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 144 · function

```
const TManagedArray<float> * UE::Chaos::ClothAsset::FConstClothCollection::GetSolverAirDamping() const
```

AST · строки 144–144

```
144 Возвращает SolverAirDamping
```

<a id="sym-113399"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetSolverSubSteps

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 145 · function

```
const TManagedArray<int32> * UE::Chaos::ClothAsset::FConstClothCollection::GetSolverSubSteps() const
```

AST · строки 145–145

```
145 Возвращает SolverSubSteps
```

<a id="sym-113400"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetSolverTimeStep

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 146 · function

```
const TManagedArray<float> * UE::Chaos::ClothAsset::FConstClothCollection::GetSolverTimeStep() const
```

AST · строки 146–146

```
146 Возвращает SolverTimeStep
```

<a id="sym-113401"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetSeamStitchStart

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 149 · function

```
const TManagedArray<int32> * UE::Chaos::ClothAsset::FConstClothCollection::GetSeamStitchStart() const
```

AST · строки 149–149

```
149 Возвращает SeamStitchStart
```

<a id="sym-113402"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetSeamStitchEnd

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 150 · function

```
const TManagedArray<int32> * UE::Chaos::ClothAsset::FConstClothCollection::GetSeamStitchEnd() const
```

AST · строки 150–150

```
150 Возвращает SeamStitchEnd
```

<a id="sym-113403"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetSeamStitch2DEndIndices

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 153 · function

```
const TManagedArray<FIntVector2> * UE::Chaos::ClothAsset::FConstClothCollection::GetSeamStitch2DEndIndices() const
```

AST · строки 153–153

```
153 Возвращает SeamStitch2DEndIndices
```

<a id="sym-113404"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetSeamStitch3DIndex

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 154 · function

```
const TManagedArray<int32> * UE::Chaos::ClothAsset::FConstClothCollection::GetSeamStitch3DIndex() const
```

AST · строки 154–154

```
154 Возвращает SeamStitch3DIndex
```

<a id="sym-113405"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetFabricBendingStiffness

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 157 · function

```
const TManagedArray<FVector3f> * UE::Chaos::ClothAsset::FConstClothCollection::GetFabricBendingStiffness() const
```

AST · строки 157–157

```
157 Возвращает FabricBendingStiffness
```

<a id="sym-113406"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetFabricBucklingStiffness

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 158 · function

```
const TManagedArray<FVector3f> * UE::Chaos::ClothAsset::FConstClothCollection::GetFabricBucklingStiffness() const
```

AST · строки 158–158

```
158 Возвращает FabricBucklingStiffness
```

<a id="sym-113407"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetFabricStretchStiffness

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 159 · function

```
const TManagedArray<FVector3f> * UE::Chaos::ClothAsset::FConstClothCollection::GetFabricStretchStiffness() const
```

AST · строки 159–159

```
159 Возвращает FabricStretchStiffness
```

<a id="sym-113408"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetFabricBucklingRatio

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 160 · function

```
const TManagedArray<float> * UE::Chaos::ClothAsset::FConstClothCollection::GetFabricBucklingRatio() const
```

AST · строки 160–160

```
160 Возвращает FabricBucklingRatio
```

<a id="sym-113409"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetFabricDensity

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 161 · function

```
const TManagedArray<float> * UE::Chaos::ClothAsset::FConstClothCollection::GetFabricDensity() const
```

AST · строки 161–161

```
161 Возвращает FabricDensity
```

<a id="sym-113410"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetFabricFriction

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 162 · function

```
const TManagedArray<float> * UE::Chaos::ClothAsset::FConstClothCollection::GetFabricFriction() const
```

AST · строки 162–162

```
162 Возвращает FabricFriction
```

<a id="sym-113411"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetFabricDamping

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 163 · function

```
const TManagedArray<float> * UE::Chaos::ClothAsset::FConstClothCollection::GetFabricDamping() const
```

AST · строки 163–163

```
163 Возвращает FabricDamping
```

<a id="sym-113412"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetFabricPressure

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 164 · function

```
const TManagedArray<float> * UE::Chaos::ClothAsset::FConstClothCollection::GetFabricPressure() const
```

AST · строки 164–164

```
164 Возвращает FabricPressure
```

<a id="sym-113413"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetFabricLayer

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 165 · function

```
const TManagedArray<int32> * UE::Chaos::ClothAsset::FConstClothCollection::GetFabricLayer() const
```

AST · строки 165–165

```
165 Возвращает FabricLayer
```

<a id="sym-113414"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetFabricCollisionThickness

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 166 · function

```
const TManagedArray<float> * UE::Chaos::ClothAsset::FConstClothCollection::GetFabricCollisionThickness() const
```

AST · строки 166–166

```
166 Возвращает FabricCollisionThickness
```

<a id="sym-113415"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetSimVertices2DStart

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 169 · function

```
const TManagedArray<int32> * UE::Chaos::ClothAsset::FConstClothCollection::GetSimVertices2DStart() const
```

AST · строки 169–169

```
169 Возвращает SimVertices2DStart
```

<a id="sym-113416"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetSimVertices2DEnd

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 170 · function

```
const TManagedArray<int32> * UE::Chaos::ClothAsset::FConstClothCollection::GetSimVertices2DEnd() const
```

AST · строки 170–170

```
170 Возвращает SimVertices2DEnd
```

<a id="sym-113417"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetSimFacesStart

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 171 · function

```
const TManagedArray<int32> * UE::Chaos::ClothAsset::FConstClothCollection::GetSimFacesStart() const
```

AST · строки 171–171

```
171 Возвращает SimFacesStart
```

<a id="sym-113418"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetSimFacesEnd

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 172 · function

```
const TManagedArray<int32> * UE::Chaos::ClothAsset::FConstClothCollection::GetSimFacesEnd() const
```

AST · строки 172–172

```
172 Возвращает SimFacesEnd
```

<a id="sym-113419"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetSimPatternFabric

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 173 · function

```
const TManagedArray<int32> * UE::Chaos::ClothAsset::FConstClothCollection::GetSimPatternFabric() const
```

AST · строки 173–173

```
173 Возвращает SimPatternFabric
```

<a id="sym-113420"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetRenderVerticesStart

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 176 · function

```
const TManagedArray<int32> * UE::Chaos::ClothAsset::FConstClothCollection::GetRenderVerticesStart() const
```

AST · строки 176–176

```
176 Возвращает RenderVerticesStart
```

<a id="sym-113421"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetRenderVerticesEnd

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 177 · function

```
const TManagedArray<int32> * UE::Chaos::ClothAsset::FConstClothCollection::GetRenderVerticesEnd() const
```

AST · строки 177–177

```
177 Возвращает RenderVerticesEnd
```

<a id="sym-113422"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetRenderFacesStart

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 178 · function

```
const TManagedArray<int32> * UE::Chaos::ClothAsset::FConstClothCollection::GetRenderFacesStart() const
```

AST · строки 178–178

```
178 Возвращает RenderFacesStart
```

<a id="sym-113423"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetRenderFacesEnd

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 179 · function

```
const TManagedArray<int32> * UE::Chaos::ClothAsset::FConstClothCollection::GetRenderFacesEnd() const
```

AST · строки 179–179

```
179 Возвращает RenderFacesEnd
```

<a id="sym-113424"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetRenderDeformerNumInfluences

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 180 · function

```
const TManagedArray<int32> * UE::Chaos::ClothAsset::FConstClothCollection::GetRenderDeformerNumInfluences() const
```

AST · строки 180–180

```
180 Возвращает RenderDeformerNumInfluences
```

<a id="sym-113425"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetRenderMaterialSoftObjectPathName

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 181 · function

```
const TManagedArray<FSoftObjectPath> * UE::Chaos::ClothAsset::FConstClothCollection::GetRenderMaterialSoftObjectPathName() const
```

AST · строки 181–181

```
181 Возвращает RenderMaterialSoftObjectPathName
```

<a id="sym-113426"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetRenderMaterialPathName

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 183 · function

```
const TManagedArray<FString> * UE::Chaos::ClothAsset::FConstClothCollection::GetRenderMaterialPathName() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 183–183

```
183 Возвращает nullptr
```

<a id="sym-113427"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetSimIndices2D

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 186 · function

```
const TManagedArray<FIntVector3> * UE::Chaos::ClothAsset::FConstClothCollection::GetSimIndices2D() const
```

AST · строки 186–186

```
186 Возвращает SimIndices2D
```

<a id="sym-113428"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetSimIndices3D

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 187 · function

```
const TManagedArray<FIntVector3> * UE::Chaos::ClothAsset::FConstClothCollection::GetSimIndices3D() const
```

AST · строки 187–187

```
187 Возвращает SimIndices3D
```

<a id="sym-113429"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetSimPosition2D

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 190 · function

```
const TManagedArray<FVector2f> * UE::Chaos::ClothAsset::FConstClothCollection::GetSimPosition2D() const
```

AST · строки 190–190

```
190 Возвращает SimPosition2D
```

<a id="sym-113430"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetSimVertex3DLookup

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 191 · function

```
const TManagedArray<int32> * UE::Chaos::ClothAsset::FConstClothCollection::GetSimVertex3DLookup() const
```

AST · строки 191–191

```
191 Возвращает SimVertex3DLookup
```

<a id="sym-113431"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetSimImportVertexID

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 192 · function

```
const TManagedArray<int32> * UE::Chaos::ClothAsset::FConstClothCollection::GetSimImportVertexID() const
```

AST · строки 192–192

```
192 Возвращает SimImportVertexID
```

<a id="sym-113432"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetSimPosition3D

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 195 · function

```
const TManagedArray<FVector3f> * UE::Chaos::ClothAsset::FConstClothCollection::GetSimPosition3D() const
```

AST · строки 195–195

```
195 Возвращает SimPosition3D
```

<a id="sym-113433"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetPreResizedSimPosition3D

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 196 · function

```
const TManagedArray<FVector3f> * UE::Chaos::ClothAsset::FConstClothCollection::GetPreResizedSimPosition3D() const
```

AST · строки 196–196

```
196 Возвращает PreResizedSimPosition3D
```

<a id="sym-113434"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetSimNormal

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 197 · function

```
const TManagedArray<FVector3f> * UE::Chaos::ClothAsset::FConstClothCollection::GetSimNormal() const
```

AST · строки 197–197

```
197 Возвращает SimNormal
```

<a id="sym-113435"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetSimBoneIndices

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 198 · function

```
const TManagedArray<TArray<int32>> * UE::Chaos::ClothAsset::FConstClothCollection::GetSimBoneIndices() const
```

AST · строки 198–198

```
198 Возвращает SimBoneIndices
```

<a id="sym-113436"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetSimBoneWeights

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 199 · function

```
const TManagedArray<TArray<float>> * UE::Chaos::ClothAsset::FConstClothCollection::GetSimBoneWeights() const
```

AST · строки 199–199

```
199 Возвращает SimBoneWeights
```

<a id="sym-113437"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetTetherKinematicIndex

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 200 · function

```
const TManagedArray<TArray<int32>> * UE::Chaos::ClothAsset::FConstClothCollection::GetTetherKinematicIndex() const
```

AST · строки 200–200

```
200 Возвращает TetherKinematicIndex
```

<a id="sym-113438"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetTetherReferenceLength

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 201 · function

```
const TManagedArray<TArray<float>> * UE::Chaos::ClothAsset::FConstClothCollection::GetTetherReferenceLength() const
```

AST · строки 201–201

```
201 Возвращает TetherReferenceLength
```

<a id="sym-113439"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetSimVertex2DLookup

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 202 · function

```
const TManagedArray<TArray<int32>> * UE::Chaos::ClothAsset::FConstClothCollection::GetSimVertex2DLookup() const
```

AST · строки 202–202

```
202 Возвращает SimVertex2DLookup
```

<a id="sym-113440"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetSeamStitchLookup

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 203 · function

```
const TManagedArray<TArray<int32>> * UE::Chaos::ClothAsset::FConstClothCollection::GetSeamStitchLookup() const
```

AST · строки 203–203

```
203 Возвращает SeamStitchLookup
```

<a id="sym-113441"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetSimCustomResizingBlend

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 204 · function

```
const TManagedArray<float> * UE::Chaos::ClothAsset::FConstClothCollection::GetSimCustomResizingBlend() const
```

AST · строки 204–204

```
204 Возвращает SimCustomResizingBlend
```

<a id="sym-113442"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetSimAccessoryMeshPosition3D

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 207 · prototype

```
const TManagedArray<FVector3f> * UE::Chaos::ClothAsset::FConstClothCollection::GetSimAccessoryMeshPosition3D(const FName & AttributeName) const
```

[Разбор связанной реализации](symbols-0114.md#sym-113350)

Комментарий исходника

```
~ Sim Vertices 3D Group -- Sim Accessory Mesh
```

<a id="sym-113443"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetSimAccessoryMeshNormal

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 208 · prototype

```
const TManagedArray<FVector3f> * UE::Chaos::ClothAsset::FConstClothCollection::GetSimAccessoryMeshNormal(const FName & AttributeName) const
```

[Разбор связанной реализации](symbols-0114.md#sym-113351)

<a id="sym-113444"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetSimAccessoryMeshBoneIndices

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 209 · prototype

```
const TManagedArray<TArray<int32>> * UE::Chaos::ClothAsset::FConstClothCollection::GetSimAccessoryMeshBoneIndices(const FName & AttributeName) const
```

[Разбор связанной реализации](symbols-0114.md#sym-113352)

<a id="sym-113445"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetSimAccessoryMeshBoneWeights

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 210 · prototype

```
const TManagedArray<TArray<float>> * UE::Chaos::ClothAsset::FConstClothCollection::GetSimAccessoryMeshBoneWeights(const FName & AttributeName) const
```

[Разбор связанной реализации](symbols-0114.md#sym-113353)

<a id="sym-113446"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetSimMorphTargetName

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 213 · function

```
const TManagedArray<FString> * UE::Chaos::ClothAsset::FConstClothCollection::GetSimMorphTargetName() const
```

AST · строки 213–213

```
213 Возвращает SimMorphTargetName
```

<a id="sym-113447"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetSimMorphTargetVerticesStart

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 214 · function

```
const TManagedArray<int32> * UE::Chaos::ClothAsset::FConstClothCollection::GetSimMorphTargetVerticesStart() const
```

AST · строки 214–214

```
214 Возвращает SimMorphTargetVerticesStart
```

<a id="sym-113448"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetSimMorphTargetVerticesEnd

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 215 · function

```
const TManagedArray<int32> * UE::Chaos::ClothAsset::FConstClothCollection::GetSimMorphTargetVerticesEnd() const
```

AST · строки 215–215

```
215 Возвращает SimMorphTargetVerticesEnd
```

<a id="sym-113449"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetSimMorphTargetPositionDelta

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 218 · function

```
const TManagedArray<FVector3f> * UE::Chaos::ClothAsset::FConstClothCollection::GetSimMorphTargetPositionDelta() const
```

AST · строки 218–218

```
218 Возвращает SimMorphTargetPositionDelta
```

<a id="sym-113450"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetSimMorphTargetTangentZDelta

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 219 · function

```
const TManagedArray<FVector3f> * UE::Chaos::ClothAsset::FConstClothCollection::GetSimMorphTargetTangentZDelta() const
```

AST · строки 219–219

```
219 Возвращает SimMorphTargetTangentZDelta
```

<a id="sym-113451"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetSimMorphTargetSimVertex3DIndex

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 220 · function

```
const TManagedArray<int32> * UE::Chaos::ClothAsset::FConstClothCollection::GetSimMorphTargetSimVertex3DIndex() const
```

AST · строки 220–220

```
220 Возвращает SimMorphTargetSimVertex3DIndex
```

<a id="sym-113452"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetRenderIndices

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 223 · function

```
const TManagedArray<FIntVector3> * UE::Chaos::ClothAsset::FConstClothCollection::GetRenderIndices() const
```

AST · строки 223–223

```
223 Возвращает RenderIndices
```

<a id="sym-113453"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetRenderPosition

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 226 · function

```
const TManagedArray<FVector3f> * UE::Chaos::ClothAsset::FConstClothCollection::GetRenderPosition() const
```

AST · строки 226–226

```
226 Возвращает RenderPosition
```

<a id="sym-113454"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetRenderNormal

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 227 · function

```
const TManagedArray<FVector3f> * UE::Chaos::ClothAsset::FConstClothCollection::GetRenderNormal() const
```

AST · строки 227–227

```
227 Возвращает RenderNormal
```

<a id="sym-113455"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetRenderTangentU

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 228 · function

```
const TManagedArray<FVector3f> * UE::Chaos::ClothAsset::FConstClothCollection::GetRenderTangentU() const
```

AST · строки 228–228

```
228 Возвращает RenderTangentU
```

<a id="sym-113456"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetRenderTangentV

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 229 · function

```
const TManagedArray<FVector3f> * UE::Chaos::ClothAsset::FConstClothCollection::GetRenderTangentV() const
```

AST · строки 229–229

```
229 Возвращает RenderTangentV
```

<a id="sym-113457"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetRenderUVs

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 230 · function

```
const TManagedArray<TArray<FVector2f>> * UE::Chaos::ClothAsset::FConstClothCollection::GetRenderUVs() const
```

AST · строки 230–230

```
230 Возвращает RenderUVs
```

<a id="sym-113458"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetRenderColor

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 231 · function

```
const TManagedArray<FLinearColor> * UE::Chaos::ClothAsset::FConstClothCollection::GetRenderColor() const
```

AST · строки 231–231

```
231 Возвращает RenderColor
```

<a id="sym-113459"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetRenderBoneIndices

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 232 · function

```
const TManagedArray<TArray<int32>> * UE::Chaos::ClothAsset::FConstClothCollection::GetRenderBoneIndices() const
```

AST · строки 232–232

```
232 Возвращает RenderBoneIndices
```

<a id="sym-113460"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetRenderBoneWeights

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 233 · function

```
const TManagedArray<TArray<float>> * UE::Chaos::ClothAsset::FConstClothCollection::GetRenderBoneWeights() const
```

AST · строки 233–233

```
233 Возвращает RenderBoneWeights
```

<a id="sym-113461"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetRenderDeformerPositionBaryCoordsAndDist

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 234 · function

```
const TManagedArray<TArray<FVector4f>> * UE::Chaos::ClothAsset::FConstClothCollection::GetRenderDeformerPositionBaryCoordsAndDist() const
```

AST · строки 234–234

```
234 Возвращает RenderDeformerPositionBaryCoordsAndDist
```

<a id="sym-113462"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetRenderDeformerNormalBaryCoordsAndDist

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 235 · function

```
const TManagedArray<TArray<FVector4f>> * UE::Chaos::ClothAsset::FConstClothCollection::GetRenderDeformerNormalBaryCoordsAndDist() const
```

AST · строки 235–235

```
235 Возвращает RenderDeformerNormalBaryCoordsAndDist
```

<a id="sym-113463"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetRenderDeformerTangentBaryCoordsAndDist

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 236 · function

```
const TManagedArray<TArray<FVector4f>> * UE::Chaos::ClothAsset::FConstClothCollection::GetRenderDeformerTangentBaryCoordsAndDist() const
```

AST · строки 236–236

```
236 Возвращает RenderDeformerTangentBaryCoordsAndDist
```

<a id="sym-113464"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetRenderDeformerSimIndices3D

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 237 · function

```
const TManagedArray<TArray<FIntVector3>> * UE::Chaos::ClothAsset::FConstClothCollection::GetRenderDeformerSimIndices3D() const
```

AST · строки 237–237

```
237 Возвращает RenderDeformerSimIndices3D
```

<a id="sym-113465"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetRenderDeformerWeight

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 238 · function

```
const TManagedArray<TArray<float>> * UE::Chaos::ClothAsset::FConstClothCollection::GetRenderDeformerWeight() const
```

AST · строки 238–238

```
238 Возвращает RenderDeformerWeight
```

<a id="sym-113466"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetRenderDeformerSkinningBlend

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 239 · function

```
const TManagedArray<float> * UE::Chaos::ClothAsset::FConstClothCollection::GetRenderDeformerSkinningBlend() const
```

AST · строки 239–239

```
239 Возвращает RenderDeformerSkinningBlend
```

<a id="sym-113467"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetRenderCustomResizingBlend

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 240 · function

```
const TManagedArray<float> * UE::Chaos::ClothAsset::FConstClothCollection::GetRenderCustomResizingBlend() const
```

AST · строки 240–240

```
240 Возвращает RenderCustomResizingBlend
```

<a id="sym-113468"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetCustomResizingRegionSet

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 243 · function

```
const TManagedArray<FString> * UE::Chaos::ClothAsset::FConstClothCollection::GetCustomResizingRegionSet() const
```

AST · строки 243–243

```
243 Возвращает CustomResizingRegionSet
```

<a id="sym-113469"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetCustomResizingRegionType

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 244 · function

```
const TManagedArray<int32> * UE::Chaos::ClothAsset::FConstClothCollection::GetCustomResizingRegionType() const
```

AST · строки 244–244

```
244 Возвращает CustomResizingRegionType
```

<a id="sym-113470"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetSimAccessoryMeshName

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 247 · function

```
const TManagedArray<FName> * UE::Chaos::ClothAsset::FConstClothCollection::GetSimAccessoryMeshName() const
```

AST · строки 247–247

```
247 Возвращает SimAccessoryMeshName
```

<a id="sym-113471"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetSimAccessoryMeshPosition3DAttribute

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 248 · function

```
const TManagedArray<FName> * UE::Chaos::ClothAsset::FConstClothCollection::GetSimAccessoryMeshPosition3DAttribute() const
```

AST · строки 248–248

```
248 Возвращает SimAccessoryMeshPosition3DAttribute
```

<a id="sym-113472"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetSimAccessoryMeshNormalAttribute

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 249 · function

```
const TManagedArray<FName> * UE::Chaos::ClothAsset::FConstClothCollection::GetSimAccessoryMeshNormalAttribute() const
```

AST · строки 249–249

```
249 Возвращает SimAccessoryMeshNormalAttribute
```

<a id="sym-113473"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetSimAccessoryMeshBoneIndicesAttribute

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 250 · function

```
const TManagedArray<FName> * UE::Chaos::ClothAsset::FConstClothCollection::GetSimAccessoryMeshBoneIndicesAttribute() const
```

AST · строки 250–250

```
250 Возвращает SimAccessoryMeshBoneIndicesAttribute
```

<a id="sym-113474"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetSimAccessoryMeshBoneWeightsAttribute

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 251 · function

```
const TManagedArray<FName> * UE::Chaos::ClothAsset::FConstClothCollection::GetSimAccessoryMeshBoneWeightsAttribute() const
```

AST · строки 251–251

```
251 Возвращает SimAccessoryMeshBoneWeightsAttribute
```

<a id="sym-113475"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::FConstClothCollection

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 257 · prototype

```
UE::Chaos::ClothAsset::FConstClothCollection::FConstClothCollection(const TSharedRef<T> & InManagedArrayCollection,TProtectedInit)
```

[Разбор связанной реализации](symbols-0114.md#sym-113289)

<a id="sym-113476"></a>

## UE::Chaos::ClothAsset::FClothCollection::FClothCollection

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 384 · prototype

```
UE::Chaos::ClothAsset::FClothCollection::FClothCollection(const TSharedRef<FManagedArrayCollection> & InManagedArrayCollection)
```

[Разбор связанной реализации](symbols-0114.md#sym-113292)

<a id="sym-113477"></a>

## UE::Chaos::ClothAsset::FClothCollection::~FClothCollection

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 385 · prototype

```
UE::Chaos::ClothAsset::FClothCollection::~FClothCollection()
```

Явное объявление · строки 385–385

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-113478"></a>

## UE::Chaos::ClothAsset::FClothCollection::FClothCollection

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 387 · prototype

```
UE::Chaos::ClothAsset::FClothCollection::FClothCollection(const FClothCollection &)
```

Явное объявление · строки 387–387

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-113479"></a>

## UE::Chaos::ClothAsset::FClothCollection::operator =

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 388 · prototype

```
FClothCollection & UE::Chaos::ClothAsset::FClothCollection::operator =(const FClothCollection &)
```

Явное объявление · строки 388–388

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-113480"></a>

## UE::Chaos::ClothAsset::FClothCollection::FClothCollection

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 389 · prototype

```
UE::Chaos::ClothAsset::FClothCollection::FClothCollection(FClothCollection &&)
```

Явное объявление · строки 389–389

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-113481"></a>

## UE::Chaos::ClothAsset::FClothCollection::operator =

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 390 · prototype

```
FClothCollection & UE::Chaos::ClothAsset::FClothCollection::operator =(FClothCollection &&)
```

Явное объявление · строки 390–390

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-113482"></a>

## UE::Chaos::ClothAsset::FClothCollection::DefineSchema

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 393 · prototype

```
void UE::Chaos::ClothAsset::FClothCollection::DefineSchema(EClothCollectionExtendedSchemas OptionalSchemas=EClothCollectionExtendedSchemas::None)
```

[Разбор связанной реализации](symbols-0114.md#sym-113293)

Комментарий исходника

```
Make the underlying collection a cloth collection.
```

<a id="sym-113483"></a>

## UE::Chaos::ClothAsset::FClothCollection::PostSerialize

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 396 · prototype

```
void UE::Chaos::ClothAsset::FClothCollection::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-0114.md#sym-113294)

Комментарий исходника

```
Do any PostSerialize fixups
```

<a id="sym-113484"></a>

## UE::Chaos::ClothAsset::FClothCollection::SetNumElements

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 399 · prototype

```
void UE::Chaos::ClothAsset::FClothCollection::SetNumElements(int32 InNumElements,const FName & GroupName)
```

[Разбор связанной реализации](symbols-0114.md#sym-113298)

Комментарий исходника

```
Set the number of elements of a group.
```

<a id="sym-113485"></a>

## UE::Chaos::ClothAsset::FClothCollection::SetNumElements

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 402 · prototype

```
int32 UE::Chaos::ClothAsset::FClothCollection::SetNumElements(int32 InNumElements,const FName & GroupName,TManagedArray<int32> * StartArray,TManagedArray<int32> * EndArray,int32 Index)
```

[Разбор связанной реализации](symbols-0114.md#sym-113299)

Комментарий исходника

```
Set the number of elements to one of the sub groups while maintaining the correct order of the data, and return the first index of the range.
```

<a id="sym-113486"></a>

## UE::Chaos::ClothAsset::FClothCollection::RemoveElements

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 405 · prototype

```
void UE::Chaos::ClothAsset::FClothCollection::RemoveElements(const FName & Group,const TArray<int32> & SortedDeletionList)
```

[Разбор связанной реализации](symbols-0114.md#sym-113301)

Комментарий исходника

```
Remove Elements
```

<a id="sym-113487"></a>

## UE::Chaos::ClothAsset::FClothCollection::RemoveElements

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 408 · prototype

```
void UE::Chaos::ClothAsset::FClothCollection::RemoveElements(const FName & GroupName,const TArray<int32> & SortedDeletionList,TManagedArray<int32> * StartArray,TManagedArray<int32> * EndArray,int32 Index)
```

[Разбор связанной реализации](symbols-0114.md#sym-113302)

Комментарий исходника

```
Remove Elements. SortedDeletionList should be global indices.
```

<a id="sym-113488"></a>

## UE::Chaos::ClothAsset::FClothCollection::FindOrAddUserDefinedAttribute

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 411 · prototype

```
TManagedArray<T> * UE::Chaos::ClothAsset::FClothCollection::FindOrAddUserDefinedAttribute(const FName & Name,const FName & GroupName,const FName & GroupDependency=NAME_None)
```

[Разбор связанной реализации](symbols-0114.md#sym-113317)

<a id="sym-113489"></a>

## UE::Chaos::ClothAsset::FClothCollection::AddUserDefinedAttribute

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 414 · function

```
void UE::Chaos::ClothAsset::FClothCollection::AddUserDefinedAttribute(const FName & Name,const FName & GroupName,const FName & GroupDependency=NAME_None)
```

AST · строки 414–417

```
416 Вызывает FindOrAddUserDefinedAttribute<T>(Name, GroupName, GroupDependency)
```

<a id="sym-113490"></a>

## UE::Chaos::ClothAsset::FClothCollection::RemoveUserDefinedAttribute

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 419 · prototype

```
void UE::Chaos::ClothAsset::FClothCollection::RemoveUserDefinedAttribute(const FName & Name,const FName & GroupName)
```

[Разбор связанной реализации](symbols-0114.md#sym-113324)

<a id="sym-113491"></a>

## UE::Chaos::ClothAsset::FClothCollection::GetUserDefinedAttribute

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 422 · prototype

```
TManagedArray<T> * UE::Chaos::ClothAsset::FClothCollection::GetUserDefinedAttribute(const FName & Name,const FName & GroupName)
```

[Разбор связанной реализации](symbols-0114.md#sym-113339)

<a id="sym-113492"></a>

## UE::Chaos::ClothAsset::FClothCollection::GetPhysicsAssetSoftObjectPathName

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 425 · function

```
TManagedArray<FSoftObjectPath> * UE::Chaos::ClothAsset::FClothCollection::GetPhysicsAssetSoftObjectPathName()
```

AST · строки 425–425

```
425 Возвращает const_cast<TManagedArray<FSoftObjectPath>*>(PhysicsAssetSoftObjectPathName)
```

<a id="sym-113493"></a>

## UE::Chaos::ClothAsset::FClothCollection::GetSkeletalMeshSoftObjectPathName

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 426 · function

```
TManagedArray<FSoftObjectPath> * UE::Chaos::ClothAsset::FClothCollection::GetSkeletalMeshSoftObjectPathName()
```

AST · строки 426–426

```
426 Возвращает const_cast<TManagedArray<FSoftObjectPath>*>(SkeletalMeshSoftObjectPathName)
```

<a id="sym-113494"></a>

## UE::Chaos::ClothAsset::FClothCollection::GetPhysicsAssetPathName

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 428 · function

```
TManagedArray<FString> * UE::Chaos::ClothAsset::FClothCollection::GetPhysicsAssetPathName()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 428–428

```
428 Возвращает nullptr
```

<a id="sym-113495"></a>

## UE::Chaos::ClothAsset::FClothCollection::GetSkeletalMeshPathName

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 430 · function

```
TManagedArray<FString> * UE::Chaos::ClothAsset::FClothCollection::GetSkeletalMeshPathName()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 430–430

```
430 Возвращает nullptr
```

<a id="sym-113496"></a>

## UE::Chaos::ClothAsset::FClothCollection::GetReferenceBoneName

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 431 · function

```
TManagedArray<FName> * UE::Chaos::ClothAsset::FClothCollection::GetReferenceBoneName()
```

AST · строки 431–431

```
431 Возвращает const_cast<TManagedArray<FName>*>(ReferenceBoneName)
```

<a id="sym-113497"></a>

## UE::Chaos::ClothAsset::FClothCollection::GetCopyAllUserAttributesToSimModel

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 432 · function

```
TManagedArray<bool> * UE::Chaos::ClothAsset::FClothCollection::GetCopyAllUserAttributesToSimModel()
```

AST · строки 432–432

```
432 Возвращает const_cast<TManagedArray<bool>*>(CopyAllUserAttributesToSimModel)
```

<a id="sym-113498"></a>

## UE::Chaos::ClothAsset::FClothCollection::GetSolverGravity

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 435 · function

```
TManagedArray<FVector3f> * UE::Chaos::ClothAsset::FClothCollection::GetSolverGravity()
```

AST · строки 435–435

```
435 Возвращает const_cast<TManagedArray<FVector3f>*>(SolverGravity)
```

<a id="sym-113499"></a>

## UE::Chaos::ClothAsset::FClothCollection::GetSolverAirDamping

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 436 · function

```
TManagedArray<float> * UE::Chaos::ClothAsset::FClothCollection::GetSolverAirDamping()
```

AST · строки 436–436

```
436 Возвращает const_cast<TManagedArray<float>*>(SolverAirDamping)
```

<a id="sym-113500"></a>

## UE::Chaos::ClothAsset::FClothCollection::GetSolverSubSteps

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 437 · function

```
TManagedArray<int32> * UE::Chaos::ClothAsset::FClothCollection::GetSolverSubSteps()
```

AST · строки 437–437

```
437 Возвращает const_cast<TManagedArray<int32>*>(SolverSubSteps)
```

<a id="sym-113501"></a>

## UE::Chaos::ClothAsset::FClothCollection::GetSolverTimeStep

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 438 · function

```
TManagedArray<float> * UE::Chaos::ClothAsset::FClothCollection::GetSolverTimeStep()
```

AST · строки 438–438

```
438 Возвращает const_cast<TManagedArray<float>*>(SolverTimeStep)
```

<a id="sym-113502"></a>

## UE::Chaos::ClothAsset::FClothCollection::GetFabricBendingStiffness

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 441 · function

```
TManagedArray<FVector3f> * UE::Chaos::ClothAsset::FClothCollection::GetFabricBendingStiffness()
```

AST · строки 441–441

```
441 Возвращает const_cast<TManagedArray<FVector3f>*>(FabricBendingStiffness)
```

<a id="sym-113503"></a>

## UE::Chaos::ClothAsset::FClothCollection::GetFabricBucklingStiffness

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 442 · function

```
TManagedArray<FVector3f> * UE::Chaos::ClothAsset::FClothCollection::GetFabricBucklingStiffness()
```

AST · строки 442–442

```
442 Возвращает const_cast<TManagedArray<FVector3f>*>(FabricBucklingStiffness)
```

<a id="sym-113504"></a>

## UE::Chaos::ClothAsset::FClothCollection::GetFabricStretchStiffness

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 443 · function

```
TManagedArray<FVector3f> * UE::Chaos::ClothAsset::FClothCollection::GetFabricStretchStiffness()
```

AST · строки 443–443

```
443 Возвращает const_cast<TManagedArray<FVector3f>*>(FabricStretchStiffness)
```

<a id="sym-113505"></a>

## UE::Chaos::ClothAsset::FClothCollection::GetFabricBucklingRatio

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 444 · function

```
TManagedArray<float> * UE::Chaos::ClothAsset::FClothCollection::GetFabricBucklingRatio()
```

AST · строки 444–444

```
444 Возвращает const_cast<TManagedArray<float>*>(FabricBucklingRatio)
```

<a id="sym-113506"></a>

## UE::Chaos::ClothAsset::FClothCollection::GetFabricDensity

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 445 · function

```
TManagedArray<float> * UE::Chaos::ClothAsset::FClothCollection::GetFabricDensity()
```

AST · строки 445–445

```
445 Возвращает const_cast<TManagedArray<float>*>(FabricDensity)
```

<a id="sym-113507"></a>

## UE::Chaos::ClothAsset::FClothCollection::GetFabricFriction

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 446 · function

```
TManagedArray<float> * UE::Chaos::ClothAsset::FClothCollection::GetFabricFriction()
```

AST · строки 446–446

```
446 Возвращает const_cast<TManagedArray<float>*>(FabricFriction)
```

<a id="sym-113508"></a>

## UE::Chaos::ClothAsset::FClothCollection::GetFabricDamping

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 447 · function

```
TManagedArray<float> * UE::Chaos::ClothAsset::FClothCollection::GetFabricDamping()
```

AST · строки 447–447

```
447 Возвращает const_cast<TManagedArray<float>*>(FabricDamping)
```

<a id="sym-113509"></a>

## UE::Chaos::ClothAsset::FClothCollection::GetFabricPressure

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 448 · function

```
TManagedArray<float> * UE::Chaos::ClothAsset::FClothCollection::GetFabricPressure()
```

AST · строки 448–448

```
448 Возвращает const_cast<TManagedArray<float>*>(FabricPressure)
```

<a id="sym-113510"></a>

## UE::Chaos::ClothAsset::FClothCollection::GetFabricLayer

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 449 · function

```
TManagedArray<int32> * UE::Chaos::ClothAsset::FClothCollection::GetFabricLayer()
```

AST · строки 449–449

```
449 Возвращает const_cast<TManagedArray<int32>*>(FabricLayer)
```

<a id="sym-113511"></a>

## UE::Chaos::ClothAsset::FClothCollection::GetFabricCollisionThickness

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 450 · function

```
TManagedArray<float> * UE::Chaos::ClothAsset::FClothCollection::GetFabricCollisionThickness()
```

AST · строки 450–450

```
450 Возвращает const_cast<TManagedArray<float>*>(FabricCollisionThickness)
```

<a id="sym-113512"></a>

## UE::Chaos::ClothAsset::FClothCollection::GetSeamStitchStart

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 453 · function

```
TManagedArray<int32> * UE::Chaos::ClothAsset::FClothCollection::GetSeamStitchStart()
```

AST · строки 453–453

```
453 Возвращает const_cast<TManagedArray<int32>*>(SeamStitchStart)
```

<a id="sym-113513"></a>

## UE::Chaos::ClothAsset::FClothCollection::GetSeamStitchEnd

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 454 · function

```
TManagedArray<int32> * UE::Chaos::ClothAsset::FClothCollection::GetSeamStitchEnd()
```

AST · строки 454–454

```
454 Возвращает const_cast<TManagedArray<int32>*>(SeamStitchEnd)
```

<a id="sym-113514"></a>

## UE::Chaos::ClothAsset::FClothCollection::GetSeamStitch2DEndIndices

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 457 · function

```
TManagedArray<FIntVector2> * UE::Chaos::ClothAsset::FClothCollection::GetSeamStitch2DEndIndices()
```

AST · строки 457–457

```
457 Возвращает const_cast<TManagedArray<FIntVector2>*>(SeamStitch2DEndIndices)
```

<a id="sym-113515"></a>

## UE::Chaos::ClothAsset::FClothCollection::GetSeamStitch3DIndex

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 458 · function

```
TManagedArray<int32> * UE::Chaos::ClothAsset::FClothCollection::GetSeamStitch3DIndex()
```

AST · строки 458–458

```
458 Возвращает const_cast<TManagedArray<int32>*>(SeamStitch3DIndex)
```

<a id="sym-113516"></a>

## UE::Chaos::ClothAsset::FClothCollection::GetSimVertices2DStart

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 461 · function

```
TManagedArray<int32> * UE::Chaos::ClothAsset::FClothCollection::GetSimVertices2DStart()
```

AST · строки 461–461

```
461 Возвращает const_cast<TManagedArray<int32>*>(SimVertices2DStart)
```

<a id="sym-113517"></a>

## UE::Chaos::ClothAsset::FClothCollection::GetSimVertices2DEnd

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 462 · function

```
TManagedArray<int32> * UE::Chaos::ClothAsset::FClothCollection::GetSimVertices2DEnd()
```

AST · строки 462–462

```
462 Возвращает const_cast<TManagedArray<int32>*>(SimVertices2DEnd)
```

<a id="sym-113518"></a>

## UE::Chaos::ClothAsset::FClothCollection::GetSimFacesStart

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 463 · function

```
TManagedArray<int32> * UE::Chaos::ClothAsset::FClothCollection::GetSimFacesStart()
```

AST · строки 463–463

```
463 Возвращает const_cast<TManagedArray<int32>*>(SimFacesStart)
```

<a id="sym-113519"></a>

## UE::Chaos::ClothAsset::FClothCollection::GetSimFacesEnd

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 464 · function

```
TManagedArray<int32> * UE::Chaos::ClothAsset::FClothCollection::GetSimFacesEnd()
```

AST · строки 464–464

```
464 Возвращает const_cast<TManagedArray<int32>*>(SimFacesEnd)
```

<a id="sym-113520"></a>

## UE::Chaos::ClothAsset::FClothCollection::GetSimPatternFabric

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 465 · function

```
TManagedArray<int32> * UE::Chaos::ClothAsset::FClothCollection::GetSimPatternFabric()
```

AST · строки 465–465

```
465 Возвращает const_cast<TManagedArray<int32>*>(SimPatternFabric)
```

<a id="sym-113521"></a>

## UE::Chaos::ClothAsset::FClothCollection::GetRenderVerticesStart

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 468 · function

```
TManagedArray<int32> * UE::Chaos::ClothAsset::FClothCollection::GetRenderVerticesStart()
```

AST · строки 468–468

```
468 Возвращает const_cast<TManagedArray<int32>*>(RenderVerticesStart)
```

<a id="sym-113522"></a>

## UE::Chaos::ClothAsset::FClothCollection::GetRenderVerticesEnd

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 469 · function

```
TManagedArray<int32> * UE::Chaos::ClothAsset::FClothCollection::GetRenderVerticesEnd()
```

AST · строки 469–469

```
469 Возвращает const_cast<TManagedArray<int32>*>(RenderVerticesEnd)
```

<a id="sym-113523"></a>

## UE::Chaos::ClothAsset::FClothCollection::GetRenderFacesStart

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 470 · function

```
TManagedArray<int32> * UE::Chaos::ClothAsset::FClothCollection::GetRenderFacesStart()
```

AST · строки 470–470

```
470 Возвращает const_cast<TManagedArray<int32>*>(RenderFacesStart)
```

<a id="sym-113524"></a>

## UE::Chaos::ClothAsset::FClothCollection::GetRenderFacesEnd

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 471 · function

```
TManagedArray<int32> * UE::Chaos::ClothAsset::FClothCollection::GetRenderFacesEnd()
```

AST · строки 471–471

```
471 Возвращает const_cast<TManagedArray<int32>*>(RenderFacesEnd)
```

<a id="sym-113525"></a>

## UE::Chaos::ClothAsset::FClothCollection::GetRenderDeformerNumInfluences

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 472 · function

```
TManagedArray<int32> * UE::Chaos::ClothAsset::FClothCollection::GetRenderDeformerNumInfluences()
```

AST · строки 472–472

```
472 Возвращает const_cast<TManagedArray<int32>*>(RenderDeformerNumInfluences)
```

<a id="sym-113526"></a>

## UE::Chaos::ClothAsset::FClothCollection::GetRenderMaterialSoftObjectPathName

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 473 · function

```
TManagedArray<FSoftObjectPath> * UE::Chaos::ClothAsset::FClothCollection::GetRenderMaterialSoftObjectPathName()
```

AST · строки 473–473

```
473 Возвращает const_cast<TManagedArray<FSoftObjectPath>*>(RenderMaterialSoftObjectPathName)
```

<a id="sym-113527"></a>

## UE::Chaos::ClothAsset::FClothCollection::GetRenderMaterialPathName

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 475 · function

```
TManagedArray<FString> * UE::Chaos::ClothAsset::FClothCollection::GetRenderMaterialPathName()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 475–475

```
475 Возвращает nullptr
```

<a id="sym-113528"></a>

## UE::Chaos::ClothAsset::FClothCollection::GetSimIndices2D

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 478 · function

```
TManagedArray<FIntVector3> * UE::Chaos::ClothAsset::FClothCollection::GetSimIndices2D()
```

AST · строки 478–478

```
478 Возвращает const_cast<TManagedArray<FIntVector3>*>(SimIndices2D)
```

<a id="sym-113529"></a>

## UE::Chaos::ClothAsset::FClothCollection::GetSimIndices3D

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 479 · function

```
TManagedArray<FIntVector3> * UE::Chaos::ClothAsset::FClothCollection::GetSimIndices3D()
```

AST · строки 479–479

```
479 Возвращает const_cast<TManagedArray<FIntVector3>*>(SimIndices3D)
```

<a id="sym-113530"></a>

## UE::Chaos::ClothAsset::FClothCollection::GetSimPosition2D

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 482 · function

```
TManagedArray<FVector2f> * UE::Chaos::ClothAsset::FClothCollection::GetSimPosition2D()
```

AST · строки 482–482

```
482 Возвращает const_cast<TManagedArray<FVector2f>*>(SimPosition2D)
```

<a id="sym-113531"></a>

## UE::Chaos::ClothAsset::FClothCollection::GetSimVertex3DLookup

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 483 · function

```
TManagedArray<int32> * UE::Chaos::ClothAsset::FClothCollection::GetSimVertex3DLookup()
```

AST · строки 483–483

```
483 Возвращает const_cast<TManagedArray<int32>*>(SimVertex3DLookup)
```

<a id="sym-113532"></a>

## UE::Chaos::ClothAsset::FClothCollection::GetSimImportVertexID

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 484 · function

```
TManagedArray<int32> * UE::Chaos::ClothAsset::FClothCollection::GetSimImportVertexID()
```

AST · строки 484–484

```
484 Возвращает const_cast<TManagedArray<int32>*>(SimImportVertexID)
```

<a id="sym-113533"></a>

## UE::Chaos::ClothAsset::FClothCollection::GetSimPosition3D

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 487 · function

```
TManagedArray<FVector3f> * UE::Chaos::ClothAsset::FClothCollection::GetSimPosition3D()
```

AST · строки 487–487

```
487 Возвращает const_cast<TManagedArray<FVector3f>*>(SimPosition3D)
```

<a id="sym-113534"></a>

## UE::Chaos::ClothAsset::FClothCollection::GetPreResizedSimPosition3D

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 488 · function

```
TManagedArray<FVector3f> * UE::Chaos::ClothAsset::FClothCollection::GetPreResizedSimPosition3D()
```

AST · строки 488–488

```
488 Возвращает const_cast<TManagedArray<FVector3f>*>(PreResizedSimPosition3D)
```

<a id="sym-113535"></a>

## UE::Chaos::ClothAsset::FClothCollection::GetSimNormal

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 489 · function

```
TManagedArray<FVector3f> * UE::Chaos::ClothAsset::FClothCollection::GetSimNormal()
```

AST · строки 489–489

```
489 Возвращает const_cast<TManagedArray<FVector3f>*>(SimNormal)
```

<a id="sym-113536"></a>

## UE::Chaos::ClothAsset::FClothCollection::GetSimBoneIndices

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 490 · function

```
TManagedArray<TArray<int32>> * UE::Chaos::ClothAsset::FClothCollection::GetSimBoneIndices()
```

AST · строки 490–490

```
490 Возвращает const_cast<TManagedArray<TArray<int32>>*>(SimBoneIndices)
```

<a id="sym-113537"></a>

## UE::Chaos::ClothAsset::FClothCollection::GetSimBoneWeights

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 491 · function

```
TManagedArray<TArray<float>> * UE::Chaos::ClothAsset::FClothCollection::GetSimBoneWeights()
```

AST · строки 491–491

```
491 Возвращает const_cast<TManagedArray<TArray<float>>*>(SimBoneWeights)
```

<a id="sym-113538"></a>

## UE::Chaos::ClothAsset::FClothCollection::GetTetherKinematicIndex

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 492 · function

```
TManagedArray<TArray<int32>> * UE::Chaos::ClothAsset::FClothCollection::GetTetherKinematicIndex()
```

AST · строки 492–492

```
492 Возвращает const_cast<TManagedArray<TArray<int32>>*>(TetherKinematicIndex)
```

<a id="sym-113539"></a>

## UE::Chaos::ClothAsset::FClothCollection::GetTetherReferenceLength

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 493 · function

```
TManagedArray<TArray<float>> * UE::Chaos::ClothAsset::FClothCollection::GetTetherReferenceLength()
```

AST · строки 493–493

```
493 Возвращает const_cast<TManagedArray<TArray<float>>*>(TetherReferenceLength)
```

<a id="sym-113540"></a>

## UE::Chaos::ClothAsset::FClothCollection::GetSimVertex2DLookup

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 494 · function

```
TManagedArray<TArray<int32>> * UE::Chaos::ClothAsset::FClothCollection::GetSimVertex2DLookup()
```

AST · строки 494–494

```
494 Возвращает const_cast<TManagedArray<TArray<int32>>*>(SimVertex2DLookup)
```

<a id="sym-113541"></a>

## UE::Chaos::ClothAsset::FClothCollection::GetSeamStitchLookup

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 495 · function

```
TManagedArray<TArray<int32>> * UE::Chaos::ClothAsset::FClothCollection::GetSeamStitchLookup()
```

AST · строки 495–495

```
495 Возвращает const_cast<TManagedArray<TArray<int32>>*>(SeamStitchLookup)
```

<a id="sym-113542"></a>

## UE::Chaos::ClothAsset::FClothCollection::GetSimCustomResizingBlend

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 496 · function

```
TManagedArray<float> * UE::Chaos::ClothAsset::FClothCollection::GetSimCustomResizingBlend()
```

AST · строки 496–496

```
496 Возвращает const_cast<TManagedArray<float>*>(SimCustomResizingBlend)
```

<a id="sym-113543"></a>

## UE::Chaos::ClothAsset::FClothCollection::GetSimAccessoryMeshPosition3D

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 499 · function

```
TManagedArray<FVector3f> * UE::Chaos::ClothAsset::FClothCollection::GetSimAccessoryMeshPosition3D(const FName & AttributeName)
```

AST · строки 499–499

```
499 Возвращает const_cast<TManagedArray<FVector3f>*>(((FConstClothCollection*)this)->GetSimAccessoryMeshPosition3D(AttributeName))
```

<a id="sym-113544"></a>

## UE::Chaos::ClothAsset::FClothCollection::GetSimAccessoryMeshNormal

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 500 · function

```
TManagedArray<FVector3f> * UE::Chaos::ClothAsset::FClothCollection::GetSimAccessoryMeshNormal(const FName & AttributeName) const
```

AST · строки 500–500

```
500 Возвращает const_cast<TManagedArray<FVector3f>*>(((FConstClothCollection*)this)->GetSimAccessoryMeshNormal(AttributeName))
```

<a id="sym-113545"></a>

## UE::Chaos::ClothAsset::FClothCollection::GetSimAccessoryMeshBoneIndices

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 501 · function

```
TManagedArray<TArray<int32>> * UE::Chaos::ClothAsset::FClothCollection::GetSimAccessoryMeshBoneIndices(const FName & AttributeName) const
```

AST · строки 501–501

```
501 Возвращает const_cast<TManagedArray<TArray<int32>>*>(((FConstClothCollection*)this)->GetSimAccessoryMeshBoneIndices(AttributeName))
```

<a id="sym-113546"></a>

## UE::Chaos::ClothAsset::FClothCollection::GetSimAccessoryMeshBoneWeights

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 502 · function

```
TManagedArray<TArray<float>> * UE::Chaos::ClothAsset::FClothCollection::GetSimAccessoryMeshBoneWeights(const FName & AttributeName) const
```

AST · строки 502–502

```
502 Возвращает const_cast<TManagedArray<TArray<float>>*>(((FConstClothCollection*)this)->GetSimAccessoryMeshBoneWeights(AttributeName))
```

<a id="sym-113547"></a>

## UE::Chaos::ClothAsset::FClothCollection::AddSimAccessoryMeshPosition3D

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 506 · prototype

```
FName UE::Chaos::ClothAsset::FClothCollection::AddSimAccessoryMeshPosition3D()
```

[Разбор связанной реализации](symbols-0114.md#sym-113354)

Комментарий исходника

```
Add accessory mesh attribute and return resulting attribute's name. Note: these currently do a linear search through existing attributes to generate a unique name.
This does not record the new attribute in the associated SimAccessoryMesh group Attribute
```

<a id="sym-113548"></a>

## UE::Chaos::ClothAsset::FClothCollection::AddSimAccessoryMeshNormal

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 507 · prototype

```
FName UE::Chaos::ClothAsset::FClothCollection::AddSimAccessoryMeshNormal()
```

[Разбор связанной реализации](symbols-0114.md#sym-113355)

<a id="sym-113549"></a>

## UE::Chaos::ClothAsset::FClothCollection::AddSimAccessoryMeshBoneIndices

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 508 · prototype

```
FName UE::Chaos::ClothAsset::FClothCollection::AddSimAccessoryMeshBoneIndices()
```

[Разбор связанной реализации](symbols-0114.md#sym-113356)

<a id="sym-113550"></a>

## UE::Chaos::ClothAsset::FClothCollection::AddSimAccessoryMeshBoneWeights

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 509 · prototype

```
FName UE::Chaos::ClothAsset::FClothCollection::AddSimAccessoryMeshBoneWeights()
```

[Разбор связанной реализации](symbols-0114.md#sym-113357)

<a id="sym-113551"></a>

## UE::Chaos::ClothAsset::FClothCollection::RemoveSimAccessoryMeshPosition3D

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 512 · prototype

```
void UE::Chaos::ClothAsset::FClothCollection::RemoveSimAccessoryMeshPosition3D(const FName & AttributeName)
```

[Разбор связанной реализации](symbols-0114.md#sym-113358)

Комментарий исходника

```
Remove accessory mesh attribute by name.
This does not reset the attribute in the associated SimAccessoryMesh group Attribute
```

<a id="sym-113552"></a>

## UE::Chaos::ClothAsset::FClothCollection::RemoveSimAccessoryMeshNormal

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 513 · prototype

```
void UE::Chaos::ClothAsset::FClothCollection::RemoveSimAccessoryMeshNormal(const FName & AttributeName)
```

[Разбор связанной реализации](symbols-0114.md#sym-113359)

<a id="sym-113553"></a>

## UE::Chaos::ClothAsset::FClothCollection::RemoveSimAccessoryMeshBoneIndices

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 514 · prototype

```
void UE::Chaos::ClothAsset::FClothCollection::RemoveSimAccessoryMeshBoneIndices(const FName & AttributeName)
```

[Разбор связанной реализации](symbols-0114.md#sym-113360)

<a id="sym-113554"></a>

## UE::Chaos::ClothAsset::FClothCollection::RemoveSimAccessoryMeshBoneWeights

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 515 · prototype

```
void UE::Chaos::ClothAsset::FClothCollection::RemoveSimAccessoryMeshBoneWeights(const FName & AttributeName)
```

[Разбор связанной реализации](symbols-0114.md#sym-113361)

<a id="sym-113555"></a>

## UE::Chaos::ClothAsset::FClothCollection::GetSimMorphTargetName

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 518 · function

```
TManagedArray<FString> * UE::Chaos::ClothAsset::FClothCollection::GetSimMorphTargetName()
```

AST · строки 518–518

```
518 Возвращает const_cast<TManagedArray<FString>*>(SimMorphTargetName)
```

<a id="sym-113556"></a>

## UE::Chaos::ClothAsset::FClothCollection::GetSimMorphTargetVerticesStart

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 519 · function

```
TManagedArray<int32> * UE::Chaos::ClothAsset::FClothCollection::GetSimMorphTargetVerticesStart()
```

AST · строки 519–519

```
519 Возвращает const_cast<TManagedArray<int32>*>(SimMorphTargetVerticesStart)
```

<a id="sym-113557"></a>

## UE::Chaos::ClothAsset::FClothCollection::GetSimMorphTargetVerticesEnd

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 520 · function

```
TManagedArray<int32> * UE::Chaos::ClothAsset::FClothCollection::GetSimMorphTargetVerticesEnd()
```

AST · строки 520–520

```
520 Возвращает const_cast<TManagedArray<int32>*>(SimMorphTargetVerticesEnd)
```

<a id="sym-113558"></a>

## UE::Chaos::ClothAsset::FClothCollection::GetSimMorphTargetPositionDelta

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 523 · function

```
TManagedArray<FVector3f> * UE::Chaos::ClothAsset::FClothCollection::GetSimMorphTargetPositionDelta()
```

AST · строки 523–523

```
523 Возвращает const_cast<TManagedArray<FVector3f>*>(SimMorphTargetPositionDelta)
```

<a id="sym-113559"></a>

## UE::Chaos::ClothAsset::FClothCollection::GetSimMorphTargetTangentZDelta

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 524 · function

```
TManagedArray<FVector3f> * UE::Chaos::ClothAsset::FClothCollection::GetSimMorphTargetTangentZDelta()
```

AST · строки 524–524

```
524 Возвращает const_cast<TManagedArray<FVector3f>*>(SimMorphTargetTangentZDelta)
```

<a id="sym-113560"></a>

## UE::Chaos::ClothAsset::FClothCollection::GetSimMorphTargetSimVertex3DIndex

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 525 · function

```
TManagedArray<int32> * UE::Chaos::ClothAsset::FClothCollection::GetSimMorphTargetSimVertex3DIndex()
```

AST · строки 525–525

```
525 Возвращает const_cast<TManagedArray<int32>*>(SimMorphTargetSimVertex3DIndex)
```

<a id="sym-113561"></a>

## UE::Chaos::ClothAsset::FClothCollection::GetRenderIndices

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 528 · function

```
TManagedArray<FIntVector3> * UE::Chaos::ClothAsset::FClothCollection::GetRenderIndices()
```

AST · строки 528–528

```
528 Возвращает const_cast<TManagedArray<FIntVector3>*>(RenderIndices)
```

<a id="sym-113562"></a>

## UE::Chaos::ClothAsset::FClothCollection::GetRenderPosition

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 531 · function

```
TManagedArray<FVector3f> * UE::Chaos::ClothAsset::FClothCollection::GetRenderPosition()
```

AST · строки 531–531

```
531 Возвращает const_cast<TManagedArray<FVector3f>*>(RenderPosition)
```

<a id="sym-113563"></a>

## UE::Chaos::ClothAsset::FClothCollection::GetRenderNormal

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 532 · function

```
TManagedArray<FVector3f> * UE::Chaos::ClothAsset::FClothCollection::GetRenderNormal()
```

AST · строки 532–532

```
532 Возвращает const_cast<TManagedArray<FVector3f>*>(RenderNormal)
```

<a id="sym-113564"></a>

## UE::Chaos::ClothAsset::FClothCollection::GetRenderTangentU

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 533 · function

```
TManagedArray<FVector3f> * UE::Chaos::ClothAsset::FClothCollection::GetRenderTangentU()
```

AST · строки 533–533

```
533 Возвращает const_cast<TManagedArray<FVector3f>*>(RenderTangentU)
```

<a id="sym-113565"></a>

## UE::Chaos::ClothAsset::FClothCollection::GetRenderTangentV

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 534 · function

```
TManagedArray<FVector3f> * UE::Chaos::ClothAsset::FClothCollection::GetRenderTangentV()
```

AST · строки 534–534

```
534 Возвращает const_cast<TManagedArray<FVector3f>*>(RenderTangentV)
```

<a id="sym-113566"></a>

## UE::Chaos::ClothAsset::FClothCollection::GetRenderUVs

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 535 · function

```
TManagedArray<TArray<FVector2f>> * UE::Chaos::ClothAsset::FClothCollection::GetRenderUVs()
```

AST · строки 535–535

```
535 Возвращает const_cast<TManagedArray<TArray<FVector2f>>*>(RenderUVs)
```

<a id="sym-113567"></a>

## UE::Chaos::ClothAsset::FClothCollection::GetRenderColor

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 536 · function

```
TManagedArray<FLinearColor> * UE::Chaos::ClothAsset::FClothCollection::GetRenderColor()
```

AST · строки 536–536

```
536 Возвращает const_cast<TManagedArray<FLinearColor>*>(RenderColor)
```

<a id="sym-113568"></a>

## UE::Chaos::ClothAsset::FClothCollection::GetRenderBoneIndices

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 537 · function

```
TManagedArray<TArray<int32>> * UE::Chaos::ClothAsset::FClothCollection::GetRenderBoneIndices()
```

AST · строки 537–537

```
537 Возвращает const_cast<TManagedArray<TArray<int32>>*>(RenderBoneIndices)
```

<a id="sym-113569"></a>

## UE::Chaos::ClothAsset::FClothCollection::GetRenderBoneWeights

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 538 · function

```
TManagedArray<TArray<float>> * UE::Chaos::ClothAsset::FClothCollection::GetRenderBoneWeights()
```

AST · строки 538–538

```
538 Возвращает const_cast<TManagedArray<TArray<float>>*>(RenderBoneWeights)
```

<a id="sym-113570"></a>

## UE::Chaos::ClothAsset::FClothCollection::GetRenderDeformerPositionBaryCoordsAndDist

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 539 · function

```
TManagedArray<TArray<FVector4f>> * UE::Chaos::ClothAsset::FClothCollection::GetRenderDeformerPositionBaryCoordsAndDist()
```

AST · строки 539–539

```
539 Возвращает const_cast<TManagedArray<TArray<FVector4f>>*>(RenderDeformerPositionBaryCoordsAndDist)
```

<a id="sym-113571"></a>

## UE::Chaos::ClothAsset::FClothCollection::GetRenderDeformerNormalBaryCoordsAndDist

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 540 · function

```
TManagedArray<TArray<FVector4f>> * UE::Chaos::ClothAsset::FClothCollection::GetRenderDeformerNormalBaryCoordsAndDist()
```

AST · строки 540–540

```
540 Возвращает const_cast<TManagedArray<TArray<FVector4f>>*>(RenderDeformerNormalBaryCoordsAndDist)
```

<a id="sym-113572"></a>

## UE::Chaos::ClothAsset::FClothCollection::GetRenderDeformerTangentBaryCoordsAndDist

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 541 · function

```
TManagedArray<TArray<FVector4f>> * UE::Chaos::ClothAsset::FClothCollection::GetRenderDeformerTangentBaryCoordsAndDist()
```

AST · строки 541–541

```
541 Возвращает const_cast<TManagedArray<TArray<FVector4f>>*>(RenderDeformerTangentBaryCoordsAndDist)
```

<a id="sym-113573"></a>

## UE::Chaos::ClothAsset::FClothCollection::GetRenderDeformerSimIndices3D

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 542 · function

```
TManagedArray<TArray<FIntVector3>> * UE::Chaos::ClothAsset::FClothCollection::GetRenderDeformerSimIndices3D()
```

AST · строки 542–542

```
542 Возвращает const_cast<TManagedArray<TArray<FIntVector3>>*>(RenderDeformerSimIndices3D)
```

<a id="sym-113574"></a>

## UE::Chaos::ClothAsset::FClothCollection::GetRenderDeformerWeight

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 543 · function

```
TManagedArray<TArray<float>> * UE::Chaos::ClothAsset::FClothCollection::GetRenderDeformerWeight()
```

AST · строки 543–543

```
543 Возвращает const_cast<TManagedArray<TArray<float>>*>(RenderDeformerWeight)
```

<a id="sym-113575"></a>

## UE::Chaos::ClothAsset::FClothCollection::GetRenderDeformerSkinningBlend

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 544 · function

```
TManagedArray<float> * UE::Chaos::ClothAsset::FClothCollection::GetRenderDeformerSkinningBlend()
```

AST · строки 544–544

```
544 Возвращает const_cast<TManagedArray<float>*>(RenderDeformerSkinningBlend)
```

<a id="sym-113576"></a>

## UE::Chaos::ClothAsset::FClothCollection::GetRenderCustomResizingBlend

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 545 · function

```
TManagedArray<float> * UE::Chaos::ClothAsset::FClothCollection::GetRenderCustomResizingBlend()
```

AST · строки 545–545

```
545 Возвращает const_cast<TManagedArray<float>*>(RenderCustomResizingBlend)
```

<a id="sym-113577"></a>

## UE::Chaos::ClothAsset::FClothCollection::GetCustomResizingRegionSet

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 548 · function

```
TManagedArray<FString> * UE::Chaos::ClothAsset::FClothCollection::GetCustomResizingRegionSet()
```

AST · строки 548–548

```
548 Возвращает const_cast<TManagedArray<FString>*>(CustomResizingRegionSet)
```

<a id="sym-113578"></a>

## UE::Chaos::ClothAsset::FClothCollection::GetCustomResizingRegionType

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 549 · function

```
TManagedArray<int32> * UE::Chaos::ClothAsset::FClothCollection::GetCustomResizingRegionType()
```

AST · строки 549–549

```
549 Возвращает const_cast<TManagedArray<int32>*>(CustomResizingRegionType)
```

<a id="sym-113579"></a>

## UE::Chaos::ClothAsset::FClothCollection::GetSimAccessoryMeshName

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 552 · function

```
TManagedArray<FName> * UE::Chaos::ClothAsset::FClothCollection::GetSimAccessoryMeshName() const
```

AST · строки 552–552

```
552 Возвращает const_cast<TManagedArray<FName>*>(SimAccessoryMeshName)
```

<a id="sym-113580"></a>

## UE::Chaos::ClothAsset::FClothCollection::GetSimAccessoryMeshPosition3DAttribute

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 553 · function

```
TManagedArray<FName> * UE::Chaos::ClothAsset::FClothCollection::GetSimAccessoryMeshPosition3DAttribute() const
```

AST · строки 553–553

```
553 Возвращает const_cast<TManagedArray<FName>*>(SimAccessoryMeshPosition3DAttribute)
```

<a id="sym-113581"></a>

## UE::Chaos::ClothAsset::FClothCollection::GetSimAccessoryMeshNormalAttribute

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 554 · function

```
TManagedArray<FName> * UE::Chaos::ClothAsset::FClothCollection::GetSimAccessoryMeshNormalAttribute() const
```

AST · строки 554–554

```
554 Возвращает const_cast<TManagedArray<FName>*>(SimAccessoryMeshNormalAttribute)
```

<a id="sym-113582"></a>

## UE::Chaos::ClothAsset::FClothCollection::GetSimAccessoryMeshBoneIndicesAttribute

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 555 · function

```
TManagedArray<FName> * UE::Chaos::ClothAsset::FClothCollection::GetSimAccessoryMeshBoneIndicesAttribute() const
```

AST · строки 555–555

```
555 Возвращает const_cast<TManagedArray<FName>*>(SimAccessoryMeshBoneIndicesAttribute)
```

<a id="sym-113583"></a>

## UE::Chaos::ClothAsset::FClothCollection::GetSimAccessoryMeshBoneWeightsAttribute

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 556 · function

```
TManagedArray<FName> * UE::Chaos::ClothAsset::FClothCollection::GetSimAccessoryMeshBoneWeightsAttribute() const
```

AST · строки 556–556

```
556 Возвращает const_cast<TManagedArray<FName>*>(SimAccessoryMeshBoneWeightsAttribute)
```

<a id="sym-113584"></a>

## UE::Chaos::ClothAsset::FClothCollection::GetManagedArrayCollection

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 559 · function

```
TSharedRef<FManagedArrayCollection> UE::Chaos::ClothAsset::FClothCollection::GetManagedArrayCollection()
```

AST · строки 559–562

```
561 Возвращает ConstCastSharedRef<FManagedArrayCollection>(ManagedArrayCollection)
```

<a id="sym-113585"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetElements

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 566 · function

```
TConstArrayView<T> UE::Chaos::ClothAsset::FConstClothCollection::GetElements(const TManagedArray<T> * ElementArray,const TManagedArray<int32> * StartArray,const TManagedArray<int32> * EndArray,int32 ArrayIndex)
```

AST · строки 566–579

```
568 Если (StartArray && EndArray && ElementArray)
570   Объявляет — const int32 Start = (*StartArray)[ArrayIndex];
571   Объявляет — const int32 End = (*EndArray)[ArrayIndex];
572   Если (Start != INDEX_NONE && End != INDEX_NONE)
574     Возвращает TConstArrayView<T>(ElementArray->GetData() + Start, End - Start + 1)
576   Вызывает checkf(Start == End, TEXT("Only one boundary of the range is set to INDEX_NONE, when both should."))
578 Возвращает TConstArrayView<T>()
```

<a id="sym-113586"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetElements

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 582 · function

```
TArrayView<T> UE::Chaos::ClothAsset::FConstClothCollection::GetElements(TManagedArray<T> * ElementArray,const TManagedArray<int32> * StartArray,const TManagedArray<int32> * EndArray,int32 ArrayIndex)
```

AST · строки 582–595

```
584 Если (StartArray && EndArray && ElementArray)
586   Объявляет — const int32 Start = (*StartArray)[ArrayIndex];
587   Объявляет — const int32 End = (*EndArray)[ArrayIndex];
588   Если (Start != INDEX_NONE && End != INDEX_NONE)
590     Возвращает TArrayView<T>(ElementArray->GetData() + Start, End - Start + 1)
592   Вызывает checkf(Start == End, TEXT("Only one boundary of the range is set to INDEX_NONE, when both should."))
594 Возвращает TArrayView<T>()
```

<a id="sym-113587"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetElements

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 598 · function

```
TConstArrayView<T> UE::Chaos::ClothAsset::FConstClothCollection::GetElements(const TManagedArray<T> * ElementArray)
```

AST · строки 598–605

```
600 Если (ElementArray)
602   Возвращает TConstArrayView<T>(ElementArray->GetData(), ElementArray->Num())
604 Возвращает TConstArrayView<T>()
```

<a id="sym-113588"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetElements

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 608 · function

```
TArrayView<T> UE::Chaos::ClothAsset::FConstClothCollection::GetElements(TManagedArray<T> * ElementArray)
```

AST · строки 608–615

```
610 Если (ElementArray)
612   Возвращает TArrayView<T>(ElementArray->GetData(), ElementArray->Num())
614 Возвращает TArrayView<T>()
```

<a id="sym-113589"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetSubElements

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 618 · function

```
TConstArrayView<T> UE::Chaos::ClothAsset::FConstClothCollection::GetSubElements(const TManagedArray<T> * SubElementArray,const TManagedArray<int32> * StartArray,const TManagedArray<int32> * EndArray,const TManagedArray<int32> * StartSubArray,const TManagedArray<int32> * EndSubArray,int32 ArrayIndex)
```

AST · строки 618–638

```
626 Если (StartArray && EndArray && SubElementArray)
628   Объявляет — const TTuple<int32, int32> StartEnd = GetSubElementsStartEnd(StartArray, EndArray, StartSubArray, EndSubArray, ArrayIndex);
629   Объявляет — const int32 Start = StartEnd.Get<0>();
630   Объявляет — const int32 End = StartEnd.Get<1>();
631   Если (Start != INDEX_NONE && End != INDEX_NONE)
633     Возвращает TConstArrayView<T>(SubElementArray->GetData() + Start, End - Start + 1)
635   Вызывает checkf(Start == End, TEXT("Only one boundary of the range is set to INDEX_NONE, when both should."))
637 Возвращает TConstArrayView<T>()
```

<a id="sym-113590"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetSubElements

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 641 · function

```
TArrayView<T> UE::Chaos::ClothAsset::FConstClothCollection::GetSubElements(TManagedArray<T> * SubElementArray,const TManagedArray<int32> * StartArray,const TManagedArray<int32> * EndArray,const TManagedArray<int32> * StartSubArray,const TManagedArray<int32> * EndSubArray,int32 ArrayIndex)
```

AST · строки 641–661

```
649 Если (StartArray && EndArray && SubElementArray)
651   Объявляет — const TTuple<int32, int32> StartEnd = GetSubElementsStartEnd(StartArray, EndArray, StartSubArray, EndSubArray, ArrayIndex);
652   Объявляет — const int32 Start = StartEnd.Get<0>();
653   Объявляет — const int32 End = StartEnd.Get<1>();
654   Если (Start != INDEX_NONE && End != INDEX_NONE)
656     Возвращает TArrayView<T>(SubElementArray->GetData() + Start, End - Start + 1)
658   Вызывает checkf(Start == End, TEXT("Only one boundary of the range is set to INDEX_NONE, when both should."))
660 Возвращает TArrayView<T>()
```

<a id="sym-113591"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::CopyArrayViewData

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 664 · function

```
void UE::Chaos::ClothAsset::FConstClothCollection::CopyArrayViewData(const TArrayView<T> & To,const TConstArrayView<T> & From)
```

AST · строки 664–671

```
666 Вызывает check(To.Num() == From.Num())
667 Цикл — for (int32 Index = 0; Index < To.Num(); ++Index)
669   Записывает в To[Index] значение From[Index]
```

<a id="sym-113592"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::CopyArrayViewDataAndApplyOffset

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 674 · function

```
void UE::Chaos::ClothAsset::FConstClothCollection::CopyArrayViewDataAndApplyOffset(const TArrayView<T> & To,const TConstArrayView<T> & From,const T Offset)
```

AST · строки 674–681

```
676 Вызывает check(To.Num() == From.Num())
677 Цикл — for (int32 Index = 0; Index < To.Num(); ++Index)
679   Записывает в To[Index] значение From[Index] + Offset
```

<a id="sym-113593"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::CopyArrayViewDataAndApplyOffset

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 684 · function

```
void UE::Chaos::ClothAsset::FConstClothCollection::CopyArrayViewDataAndApplyOffset(const TArrayView<TArray<T>> & To,const TConstArrayView<TArray<T>> & From,const T Offset)
```

AST · строки 684–695

```
686 Вызывает check(To.Num() == From.Num())
687 Цикл — for (int32 Index = 0; Index < To.Num(); ++Index)
689   Записывает в To[Index] значение From[Index]
690   Перебор — for (T& Value : To[Index])
692     Обновляет Value операцией += с Offset
```

<a id="sym-113594"></a>

## UE::Chaos::ClothAsset::FConstClothCollection::GetElementsTypeHash

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothCollection.h, строка 698 · function

```
uint32 UE::Chaos::ClothAsset::FConstClothCollection::GetElementsTypeHash(const TManagedArray<T> * ElementArray)
```

AST · строки 698–705

```
700 Если (ElementArray)
702   Возвращает GetTypeHash(*ElementArray)
704 Возвращает GetTypeHash(ElementArray)
```

<a id="sym-113595"></a>

## UE::Chaos::ClothAsset::Private::SimMeshBuilder::IntersectCircles

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothGeometryTools.cpp, строка 45 · function

```
EIntersectCirclesResult UE::Chaos::ClothAsset::Private::SimMeshBuilder::IntersectCircles(const FVector2f & C0,float R0,const FVector2f & C1,float R1,FVector2f & OutI0,FVector2f & OutI1)
```

AST · строки 45–82

```
47 Объявляет — const FVector2f C0C1 = C0 - C1;
48 Объявляет — const float D = C0C1.Length();
49 Если (D < SMALL_NUMBER)
51   Возвращает EIntersectCirclesResult::Coincident
53 Иначе
53   Если (D > R0 + R1)
55     Возвращает EIntersectCirclesResult::Separate
57   Иначе
57     Если (D < FMath::Abs(R0 - R1))
59       Возвращает EIntersectCirclesResult::Contained
61 Объявляет — const float SquareR0 = R0 * R0;
62 Объявляет — const float SquareR1 = R1 * R1;
63 Объявляет — const float SquareD = D * D;
64 Объявляет — const float A = (SquareD - SquareR1 + SquareR0) / (2.f * D);
66 Записывает в OutI0 значение OutI1 = C0 + A * (C1 - C0) / D
68 Если (FMath::Abs(A - R0) < SMALL_NUMBER)
70   Возвращает EIntersectCirclesResult::SingleIntersect
73 Объявляет — const float SquareA = A * A;
74 Объявляет — const float H = FMath::Sqrt(SquareR0 - SquareA);
76 Объявляет — const FVector2f N(C0C1.Y, -C0C1.X);
78 Обновляет OutI0 операцией += с N * H / D
79 Обновляет OutI1 операцией -= с N * H / D
81 Возвращает EIntersectCirclesResult::DoubleIntersect
```

<a id="sym-113596"></a>

## UE::Chaos::ClothAsset::Private::SimMeshBuilder::MakeSortedIntVector2

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothGeometryTools.cpp, строка 84 · function

```
FIntVector2 UE::Chaos::ClothAsset::Private::SimMeshBuilder::MakeSortedIntVector2(int32 Index0,int32 Index1)
```

AST · строки 84–87

```
86 Возвращает Index0 < Index1 ? FIntVector2(Index0, Index1) : FIntVector2(Index1, Index0)
```

<a id="sym-113597"></a>

## UE::Chaos::ClothAsset::Private::SimMeshBuilder::UnwrapDynamicMesh

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothGeometryTools.cpp, строка 89 · function

```
void UE::Chaos::ClothAsset::Private::SimMeshBuilder::UnwrapDynamicMesh(const UE::Geometry::FDynamicMesh3 & DynamicMesh,bool bImportNormals,TArray<FIsland> & OutIslands)
```

AST · строки 89–287

```
91 Объявляет — using namespace UE::Geometry;
92 Объявляет — const UE::Geometry::FDynamicMeshAttributeSet* const AttributeSet = DynamicMesh.Attributes();
93 Объявляет — const UE::Geometry::FDynamicMeshNormalOverlay* const NormalOverlay = bImportNormals && AttributeSet ? AttributeSet->PrimaryNormals() : nullptr;
95 Вызывает OutIslands.Reset()
96 Объявляет — constexpr float SquaredWeldingDistance = FMath::Square(0.01f);
99 Объявляет — const int32 NumTriangles = DynamicMesh.TriangleCount();
100 Объявляет — TSet<int32> VisitedTriangles;
101 Вызывает VisitedTriangles.Reserve(NumTriangles)
104 Перебор — for (int32 SeedTriangle : DynamicMesh.TriangleIndicesItr())
106   Если (VisitedTriangles.Contains(SeedTriangle))
108     Переходит к следующей итерации — continue;
110   Объявляет — const FIndex3i TriangleIndices = DynamicMesh.GetTriangle(SeedTriangle);
111   Объявляет — const FIndex3i TriangleNormalElements = NormalOverlay ? NormalOverlay->GetTriangle(SeedTriangle) : FIndex3i::Invalid();
113   Объявляет — const int32 SeedIndex0 = TriangleIndices[0];
114   Объявляет — const int32 SeedIndex1 = TriangleIndices[1];
116   Объявляет — const FVector3f Position0(DynamicMesh.GetVertex(SeedIndex0));
117   Объявляет — const FVector3f Position1(DynamicMesh.GetVertex(SeedIndex1));
118   Объявляет — const float Position01DistSq = FVector3f::DistSquared(Position0, Position1);
120   Если (Position01DistSq <= SquaredWeldingDistance)
122     Переходит к следующей итерации — continue;
126   Объявляет — FIsland& Island = OutIslands.AddDefaulted_GetRef();
128   Вызывает Island.Positions3D.Add(Position0)
129   Вызывает Island.Positions3D.Add(Position1)
130   Если (NormalOverlay)
132     Вызывает Island.Normals.Add(NormalOverlay->GetElement(TriangleNormalElements[0]))
133     Вызывает Island.Normals.Add(NormalOverlay->GetElement(TriangleNormalElements[1]))
135   Вызывает Island.PositionToSourceIndex.Add(SeedIndex0)
136   Вызывает Island.PositionToSourceIndex.Add(SeedIndex1)
138   Объявляет — const int32 SeedIndex2D0 = Island.Positions2D.Add(FVector2f::ZeroVector);
139   Объявляет — const int32 SeedIndex2D1 = Island.Positions2D.Add(FVector2f(FMath::Sqrt(Position01DistSq), 0.f));
141   Объявляет — struct FVisitor { int32 Triangle; FIndex2i OldEdge; FIndex2i NewEdge; FIndex2i NormalIndices; int32 CrossEdgePoint; // Keep the opposite point to orientate degenerate cases } Visitor = { SeedTriangle, FIndex2i(SeedIndex0, SeedIndex1), FIndex2i(SeedIndex2D0, SeedIndex2D1), FIndex2i(TriangleNormalElements[0], TriangleNormalElements[1]), INDEX_NONE };
157   Вызывает VisitedTriangles.Add(SeedTriangle)
159   Объявляет — TQueue<FVisitor> Visitors;
160   Тело цикла — do
162     Объявляет — const int32 Triangle = Visitor.Triangle;
163     Объявляет — const int32 CrossEdgePoint = Visitor.CrossEdgePoint;
164     Объявляет — const int32 OldIndex0 = Visitor.OldEdge.A;
165     Объявляет — const int32 OldIndex1 = Visitor.OldEdge.B;
166     Объявляет — const int32 NewIndex0 = Visitor.NewEdge.A;
167     Объявляет — const int32 NewIndex1 = Visitor.NewEdge.B;
168     Объявляет — const int32 NormalIndex0 = Visitor.NormalIndices.A;
169     Объявляет — const int32 NormalIndex1 = Visitor.NormalIndices.B;
173     Объявляет — const int32 OldIndex2 = IndexUtil::FindTriOtherVtxUnsafe(OldIndex0, OldIndex1, DynamicMesh.GetTriangle(Triangle));
174     Объявляет — const int32 NormalIndex2 = NormalOverlay ? IndexUtil::FindTriOtherVtxUnsafe(NormalIndex0, NormalIndex1, NormalOverlay->GetTriangle(Triangle)) : INDEX_NONE;
177     Объявляет — const FVector3f P0(DynamicMesh.GetVertexRef(OldIndex0));
178     Объявляет — const FVector3f P1(DynamicMesh.GetVertexRef(OldIndex1));
179     Объявляет — const FVector3f P2(DynamicMesh.GetVertexRef(OldIndex2));
181     Объявляет — const float R0 = FVector3f::Dist(P0, P2);
182     Объявляет — const float R1 = FVector3f::Dist(P1, P2);
183     Объявляет — const FVector2f& C0 = Island.Positions2D[NewIndex0];
184     Объявляет — const FVector2f& C1 = Island.Positions2D[NewIndex1];
186     Объявляет — FVector2f I0, I1;
187     Объявляет — const EIntersectCirclesResult IntersectCirclesResult = IntersectCircles(C0, R0, C1, R1, I0, I1);
189     Объявляет — FVector2f C2;
190     Выбор ветви — switch (IntersectCirclesResult)
192       Ветка EIntersectCirclesResult::SingleIntersect
193         Записывает в C2 значение I0
194         Выходит из ближайшего цикла или switch — break;
195       Ветка EIntersectCirclesResult::DoubleIntersect
196         Записывает в C2 значение (FVector2f::CrossProduct(C0 - C1, C0 - I0) > 0) ? I0 : I1
197         Выходит из ближайшего цикла или switch — break;
198       Ветка EIntersectCirclesResult::Coincident
199         Вызывает check(CrossEdgePoint != INDEX_NONE)
200         Записывает в C2 значение C0 - (Island.Positions2D[CrossEdgePoint] - C0).GetSafeNormal() * R0
201         Выходит из ближайшего цикла или switch — break;
202       Ветка EIntersectCirclesResult::Separate
202         Операция — [[fallthrough]];
203       Ветка EIntersectCirclesResult::Contained
204         Записывает в C2 значение C0 - (C1 - C0).GetSafeNormal() * R0
205         Выходит из ближайшего цикла или switch — break;
209     Объявляет — int32 NewIndex2 = INDEX_NONE;
210     Цикл — for (int32 UsedIndex = 0; UsedIndex < Island.Positions2D.Num(); ++UsedIndex)
212       Если (Island.PositionToSourceIndex[UsedIndex] == OldIndex2 && FVector2f::DistSquared(Island.Positions2D[UsedIndex], C2) <= SquaredWeldingDistance)
215         Записывает в NewIndex2 значение UsedIndex
216         Выходит из ближайшего цикла или switch — break;
220     Если (NewIndex2 == INDEX_NONE)
222       Записывает в NewIndex2 значение Island.Positions2D.Add(C2)
223       Вызывает Island.Positions3D.Add(P2)
224       Если (NormalOverlay)
226         Вызывает Island.Normals.Add(NormalOverlay->GetElement(NormalIndex2))
228       Вызывает Island.PositionToSourceIndex.Add(OldIndex2)
232     Если (NewIndex0 != NewIndex1 && NewIndex1 != NewIndex2 && NewIndex2 != NewIndex0)
234       Вызывает Island.Indices.Add(NewIndex0)
235       Вызывает Island.Indices.Add(NewIndex1)
236       Вызывает Island.Indices.Add(NewIndex2)
240     Объявляет — const FIndex2i OldEdgeList[3] = { FIndex2i(OldIndex1, OldIndex0), // Reversed as to keep the correct winding order FIndex2i(OldIndex2, OldIndex1), FIndex2i(OldIndex0, OldIndex2) };
246     Объявляет — const FIndex3i NewEdgeList[3] = { FIndex3i(NewIndex1, NewIndex0, NewIndex2), // Adds opposite point index FIndex3i(NewIndex2, NewIndex1, NewIndex0), FIndex3i(NewIndex0, NewIndex2, NewIndex1) };
252     Объявляет — const FIndex2i NormalEdgeList[3] = { FIndex2i(NormalIndex1, NormalIndex0), FIndex2i(NormalIndex2, NormalIndex1), FIndex2i(NormalIndex0, NormalIndex2) };
258     Цикл — for (int32 Edge = 0; Edge < 3; ++Edge)
260       Объявляет — const int32 EdgeIndex0 = OldEdgeList[Edge].A;
261       Объявляет — const int32 EdgeIndex1 = OldEdgeList[Edge].B;
263       Объявляет — const FIndex2i EdgeT = DynamicMesh.GetEdgeT(DynamicMesh.FindEdgeFromTri(EdgeIndex0, EdgeIndex1, Triangle));
264       Объявляет — const int32 NeighborTriangle = EdgeT.OtherElement(Triangle);
265       Если (NeighborTriangle != IndexConstants::InvalidID)
267         Если (!VisitedTriangles.Contains(NeighborTriangle))
270           Вызывает VisitedTriangles.Add(NeighborTriangle)
273           Вызывает Visitors.Enqueue(FVisitor { NeighborTriangle, OldEdgeList[Edge], FIndex2i(NewEdgeList[Edge].A, NewEdgeList[Edge].B), NormalEdgeList[Edge], NewEdgeList[Edge].C, // Pass the cross edge 2D opposite point to help define orientation of any degenerated triangles })
160   Условие продолжения — (Visitors.Dequeue(Visitor))
```

<a id="sym-113598"></a>

## UE::Chaos::ClothAsset::Private::SimMeshBuilder::BuildIslandsFromDynamicMeshUVs

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothGeometryTools.cpp, строка 289 · function

```
void UE::Chaos::ClothAsset::Private::SimMeshBuilder::BuildIslandsFromDynamicMeshUVs(const UE::Geometry::FDynamicMeshUVOverlay & UVOverlay,const FVector2f & UVScale,bool bImportNormals,TArray<FIsland> & OutIslands)
```

AST · строки 289–379

```
291 Объявляет — using namespace UE::Geometry;
293 Объявляет — const FDynamicMesh3* const DynamicMesh = UVOverlay.GetParentMesh();
294 Вызывает check(DynamicMesh)
295 Объявляет — const UE::Geometry::FDynamicMeshAttributeSet* const AttributeSet = DynamicMesh->Attributes();
296 Объявляет — const UE::Geometry::FDynamicMeshNormalOverlay* const NormalOverlay = bImportNormals && AttributeSet ? AttributeSet->PrimaryNormals() : nullptr;
298 Вызывает OutIslands.Reset()
301 Объявляет — const int32 NumTriangles = DynamicMesh->TriangleCount();
302 Объявляет — TSet<int32> VisitedTriangles;
303 Вызывает VisitedTriangles.Reserve(NumTriangles)
306 Объявляет — TArray<int32> SourceElementIndexToNewIndex;
308 Перебор — for (int32 SeedTriangle : DynamicMesh->TriangleIndicesItr())
310   Если (VisitedTriangles.Contains(SeedTriangle))
312     Переходит к следующей итерации — continue;
316   Объявляет — FIsland& Island = OutIslands.AddDefaulted_GetRef();
317   Вызывает SourceElementIndexToNewIndex.Init(INDEX_NONE, UVOverlay.MaxElementID())
319   Объявляет — struct FVisitor { int32 Triangle; } Visitor = { SeedTriangle };
327   Вызывает VisitedTriangles.Add(SeedTriangle)
329   Объявляет — TQueue<FVisitor> Visitors;
330   Тело цикла — do
332     Объявляет — const int32 Triangle = Visitor.Triangle;
333     Объявляет — const FIndex3i TriangleIndices = DynamicMesh->GetTriangle(Triangle);
334     Объявляет — const FIndex3i TriangleUVElements = UVOverlay.GetTriangle(Triangle);
335     Объявляет — const FIndex3i TriangleNormalElements = NormalOverlay ? NormalOverlay->GetTriangle(Triangle) : FIndex3i::Invalid();
337     Объявляет — auto GetOrAddNewIndex = [&UVOverlay, &Island, &SourceElementIndexToNewIndex, &DynamicMesh, &UVScale, NormalOverlay](int32 ElementId, int32 VertexId, int32 NormalId) { int32& NewIndex = SourceElementIndexToNewIndex[ElementId]; if (NewIndex == INDEX_NONE) { NewIndex = Island.Positions3D.Add(FVector3f(DynamicMesh->GetVertexRef(VertexId))); Island.Positions2D.Add((FVector2f(1.f) - UVOverlay.GetElement(ElementId)) * UVScale); // The static mesh import uses 1 - UV for some reason if (NormalOverlay) { Island.Normals.Add(NormalOverlay->GetElement(NormalId)); } Island.PositionToSourceIndex.Add(VertexId); } return NewIndex; };
353     Объявляет — const int32 NewIndex0 = GetOrAddNewIndex(TriangleUVElements[0], TriangleIndices[0], TriangleNormalElements[0]);
354     Объявляет — const int32 NewIndex1 = GetOrAddNewIndex(TriangleUVElements[1], TriangleIndices[1], TriangleNormalElements[1]);
355     Объявляет — const int32 NewIndex2 = GetOrAddNewIndex(TriangleUVElements[2], TriangleIndices[2], TriangleNormalElements[2]);
356     Вызывает Island.Indices.Add(NewIndex0)
357     Вызывает Island.Indices.Add(NewIndex1)
358     Вызывает Island.Indices.Add(NewIndex2)
360     Объявляет — TArray<int32> NeighborTriangles;
361     Цикл — for (int32 LocalVertexId = 0; LocalVertexId < 3; ++LocalVertexId)
363       Вызывает NeighborTriangles.Reset()
364       Вызывает UVOverlay.GetElementTriangles(TriangleUVElements[LocalVertexId], NeighborTriangles)
365       Перебор — for (const int32 NeighborTriangle : NeighborTriangles)
367         Если (!VisitedTriangles.Contains(NeighborTriangle))
370           Вызывает VisitedTriangles.Add(NeighborTriangle)
373           Вызывает Visitors.Enqueue(FVisitor({ NeighborTriangle }))
330   Условие продолжения — (Visitors.Dequeue(Visitor))
```

<a id="sym-113599"></a>

## UE::Chaos::ClothAsset::Private::SimMeshBuilder::BuildIslandsFromDynamicMeshUVs::__anon80a1af4d0102

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothGeometryTools.cpp, строка 338 · function

```
UE::Chaos::ClothAsset::Private::SimMeshBuilder::BuildIslandsFromDynamicMeshUVs::__anon80a1af4d0102(int32 ElementId, int32 VertexId, int32 NormalId)
```

Лямбда AST · строки 338–351

```
337 Захват лямбды — [&UVOverlay, &Island, &SourceElementIndexToNewIndex, &DynamicMesh, &UVScale, NormalOverlay]
339 Объявляет — int32& NewIndex = SourceElementIndexToNewIndex[ElementId];
340 Если (NewIndex == INDEX_NONE)
342   Записывает в NewIndex значение Island.Positions3D.Add(FVector3f(DynamicMesh->GetVertexRef(VertexId)))
343   Вызывает Island.Positions2D.Add((FVector2f(1.f) - UVOverlay.GetElement(ElementId)) * UVScale)
344   Если (NormalOverlay)
346     Вызывает Island.Normals.Add(NormalOverlay->GetElement(NormalId))
348   Вызывает Island.PositionToSourceIndex.Add(VertexId)
350 Возвращает NewIndex
```

<a id="sym-113600"></a>

## UE::Chaos::ClothAsset::Private::SimMeshBuilder::BuildSeams

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothGeometryTools.cpp, строка 388 · function

```
void UE::Chaos::ClothAsset::Private::SimMeshBuilder::BuildSeams(const TArray<FIsland> & Islands,const UE::Geometry::FDynamicMesh3 & DynamicMesh,int32 PatternIndexOffset,TArray<FSeam> & OutSeams)
```

AST · строки 388–454

```
390 Вызывает OutSeams.Reset()
392 Объявляет — const UE::Geometry::FNonManifoldMappingSupport NonManifoldMapping(DynamicMesh);
394 Объявляет — TArray<TMap<int32, TArray<int32>>> IslandSourceIndexToPositions;
395 Вызывает IslandSourceIndexToPositions.SetNum(Islands.Num())
397 Цикл — for (int32 IslandIndex = 0; IslandIndex < Islands.Num(); ++IslandIndex)
399   Объявляет — const FIsland& Island = Islands[IslandIndex];
400   Объявляет — TMap<int32, TArray<int32>>& SourceIndexToPositions = IslandSourceIndexToPositions[IslandIndex];
403   Вызывает SourceIndexToPositions.Reserve(Island.PositionToSourceIndex.Num())
404   Цикл — for (int32 PositionIndex = 0; PositionIndex < Island.PositionToSourceIndex.Num(); ++PositionIndex)
406     Объявляет — const int32 SourceIndex = NonManifoldMapping.GetOriginalNonManifoldVertexID(Island.PositionToSourceIndex[PositionIndex]);
407     Вызывает SourceIndexToPositions.FindOrAdd(SourceIndex).Add(PositionIndex)
411   Объявляет — FSeam InternalSeam;
412   Записывает в InternalSeam.Patterns значение FIntVector2(IslandIndex + PatternIndexOffset)
413   Перебор — for (const TPair<int32, TArray<int32>>& Source : SourceIndexToPositions)
415     Цикл — for (int32 FirstSourceArrayIdx = 0; FirstSourceArrayIdx < Source.Value.Num() - 1; ++FirstSourceArrayIdx)
417       Цикл — for (int32 SecondSourceArrayIdx = FirstSourceArrayIdx + 1; SecondSourceArrayIdx < Source.Value.Num(); ++SecondSourceArrayIdx)
419         Вызывает InternalSeam.Stitches.Emplace(MakeSortedIntVector2(Source.Value[FirstSourceArrayIdx], Source.Value[SecondSourceArrayIdx]))
423   Если (InternalSeam.Stitches.Num())
425     Вызывает OutSeams.Emplace(MoveTemp(InternalSeam))
428   Цикл — for (int32 OtherIslandIndex = 0; OtherIslandIndex < IslandIndex; ++OtherIslandIndex)
431     Объявляет — const TMap<int32, TArray<int32>>& OtherSourceIndexToPositions = IslandSourceIndexToPositions[OtherIslandIndex];
433     Объявляет — FSeam Seam;
434     Записывает в Seam.Patterns значение FIntVector2(OtherIslandIndex + PatternIndexOffset, IslandIndex + PatternIndexOffset)
435     Перебор — for (const TPair<int32, TArray<int32>>& FirstSource : SourceIndexToPositions)
437       Если (const TArray<int32>* OtherSource = OtherSourceIndexToPositions.Find(FirstSource.Key))
439         Перебор — for (const int32 FirstSourceVert : FirstSource.Value)
441           Перебор — for (const int32 OtherSourceVert : *OtherSource)
443             Вызывает Seam.Stitches.Emplace(FIntVector2(OtherSourceVert, FirstSourceVert))
448     Если (Seam.Stitches.Num())
450       Вызывает OutSeams.Emplace(MoveTemp(Seam))
```

<a id="sym-113601"></a>

## UE::Chaos::ClothAsset::Private::SimMeshBuilder::AddSeam

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothGeometryTools.cpp, строка 456 · function

```
void UE::Chaos::ClothAsset::Private::SimMeshBuilder::AddSeam(FCollectionClothFacade & Cloth,const FSeam & Seam)
```

AST · строки 456–469

```
458 Объявляет — const int32 Pattern0Start = Cloth.GetSimPattern(Seam.Patterns[0]).GetSimVertices2DOffset();
459 Объявляет — const int32 Pattern1Start = Cloth.GetSimPattern(Seam.Patterns[1]).GetSimVertices2DOffset();
461 Объявляет — FCollectionClothSeamFacade SeamFacade = Cloth.AddGetSeam();
462 Объявляет — TArray<FIntVector2> Stitches;
463 Вызывает Stitches.Reset(Seam.Stitches.Num())
464 Перебор — for (const FIntVector2& Stitch : Seam.Stitches)
466   Вызывает Stitches.Emplace(Stitch[0] + Pattern0Start, Stitch[1] + Pattern1Start)
468 Вызывает SeamFacade.Initialize(Stitches)
```

<a id="sym-113602"></a>

## UE::Chaos::ClothAsset::FClothGeometryTools::HasSimMesh

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothGeometryTools.cpp, строка 473 · function

```
bool UE::Chaos::ClothAsset::FClothGeometryTools::HasSimMesh(const TSharedRef<const FManagedArrayCollection> & ClothCollection)
```

AST · строки 473–477

```
475 Объявляет — FCollectionClothConstFacade ClothFacade(ClothCollection);
476 Возвращает ClothFacade.GetNumSimVertices2D() > 0 && ClothFacade.GetNumSimVertices3D() && ClothFacade.GetNumSimFaces() > 0
```

<a id="sym-113603"></a>

## UE::Chaos::ClothAsset::FClothGeometryTools::HasRenderMesh

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothGeometryTools.cpp, строка 479 · function

```
bool UE::Chaos::ClothAsset::FClothGeometryTools::HasRenderMesh(const TSharedRef<const FManagedArrayCollection> & ClothCollection)
```

AST · строки 479–483

```
481 Объявляет — FCollectionClothConstFacade ClothFacade(ClothCollection);
482 Возвращает ClothFacade.GetNumRenderVertices() > 0 && ClothFacade.GetNumRenderFaces() > 0
```

<a id="sym-113604"></a>

## UE::Chaos::ClothAsset::FClothGeometryTools::DeleteRenderMesh

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothGeometryTools.cpp, строка 485 · function

```
void UE::Chaos::ClothAsset::FClothGeometryTools::DeleteRenderMesh(const TSharedRef<FManagedArrayCollection> & ClothCollection)
```

AST · строки 485–489

```
487 Объявляет — FCollectionClothFacade ClothFacade(ClothCollection);
488 Вызывает ClothFacade.SetNumRenderPatterns(0)
```

<a id="sym-113605"></a>

## UE::Chaos::ClothAsset::FClothGeometryTools::DeleteSimMesh

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothGeometryTools.cpp, строка 491 · function

```
void UE::Chaos::ClothAsset::FClothGeometryTools::DeleteSimMesh(const TSharedRef<FManagedArrayCollection> & ClothCollection)
```

AST · строки 491–500

```
493 Объявляет — ::Chaos::Softs::FEmbeddedSpringFacade SpringFacade(ClothCollection.Get(), ClothCollectionGroup::SimVertices3D);
494 Вызывает SpringFacade.SetNumSpringConstraints(0)
496 Объявляет — FCollectionClothFacade ClothFacade(ClothCollection);
497 Вызывает ClothFacade.SetNumSimPatterns(0)
498 Вызывает ClothFacade.RemoveAllSimVertices3D()
499 Вызывает ClothFacade.SetNumSeams(0)
```

<a id="sym-113606"></a>

## UE::Chaos::ClothAsset::FClothGeometryTools::DeleteTethers

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothGeometryTools.cpp, строка 502 · function

```
void UE::Chaos::ClothAsset::FClothGeometryTools::DeleteTethers(const TSharedRef<FManagedArrayCollection> & ClothCollection)
```

AST · строки 502–513

```
504 Объявляет — FCollectionClothFacade ClothFacade(ClothCollection);
505 Перебор — for (TArray<int32>& KinematicIndex : ClothFacade.GetTetherKinematicIndex())
507   Вызывает KinematicIndex.Reset()
509 Перебор — for (TArray<float>& ReferenceLength : ClothFacade.GetTetherReferenceLength())
511   Вызывает ReferenceLength.Reset()
```

<a id="sym-113607"></a>

## UE::Chaos::ClothAsset::FClothGeometryTools::DeleteSelections

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothGeometryTools.cpp, строка 515 · function

```
void UE::Chaos::ClothAsset::FClothGeometryTools::DeleteSelections(const TSharedRef<FManagedArrayCollection> & ClothCollection,const FName Group)
```

AST · строки 515–527

```
517 Объявляет — FCollectionClothSelectionFacade ClothSelectionFacade(ClothCollection);
518 Объявляет — const TArray<FName> Names = ClothSelectionFacade.GetNames();
520 Перебор — for (const FName Name : Names)
522   Если (Group == NAME_None || ClothSelectionFacade.GetSelectionGroup(Name) == Group)
524     Вызывает ClothSelectionFacade.RemoveSelectionSet(Name)
```

<a id="sym-113608"></a>

## UE::Chaos::ClothAsset::FClothGeometryTools::CopySimMeshToRenderMesh

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothGeometryTools.cpp, строка 529 · function

```
void UE::Chaos::ClothAsset::FClothGeometryTools::CopySimMeshToRenderMesh(const TSharedRef<FManagedArrayCollection> & ClothCollection,const FSoftObjectPath & RenderMaterialPathName,bool bSingleRenderPattern)
```

AST · строки 529–628

```
531 Объявляет — FCollectionClothFacade ClothFacade(ClothCollection);
536 Объявляет — const int32 NumRenderPatterns = bSingleRenderPattern ? 1 : ClothFacade.GetNumSimPatterns();
537 Вызывает ClothFacade.SetNumRenderPatterns(NumRenderPatterns)
538 Объявляет — const int32 TotalNumFaces = ClothFacade.GetNumSimFaces();
539 Объявляет — const int32 TotalNumVertices = ClothFacade.GetNumSimVertices2D();
540 Цикл — for (int32 RenderPatternIndex = 0; RenderPatternIndex < NumRenderPatterns; ++RenderPatternIndex)
542   Объявляет — FCollectionClothRenderPatternFacade RenderPattern = ClothFacade.GetRenderPattern(RenderPatternIndex);
543   Вызывает RenderPattern.SetRenderMaterialSoftObjectPathName(RenderMaterialPathName)
544   Вызывает RenderPattern.SetNumRenderVertices(bSingleRenderPattern ? TotalNumVertices : ClothFacade.GetSimPattern(RenderPatternIndex).GetNumSimVertices2D())
545   Вызывает RenderPattern.SetNumRenderFaces(bSingleRenderPattern ? TotalNumFaces : ClothFacade.GetSimPattern(RenderPatternIndex).GetNumSimFaces())
549 Объявляет — FVector2f MinPosition(TNumericLimits<float>::Max());
550 Объявляет — FVector2f MaxPosition(TNumericLimits<float>::Lowest());
552 Объявляет — const TConstArrayView<FVector2f> SimPosition2D = ClothFacade.GetSimPosition2D();
553 Объявляет — const TConstArrayView<FVector3f> SimNormal = ClothFacade.GetSimNormal();
554 Объявляет — const TArrayView<FVector3f> RenderTangentU = ClothFacade.GetRenderTangentU();
555 Объявляет — const TArrayView<FVector3f> RenderTangentV = ClothFacade.GetRenderTangentV();
557 Цикл — for (int32 VertexIndex = 0; VertexIndex < TotalNumVertices; ++VertexIndex)
559   Записывает в MinPosition значение FVector2f::Min(MinPosition, SimPosition2D[VertexIndex])
560   Записывает в MaxPosition значение FVector2f::Max(MaxPosition, SimPosition2D[VertexIndex])
562   Записывает в RenderTangentU[VertexIndex] значение FVector3f::ZeroVector
563   Записывает в RenderTangentV[VertexIndex] значение FVector3f::ZeroVector
565 Объявляет — const FVector2f UVScale = MaxPosition - MinPosition;
566 Объявляет — const FVector2f UVInvScale( UVScale.X < SMALL_NUMBER ? 0.f : 1.f / UVScale.X, UVScale.Y < SMALL_NUMBER ? 0.f : 1.f / UVScale.Y);
571 Объявляет — const TConstArrayView<FVector3f> SimPosition3D = ClothFacade.GetSimPosition3D();
572 Объявляет — const TConstArrayView<int32> SimVertex3DLookup = ClothFacade.GetSimVertex3DLookup();
573 Объявляет — const TConstArrayView<FIntVector3> SimIndices = ClothFacade.GetSimIndices2D();
574 Объявляет — const TArrayView<FIntVector3> RenderIndices = ClothFacade.GetRenderIndices();
575 Цикл — for (int32 FaceIndex = 0; FaceIndex < TotalNumFaces; ++FaceIndex)
577   Объявляет — const FIntVector3& Face = SimIndices[FaceIndex];
578   Записывает в RenderIndices[FaceIndex] значение Face
580   Объявляет — const FVector3f Pos01 = SimPosition3D[SimVertex3DLookup[Face[1]]] - SimPosition3D[SimVertex3DLookup[Face[0]]];
581   Объявляет — const FVector3f Pos02 = SimPosition3D[SimVertex3DLookup[Face[2]]] - SimPosition3D[SimVertex3DLookup[Face[0]]];
582   Объявляет — const FVector2f UV01 = SimPosition2D[Face[1]] - SimPosition2D[Face[0]];
583   Объявляет — const FVector2f UV02 = SimPosition2D[Face[2]] - SimPosition2D[Face[0]];
585   Объявляет — const float Denom = UV01.X * UV02.Y - UV01.Y * UV02.X;
586   Объявляет — const float InvDenom = (FMath::Abs(Denom) < SMALL_NUMBER) ? 0.f : 1.f / Denom;
587   Объявляет — const FVector3f TangentU = (Pos01 * UV02.Y - Pos02 * UV01.Y) * InvDenom;
588   Объявляет — const FVector3f TangentV = (Pos02 * UV01.X - Pos01 * UV02.X) * InvDenom;
590   Цикл — for (int32 PointIndex = 0; PointIndex < 3; ++PointIndex)
592     Обновляет RenderTangentU[Face[PointIndex]] операцией += с TangentU
593     Обновляет RenderTangentV[Face[PointIndex]] операцией += с TangentV
598 Объявляет — const TArrayView<FVector3f> RenderPosition = ClothFacade.GetRenderPosition();
599 Объявляет — const TArrayView<FVector3f> RenderNormal = ClothFacade.GetRenderNormal();
600 Объявляет — const TArrayView<TArray<FVector2f>> RenderUVs = ClothFacade.GetRenderUVs();
601 Объявляет — const TArrayView<FLinearColor> RenderColor = ClothFacade.GetRenderColor();
602 Объявляет — const TArrayView<TArray<int32>> RenderBoneIndices = ClothFacade.GetRenderBoneIndices();
603 Объявляет — const TArrayView<TArray<float>> RenderBoneWeights = ClothFacade.GetRenderBoneWeights();
606 Объявляет — const TArrayView<TArray<int32>> SimBoneIndices = ClothFacade.GetSimBoneIndices();
607 Объявляет — const TArrayView<TArray<float>> SimBoneWeights = ClothFacade.GetSimBoneWeights();
609 Цикл — for (int32 VertexIndex = 0; VertexIndex < TotalNumVertices; ++VertexIndex)
611   Объявляет — const int32 VertexIndex3D = SimVertex3DLookup[VertexIndex];
613   Записывает в RenderPosition[VertexIndex] значение SimPosition3D[VertexIndex3D]
614   Записывает в RenderNormal[VertexIndex] значение -SimNormal[VertexIndex3D]
615   Записывает в RenderUVs[VertexIndex] значение { (SimPosition2D[VertexIndex] - MinPosition) * UVInvScale }
616   Записывает в RenderUVs[VertexIndex][0].Y значение 1.f - RenderUVs[VertexIndex][0].Y
617   Записывает в RenderColor[VertexIndex] значение FLinearColor::White
618   Вызывает RenderTangentU[VertexIndex].Normalize()
619   Вызывает RenderTangentV[VertexIndex].Normalize()
620   Записывает в RenderBoneIndices[VertexIndex] значение SimBoneIndices[VertexIndex3D]
621   Записывает в RenderBoneWeights[VertexIndex] значение SimBoneWeights[VertexIndex3D]
625 Объявляет — constexpr bool bBindSimMesh = false;
626 Объявляет — constexpr bool bBindRenderMesh = true;
627 Вызывает BindMeshToRootBone(ClothCollection, bBindSimMesh, bBindRenderMesh)
```

<a id="sym-113609"></a>

## UE::Chaos::ClothAsset::FClothGeometryTools::ReverseMesh

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothGeometryTools.cpp, строка 630 · function

```
void UE::Chaos::ClothAsset::FClothGeometryTools::ReverseMesh(const TSharedRef<FManagedArrayCollection> & ClothCollection,bool bReverseSimMeshNormals,bool bReverseSimMeshWindingOrder,bool bReverseRenderMeshNormals,bool bReverseRenderMeshWindingOrder,const TArray<int32> & SimPatternSelection,const TArray<int32> & RenderPatternSelection)
```

AST с фрагментами · строки 630–744

```
639 Объявляет — auto ReverseSimNormals = [](const TArrayView<FVector3f>& SimNormal) { for (int32 VertexIndex = 0; VertexIndex < SimNormal.Num(); ++VertexIndex) { SimNormal[VertexIndex] = -SimNormal[VertexIndex]; } };
646 Объявляет — auto ReverseRenderNormals = [](const TArrayView<FVector3f>& RenderNormal, const TArrayView<FVector3f>& RenderTangentU) { check(RenderNormal.Num() == RenderTangentU.Num()) for (int32 VertexIndex = 0; VertexIndex < RenderNormal.Num(); ++VertexIndex) { RenderNormal[VertexIndex] = -RenderNormal[VertexIndex]; // Equivalent of rotating the normal basis RenderTangentU[VertexIndex] = -RenderTangentU[VertexIndex]; // around tangent V } };
655 Объявляет — auto ReverseWindingOrder = [](const TArrayView<FIntVector3>& Indices) { for (int32 FaceIndex = 0; FaceIndex < Indices.Num(); ++FaceIndex) { Swap(Indices[FaceIndex][1], Indices[FaceIndex][2]); } };
663 Объявляет — FCollectionClothFacade ClothFacade(ClothCollection);
665 Если (SimPatternSelection.IsEmpty())
667   Если (bReverseSimMeshNormals)
669     Вызывает ReverseSimNormals(ClothFacade.GetSimNormal())
672   Если (bReverseSimMeshWindingOrder)
674     Вызывает ReverseWindingOrder(ClothFacade.GetSimIndices2D())
675     Вызывает ReverseWindingOrder(ClothFacade.GetSimIndices3D())
678 Иначе
681   Объявляет — TBitArray AlreadyFlippedNormal;
682   Если (bReverseSimMeshNormals)
684     Вызывает AlreadyFlippedNormal.Init(false, ClothFacade.GetNumSimVertices3D())
686   Объявляет — const TArrayView<FVector3f> AllSimNormals = ClothFacade.GetSimNormal();
687   Цикл — for (int32 PatternIndex = 0; PatternIndex < ClothFacade.GetNumSimPatterns(); ++PatternIndex)
689     Если (SimPatternSelection.Find(PatternIndex) != INDEX_NONE)
691       Объявляет — FCollectionClothSimPatternFacade ClothPatternFacade = ClothFacade.GetSimPattern(PatternIndex);
693       Если (bReverseSimMeshNormals)
695         Объявляет — const TConstArrayView<int32> SimVertex3DLookup = static_cast<FCollectionClothSimPatternConstFacade&>(ClothPatternFacade).GetSimVertex3DLookup();
696         Перебор — for (int32 VertexIndex3D : SimVertex3DLookup)
698           Если (!AlreadyFlippedNormal[VertexIndex3D])
700             Записывает в AllSimNormals[VertexIndex3D] значение -AllSimNormals[VertexIndex3D]
701             Записывает в AlreadyFlippedNormal[VertexIndex3D] значение true
706       Если (bReverseSimMeshWindingOrder)
708         Вызывает ReverseWindingOrder(ClothPatternFacade.GetSimIndices2D())
709         Вызывает ReverseWindingOrder(ClothPatternFacade.GetSimIndices3D())
715 Если (RenderPatternSelection.IsEmpty())
717   Если (bReverseRenderMeshNormals)
719     Вызывает ReverseRenderNormals(ClothFacade.GetRenderNormal(), ClothFacade.GetRenderTangentU())
721   Если (bReverseRenderMeshWindingOrder)
723     Вызывает ReverseWindingOrder(ClothFacade.GetRenderIndices())
726 Иначе
728   Цикл — for (int32 PatternIndex = 0; PatternIndex < ClothFacade.GetNumRenderPatterns(); ++PatternIndex)
730     Если (RenderPatternSelection.Find(PatternIndex) != INDEX_NONE)
732       Объявляет — FCollectionClothRenderPatternFacade ClothPatternFacade = ClothFacade.GetRenderPattern(PatternIndex);
733       Если (bReverseRenderMeshNormals)
735         Вызывает ReverseRenderNormals(ClothPatternFacade.GetRenderNormal(), ClothPatternFacade.GetRenderTangentU())
737       Если (bReverseRenderMeshWindingOrder)
739         Вызывает ReverseWindingOrder(ClothPatternFacade.GetRenderIndices())
```

<a id="sym-113610"></a>

## UE::Chaos::ClothAsset::FClothGeometryTools::ReverseMesh::__anon80a1af4d0202

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothGeometryTools.cpp, строка 640 · function

```
UE::Chaos::ClothAsset::FClothGeometryTools::ReverseMesh::__anon80a1af4d0202(const TArrayView<FVector3f>& SimNormal)
```

Лямбда AST · строки 640–645

```
639 Захват лямбды — []
641 Цикл — for (int32 VertexIndex = 0; VertexIndex < SimNormal.Num(); ++VertexIndex)
643   Записывает в SimNormal[VertexIndex] значение -SimNormal[VertexIndex]
```

<a id="sym-113611"></a>

## UE::Chaos::ClothAsset::FClothGeometryTools::ReverseMesh::__anon80a1af4d0302

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothGeometryTools.cpp, строка 647 · function

```
UE::Chaos::ClothAsset::FClothGeometryTools::ReverseMesh::__anon80a1af4d0302(const TArrayView<FVector3f>& RenderNormal, const TArrayView<FVector3f>& RenderTangentU)
```

Лямбда AST с фрагментами · строки 647–654

```
646 Захват лямбды — []
648 Вызывает check(RenderNormal.Num() == RenderTangentU.Num())
649 Цикл — for (int32 VertexIndex = 0; VertexIndex < RenderNormal.Num(); ++VertexIndex)
651   Записывает в RenderNormal[VertexIndex] значение -RenderNormal[VertexIndex]
652   Записывает в RenderTangentU[VertexIndex] значение -RenderTangentU[VertexIndex]
```

<a id="sym-113612"></a>

## UE::Chaos::ClothAsset::FClothGeometryTools::ReverseMesh::__anon80a1af4d0402

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothGeometryTools.cpp, строка 656 · function

```
UE::Chaos::ClothAsset::FClothGeometryTools::ReverseMesh::__anon80a1af4d0402(const TArrayView<FIntVector3>& Indices)
```

Лямбда AST · строки 656–661

```
655 Захват лямбды — []
657 Цикл — for (int32 FaceIndex = 0; FaceIndex < Indices.Num(); ++FaceIndex)
659   Вызывает Swap(Indices[FaceIndex][1], Indices[FaceIndex][2])
```

<a id="sym-113613"></a>

## UE::Chaos::ClothAsset::FClothGeometryTools::RecalculateRenderMeshNormals

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothGeometryTools.cpp, строка 746 · function

```
void UE::Chaos::ClothAsset::FClothGeometryTools::RecalculateRenderMeshNormals(const TSharedRef<FManagedArrayCollection> & ClothCollection)
```

AST · строки 746–818

```
748 Объявляет — FCollectionClothFacade ClothFacade(ClothCollection);
750 Объявляет — const TConstArrayView<FIntVector3> FaceIndices = ClothFacade.GetRenderIndices();
751 Объявляет — const TConstArrayView<FVector3f> Positions = ClothFacade.GetRenderPosition();
752 Объявляет — const TConstArrayView<TArray<FVector2f>> UVs = ClothFacade.GetRenderUVs();
753 Объявляет — const TArrayView<FVector3f> Normals = ClothFacade.GetRenderNormal();
754 Объявляет — const TArrayView<FVector3f> TangentUs = ClothFacade.GetRenderTangentU();
755 Объявляет — const TArrayView<FVector3f> TangentVs = ClothFacade.GetRenderTangentV();
757 Вызывает check(Positions.Num() == UVs.Num())
758 Вызывает check(Positions.Num() == Normals.Num())
759 Вызывает check(Positions.Num() == TangentUs.Num())
760 Вызывает check(Positions.Num() == TangentVs.Num())
763 Объявляет — TArray<float> BasisDeterminantSigns;
764 Вызывает BasisDeterminantSigns.SetNumUninitialized(Normals.Num())
765 Цикл — for (int32 VertexIndex = 0; VertexIndex < Normals.Num(); ++VertexIndex)
767   Записывает в BasisDeterminantSigns[VertexIndex] значение GetBasisDeterminantSign(FVector3d(TangentUs[VertexIndex]), FVector3d(TangentVs[VertexIndex]), FVector3d(Normals[VertexIndex]))
770 Вызывает FMemory::Memzero(Normals.GetData(), Normals.NumBytes())
771 Вызывает FMemory::Memzero(TangentUs.GetData(), TangentUs.NumBytes())
773 Цикл — for (int32 FaceIndex = 0; FaceIndex < FaceIndices.Num(); ++FaceIndex)
775   Объявляет — const FIntVector3& Face = FaceIndices[FaceIndex];
777   Объявляет — const FVector3f& Pos0 = Positions[Face[0]];
778   Объявляет — const FVector3f& Pos1 = Positions[Face[1]];
779   Объявляет — const FVector3f& Pos2 = Positions[Face[2]];
780   Объявляет — const FVector3f Pos01 = Pos1 - Pos0;
781   Объявляет — const FVector3f Pos02 = Pos2 - Pos0;
782   Объявляет — const FVector3f Normal = FVector3f::CrossProduct(Pos02, Pos01);
784   Объявляет — FVector3f TangentU;
785   Если (UVs[Face[0]].Num() && UVs[Face[1]].Num() && UVs[Face[2]].Num())
787     Объявляет — const FVector2f UV01 = UVs[Face[1]][0] - UVs[Face[0]][0];
788     Объявляет — const FVector2f UV02 = UVs[Face[2]][0] - UVs[Face[0]][0];
789     Объявляет — const float Denom = UV01.X * UV02.Y - UV01.Y * UV02.X;
790     Объявляет — const float InvDenom = (FMath::Abs(Denom) < SMALL_NUMBER) ? 0.f : 1.f / Denom;
791     Записывает в TangentU значение (Pos01 * UV02.Y - Pos02 * UV01.Y) * InvDenom
793   Иначе
795     Записывает в TangentU значение (Pos1 + Pos2) * 0.5f - Pos0
798   Перебор — for (const int32 PointIndex : { 0, 1, 2 })
800     Обновляет Normals[Face[PointIndex]] операцией += с Normal
801     Обновляет TangentUs[Face[PointIndex]] операцией += с TangentU
805 Объявляет — const int32 NumVertices = Positions.Num();
806 Вызывает ParallelFor(NumVertices, [&Normals, &TangentUs, &TangentVs, &BasisDeterminantSigns](const int32 VertexIndex) { FVector3f& Normal = Normals[VertexIndex]; FVector3f& TangentU = TangentUs[VertexIndex]; FVector3f& TangentV = TangentVs[VertexIndex]; Normal= Normal.GetSafeNormal(); TangentU = TangentU.GetSafeNormal(); TangentU = TangentU - FVector3f::DotProduct(TangentU, Normal) * Normal; TangentV = BasisDeterminantSigns[VertexIndex] * FVector3f::CrossProduct(Normal, TangentU); TangentV = TangentV.GetSafeNormal(); }, NumVertices < 2000)
```

<a id="sym-113614"></a>

## UE::Chaos::ClothAsset::FClothGeometryTools::RecalculateRenderMeshNormals::__anon80a1af4d0502

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothGeometryTools.cpp, строка 807 · function

```
UE::Chaos::ClothAsset::FClothGeometryTools::RecalculateRenderMeshNormals::__anon80a1af4d0502(const int32 VertexIndex)
```

Лямбда AST · строки 807–817

```
806 Захват лямбды — [&Normals, &TangentUs, &TangentVs, &BasisDeterminantSigns]
808 Объявляет — FVector3f& Normal = Normals[VertexIndex];
809 Объявляет — FVector3f& TangentU = TangentUs[VertexIndex];
810 Объявляет — FVector3f& TangentV = TangentVs[VertexIndex];
812 Записывает в Normal значение Normal.GetSafeNormal()
813 Записывает в TangentU значение TangentU.GetSafeNormal()
814 Записывает в TangentU значение TangentU - FVector3f::DotProduct(TangentU, Normal) * Normal
815 Записывает в TangentV значение BasisDeterminantSigns[VertexIndex] * FVector3f::CrossProduct(Normal, TangentU)
816 Записывает в TangentV значение TangentV.GetSafeNormal()
```

<a id="sym-113615"></a>

## UE::Chaos::ClothAsset::FClothGeometryTools::BindMeshToRootBone

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothGeometryTools.cpp, строка 820 · function

```
void UE::Chaos::ClothAsset::FClothGeometryTools::BindMeshToRootBone(const TSharedRef<FManagedArrayCollection> & ClothCollection,bool bBindSimMesh,bool bBindRenderMesh)
```

AST · строки 820–856

```
825 Если (!bBindSimMesh && !bBindRenderMesh)
827   Завершает вызов без значения
830 Объявляет — FCollectionClothFacade ClothFacade(ClothCollection);
831 Если (bBindSimMesh)
833   Объявляет — const int32 NumVertices = ClothFacade.GetNumSimVertices3D();
834   Объявляет — TArrayView<TArray<int32>> BoneIndices = ClothFacade.GetSimBoneIndices();
835   Объявляет — TArrayView<TArray<float>> BoneWeights = ClothFacade.GetSimBoneWeights();
837   Цикл — for (int32 VertexIndex = 0; VertexIndex < NumVertices; ++VertexIndex)
839     Записывает в BoneIndices[VertexIndex] значение { 0 }
840     Записывает в BoneWeights[VertexIndex] значение { 1.0f }
844 Если (bBindRenderMesh)
846   Объявляет — const int32 NumVertices = ClothFacade.GetNumRenderVertices();
847   Объявляет — TArrayView<TArray<int32>> BoneIndices = ClothFacade.GetRenderBoneIndices();
848   Объявляет — TArrayView<TArray<float>> BoneWeights = ClothFacade.GetRenderBoneWeights();
850   Цикл — for (int32 VertexIndex = 0; VertexIndex < NumVertices; ++VertexIndex)
852     Записывает в BoneIndices[VertexIndex] значение { 0 }
853     Записывает в BoneWeights[VertexIndex] значение { 1.0f }
```

<a id="sym-113616"></a>

## UE::Chaos::ClothAsset::FClothGeometryTools::BuildSimMeshFromDynamicMeshes

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothGeometryTools.cpp, строка 859 · function

```
void UE::Chaos::ClothAsset::FClothGeometryTools::BuildSimMeshFromDynamicMeshes(const TSharedRef<FManagedArrayCollection> & ClothCollection,const UE::Geometry::FDynamicMesh3 & Mesh2D,const UE::Geometry::FDynamicMesh3 & Mesh3D,int32 PatternIndexLayerID,bool bTransferWeightMaps,bool bTransferSimSkinningData,bool bAppend,TMap<int,int32> & OutDynamicMeshToClothVertexMap)
```

AST · строки 859–986

```
869 Объявляет — using namespace UE::Geometry;
871 Если (!bAppend)
873   Вызывает DeleteSimMesh(ClothCollection)
875 Объявляет — FCollectionClothFacade Cloth(ClothCollection);
876 Вызывает checkf(Cloth.IsValid(), TEXT("Invalid ClothCollection passed into BuildSimMeshFromDynamicMeshes"))
878 Вызывает check(Mesh2D.HasAttributes())
879 Объявляет — const FDynamicMeshPolygroupAttribute* const PatternLayer = Mesh2D.Attributes()->GetPolygroupLayer((int)PatternIndexLayerID);
880 Вызывает check(PatternLayer)
882 Объявляет — TArray<TArray<int>> PatternIndices;
883 Цикл — for (int FaceID = 0; FaceID < Mesh2D.MaxTriangleID(); ++FaceID)
885   Объявляет — const int32 PatternID = PatternLayer->GetValue(FaceID);
886   Если (PatternID >= PatternIndices.Num())
888     Вызывает PatternIndices.SetNum(PatternID + 1)
891   Объявляет — const FIndex3i Tri = Mesh2D.GetTriangle(FaceID);
892   Вызывает PatternIndices[PatternID].Add(Tri[0])
893   Вызывает PatternIndices[PatternID].Add(Tri[1])
894   Вызывает PatternIndices[PatternID].Add(Tri[2])
897 Объявляет — TMap<int, FIntVector2> MeshVertexToPatternAndVertex;
899 Цикл — for (int32 PatternID = 0; PatternID < PatternIndices.Num(); ++PatternID)
901   Объявляет — FCollectionClothSimPatternFacade Pattern = Cloth.AddGetSimPattern();
902   Объявляет — const int32 PatternVertexOffset = Pattern.GetSimVertices2DOffset();
904   Объявляет — TArray<FVector2f> Positions2D;
905   Объявляет — TArray<FVector3f> Positions3D;
907   Объявляет — const TArray<int>& InPatternIndexBuffer = PatternIndices[PatternID];
909   Объявляет — TArray<int> LocalPatternIndexBuffer;
911   Перебор — for (const int VertexIndex : InPatternIndexBuffer)
913     Объявляет — int32 PatternVertexID;
915     Если (!MeshVertexToPatternAndVertex.Contains(VertexIndex))
917       Объявляет — const FVector3d InPosition2D = Mesh2D.GetVertex(VertexIndex);
918       Записывает в PatternVertexID значение Positions2D.Add(FVector2f(InPosition2D[0], InPosition2D[1]))
920       Объявляет — const FVector3d InPosition3D = Mesh3D.GetVertex(VertexIndex);
921       Вызывает Positions3D.Add(FVector3f(InPosition3D))
923       Вызывает MeshVertexToPatternAndVertex.Add({ VertexIndex, FIntVector2{PatternID, PatternVertexID}})
925     Иначе
927       Вызывает check(MeshVertexToPatternAndVertex[VertexIndex][0] == PatternID)
928       Записывает в PatternVertexID значение MeshVertexToPatternAndVertex[VertexIndex][1]
931     Вызывает LocalPatternIndexBuffer.Add(PatternVertexID)
934   Вызывает Pattern.Initialize(Positions2D, Positions3D, LocalPatternIndexBuffer)
937 Цикл — for (int InGlobalVertexIndex = 0; InGlobalVertexIndex < Mesh2D.MaxVertexID(); ++InGlobalVertexIndex)
939   Объявляет — const int32 PatternID = MeshVertexToPatternAndVertex[InGlobalVertexIndex][0];
940   Объявляет — const int32 VertexID = MeshVertexToPatternAndVertex[InGlobalVertexIndex][1];
941   Объявляет — const int32 ClothGlobalIndex = Cloth.GetSimPattern(PatternID).GetSimVertices2DOffset() + VertexID;
943   Вызывает OutDynamicMeshToClothVertexMap.Add({ InGlobalVertexIndex, ClothGlobalIndex })
947 Если (bTransferSimSkinningData)
949   Объявляет — const UE::Geometry::FDynamicMeshVertexSkinWeightsAttribute* const SkinWeights = Mesh2D.Attributes() ? Mesh2D.Attributes()->GetSkinWeightsAttribute(FName("Default")) : nullptr;
950   Если (SkinWeights)
952     Объявляет — TArrayView<TArray<int32>> BoneIndices = Cloth.GetSimBoneIndices();
953     Объявляет — TArrayView<TArray<float>> BoneWeights = Cloth.GetSimBoneWeights();
954     Перебор — for (int32 MeshVertexIndex : Mesh2D.VertexIndicesItr())
956       Объявляет — const int32 ClothVertexIndex = OutDynamicMeshToClothVertexMap[MeshVertexIndex];
957       Вызывает SkinWeights->GetValue(MeshVertexIndex, BoneIndices[ClothVertexIndex], BoneWeights[ClothVertexIndex])
963 Если (bTransferWeightMaps && Mesh2D.Attributes())
965   Объявляет — const UE::Geometry::FDynamicMeshAttributeSet* const AttributeSet = Mesh2D.Attributes();
966   Цикл — for (int32 WeightMapLayerIndex = 0; WeightMapLayerIndex < AttributeSet->NumWeightLayers(); ++WeightMapLayerIndex)
968     Если (const UE::Geometry::FDynamicMeshWeightAttribute* const WeightMapAttribute = AttributeSet->GetWeightLayer(WeightMapLayerIndex))
970       Объявляет — const FName WeightMapName = WeightMapAttribute->GetName();
971       Вызывает Cloth.AddWeightMap(WeightMapName)
972       Объявляет — TArrayView<float> OutWeightMap = Cloth.GetWeightMap(WeightMapName);
974       Перебор — for (const int32 MeshVertexIndex : Mesh2D.VertexIndicesItr())
976         Объявляет — float VertexWeight;
977         Вызывает WeightMapAttribute->GetValue(MeshVertexIndex, &VertexWeight)
979         Объявляет — const int32 ClothVertexIndex = OutDynamicMeshToClothVertexMap[MeshVertexIndex];
980         Записывает в OutWeightMap[ClothVertexIndex] значение VertexWeight
```

<a id="sym-113617"></a>

## UE::Chaos::ClothAsset::FClothGeometryTools::BuildSimMeshFromDynamicMesh

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothGeometryTools.cpp, строка 989 · function

```
void UE::Chaos::ClothAsset::FClothGeometryTools::BuildSimMeshFromDynamicMesh(const TSharedRef<FManagedArrayCollection> & ClothCollection,const UE::Geometry::FDynamicMesh3 & DynamicMesh,int32 UVChannelIndex,const FVector2f & UVScale,bool bAppend,bool bImportNormals,TArray<int32> * OutSim2DToSourceIndex)
```

AST · строки 989–1082

```
994 Объявляет — using namespace Private::SimMeshBuilder;
996 Если (!bAppend)
998   Вызывает DeleteSimMesh(ClothCollection)
1000   Если (OutSim2DToSourceIndex)
1002     Вызывает OutSim2DToSourceIndex->Reset()
1006 Объявляет — const UE::Geometry::FDynamicMeshAttributeSet* const AttributeSet = DynamicMesh.Attributes();
1007 Объявляет — const UE::Geometry::FDynamicMeshUVOverlay* const UVOverlay = AttributeSet ? AttributeSet->GetUVLayer(UVChannelIndex) : nullptr;
1008 Объявляет — const UE::Geometry::FDynamicMeshVertexSkinWeightsAttribute* SkinWeights = AttributeSet ? AttributeSet->GetSkinWeightsAttribute(FName("Default")) : nullptr;
1009 Объявляет — const UE::Geometry::FNonManifoldMappingSupport NonManifoldMapping(DynamicMesh);
1011 Объявляет — TArray<FIsland> Islands;
1012 Если (UVOverlay)
1014   Вызывает BuildIslandsFromDynamicMeshUVs(*UVOverlay, UVScale, bImportNormals, Islands)
1016 Иначе
1018   Вызывает UnwrapDynamicMesh(DynamicMesh, bImportNormals, Islands)
1021 Объявляет — FCollectionClothFacade Cloth(ClothCollection);
1022 Объявляет — const int32 PatternIndexOffset = bAppend ? Cloth.GetNumSimPatterns() : 0;
1023 Перебор — for (FIsland& Island : Islands)
1025   Если (Island.Indices.Num() && Island.Positions2D.Num() && Island.Positions3D.Num())
1027     Объявляет — FCollectionClothSimPatternFacade Pattern = Cloth.AddGetSimPattern();
1028     Объявляет — const int32 VertexOffset = Cloth.GetNumSimVertices3D();
1029     Вызывает Pattern.Initialize(Island.Positions2D, Island.Positions3D, Island.Indices, INDEX_NONE, Island.Normals)
1032     Если (SkinWeights)
1034       Объявляет — TArrayView<TArray<int32>> BoneIndices = Cloth.GetSimBoneIndices();
1035       Объявляет — TArrayView<TArray<float>> BoneWeights = Cloth.GetSimBoneWeights();
1036       Объявляет — const int32 VertexCount = Island.Positions3D.Num();
1037       Цикл — for (int32 VertexIndex = 0; VertexIndex < VertexCount; ++VertexIndex)
1039         Вызывает SkinWeights->GetValue(Island.PositionToSourceIndex[VertexIndex], BoneIndices[VertexIndex + VertexOffset], BoneWeights[VertexIndex + VertexOffset])
1044     Если (AttributeSet)
1046       Цикл — for (int32 WeightMapLayerIndex = 0; WeightMapLayerIndex < AttributeSet->NumWeightLayers(); ++WeightMapLayerIndex)
1048         Если (const UE::Geometry::FDynamicMeshWeightAttribute* const WeightMapAttribute = AttributeSet->GetWeightLayer(WeightMapLayerIndex))
1050           Объявляет — const FName WeightMapName = WeightMapAttribute->GetName();
1051           Вызывает Cloth.AddWeightMap(WeightMapName)
1052           Объявляет — TArrayView<float> OutWeightMap = Cloth.GetWeightMap(WeightMapName);
1054           Цикл — for (int32 VertexIndex = 0; VertexIndex < Island.Positions3D.Num(); ++VertexIndex)
1056             Объявляет — float VertexWeight;
1057             Вызывает WeightMapAttribute->GetValue(Island.PositionToSourceIndex[VertexIndex], &VertexWeight)
1058             Записывает в OutWeightMap[VertexIndex + VertexOffset] значение VertexWeight
1065     Если (OutSim2DToSourceIndex)
1067       Вызывает OutSim2DToSourceIndex->Reserve(OutSim2DToSourceIndex->Num() + Island.PositionToSourceIndex.Num())
1068       Цикл — for (int32 VertexIndex = 0; VertexIndex < Island.PositionToSourceIndex.Num(); ++VertexIndex)
1070         Вызывает OutSim2DToSourceIndex->Add(NonManifoldMapping.GetOriginalNonManifoldVertexID(Island.PositionToSourceIndex[VertexIndex]))
1076 Объявляет — TArray<FSeam> Seams;
1077 Вызывает BuildSeams(Islands, DynamicMesh, PatternIndexOffset, Seams)
1078 Перебор — for (const FSeam& Seam : Seams)
1080   Вызывает AddSeam(Cloth, Seam)
```

<a id="sym-113618"></a>

## UE::Chaos::ClothAsset::FClothGeometryTools::CleanupAndCompactMesh

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothGeometryTools.cpp, строка 1084 · function

```
void UE::Chaos::ClothAsset::FClothGeometryTools::CleanupAndCompactMesh(const TSharedRef<FManagedArrayCollection> & ClothCollection)
```

AST · строки 1084–1295

```
1086 Объявляет — FCollectionClothFacade Cloth(ClothCollection);
1088 Объявляет — TArray<int32> SimPatternsToRemove;
1089 Цикл — for (int32 PatternIndex = 0; PatternIndex < Cloth.GetNumSimPatterns(); ++PatternIndex)
1091   Объявляет — FCollectionClothSimPatternFacade Pattern = Cloth.GetSimPattern(PatternIndex);
1094   Объявляет — TArray<int32> FacesToRemove;
1095   Объявляет — TConstArrayView<FIntVector3> SimIndices3D = Pattern.GetSimIndices3D();
1096   Объявляет — TConstArrayView<FIntVector3> SimIndices2D = Pattern.GetSimIndices2D();
1097   Цикл — for (int32 FaceIndex = 0; FaceIndex < SimIndices3D.Num(); ++FaceIndex)
1099     Если (SimIndices3D[FaceIndex][0] == INDEX_NONE || SimIndices3D[FaceIndex][1] == INDEX_NONE || SimIndices3D[FaceIndex][2] == INDEX_NONE || SimIndices2D[FaceIndex][0] == INDEX_NONE || SimIndices2D[FaceIndex][1] == INDEX_NONE || SimIndices2D[FaceIndex][2] == INDEX_NONE || SimIndices3D[FaceIndex][0] == SimIndices3D[FaceIndex][1] || SimIndices3D[FaceIndex][0] == SimIndices3D[FaceIndex][2] || SimIndices3D[FaceIndex][1] == SimIndices3D[FaceIndex][2] || SimIndices2D[FaceIndex][0] == SimIndices2D[FaceIndex][1] || SimIndices2D[FaceIndex][0] == SimIndices2D[FaceIndex][2] || SimIndices2D[FaceIndex][1] == SimIndices2D[FaceIndex][2])
1115       Вызывает FacesToRemove.Add(FaceIndex)
1119   Если (FacesToRemove.Num())
1121     Вызывает Pattern.RemoveSimFaces(FacesToRemove)
1126   Объявляет — TConstArrayView<FIntVector3> SimIndices2D = Pattern.GetSimIndices2D();
1127   Объявляет — const int32 SimVertex2DOffset = Pattern.GetSimVertices2DOffset();
1128   Объявляет — TBitArray SimVertex2DToRemove;
1129   Вызывает SimVertex2DToRemove.Init(true, Pattern.GetNumSimVertices2D())
1130   Перебор — for (const FIntVector3& Face : SimIndices2D)
1132     Записывает в SimVertex2DToRemove[Face[0] - SimVertex2DOffset] значение false
1133     Записывает в SimVertex2DToRemove[Face[1] - SimVertex2DOffset] значение false
1134     Записывает в SimVertex2DToRemove[Face[2] - SimVertex2DOffset] значение false
1137   Объявляет — TArray<int32> SimVertex2DToRemoveList;
1138   Цикл — for (TConstSetBitIterator ToRemoveIter(SimVertex2DToRemove); ToRemoveIter; ++ToRemoveIter)
1140     Вызывает SimVertex2DToRemoveList.Add(ToRemoveIter.GetIndex())
1143   Если (SimVertex2DToRemoveList.Num())
1145     Вызывает Pattern.RemoveSimVertices2D(SimVertex2DToRemoveList)
1149   Если (Pattern.IsEmpty())
1151     Вызывает SimPatternsToRemove.Add(PatternIndex)
1154 Если (!SimPatternsToRemove.IsEmpty())
1156   Вызывает Cloth.RemoveSimPatterns(SimPatternsToRemove)
1161 Объявляет — TConstArrayView<FIntVector3> SimIndices3D = Cloth.GetSimIndices3D();
1162 Объявляет — TBitArray SimVertex3DToRemove;
1163 Вызывает SimVertex3DToRemove.Init(true, Cloth.GetNumSimVertices3D())
1164 Перебор — for (const FIntVector3& Face : SimIndices3D)
1166   Записывает в SimVertex3DToRemove[Face[0]] значение false
1167   Записывает в SimVertex3DToRemove[Face[1]] значение false
1168   Записывает в SimVertex3DToRemove[Face[2]] значение false
1171 Объявляет — TArray<int32> SimVertex3DToRemoveList;
1172 Цикл — for (TConstSetBitIterator ToRemoveIter(SimVertex3DToRemove); ToRemoveIter; ++ToRemoveIter)
1174   Вызывает SimVertex3DToRemoveList.Add(ToRemoveIter.GetIndex())
1177 Если (SimVertex3DToRemoveList.Num())
1179   Вызывает Cloth.RemoveSimVertices3D(SimVertex3DToRemoveList)
1186 Вызывает Cloth.CompactSimVertex2DLookup()
1188 Объявляет — TArrayView<TArray<int32>> TetherKinematicIndex = Cloth.GetTetherKinematicIndex();
1189 Объявляет — TArrayView<TArray<float>> TetherReferenceLength = Cloth.GetTetherReferenceLength();
1190 Объявляет — const int32 NumVertices = TetherKinematicIndex.Num();
1191 Цикл — for (int32 VertexIdx = 0; VertexIdx < NumVertices; ++VertexIdx)
1193   Цикл — for (int32 TetherIdx = 0; TetherIdx < TetherKinematicIndex[VertexIdx].Num(); )
1195     Если (TetherKinematicIndex[VertexIdx][TetherIdx] == INDEX_NONE)
1197       Вызывает TetherKinematicIndex[VertexIdx].RemoveAtSwap(TetherIdx)
1198       Вызывает TetherReferenceLength[VertexIdx].RemoveAtSwap(TetherIdx)
1199       Переходит к следующей итерации — continue;
1201     Операция — ++TetherIdx
1206 Объявляет — TArray<int32> SeamsToRemove;
1207 Цикл — for (int32 SeamIndex = 0; SeamIndex < Cloth.GetNumSeams(); ++SeamIndex)
1209   Объявляет — FCollectionClothSeamFacade Seam = Cloth.GetSeam(SeamIndex);
1210   Вызывает Seam.CleanupAndCompact()
1211   Если (Seam.GetNumSeamStitches() == 0)
1213     Вызывает SeamsToRemove.Add(SeamIndex)
1216 Если (!SeamsToRemove.IsEmpty())
1218   Вызывает Cloth.RemoveSeams(SeamsToRemove)
1220 Вызывает Cloth.CompactSeamStitchLookup()
1223 Объявляет — TArray<int32> RenderPatternsToRemove;
1224 Цикл — for (int32 PatternIndex = 0; PatternIndex < Cloth.GetNumRenderPatterns(); ++PatternIndex)
1226   Объявляет — FCollectionClothRenderPatternFacade Pattern = Cloth.GetRenderPattern(PatternIndex);
1229   Объявляет — TArray<int32> FacesToRemove;
1230   Объявляет — TConstArrayView<FIntVector3> RenderIndices = Pattern.GetRenderIndices();
1231   Цикл — for (int32 FaceIndex = 0; FaceIndex < RenderIndices.Num(); ++FaceIndex)
1233     Если (RenderIndices[FaceIndex][0] == INDEX_NONE || RenderIndices[FaceIndex][1] == INDEX_NONE || RenderIndices[FaceIndex][2] == INDEX_NONE || RenderIndices[FaceIndex][0] == RenderIndices[FaceIndex][1] || RenderIndices[FaceIndex][0] == RenderIndices[FaceIndex][2] || RenderIndices[FaceIndex][1] == RenderIndices[FaceIndex][2])
1241       Вызывает FacesToRemove.Add(FaceIndex)
1245   Если (FacesToRemove.Num())
1247     Вызывает Pattern.RemoveRenderFaces(FacesToRemove)
1253   Объявляет — TConstArrayView<FIntVector3> RenderIndices = Pattern.GetRenderIndices();
1254   Объявляет — const int32 RenderVertexOffset = Pattern.GetRenderVerticesOffset();
1255   Объявляет — TBitArray RenderVertexToRemove;
1256   Вызывает RenderVertexToRemove.Init(true, Pattern.GetNumRenderVertices())
1257   Перебор — for (const FIntVector3& Face : RenderIndices)
1259     Записывает в RenderVertexToRemove[Face[0] - RenderVertexOffset] значение false
1260     Записывает в RenderVertexToRemove[Face[1] - RenderVertexOffset] значение false
1261     Записывает в RenderVertexToRemove[Face[2] - RenderVertexOffset] значение false
1264   Объявляет — TArray<int32> RenderVertexToRemoveList;
1265   Цикл — for (TConstSetBitIterator ToRemoveIter(RenderVertexToRemove); ToRemoveIter; ++ToRemoveIter)
1267     Вызывает RenderVertexToRemoveList.Add(ToRemoveIter.GetIndex())
1270   Если (RenderVertexToRemoveList.Num())
1272     Вызывает Pattern.RemoveRenderVertices(RenderVertexToRemoveList)
1276   Если (Pattern.IsEmpty())
1278     Вызывает RenderPatternsToRemove.Add(PatternIndex)
1281 Если (!RenderPatternsToRemove.IsEmpty())
1283   Вызывает Cloth.RemoveRenderPatterns(RenderPatternsToRemove)
1285 Ветка препроцессора — #if DO_ENSURE
1286   Цикл — for (int32 SeamIndex = 0; SeamIndex < Cloth.GetNumSeams(); ++SeamIndex)
1288     Вызывает Cloth.GetSeam(SeamIndex).ValidateSeam()
1291 Объявляет — ::Chaos::Softs::FEmbeddedSpringFacade SpringFacade(ClothCollection.Get(), ClothCollectionGroup::SimVertices3D);
1292 Вызывает SpringFacade.CleanupAndCompactInvalidSprings()
1294 Вызывает Cloth.CompactSimMorphTargets()
```

<a id="sym-113619"></a>

## UE::Chaos::ClothAsset::FClothGeometryTools::StripUnusedUserAttributes

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothGeometryTools.cpp, строка 1297 · function

```
void UE::Chaos::ClothAsset::FClothGeometryTools::StripUnusedUserAttributes(const TSharedRef<FManagedArrayCollection> & ClothCollection,bool bStripUnusedSimWeightMaps,const TArray<FName> & ExtraSimWeightMaps,bool bStripUnusedSets,const TArray<FName> & ExtraSets,bool bStripUnusedFaceIntMaps,const TArray<FName> & ExtraFaceIntMaps,bool bStripUnusedRenderWeightMaps,const TArray<FName> & ExtraRenderWeightMaps)
```

AST · строки 1297–1367

```
1299 Объявляет — const ::Chaos::Softs::FCollectionPropertyConstFacade Properties(ClothCollection);
1300 Объявляет — FCollectionClothFacade Cloth(ClothCollection);
1302 Объявляет — auto IsNameUsedInProperties = [&Properties](const FName& WeightMapName)->bool { for (int32 PropertyIndex = 0; PropertyIndex < Properties.Num(); ++PropertyIndex) { if (Properties.GetStringValue(PropertyIndex) == WeightMapName) { return true; } } return false; };
1314 Объявляет — auto IsNameReserved = [&Properties](const FName& WeightMapName)->bool { return WeightMapName.ToString().StartsWith(TEXT("_")); };
1319 Если (bStripUnusedSimWeightMaps)
1321   Объявляет — const TArray<FName> WeightMapNames = Cloth.GetWeightMapNames();
1322   Перебор — for (const FName& WeightMapName : WeightMapNames)
1324     Если (!(IsNameUsedInProperties(WeightMapName) || IsNameReserved(WeightMapName) || ExtraSimWeightMaps.Contains(WeightMapName)))
1326       Вызывает Cloth.RemoveWeightMap(WeightMapName)
1331 Если (bStripUnusedSets)
1333   Объявляет — FCollectionClothSelectionFacade Selection(ClothCollection);
1334   Объявляет — const TArray<FName> SelectionNames = Selection.GetNames();
1335   Перебор — for (const FName& SelectionName : SelectionNames)
1337     Если (!(IsNameUsedInProperties(SelectionName) || IsNameReserved(SelectionName) || ExtraSets.Contains(SelectionName)))
1339       Вызывает Selection.RemoveSelectionSet(SelectionName)
1344 Если (bStripUnusedFaceIntMaps)
1346   Объявляет — const TArray<FName> FaceIntMapNames = Cloth.GetUserDefinedAttributeNames<int32>(ClothCollectionGroup::SimFaces);
1347   Перебор — for (const FName& FaceIntMapName : FaceIntMapNames)
1349     Если (!(IsNameUsedInProperties(FaceIntMapName) || IsNameReserved(FaceIntMapName) || ExtraFaceIntMaps.Contains(FaceIntMapName)))
1351       Вызывает Cloth.RemoveUserDefinedAttribute(FaceIntMapName, ClothCollectionGroup::SimFaces)
1356 Если (bStripUnusedRenderWeightMaps)
1358   Объявляет — const TArray<FName> WeightMapNames = Cloth.GetUserDefinedAttributeNames<float>(ClothCollectionGroup::RenderVertices);
1359   Перебор — for (const FName& WeightMapName : WeightMapNames)
1361     Если (!(IsNameUsedInProperties(WeightMapName) || IsNameReserved(WeightMapName) || ExtraRenderWeightMaps.Contains(WeightMapName)))
1363       Вызывает Cloth.RemoveUserDefinedAttribute(WeightMapName, ClothCollectionGroup::RenderVertices)
```

<a id="sym-113620"></a>

## UE::Chaos::ClothAsset::FClothGeometryTools::StripUnusedUserAttributes::__anon80a1af4d0602

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothGeometryTools.cpp, строка 1303 · function

```
bool UE::Chaos::ClothAsset::FClothGeometryTools::StripUnusedUserAttributes::__anon80a1af4d0602(const FName& WeightMapName)
```

Лямбда AST · строки 1303–1312

```
1302 Захват лямбды — [&Properties]
1304 Цикл — for (int32 PropertyIndex = 0; PropertyIndex < Properties.Num(); ++PropertyIndex)
1306   Если (Properties.GetStringValue(PropertyIndex) == WeightMapName)
1308     Возвращает true
1311 Возвращает false
```

<a id="sym-113621"></a>

## UE::Chaos::ClothAsset::FClothGeometryTools::StripUnusedUserAttributes::__anon80a1af4d0702

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothGeometryTools.cpp, строка 1315 · function

```
bool UE::Chaos::ClothAsset::FClothGeometryTools::StripUnusedUserAttributes::__anon80a1af4d0702(const FName& WeightMapName)
```

Лямбда AST · строки 1315–1317

```
1314 Захват лямбды — [&Properties]
1316 Возвращает WeightMapName.ToString().StartsWith(TEXT("_"))
```

<a id="sym-113622"></a>

## UE::Chaos::ClothAsset::FClothGeometryTools::BuildConnectedSeams

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothGeometryTools.cpp, строка 1369 · function

```
void UE::Chaos::ClothAsset::FClothGeometryTools::BuildConnectedSeams(const TArray<FIntVector2> & InputStitches,const UE::Geometry::FDynamicMesh3 & Mesh,TArray<TArray<FIntVector2>> & Seams)
```

AST · строки 1369–1440

```
1373 Объявляет — TArray<FIntVector2> Stitches = InputStitches;
1376 Вызывает Stitches.SetNum(Algo::RemoveIf(Stitches, [](const FIntVector2& Stitch) { return Stitch[0] == INDEX_NONE || Stitch[1] == INDEX_NONE; }))
1381 Цикл с условием — while (Stitches.Num() > 0)
1383   Объявляет — TArray<FIntVector2> Seam;
1385   Объявляет — const FIntVector2 FirstStitch = Stitches.Last();
1386   Вызывает Seam.Add(FirstStitch)
1387   Вызывает Stitches.RemoveAt(Stitches.Num() - 1)
1389   Объявляет — FIntVector2 CurrStitch = FirstStitch;
1390   Объявляет — bool bFoundNextStitch = true;
1391   Объявляет — bool bReverseSearch = false;
1392   Цикл с условием — while (Stitches.Num() > 0 && (bFoundNextStitch || !bReverseSearch))
1394     Записывает в bFoundNextStitch значение false
1396     Цикл — for (int32 TestStitchIndex = 0; TestStitchIndex < Stitches.Num(); ++TestStitchIndex)
1398       Объявляет — FIntVector2 TestStitch = Stitches[TestStitchIndex];
1402       Объявляет — const int32 A = CurrStitch[0];
1403       Объявляет — const int32 B = CurrStitch[1];
1404       Объявляет — const int32 C = TestStitch[0];
1405       Объявляет — const int32 D = TestStitch[1];
1407       Если (Mesh.FindEdge(A, C) != UE::Geometry::FDynamicMesh3::InvalidID && Mesh.FindEdge(B, D) != UE::Geometry::FDynamicMesh3::InvalidID)
1409         Вызывает Seam.Add(TestStitch)
1410         Записывает в bFoundNextStitch значение true
1412       Иначе
1412         Если (Mesh.FindEdge(A, D) != UE::Geometry::FDynamicMesh3::InvalidID && Mesh.FindEdge(B, C) != UE::Geometry::FDynamicMesh3::InvalidID)
1414           Вызывает Swap(TestStitch[0], TestStitch[1])
1415           Вызывает Seam.Add(TestStitch)
1416           Записывает в bFoundNextStitch значение true
1419       Если (bFoundNextStitch)
1421         Вызывает Stitches.RemoveAt(TestStitchIndex)
1422         Записывает в CurrStitch значение TestStitch
1423         Выходит из ближайшего цикла или switch — break;
1428     Если (!bFoundNextStitch && !bReverseSearch)
1430       Вызывает Algo::Reverse(Seam)
1431       Записывает в bReverseSearch значение true
1432       Записывает в bFoundNextStitch значение true
1433       Записывает в CurrStitch значение FirstStitch
1438   Вызывает Seams.Add(Seam)
```

<a id="sym-113623"></a>

## UE::Chaos::ClothAsset::FClothGeometryTools::BuildConnectedSeams::__anon80a1af4d0802

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothGeometryTools.cpp, строка 1377 · function

```
UE::Chaos::ClothAsset::FClothGeometryTools::BuildConnectedSeams::__anon80a1af4d0802(const FIntVector2& Stitch)
```

Лямбда AST · строки 1377–1379

```
1376 Захват лямбды — []
1378 Возвращает Stitch[0] == INDEX_NONE || Stitch[1] == INDEX_NONE
```

<a id="sym-113624"></a>

## UE::Chaos::ClothAsset::FClothGeometryTools::BuildConnectedSeams2D

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothGeometryTools.cpp, строка 1443 · function

```
void UE::Chaos::ClothAsset::FClothGeometryTools::BuildConnectedSeams2D(const TSharedRef<const FManagedArrayCollection> & ClothCollection,int32 SeamIndex,const UE::Geometry::FDynamicMesh3 & Mesh,TArray<TArray<FIntVector2>> & Seams)
```

AST · строки 1443–1459

```
1448 Объявляет — using namespace UE::Geometry;
1450 Объявляет — FNonManifoldMappingSupport NonManifold(Mesh);
1451 Вызывает checkf(!NonManifold.IsNonManifoldVertexInSource(), TEXT("Cloth source is non-manifold. Cannot use FDynamicMesh to build connected seams"))
1453 Объявляет — const FCollectionClothConstFacade ClothFacade(ClothCollection);
1454 Объявляет — const FCollectionClothSeamConstFacade SeamFacade = ClothFacade.GetSeam(SeamIndex);
1456 Объявляет — const TArray<FIntVector2> Stitches(SeamFacade.GetSeamStitch2DEndIndices());
1458 Вызывает BuildConnectedSeams(Stitches, Mesh, Seams)
```

<a id="sym-113625"></a>

## UE::Chaos::ClothAsset::FClothGeometryTools::SampleVertices

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothGeometryTools.cpp, строка 1461 · function

```
void UE::Chaos::ClothAsset::FClothGeometryTools::SampleVertices(const TConstArrayView<FVector3f> VertexPositions,float CullDiameterSq,TSet<int32> & OutVertexSet)
```

AST · строки 1461–1489

```
1463 Вызывает check(CullDiameterSq > 0.0f)
1465 Объявляет — TArray<bool> VertexIsValid;
1466 Вызывает VertexIsValid.Init(true, VertexPositions.Num())
1468 Цикл — for (int32 Index = 0; Index < VertexPositions.Num(); ++Index)
1470   Если (!VertexIsValid[Index])
1472     Переходит к следующей итерации — continue;
1474   Вызывает OutVertexSet.Add(Index)
1476   Объявляет — const FVector3f& Pos0 = VertexPositions[Index];
1477   Цикл — for (int32 CompareIndex = Index + 1; CompareIndex < VertexPositions.Num(); ++CompareIndex)
1479     Если (!VertexIsValid[CompareIndex])
1481       Переходит к следующей итерации — continue;
1483     Если (FVector3f::DistSquared(Pos0, VertexPositions[CompareIndex]) < CullDiameterSq)
1485       Записывает в VertexIsValid[CompareIndex] значение false
```

<a id="sym-113626"></a>

## UE::Chaos::ClothAsset::FClothGeometryTools::ConvertSelectionToNewGroupType

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothGeometryTools.cpp, строка 1491 · function

```
bool UE::Chaos::ClothAsset::FClothGeometryTools::ConvertSelectionToNewGroupType(const TSharedRef<const FManagedArrayCollection> & ClothCollection,const FName & SelectionName,const FName & GroupName,bool bSecondarySelection,TSet<int32> & OutSelectionSet)
```

AST с фрагментами · строки 1491–1711

```
1493 Объявляет — FCollectionClothSelectionConstFacade SelectionFacade(ClothCollection);
1494 Объявляет — FCollectionClothConstFacade ClothFacade(ClothCollection);
1495 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (!SelectionFacade.IsValid() || !ClothFacade.IsValid() || (bSecondarySelection ? !SelectionFacade.HasSelectionSecondarySet(SelectionName) : !SelectionFacade.HasSelection(SelectionName)))
1498 Возвращает false
1501 Объявляет — const TSet<int32>& OrigSelectionSet = bSecondarySelection ? SelectionFacade.GetSelectionSecondarySet(SelectionName) : SelectionFacade.GetSelectionSet(SelectionName);
1502 Объявляет — const FName OrigSelectionGroup = bSecondarySelection ? SelectionFacade.GetSelectionSecondaryGroup(SelectionName) : SelectionFacade.GetSelectionGroup(SelectionName);
1503 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS if (OrigSelectionGroup == GroupName)
1507 Записывает в OutSelectionSet значение OrigSelectionSet
1508 Возвращает true
1511 Объявляет — auto ConvertVerticesToFaces = [&OrigSelectionSet, &OutSelectionSet](const TConstArrayView<FIntVector3>& Indices) { OutSelectionSet.Reset(); OutSelectionSet.Reserve(OrigSelectionSet.Num()); for (int32 FaceIndex = 0; FaceIndex < Indices.Num(); ++FaceIndex) { const FIntVector3& Element = Indices[FaceIndex]; if (OrigSelectionSet.Contains(Element[0]) && OrigSelectionSet.Contains(Element[1]) && OrigSelectionSet.Contains(Element[2])) { OutSelectionSet.Add(FaceIndex); } } };
1528 Объявляет — auto ConvertFacesToVertices = [&OrigSelectionSet, &OutSelectionSet](const TConstArrayView<FIntVector3>& Indices) { OutSelectionSet.Reset(); OutSelectionSet.Reserve(OrigSelectionSet.Num()); for (const int32 FaceIndex : OrigSelectionSet) { if (Indices.IsValidIndex(FaceIndex)) { OutSelectionSet.Add(Indices[FaceIndex][0]); OutSelectionSet.Add(Indices[FaceIndex][1]); OutSelectionSet.Add(Indices[FaceIndex][2]); } } };
1543 Объявляет — auto AppendElementRange = [&OutSelectionSet](const int32 StartIndex, const int32 NumElements) { OutSelectionSet.Reserve(OutSelectionSet.Num() + NumElements); for (int32 ElemIndex = StartIndex; ElemIndex < StartIndex + NumElements; ++ElemIndex) { OutSelectionSet.Add(ElemIndex); } };
1552 Если (OrigSelectionGroup == ClothCollectionGroup::SimVertices2D)
1554   Если (GroupName == ClothCollectionGroup::SimFaces)
1556     Вызывает ConvertVerticesToFaces(ClothFacade.GetSimIndices2D())
1557     Возвращает true
1559   Иначе
1559     Если (GroupName == ClothCollectionGroup::SimVertices3D)
1561       Объявляет — const TConstArrayView<int32> SimVertex3DLookup = ClothFacade.GetSimVertex3DLookup();
1562       Вызывает OutSelectionSet.Reset()
1563       Вызывает OutSelectionSet.Reserve(OrigSelectionSet.Num())
1564       Перебор — for (const int32 OrigSelection : OrigSelectionSet)
1566         Если (SimVertex3DLookup.IsValidIndex(OrigSelection))
1568           Вызывает OutSelectionSet.Add(SimVertex3DLookup[OrigSelection])
1571       Возвращает true
1574 Иначе
1574   Если (OrigSelectionGroup == ClothCollectionGroup::SimVertices3D)
1576     Если (GroupName == ClothCollectionGroup::SimFaces)
1578       Вызывает ConvertVerticesToFaces(ClothFacade.GetSimIndices3D())
1579       Возвращает true
1581     Иначе
1581       Если (GroupName == ClothCollectionGroup::SimVertices2D)
1583         Объявляет — const TConstArrayView<TArray<int32>> SimVertex2DLookup = ClothFacade.GetSimVertex2DLookup();
1584         Вызывает OutSelectionSet.Reset()
1585         Вызывает OutSelectionSet.Reserve(OrigSelectionSet.Num())
1586         Перебор — for (const int32 OrigSelection : OrigSelectionSet)
1588           Если (SimVertex2DLookup.IsValidIndex(OrigSelection))
1590             Перебор — for (const int32 Vertex2D : SimVertex2DLookup[OrigSelection])
1592               Вызывает OutSelectionSet.Add(Vertex2D)
1596         Возвращает true
1599   Иначе
1599     Если (OrigSelectionGroup == ClothCollectionGroup::SimFaces)
1601       Если (GroupName == ClothCollectionGroup::SimVertices2D)
1603         Вызывает ConvertFacesToVertices(ClothFacade.GetSimIndices2D())
1604         Возвращает true
1606       Иначе
1606         Если (GroupName == ClothCollectionGroup::SimVertices3D)
1608           Вызывает ConvertFacesToVertices(ClothFacade.GetSimIndices3D())
1609           Возвращает true
1612     Иначе
1612       Если (OrigSelectionGroup == ClothCollectionGroup::SimPatterns)
1614         Объявляет — const int32 NumSimPatterns = ClothFacade.GetNumSimPatterns();
1615         Если (GroupName == ClothCollectionGroup::SimFaces)
1617           Вызывает OutSelectionSet.Reset()
1618           Перебор — for (const int32 PatternIndex : OrigSelectionSet)
1620             Если (PatternIndex >= 0 && PatternIndex < NumSimPatterns)
1622               Объявляет — const FCollectionClothSimPatternConstFacade PatternFacade = ClothFacade.GetSimPattern(PatternIndex);
1623               Вызывает AppendElementRange(PatternFacade.GetSimFacesOffset(), PatternFacade.GetNumSimFaces())
1626           Возвращает true
1628         Иначе
1628           Если (GroupName == ClothCollectionGroup::SimVertices2D)
1630             Вызывает OutSelectionSet.Reset()
1631             Перебор — for (const int32 PatternIndex : OrigSelectionSet)
1633               Если (PatternIndex >= 0 && PatternIndex < NumSimPatterns)
1635                 Объявляет — const FCollectionClothSimPatternConstFacade PatternFacade = ClothFacade.GetSimPattern(PatternIndex);
1636                 Вызывает AppendElementRange(PatternFacade.GetSimVertices2DOffset(), PatternFacade.GetNumSimVertices2D())
1639             Возвращает true
1641           Иначе
1641             Если (GroupName == ClothCollectionGroup::SimVertices3D)
1643               Вызывает OutSelectionSet.Reset()
1644               Перебор — for (const int32 PatternIndex : OrigSelectionSet)
1646                 Если (PatternIndex >= 0 && PatternIndex < NumSimPatterns)
1648                   Объявляет — const FCollectionClothSimPatternConstFacade PatternFacade = ClothFacade.GetSimPattern(PatternIndex);
1649                   Вызывает OutSelectionSet.Reserve(OutSelectionSet.Num() + PatternFacade.GetNumSimVertices2D())
1651                   Объявляет — const TConstArrayView<FIntVector> SimIndices3D = PatternFacade.GetSimIndices3D();
1652                   Перебор — for (const FIntVector& Indices : SimIndices3D)
1654                     Вызывает OutSelectionSet.Add(Indices[0])
1655                     Вызывает OutSelectionSet.Add(Indices[1])
1656                     Вызывает OutSelectionSet.Add(Indices[2])
1660               Возвращает true
1663       Иначе
1663         Если (OrigSelectionGroup == ClothCollectionGroup::RenderVertices)
1665           Если (GroupName == ClothCollectionGroup::RenderFaces)
1667             Вызывает ConvertVerticesToFaces(ClothFacade.GetRenderIndices())
1668             Возвращает true
1671         Иначе
1671           Если (OrigSelectionGroup == ClothCollectionGroup::RenderFaces)
1673             Если (GroupName == ClothCollectionGroup::RenderVertices)
1675               Вызывает ConvertFacesToVertices(ClothFacade.GetRenderIndices())
1676               Возвращает true
1679           Иначе
1679             Если (OrigSelectionGroup == ClothCollectionGroup::RenderPatterns)
1681               Объявляет — const int32 NumRenderPatterns = ClothFacade.GetNumRenderPatterns();
1682               Если (GroupName == ClothCollectionGroup::RenderFaces)
1684                 Вызывает OutSelectionSet.Reset()
1685                 Перебор — for (const int32 PatternIndex : OrigSelectionSet)
1687                   Если (PatternIndex >= 0 && PatternIndex < NumRenderPatterns)
1689                     Объявляет — const FCollectionClothRenderPatternConstFacade PatternFacade = ClothFacade.GetRenderPattern(PatternIndex);
1690                     Вызывает AppendElementRange(PatternFacade.GetRenderFacesOffset(), PatternFacade.GetNumRenderFaces())
1693                 Возвращает true
1695               Иначе
1695                 Если (GroupName == ClothCollectionGroup::RenderVertices)
1697                   Вызывает OutSelectionSet.Reset()
1698                   Перебор — for (const int32 PatternIndex : OrigSelectionSet)
1700                     Если (PatternIndex >= 0 && PatternIndex < NumRenderPatterns)
1702                       Объявляет — const FCollectionClothRenderPatternConstFacade PatternFacade = ClothFacade.GetRenderPattern(PatternIndex);
1703                       Вызывает AppendElementRange(PatternFacade.GetRenderVerticesOffset(), PatternFacade.GetNumRenderVertices())
1706                   Возвращает true
1710 Возвращает false
```

<a id="sym-113627"></a>

## UE::Chaos::ClothAsset::FClothGeometryTools::ConvertSelectionToNewGroupType::__anon80a1af4d0902

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothGeometryTools.cpp, строка 1512 · function

```
UE::Chaos::ClothAsset::FClothGeometryTools::ConvertSelectionToNewGroupType::__anon80a1af4d0902(const TConstArrayView<FIntVector3>& Indices)
```

Лямбда AST · строки 1512–1525

```
1511 Захват лямбды — [&OrigSelectionSet, &OutSelectionSet]
1513 Вызывает OutSelectionSet.Reset()
1514 Вызывает OutSelectionSet.Reserve(OrigSelectionSet.Num())
1515 Цикл — for (int32 FaceIndex = 0; FaceIndex < Indices.Num(); ++FaceIndex)
1517   Объявляет — const FIntVector3& Element = Indices[FaceIndex];
1518   Если (OrigSelectionSet.Contains(Element[0]) && OrigSelectionSet.Contains(Element[1]) && OrigSelectionSet.Contains(Element[2]))
1522     Вызывает OutSelectionSet.Add(FaceIndex)
```

<a id="sym-113628"></a>

## UE::Chaos::ClothAsset::FClothGeometryTools::ConvertSelectionToNewGroupType::__anon80a1af4d0a02

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothGeometryTools.cpp, строка 1529 · function

```
UE::Chaos::ClothAsset::FClothGeometryTools::ConvertSelectionToNewGroupType::__anon80a1af4d0a02(const TConstArrayView<FIntVector3>& Indices)
```

Лямбда AST · строки 1529–1541

```
1528 Захват лямбды — [&OrigSelectionSet, &OutSelectionSet]
1530 Вызывает OutSelectionSet.Reset()
1531 Вызывает OutSelectionSet.Reserve(OrigSelectionSet.Num())
1532 Перебор — for (const int32 FaceIndex : OrigSelectionSet)
1534   Если (Indices.IsValidIndex(FaceIndex))
1536     Вызывает OutSelectionSet.Add(Indices[FaceIndex][0])
1537     Вызывает OutSelectionSet.Add(Indices[FaceIndex][1])
1538     Вызывает OutSelectionSet.Add(Indices[FaceIndex][2])
```

<a id="sym-113629"></a>

## UE::Chaos::ClothAsset::FClothGeometryTools::ConvertSelectionToNewGroupType::__anon80a1af4d0b02

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothGeometryTools.cpp, строка 1544 · function

```
UE::Chaos::ClothAsset::FClothGeometryTools::ConvertSelectionToNewGroupType::__anon80a1af4d0b02(const int32 StartIndex, const int32 NumElements)
```

Лямбда AST · строки 1544–1550

```
1543 Захват лямбды — [&OutSelectionSet]
1545 Вызывает OutSelectionSet.Reserve(OutSelectionSet.Num() + NumElements)
1546 Цикл — for (int32 ElemIndex = StartIndex; ElemIndex < StartIndex + NumElements; ++ElemIndex)
1548   Вызывает OutSelectionSet.Add(ElemIndex)
```

<a id="sym-113630"></a>

## UE::Chaos::ClothAsset::FClothGeometryTools::ConvertSelectionToNewGroupType

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothGeometryTools.cpp, строка 1713 · function

```
bool UE::Chaos::ClothAsset::FClothGeometryTools::ConvertSelectionToNewGroupType(const TSharedRef<const FManagedArrayCollection> & ClothCollection,const FName & SelectionName,const FName & GroupName,TSet<int32> & OutSelectionSet)
```

AST с фрагментами · строки 1713–1719

```
1715 Объявляет — constexpr bool bSecondarySelection = false;
1716 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return ConvertSelectionToNewGroupType(ClothCollection, SelectionName, GroupName, bSecondarySelection, OutSelectionSet);
1718 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-113631"></a>

## UE::Chaos::ClothAsset::FClothGeometryTools::SelectAllInGroupType

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothGeometryTools.cpp, строка 1721 · function

```
void UE::Chaos::ClothAsset::FClothGeometryTools::SelectAllInGroupType(const TSharedRef<FManagedArrayCollection> & ClothCollection,const FName & SelectionName,const FName & GroupName)
```

AST · строки 1721–1735

```
1723 Объявляет — FCollectionClothSelectionFacade SelectionFacade(ClothCollection);
1724 Вызывает SelectionFacade.DefineSchema()
1725 Если (ClothCollection->HasGroup(GroupName))
1727   Объявляет — const int32 GroupSize = ClothCollection->NumElements(GroupName);
1728   Объявляет — TSet<int32>& NewSelectionSet = SelectionFacade.FindOrAddSelectionSet(SelectionName, GroupName);
1729   Вызывает NewSelectionSet.Reserve(GroupSize)
1730   Цикл — for (int32 Index = 0; Index < GroupSize; ++Index)
1732     Вызывает NewSelectionSet.Add(Index)
```

<a id="sym-113632"></a>

## UE::Chaos::ClothAsset::FClothGeometryTools::TransferWeightMap

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothGeometryTools.cpp, строка 1737 · function

```
void UE::Chaos::ClothAsset::FClothGeometryTools::TransferWeightMap(const TConstArrayView<FVector3f> & SourcePositions,const TConstArrayView<FIntVector3> & InSourceIndices,const TConstArrayView<float> & SourceWeights,const TConstArrayView<FVector3f> & TargetPositions,const TConstArrayView<FVector3f> & TargetNormals,const TConstArrayView<FIntVector3> & InTargetIndices,const TArrayView<float> & TargetWeights)
```

AST · строки 1737–1801

```
1746 Вызывает check(TargetWeights.Num() == TargetPositions.Num())
1747 Если (!ensure(SourcePositions.Num() <= 65536))
1749   Завершает вызов без значения
1752 Объявляет — TArray<uint32> SourceIndices;
1753 Вызывает SourceIndices.Reserve(InSourceIndices.Num() * 3)
1754 Перебор — for (const FIntVector3& InSourceIndex : InSourceIndices)
1756   Вызывает SourceIndices.Add(InSourceIndex[0])
1757   Вызывает SourceIndices.Add(InSourceIndex[1])
1758   Вызывает SourceIndices.Add(InSourceIndex[2])
1760 Объявляет — TArray<uint32> TargetIndices;
1761 Вызывает TargetIndices.Reserve(InTargetIndices.Num() * 3)
1762 Перебор — for (const FIntVector3& InTargetIndex : InTargetIndices)
1764   Вызывает TargetIndices.Add(InTargetIndex[0])
1765   Вызывает TargetIndices.Add(InTargetIndex[1])
1766   Вызывает TargetIndices.Add(InTargetIndex[2])
1769 Объявляет — const ClothingMeshUtils::ClothMeshDesc SourceMeshDesc(SourcePositions, SourceIndices);
1770 Объявляет — const ClothingMeshUtils::ClothMeshDesc TargetMeshDesc(TargetPositions, TargetNormals, TargetIndices);
1772 Объявляет — TArray<FMeshToMeshVertData> MeshToMeshVertData;
1773 Объявляет — const FPointWeightMap* const MaxDistances = nullptr;
1774 Объявляет — constexpr bool bUseSmoothTransitions = false;
1775 Объявляет — constexpr bool bUseMultipleInfluences = false;
1776 Объявляет — constexpr float SkinningKernelRadius = 0.f;
1778 Вызывает ClothingMeshUtils::GenerateMeshToMeshVertData( MeshToMeshVertData, TargetMeshDesc, SourceMeshDesc, MaxDistances, bUseSmoothTransitions, bUseMultipleInfluences, SkinningKernelRadius)
1787 Вызывает check(MeshToMeshVertData.Num() == TargetWeights.Num())
1788 Цикл — for (int32 Index = 0; Index < TargetWeights.Num(); ++Index)
1790   Объявляет — const FMeshToMeshVertData& MeshToMeshVertDatum = MeshToMeshVertData[Index];
1792   Объявляет — const uint16 VertIndex0 = MeshToMeshVertDatum.SourceMeshVertIndices[0];
1793   Объявляет — const uint16 VertIndex1 = MeshToMeshVertDatum.SourceMeshVertIndices[1];
1794   Объявляет — const uint16 VertIndex2 = MeshToMeshVertDatum.SourceMeshVertIndices[2];
1796   Записывает в TargetWeights[Index] значение FMath::Clamp( SourceWeights[VertIndex0] * MeshToMeshVertDatum.PositionBaryCoordsAndDist[0] + SourceWeights[VertIndex1] * MeshToMeshVertDatum.PositionBaryCoordsAndDist[1] + SourceWeights[VertIndex2] * MeshToMeshVertDatum.PositionBaryCoordsAndDist[2], 0.f, 1.f)
```

<a id="sym-113633"></a>

## UE::Chaos::ClothAsset::FClothGeometryTools::GenerateKinematicVertices3D

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothGeometryTools.cpp, строка 1803 · function

```
TSet<int32> UE::Chaos::ClothAsset::FClothGeometryTools::GenerateKinematicVertices3D(const TSharedRef<FManagedArrayCollection> & ClothCollection,const FName & MaxDistanceMapName,const FVector2f & MaxDistanceValue,const FName & InputKinematicVertices,float KinematicDistanceThreshold)
```

AST · строки 1803–1839

```
1805 Объявляет — TSet<int32> KinematicVertices;
1808 Объявляет — FCollectionClothSelectionConstFacade SelectionFacade(ClothCollection);
1809 Если (InputKinematicVertices != NAME_None && SelectionFacade.IsValid() && SelectionFacade.HasSelection(InputKinematicVertices) && SelectionFacade.GetSelectionGroup(InputKinematicVertices) == UE::Chaos::ClothAsset::ClothCollectionGroup::SimVertices3D)
1811   Записывает в KinematicVertices значение SelectionFacade.GetSelectionSet(InputKinematicVertices)
1814 Объявляет — FCollectionClothFacade ClothFacade(ClothCollection);
1815 Если (ClothFacade.IsValid())
1817   Если (ClothFacade.HasWeightMap(MaxDistanceMapName))
1819     Объявляет — TConstArrayView<float> MaxDistanceMap = ClothFacade.GetWeightMap(MaxDistanceMapName);
1820     Объявляет — const FVector2f MaxDistanceOffsetRange(MaxDistanceValue[0], MaxDistanceValue[1] - MaxDistanceValue[0]);
1821     Цикл — for (int32 Index = 0; Index < MaxDistanceMap.Num(); ++Index)
1823       Если (MaxDistanceOffsetRange[0] + MaxDistanceMap[Index] * MaxDistanceOffsetRange[1] < KinematicDistanceThreshold)
1825         Вызывает KinematicVertices.Add(Index)
1829   Иначе
1829     Если (MaxDistanceValue[0] < KinematicDistanceThreshold)
1831       Вызывает KinematicVertices.Reserve(ClothFacade.GetNumSimVertices3D())
1832       Цикл — for (int32 Index = 0; Index < ClothFacade.GetNumSimVertices3D(); ++Index)
1834         Вызывает KinematicVertices.Add(Index)
1838 Возвращает KinematicVertices
```

<a id="sym-113634"></a>

## UE::Chaos::ClothAsset::FClothGeometryTools::ApplyProxyDeformer

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothGeometryTools.cpp, строка 1841 · function

```
void UE::Chaos::ClothAsset::FClothGeometryTools::ApplyProxyDeformer(const TSharedRef<FManagedArrayCollection> & ClothCollection,bool bIgnoreSkinningBlend)
```

AST · строки 1841–1848

```
1843 Объявляет — FCollectionClothFacade ClothFacade(ClothCollection);
1844 Если (ClothFacade.IsValid(EClothCollectionExtendedSchemas::RenderDeformer))
1846   Возвращает ApplyProxyDeformer(ClothFacade, bIgnoreSkinningBlend, ClothFacade.GetSimPosition3D(), ClothFacade.GetSimNormal())
```

<a id="sym-113635"></a>

## UE::Chaos::ClothAsset::FClothGeometryTools::ApplyProxyDeformer

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothGeometryTools.cpp, строка 1850 · function

```
void UE::Chaos::ClothAsset::FClothGeometryTools::ApplyProxyDeformer(FCollectionClothFacade & ClothFacade,bool bIgnoreSkinningBlend,const TConstArrayView<FVector3f> & SimPositions,const TConstArrayView<FVector3f> & SimNormals)
```

AST · строки 1850–1965

```
1852 Если (ClothFacade.IsValid(EClothCollectionExtendedSchemas::RenderDeformer))
1855   Цикл — for (int32 SectionIndex = 0; SectionIndex < ClothFacade.GetNumRenderPatterns(); ++SectionIndex)
1857     Объявляет — FCollectionClothRenderPatternFacade RenderPatternFacade = ClothFacade.GetRenderPattern(SectionIndex);
1858     Объявляет — const int32 RenderDeformerNumInfluences = RenderPatternFacade.GetRenderDeformerNumInfluences();
1859     Если (RenderDeformerNumInfluences > 0)
1861       Объявляет — TArrayView<FVector3f> RenderPositions = RenderPatternFacade.GetRenderPosition();
1862       Объявляет — TArrayView<FVector3f> RenderNormal = RenderPatternFacade.GetRenderNormal();
1863       Объявляет — TArrayView<FVector3f> RenderTangentU = RenderPatternFacade.GetRenderTangentU();
1864       Объявляет — TArrayView<FVector3f> RenderTangentV = RenderPatternFacade.GetRenderTangentV();
1866       Объявляет — TConstArrayView<TArray<FVector4f>> PositionBaryCoordsAndDist = RenderPatternFacade.GetRenderDeformerPositionBaryCoordsAndDist();
1867       Объявляет — TConstArrayView<TArray<FVector4f>> NormalBaryCoordsAndDist = RenderPatternFacade.GetRenderDeformerNormalBaryCoordsAndDist();
1868       Объявляет — TConstArrayView<TArray<FVector4f>> TangentBaryCoordsAndDist = RenderPatternFacade.GetRenderDeformerTangentBaryCoordsAndDist();
1869       Объявляет — TConstArrayView<TArray<FIntVector3>> SimIndices3D = RenderPatternFacade.GetRenderDeformerSimIndices3D();
1870       Объявляет — TConstArrayView<TArray<float>> DeformerWeight = RenderPatternFacade.GetRenderDeformerWeight();
1871       Объявляет — TConstArrayView<float> SkinningBlend = RenderPatternFacade.GetRenderDeformerSkinningBlend();
1873       Цикл — for (int32 Index = 0; Index < RenderPatternFacade.GetNumRenderVertices(); ++Index)
1875         Объявляет — const float SkinningBlendValue = bIgnoreSkinningBlend ? 0.f : SkinningBlend[Index];
1876         Если (SkinningBlendValue < 1)
1878           Объявляет — FVector3f AveragedSimPosition(0.f);
1879           Объявляет — FVector3f NormalPosition(0.f);
1880           Объявляет — FVector3f TangentPosition(0.f);
1882           Объявляет — float SumWeights = 0.f;
1883           Объявляет — float SimulWeight = 0.f;
1884           Цикл — for (int32 Influence = 0; Influence < RenderDeformerNumInfluences; ++Influence)
1886             Объявляет — const FVector3f& SimPosA = SimPositions[SimIndices3D[Index][Influence].X];
1887             Объявляет — const FVector3f& SimPosB = SimPositions[SimIndices3D[Index][Influence].Y];
1888             Объявляет — const FVector3f& SimPosC = SimPositions[SimIndices3D[Index][Influence].Z];
1890             Объявляет — const FVector3f& SimNormalA = SimNormals[SimIndices3D[Index][Influence].X];
1891             Объявляет — const FVector3f& SimNormalB = SimNormals[SimIndices3D[Index][Influence].Y];
1892             Объявляет — const FVector3f& SimNormalC = SimNormals[SimIndices3D[Index][Influence].Z];
1894             Обновляет SimulWeight операцией += с 1.f - SkinningBlendValue
1896             Объявляет — float Weight = 1.f;
1897             Если (RenderDeformerNumInfluences > 1)
1899               Записывает в Weight значение DeformerWeight[Index][Influence]
1900               Обновляет SumWeights операцией += с Weight
1902             Иначе
1904               Записывает в Weight значение 1.f
1905               Записывает в SumWeights значение 1.f
1908             Объявляет — auto InterpolatePosition = [Weight, &SimPosA, &SimPosB, &SimPosC, &SimNormalA, &SimNormalB, &SimNormalC](const FVector4f& BaryCoord)->FVector3f { // Note: coordinates are calculated with inverted normals, so subtract them here. return Weight * ( BaryCoord.X * (SimPosA - SimNormalA * BaryCoord.W) + BaryCoord.Y * (SimPosB - SimNormalB * BaryCoord.W) + BaryCoord.Z * (SimPosC - SimNormalC * BaryCoord.W)); };
1917             Объявляет — const FVector4f& BaryCoordPos = PositionBaryCoordsAndDist[Index][Influence];
1918             Обновляет AveragedSimPosition операцией += с InterpolatePosition(BaryCoordPos)
1920             Объявляет — const FVector4f& BaryCoordNormal = NormalBaryCoordsAndDist[Index][Influence];
1921             Обновляет NormalPosition операцией += с InterpolatePosition(BaryCoordNormal)
1923             Объявляет — const FVector4f& BaryCoordTangent = TangentBaryCoordsAndDist[Index][Influence];
1924             Обновляет TangentPosition операцией += с InterpolatePosition(BaryCoordTangent)
1928           Объявляет — FVector3f Normal(0.f);
1929           Объявляет — FVector3f TangentU(0.f);
1930           Объявляет — FVector3f TangentV(0.f);
1931           Если (SumWeights > UE_KINDA_SMALL_NUMBER)
1933             Объявляет — float InvWeight = 1.f / SumWeights;
1934             Обновляет AveragedSimPosition операцией *= с InvWeight
1935             Обновляет TangentPosition операцией *= с InvWeight
1936             Обновляет NormalPosition операцией *= с InvWeight
1938             Записывает в TangentU значение (TangentPosition - AveragedSimPosition).GetSafeNormal()
1939             Записывает в Normal значение (NormalPosition - AveragedSimPosition).GetSafeNormal()
1941             Записывает в TangentV значение FVector3f::CrossProduct(Normal, TangentU).GetSafeNormal()
1944             Обновляет TangentV операцией *= с GetBasisDeterminantSign(FVector(RenderTangentU[Index]), FVector(RenderTangentV[Index]), FVector(RenderNormal[Index]))
1946           Иначе
1948             Записывает в SimulWeight значение 0.f
1951           Если (RenderDeformerNumInfluences > 1)
1953             Обновляет SimulWeight операцией /= с RenderDeformerNumInfluences
1956           Записывает в RenderPositions[Index] значение FMath::Lerp(RenderPositions[Index], AveragedSimPosition, SimulWeight)
1957           Записывает в RenderNormal[Index] значение FMath::Lerp(RenderNormal[Index], Normal, SimulWeight).GetSafeNormal()
1958           Записывает в RenderTangentU[Index] значение FMath::Lerp(RenderTangentU[Index], TangentU, SimulWeight).GetSafeNormal()
1959           Записывает в RenderTangentV[Index] значение FMath::Lerp(RenderTangentV[Index], TangentV, SimulWeight).GetSafeNormal()
```

<a id="sym-113636"></a>

## UE::Chaos::ClothAsset::FClothGeometryTools::ApplyProxyDeformer::__anon80a1af4d0c02

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/ClothGeometryTools.cpp, строка 1909 · function

```
FVector3f UE::Chaos::ClothAsset::FClothGeometryTools::ApplyProxyDeformer::__anon80a1af4d0c02(const FVector4f& BaryCoord)
```

Лямбда AST · строки 1909–1915

```
1908 Захват лямбды — [Weight, &SimPosA, &SimPosB, &SimPosC, &SimNormalA, &SimNormalB, &SimNormalC]
1911 Возвращает Weight * ( BaryCoord.X * (SimPosA - SimNormalA * BaryCoord.W) + BaryCoord.Y * (SimPosB - SimNormalB * BaryCoord.W) + BaryCoord.Z * (SimPosC - SimNormalC * BaryCoord.W))
```

<a id="sym-113637"></a>

## UE::Chaos::ClothAsset::FCollectionClothFabricConstFacade::FAnisotropicData::FAnisotropicData

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFabricFacade.cpp, строка 10 · function

```
UE::Chaos::ClothAsset::FCollectionClothFabricConstFacade::FAnisotropicData::FAnisotropicData(const float WeftValue,const float WarpValue,const float BiasValue)
```

Границы Ctags · строки 10–12

```
12 Пустое тело функции.
```

<a id="sym-113638"></a>

## UE::Chaos::ClothAsset::FCollectionClothFabricConstFacade::FAnisotropicData::FAnisotropicData

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFabricFacade.cpp, строка 14 · function

```
UE::Chaos::ClothAsset::FCollectionClothFabricConstFacade::FAnisotropicData::FAnisotropicData(const FVector3f & VectorDatas)
```

Границы Ctags · строки 14–16

```
16 Пустое тело функции.
```

<a id="sym-113639"></a>

## UE::Chaos::ClothAsset::FCollectionClothFabricConstFacade::FAnisotropicData::FAnisotropicData

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFabricFacade.cpp, строка 18 · function

```
UE::Chaos::ClothAsset::FCollectionClothFabricConstFacade::FAnisotropicData::FAnisotropicData(const float & FloatDatas)
```

Границы Ctags · строки 18–20

```
20 Пустое тело функции.
```

<a id="sym-113640"></a>

## UE::Chaos::ClothAsset::FCollectionClothFabricConstFacade::FAnisotropicData::GetVectorDatas

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFabricFacade.cpp, строка 22 · function

```
FVector3f UE::Chaos::ClothAsset::FCollectionClothFabricConstFacade::FAnisotropicData::GetVectorDatas() const
```

Возвращает результат FVector3f с аргументами Weft, Warp, Bias. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 22–25

```
24 Возвращает FVector3f(Weft, Warp, Bias)
```

<a id="sym-113641"></a>

## UE::Chaos::ClothAsset::FCollectionClothFabricConstFacade::GetBendingStiffness

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFabricFacade.cpp, строка 27 · function

```
FCollectionClothFabricConstFacade::FAnisotropicData UE::Chaos::ClothAsset::FCollectionClothFabricConstFacade::GetBendingStiffness() const
```

AST · строки 27–31

```
29 Возвращает ClothCollection->GetFabricBendingStiffness() ? FCollectionClothFabricConstFacade::FAnisotropicData( ClothCollection->GetElements(ClothCollection->GetFabricBendingStiffness())[GetElementIndex()]) : FAnisotropicData(FDefaultFabric::BendingStiffness)
```

<a id="sym-113642"></a>

## UE::Chaos::ClothAsset::FCollectionClothFabricConstFacade::GetBucklingRatio

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFabricFacade.cpp, строка 33 · function

```
float UE::Chaos::ClothAsset::FCollectionClothFabricConstFacade::GetBucklingRatio() const
```

AST · строки 33–37

```
35 Возвращает ClothCollection->GetFabricBucklingRatio() ? ClothCollection->GetElements(ClothCollection->GetFabricBucklingRatio())[GetElementIndex()] : FDefaultFabric::BucklingRatio
```

<a id="sym-113643"></a>

## UE::Chaos::ClothAsset::FCollectionClothFabricConstFacade::GetBucklingStiffness

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFabricFacade.cpp, строка 39 · function

```
FCollectionClothFabricConstFacade::FAnisotropicData UE::Chaos::ClothAsset::FCollectionClothFabricConstFacade::GetBucklingStiffness() const
```

AST · строки 39–43

```
41 Возвращает ClothCollection->GetFabricBucklingStiffness() ? FCollectionClothFabricConstFacade::FAnisotropicData( ClothCollection->GetElements(ClothCollection->GetFabricBucklingStiffness())[GetElementIndex()]) : FAnisotropicData(FDefaultFabric::BucklingStiffness)
```

<a id="sym-113644"></a>

## UE::Chaos::ClothAsset::FCollectionClothFabricConstFacade::GetStretchStiffness

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFabricFacade.cpp, строка 45 · function

```
FCollectionClothFabricConstFacade::FAnisotropicData UE::Chaos::ClothAsset::FCollectionClothFabricConstFacade::GetStretchStiffness() const
```

AST · строки 45–49

```
47 Возвращает ClothCollection->GetFabricStretchStiffness() ? FCollectionClothFabricConstFacade::FAnisotropicData( ClothCollection->GetElements(ClothCollection->GetFabricStretchStiffness())[GetElementIndex()]) : FAnisotropicData(FDefaultFabric::StretchStiffness)
```

<a id="sym-113645"></a>

## UE::Chaos::ClothAsset::FCollectionClothFabricConstFacade::GetDensity

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFabricFacade.cpp, строка 51 · function

```
float UE::Chaos::ClothAsset::FCollectionClothFabricConstFacade::GetDensity() const
```

AST · строки 51–54

```
53 Возвращает ClothCollection->GetFabricDensity() ? ClothCollection->GetElements(ClothCollection->GetFabricDensity())[GetElementIndex()] : FDefaultFabric::Density
```

<a id="sym-113646"></a>

## UE::Chaos::ClothAsset::FCollectionClothFabricConstFacade::GetDamping

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFabricFacade.cpp, строка 56 · function

```
float UE::Chaos::ClothAsset::FCollectionClothFabricConstFacade::GetDamping() const
```

AST · строки 56–59

```
58 Возвращает ClothCollection->GetFabricDamping() ? ClothCollection->GetElements(ClothCollection->GetFabricDamping())[GetElementIndex()] : FDefaultFabric::Damping
```

<a id="sym-113647"></a>

## UE::Chaos::ClothAsset::FCollectionClothFabricConstFacade::GetFriction

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFabricFacade.cpp, строка 61 · function

```
float UE::Chaos::ClothAsset::FCollectionClothFabricConstFacade::GetFriction() const
```

AST · строки 61–64

```
63 Возвращает ClothCollection->GetFabricFriction() ? ClothCollection->GetElements(ClothCollection->GetFabricFriction())[GetElementIndex()] : FDefaultFabric::Friction
```

<a id="sym-113648"></a>

## UE::Chaos::ClothAsset::FCollectionClothFabricConstFacade::GetPressure

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFabricFacade.cpp, строка 66 · function

```
float UE::Chaos::ClothAsset::FCollectionClothFabricConstFacade::GetPressure() const
```

AST · строки 66–69

```
68 Возвращает ClothCollection->GetFabricPressure() ? ClothCollection->GetElements(ClothCollection->GetFabricPressure())[GetElementIndex()] : FDefaultFabric::Pressure
```

<a id="sym-113649"></a>

## UE::Chaos::ClothAsset::FCollectionClothFabricConstFacade::GetLayer

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFabricFacade.cpp, строка 71 · function

```
int32 UE::Chaos::ClothAsset::FCollectionClothFabricConstFacade::GetLayer() const
```

AST · строки 71–74

```
73 Возвращает ClothCollection->GetFabricLayer() ? ClothCollection->GetElements(ClothCollection->GetFabricLayer())[GetElementIndex()] : FDefaultFabric::Layer
```

<a id="sym-113650"></a>

## UE::Chaos::ClothAsset::FCollectionClothFabricConstFacade::GetCollisionThickness

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFabricFacade.cpp, строка 76 · function

```
float UE::Chaos::ClothAsset::FCollectionClothFabricConstFacade::GetCollisionThickness() const
```

AST · строки 76–79

```
78 Возвращает ClothCollection->GetFabricCollisionThickness() ? ClothCollection->GetElements(ClothCollection->GetFabricCollisionThickness())[GetElementIndex()] : FDefaultFabric::CollisionThickness
```

<a id="sym-113651"></a>

## UE::Chaos::ClothAsset::FCollectionClothFabricConstFacade::FCollectionClothFabricConstFacade

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFabricFacade.cpp, строка 81 · function

```
UE::Chaos::ClothAsset::FCollectionClothFabricConstFacade::FCollectionClothFabricConstFacade(const TSharedRef<const FConstClothCollection> & ClothCollection,int32 InFabricIndex)
```

AST · строки 81–87

```
82 Инициализирует — : ClothCollection(ClothCollection) , FabricIndex(InFabricIndex)
85 Вызывает check(ClothCollection->IsValid())
86 Вызывает check(FabricIndex >= 0 && FabricIndex < ClothCollection->GetNumElements(ClothCollectionGroup::Fabrics))
```

<a id="sym-113652"></a>

## UE::Chaos::ClothAsset::FCollectionClothFabricFacade::Initialize

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFabricFacade.cpp, строка 89 · function

```
void UE::Chaos::ClothAsset::FCollectionClothFabricFacade::Initialize(const FAnisotropicData & BendingStiffness,const float BucklingRatio,const FAnisotropicData & BucklingStiffness,const FAnisotropicData & StretchStiffness,const float Density,const float Friction,const float Damping,const float Pressure,const int32 Layer,const float CollisionThickness)
```

AST · строки 89–112

```
93 Объявляет — const int32 ElementIndex = GetElementIndex();
94 Вызывает check((ElementIndex >= 0) && (ElementIndex < ClothCollection->GetNumElements(ClothCollectionGroup::Fabrics)))
96 Объявляет — const TSharedRef<class FClothCollection> ClothCol = GetClothCollection();
97 Если (!ClothCol->IsValid(EClothCollectionExtendedSchemas::Fabrics))
99   Вызывает ClothCol->DefineSchema(EClothCollectionExtendedSchemas::Fabrics)
102 Записывает в ClothCol->GetElements(ClothCol->GetFabricBendingStiffness())[ElementIndex] значение BendingStiffness.GetVectorDatas()
103 Записывает в ClothCol->GetElements(ClothCol->GetFabricBucklingRatio())[ElementIndex] значение BucklingRatio
104 Записывает в ClothCol->GetElements(ClothCol->GetFabricStretchStiffness())[ElementIndex] значение StretchStiffness.GetVectorDatas()
105 Записывает в ClothCol->GetElements(ClothCol->GetFabricBucklingStiffness())[ElementIndex] значение BucklingStiffness.GetVectorDatas()
106 Записывает в ClothCol->GetElements(ClothCol->GetFabricFriction())[ElementIndex] значение Friction
107 Записывает в ClothCol->GetElements(ClothCol->GetFabricDensity())[ElementIndex] значение Density
108 Записывает в ClothCol->GetElements(ClothCol->GetFabricDamping())[ElementIndex] значение Damping
109 Записывает в ClothCol->GetElements(ClothCol->GetFabricPressure())[ElementIndex] значение Pressure
110 Записывает в ClothCol->GetElements(ClothCol->GetFabricLayer())[ElementIndex] значение Layer
111 Записывает в ClothCol->GetElements(ClothCol->GetFabricCollisionThickness())[ElementIndex] значение CollisionThickness
```

<a id="sym-113653"></a>

## UE::Chaos::ClothAsset::FCollectionClothFabricFacade::Initialize

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFabricFacade.cpp, строка 114 · function

```
void UE::Chaos::ClothAsset::FCollectionClothFabricFacade::Initialize(const FCollectionClothFabricConstFacade & OtherFabricFacade,const float Pressure,const int32 Layer,const float CollisionThickness)
```

AST · строки 114–120

```
117 Вызывает Initialize( OtherFabricFacade.GetBendingStiffness(), OtherFabricFacade.GetBucklingRatio(), OtherFabricFacade.GetBucklingStiffness(), OtherFabricFacade.GetStretchStiffness(), OtherFabricFacade.GetDensity(), OtherFabricFacade.GetFriction(), OtherFabricFacade.GetDamping(), Pressure, Layer, CollisionThickness)
```

<a id="sym-113654"></a>

## UE::Chaos::ClothAsset::FCollectionClothFabricFacade::Initialize

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFabricFacade.cpp, строка 122 · function

```
void UE::Chaos::ClothAsset::FCollectionClothFabricFacade::Initialize(const FCollectionClothFabricConstFacade & OtherFabricFacade)
```

AST · строки 122–127

```
124 Вызывает Initialize( OtherFabricFacade.GetBendingStiffness(), OtherFabricFacade.GetBucklingRatio(), OtherFabricFacade.GetBucklingStiffness(), OtherFabricFacade.GetStretchStiffness(), OtherFabricFacade.GetDensity(), OtherFabricFacade.GetFriction(), OtherFabricFacade.GetDamping(), OtherFabricFacade.GetPressure(), OtherFabricFacade.GetLayer(), OtherFabricFacade.GetCollisionThickness())
```

<a id="sym-113655"></a>

## UE::Chaos::ClothAsset::FCollectionClothFabricFacade::FCollectionClothFabricFacade

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFabricFacade.cpp, строка 129 · function

```
UE::Chaos::ClothAsset::FCollectionClothFabricFacade::FCollectionClothFabricFacade(const TSharedRef<FClothCollection> & ClothCollection,int32 InFabricIndex)
```

AST · строки 129–132

```
130 Инициализирует — : FCollectionClothFabricConstFacade(ClothCollection, InFabricIndex)
131 Пустое тело функции.
```

<a id="sym-113656"></a>

## UE::Chaos::ClothAsset::FCollectionClothFabricFacade::Reset

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFabricFacade.cpp, строка 134 · function

```
void UE::Chaos::ClothAsset::FCollectionClothFabricFacade::Reset()
```

Передаёт управление SetDefaults без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 134–137

```
136 Вызывает SetDefaults()
```

<a id="sym-113657"></a>

## UE::Chaos::ClothAsset::FCollectionClothFabricFacade::SetDefaults

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFabricFacade.cpp, строка 139 · function

```
void UE::Chaos::ClothAsset::FCollectionClothFabricFacade::SetDefaults()
```

Передаёт управление Initialize с аргументами FDefaultFabric::BendingStiffness, FDefaultFabric::BucklingRatio, FDefaultFabric::BucklingStiffness, FDefaultFabric::StretchStiffness, FDefaultFabric::Density, FDefaultFabric::Friction, FDefaultFabric::Damping, FDefaultFabric::Pressure, FDefaultFabric::Layer, FDefaultFabric::CollisionThickness. Сам вызов записан как отдельная инструкция.

AST · строки 139–144

```
141 Вызывает Initialize(FDefaultFabric::BendingStiffness, FDefaultFabric::BucklingRatio, FDefaultFabric::BucklingStiffness, FDefaultFabric::StretchStiffness, FDefaultFabric::Density, FDefaultFabric::Friction, FDefaultFabric::Damping, FDefaultFabric::Pressure, FDefaultFabric::Layer, FDefaultFabric::CollisionThickness)
```

<a id="sym-113658"></a>

## UE::Chaos::ClothAsset::FCollectionClothFabricFacade::GetClothCollection

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFabricFacade.cpp, строка 146 · function

```
TSharedRef<class FClothCollection> UE::Chaos::ClothAsset::FCollectionClothFabricFacade::GetClothCollection()
```

AST · строки 146–149

```
148 Возвращает StaticCastSharedRef<class FClothCollection>(ConstCastSharedRef<class FConstClothCollection>(ClothCollection))
```

<a id="sym-113659"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::FCollectionClothConstFacade

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 13 · function

```
UE::Chaos::ClothAsset::FCollectionClothConstFacade::FCollectionClothConstFacade(const TSharedRef<const FManagedArrayCollection> & ManagedArrayCollection)
```

AST · строки 13–16

```
14 Инициализирует — : ClothCollection(MakeShared<FConstClothCollection>(ManagedArrayCollection))
15 Пустое тело функции.
```

<a id="sym-113660"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::FCollectionClothConstFacade

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 18 · function

```
UE::Chaos::ClothAsset::FCollectionClothConstFacade::FCollectionClothConstFacade(const TSharedRef<const FConstClothCollection> & ClothCollection)
```

AST · строки 18–21

```
19 Инициализирует — :ClothCollection(ClothCollection)
20 Пустое тело функции.
```

<a id="sym-113661"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::IsValid

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 23 · function

```
bool UE::Chaos::ClothAsset::FCollectionClothConstFacade::IsValid(EClothCollectionExtendedSchemas OptionalSchemas) const
```

AST · строки 23–26

```
25 Возвращает ClothCollection->IsValid(OptionalSchemas) && (EnumHasAnyFlags(OptionalSchemas, EClothCollectionExtendedSchemas::CookedOnly) || ClothCollection->GetNumElements(ClothCollectionGroup::Lods) == 1)
```

<a id="sym-113662"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::HasValidSimulationData

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 28 · function

```
bool UE::Chaos::ClothAsset::FCollectionClothConstFacade::HasValidSimulationData() const
```

AST · строки 28–35

```
30 Возвращает IsValid() && GetNumSimPatterns() && GetNumSimVertices2D() && GetNumSimVertices3D() && GetNumSimFaces()
```

<a id="sym-113663"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::HasValidRenderData

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 37 · function

```
bool UE::Chaos::ClothAsset::FCollectionClothConstFacade::HasValidRenderData() const
```

AST · строки 37–43

```
39 Возвращает IsValid() && GetNumRenderPatterns() && GetNumRenderVertices() && GetNumRenderFaces()
```

<a id="sym-113664"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::HasValidData

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 45 · function

```
bool UE::Chaos::ClothAsset::FCollectionClothConstFacade::HasValidData() const
```

AST · строки 45–55

```
47 Возвращает IsValid() && GetNumSimPatterns() && GetNumRenderPatterns() && GetNumSimVertices2D() && GetNumSimVertices3D() && GetNumSimFaces() && GetNumRenderVertices() && GetNumRenderFaces()
```

<a id="sym-113665"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::CalculateTypeHash

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 57 · function

```
uint32 UE::Chaos::ClothAsset::FCollectionClothConstFacade::CalculateTypeHash(bool bIncludeWeightMaps,uint32 PreviousHash) const
```

AST · строки 57–168

```
59 Вызывает check(IsValid())
60 Объявляет — uint32 ResultHash = PreviousHash;
63 Записывает в ResultHash значение HashCombineFast(ResultHash, GetTypeHash(GetPhysicsAssetSoftObjectPathName()))
64 Записывает в ResultHash значение HashCombineFast(ResultHash, GetTypeHash(GetSkeletalMeshSoftObjectPathName()))
65 Записывает в ResultHash значение HashCombineFast(ResultHash, GetTypeHash(GetReferenceBoneName()))
66 Записывает в ResultHash значение HashCombineFast(ResultHash, GetTypeHash(GetCopyAllUserAttributesToSimModel()))
69 Записывает в ResultHash значение HashCombineFast(ResultHash, GetTypeHash(GetSolverGravity()))
70 Записывает в ResultHash значение HashCombineFast(ResultHash, GetTypeHash(GetSolverAirDamping()))
71 Записывает в ResultHash значение HashCombineFast(ResultHash, GetTypeHash(GetSolverSubSteps()))
72 Записывает в ResultHash значение HashCombineFast(ResultHash, GetTypeHash(GetSolverTimeStep()))
75 Записывает в ResultHash значение HashCombineFast(ResultHash, ClothCollection->GetElementsTypeHash(ClothCollection->GetSeamStitchStart()))
76 Записывает в ResultHash значение HashCombineFast(ResultHash, ClothCollection->GetElementsTypeHash(ClothCollection->GetSeamStitchEnd()))
79 Записывает в ResultHash значение HashCombineFast(ResultHash, ClothCollection->GetElementsTypeHash(ClothCollection->GetSeamStitch2DEndIndices()))
80 Записывает в ResultHash значение HashCombineFast(ResultHash, ClothCollection->GetElementsTypeHash(ClothCollection->GetSeamStitch3DIndex()))
83 Записывает в ResultHash значение HashCombineFast(ResultHash, ClothCollection->GetElementsTypeHash(ClothCollection->GetSimVertices2DStart()))
84 Записывает в ResultHash значение HashCombineFast(ResultHash, ClothCollection->GetElementsTypeHash(ClothCollection->GetSimVertices2DEnd()))
85 Записывает в ResultHash значение HashCombineFast(ResultHash, ClothCollection->GetElementsTypeHash(ClothCollection->GetSimFacesStart()))
86 Записывает в ResultHash значение HashCombineFast(ResultHash, ClothCollection->GetElementsTypeHash(ClothCollection->GetSimFacesEnd()))
87 Записывает в ResultHash значение HashCombineFast(ResultHash, ClothCollection->GetElementsTypeHash(ClothCollection->GetSimPatternFabric()))
90 Записывает в ResultHash значение HashCombineFast(ResultHash, ClothCollection->GetElementsTypeHash(ClothCollection->GetRenderVerticesStart()))
91 Записывает в ResultHash значение HashCombineFast(ResultHash, ClothCollection->GetElementsTypeHash(ClothCollection->GetRenderVerticesEnd()))
92 Записывает в ResultHash значение HashCombineFast(ResultHash, ClothCollection->GetElementsTypeHash(ClothCollection->GetRenderFacesStart()))
93 Записывает в ResultHash значение HashCombineFast(ResultHash, ClothCollection->GetElementsTypeHash(ClothCollection->GetRenderFacesEnd()))
94 Записывает в ResultHash значение HashCombineFast(ResultHash, ClothCollection->GetElementsTypeHash(ClothCollection->GetRenderMaterialSoftObjectPathName()))
95 Записывает в ResultHash значение HashCombineFast(ResultHash, ClothCollection->GetElementsTypeHash(ClothCollection->GetRenderDeformerNumInfluences()))
98 Записывает в ResultHash значение HashCombineFast(ResultHash, ClothCollection->GetElementsTypeHash(ClothCollection->GetSimIndices2D()))
99 Записывает в ResultHash значение HashCombineFast(ResultHash, ClothCollection->GetElementsTypeHash(ClothCollection->GetSimIndices3D()))
102 Записывает в ResultHash значение HashCombineFast(ResultHash, ClothCollection->GetElementsTypeHash(ClothCollection->GetSimPosition2D()))
103 Записывает в ResultHash значение HashCombineFast(ResultHash, ClothCollection->GetElementsTypeHash(ClothCollection->GetSimVertex3DLookup()))
106 Записывает в ResultHash значение HashCombineFast(ResultHash, ClothCollection->GetElementsTypeHash(ClothCollection->GetSimPosition3D()))
107 Записывает в ResultHash значение HashCombineFast(ResultHash, ClothCollection->GetElementsTypeHash(ClothCollection->GetSimNormal()))
108 Записывает в ResultHash значение HashCombineFast(ResultHash, ClothCollection->GetElementsTypeHash(ClothCollection->GetSimBoneIndices()))
109 Записывает в ResultHash значение HashCombineFast(ResultHash, ClothCollection->GetElementsTypeHash(ClothCollection->GetSimBoneWeights()))
110 Записывает в ResultHash значение HashCombineFast(ResultHash, ClothCollection->GetElementsTypeHash(ClothCollection->GetTetherKinematicIndex()))
111 Записывает в ResultHash значение HashCombineFast(ResultHash, ClothCollection->GetElementsTypeHash(ClothCollection->GetTetherReferenceLength()))
112 Записывает в ResultHash значение HashCombineFast(ResultHash, ClothCollection->GetElementsTypeHash(ClothCollection->GetSimVertex2DLookup()))
113 Записывает в ResultHash значение HashCombineFast(ResultHash, ClothCollection->GetElementsTypeHash(ClothCollection->GetSeamStitchLookup()))
114 Записывает в ResultHash значение HashCombineFast(ResultHash, ClothCollection->GetElementsTypeHash(ClothCollection->GetSimCustomResizingBlend()))
115 Записывает в ResultHash значение HashCombineFast(ResultHash, ClothCollection->GetElementsTypeHash(ClothCollection->GetPreResizedSimPosition3D()))
118 Записывает в ResultHash значение HashCombineFast(ResultHash, ClothCollection->GetElementsTypeHash(ClothCollection->GetSimMorphTargetName()))
119 Записывает в ResultHash значение HashCombineFast(ResultHash, ClothCollection->GetElementsTypeHash(ClothCollection->GetSimMorphTargetVerticesStart()))
120 Записывает в ResultHash значение HashCombineFast(ResultHash, ClothCollection->GetElementsTypeHash(ClothCollection->GetSimMorphTargetVerticesEnd()))
123 Записывает в ResultHash значение HashCombineFast(ResultHash, ClothCollection->GetElementsTypeHash(ClothCollection->GetSimMorphTargetPositionDelta()))
124 Записывает в ResultHash значение HashCombineFast(ResultHash, ClothCollection->GetElementsTypeHash(ClothCollection->GetSimMorphTargetTangentZDelta()))
125 Записывает в ResultHash значение HashCombineFast(ResultHash, ClothCollection->GetElementsTypeHash(ClothCollection->GetSimMorphTargetSimVertex3DIndex()))
128 Записывает в ResultHash значение HashCombineFast(ResultHash, ClothCollection->GetElementsTypeHash(ClothCollection->GetFabricBendingStiffness()))
129 Записывает в ResultHash значение HashCombineFast(ResultHash, ClothCollection->GetElementsTypeHash(ClothCollection->GetFabricBucklingRatio()))
130 Записывает в ResultHash значение HashCombineFast(ResultHash, ClothCollection->GetElementsTypeHash(ClothCollection->GetFabricBucklingStiffness()))
131 Записывает в ResultHash значение HashCombineFast(ResultHash, ClothCollection->GetElementsTypeHash(ClothCollection->GetFabricDamping()))
132 Записывает в ResultHash значение HashCombineFast(ResultHash, ClothCollection->GetElementsTypeHash(ClothCollection->GetFabricDensity()))
133 Записывает в ResultHash значение HashCombineFast(ResultHash, ClothCollection->GetElementsTypeHash(ClothCollection->GetFabricFriction()))
134 Записывает в ResultHash значение HashCombineFast(ResultHash, ClothCollection->GetElementsTypeHash(ClothCollection->GetFabricStretchStiffness()))
135 Записывает в ResultHash значение HashCombineFast(ResultHash, ClothCollection->GetElementsTypeHash(ClothCollection->GetFabricPressure()))
136 Записывает в ResultHash значение HashCombineFast(ResultHash, ClothCollection->GetElementsTypeHash(ClothCollection->GetFabricLayer()))
137 Записывает в ResultHash значение HashCombineFast(ResultHash, ClothCollection->GetElementsTypeHash(ClothCollection->GetFabricCollisionThickness()))
140 Записывает в ResultHash значение HashCombineFast(ResultHash, ClothCollection->GetElementsTypeHash(ClothCollection->GetRenderIndices()))
143 Записывает в ResultHash значение HashCombineFast(ResultHash, ClothCollection->GetElementsTypeHash(ClothCollection->GetRenderPosition()))
144 Записывает в ResultHash значение HashCombineFast(ResultHash, ClothCollection->GetElementsTypeHash(ClothCollection->GetRenderNormal()))
145 Записывает в ResultHash значение HashCombineFast(ResultHash, ClothCollection->GetElementsTypeHash(ClothCollection->GetRenderTangentU()))
146 Записывает в ResultHash значение HashCombineFast(ResultHash, ClothCollection->GetElementsTypeHash(ClothCollection->GetRenderTangentV()))
147 Записывает в ResultHash значение HashCombineFast(ResultHash, ClothCollection->GetElementsTypeHash(ClothCollection->GetRenderUVs()))
148 Записывает в ResultHash значение HashCombineFast(ResultHash, ClothCollection->GetElementsTypeHash(ClothCollection->GetRenderColor()))
149 Записывает в ResultHash значение HashCombineFast(ResultHash, ClothCollection->GetElementsTypeHash(ClothCollection->GetRenderBoneIndices()))
150 Записывает в ResultHash значение HashCombineFast(ResultHash, ClothCollection->GetElementsTypeHash(ClothCollection->GetRenderBoneWeights()))
151 Записывает в ResultHash значение HashCombineFast(ResultHash, ClothCollection->GetElementsTypeHash(ClothCollection->GetRenderDeformerPositionBaryCoordsAndDist()))
152 Записывает в ResultHash значение HashCombineFast(ResultHash, ClothCollection->GetElementsTypeHash(ClothCollection->GetRenderDeformerNormalBaryCoordsAndDist()))
153 Записывает в ResultHash значение HashCombineFast(ResultHash, ClothCollection->GetElementsTypeHash(ClothCollection->GetRenderDeformerTangentBaryCoordsAndDist()))
154 Записывает в ResultHash значение HashCombineFast(ResultHash, ClothCollection->GetElementsTypeHash(ClothCollection->GetRenderDeformerSimIndices3D()))
155 Записывает в ResultHash значение HashCombineFast(ResultHash, ClothCollection->GetElementsTypeHash(ClothCollection->GetRenderDeformerWeight()))
156 Записывает в ResultHash значение HashCombineFast(ResultHash, ClothCollection->GetElementsTypeHash(ClothCollection->GetRenderDeformerSkinningBlend()))
157 Записывает в ResultHash значение HashCombineFast(ResultHash, ClothCollection->GetElementsTypeHash(ClothCollection->GetRenderCustomResizingBlend()))
160 Записывает в ResultHash значение HashCombineFast(ResultHash, ClothCollection->GetElementsTypeHash(ClothCollection->GetCustomResizingRegionSet()))
161 Записывает в ResultHash значение HashCombineFast(ResultHash, ClothCollection->GetElementsTypeHash(ClothCollection->GetCustomResizingRegionType()))
163 Если (bIncludeWeightMaps)
165   Записывает в ResultHash значение CalculateWeightMapTypeHash(ResultHash)
167 Возвращает ResultHash
```

<a id="sym-113666"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::CalculateWeightMapTypeHash

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 170 · function

```
uint32 UE::Chaos::ClothAsset::FCollectionClothConstFacade::CalculateWeightMapTypeHash(uint32 PreviousHash) const
```

AST · строки 170–180

```
172 Объявляет — uint32 ResultHash = PreviousHash;
173 Объявляет — const TArray<FName> WeightMapNames = GetWeightMapNames();
174 Перебор — for (const FName& WeightMapName : WeightMapNames)
176   Записывает в ResultHash значение HashCombineFast(ResultHash, GetTypeHash(WeightMapName))
177   Записывает в ResultHash значение HashCombineFast(ResultHash, ClothCollection->GetElementsTypeHash(ClothCollection->GetUserDefinedAttribute<float>(WeightMapName, ClothCollectionGroup::SimVertices3D)))
179 Возвращает ResultHash
```

<a id="sym-113667"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::CalculateUserDefinedAttributesTypeHash

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 183 · function

```
uint32 UE::Chaos::ClothAsset::FCollectionClothConstFacade::CalculateUserDefinedAttributesTypeHash(const FName & GroupName,uint32 PreviousHash) const
```

AST · строки 183–193

```
185 Объявляет — uint32 ResultHash = PreviousHash;
186 Объявляет — const TArray<FName> AttributesNames = GetUserDefinedAttributeNames<T>(GroupName);
187 Перебор — for (const FName& AttributesName : AttributesNames)
189   Записывает в ResultHash значение HashCombineFast(ResultHash, GetTypeHash(AttributesName))
190   Записывает в ResultHash значение HashCombineFast(ResultHash, ClothCollection->GetElementsTypeHash(ClothCollection->GetUserDefinedAttribute<T>(AttributesName, GroupName)))
192 Возвращает ResultHash
```

<a id="sym-113668"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::CalculateUserDefinedAttributesTypeHash

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 194 · prototype

```
uint32 UE::Chaos::ClothAsset::FCollectionClothConstFacade::CalculateUserDefinedAttributesTypeHash(const FName & GroupName,uint32 PreviousHash) const
```

[Разбор связанной реализации](symbols-0114.md#sym-113667)

<a id="sym-113669"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::CalculateUserDefinedAttributesTypeHash

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 195 · prototype

```
uint32 UE::Chaos::ClothAsset::FCollectionClothConstFacade::CalculateUserDefinedAttributesTypeHash(const FName & GroupName,uint32 PreviousHash) const
```

[Разбор связанной реализации](symbols-0114.md#sym-113667)

<a id="sym-113670"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::CalculateUserDefinedAttributesTypeHash

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 196 · prototype

```
uint32 UE::Chaos::ClothAsset::FCollectionClothConstFacade::CalculateUserDefinedAttributesTypeHash(const FName & GroupName,uint32 PreviousHash) const
```

[Разбор связанной реализации](symbols-0114.md#sym-113667)

<a id="sym-113671"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetPhysicsAssetSoftObjectPathName

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 199 · function

```
uint32 FCollectionClothConstFacade::CalculateUserDefinedAttributesTypeHash const FSoftObjectPath & UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetPhysicsAssetSoftObjectPathName() const
```

Границы Ctags · строки 199–203

```
201 Объявляет — static const FSoftObjectPath EmptyString;
202 Возвращает ClothCollection->GetPhysicsAssetSoftObjectPathName() && ClothCollection->GetNumElements(ClothCollectionGroup::Lods) > 0 ? (*ClothCollection->GetPhysicsAssetSoftObjectPathName())[0] : EmptyString
```

<a id="sym-113672"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSkeletalMeshSoftObjectPathName

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 205 · function

```
const FSoftObjectPath & UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSkeletalMeshSoftObjectPathName() const
```

Границы Ctags · строки 205–209

```
207 Объявляет — static const FSoftObjectPath EmptyString;
208 Возвращает ClothCollection->GetSkeletalMeshSoftObjectPathName() && ClothCollection->GetNumElements(ClothCollectionGroup::Lods) > 0 ? (*ClothCollection->GetSkeletalMeshSoftObjectPathName())[0] : EmptyString
```

<a id="sym-113673"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetReferenceBoneName

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 211 · function

```
FName UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetReferenceBoneName() const
```

AST · строки 211–214

```
213 Возвращает ClothCollection->GetReferenceBoneName() && ClothCollection->GetNumElements(ClothCollectionGroup::Lods) > 0 ? (*ClothCollection->GetReferenceBoneName())[0] : NAME_None
```

<a id="sym-113674"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetCopyAllUserAttributesToSimModel

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 216 · function

```
bool UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetCopyAllUserAttributesToSimModel() const
```

AST · строки 216–219

```
218 Возвращает ClothCollection->GetCopyAllUserAttributesToSimModel() && ClothCollection->GetNumElements(ClothCollectionGroup::Lods) > 0 ? (*ClothCollection->GetCopyAllUserAttributesToSimModel())[0] : false
```

<a id="sym-113675"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::HasSolverElement

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 221 · function

```
bool UE::Chaos::ClothAsset::FCollectionClothConstFacade::HasSolverElement() const
```

AST · строки 221–224

```
223 Возвращает ClothCollection->GetNumElements(ClothCollectionGroup::Solvers) == 1
```

<a id="sym-113676"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSolverGravity

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 226 · function

```
const FVector3f & UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSolverGravity() const
```

Границы Ctags · строки 226–229

```
228 Возвращает (ClothCollection->GetSolverGravity() && HasSolverElement()) ? (*ClothCollection->GetSolverGravity())[0] : FDefaultSolver::Gravity
```

<a id="sym-113677"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSolverAirDamping

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 231 · function

```
float UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSolverAirDamping() const
```

AST · строки 231–234

```
233 Возвращает (ClothCollection->GetSolverAirDamping() && HasSolverElement()) ? (*ClothCollection->GetSolverAirDamping())[0] : FDefaultSolver::AirDamping
```

<a id="sym-113678"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSolverSubSteps

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 236 · function

```
int32 UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSolverSubSteps() const
```

AST · строки 236–239

```
238 Возвращает (ClothCollection->GetSolverSubSteps() && HasSolverElement()) ? (*ClothCollection->GetSolverSubSteps())[0] : FDefaultSolver::SubSteps
```

<a id="sym-113679"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSolverTimeStep

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 241 · function

```
float UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSolverTimeStep() const
```

AST · строки 241–244

```
243 Возвращает (ClothCollection->GetSolverTimeStep() && HasSolverElement()) ? (*ClothCollection->GetSolverTimeStep())[0] : FDefaultSolver::TimeStep
```

<a id="sym-113680"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetNumSimVertices2D

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 246 · function

```
int32 UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetNumSimVertices2D() const
```

Возвращает результат ClothCollection->GetNumElements с аргументами ClothCollectionGroup::SimVertices2D. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 246–249

```
248 Возвращает ClothCollection->GetNumElements(ClothCollectionGroup::SimVertices2D)
```

<a id="sym-113681"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSimPosition2D

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 251 · function

```
TConstArrayView<FVector2f> UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSimPosition2D() const
```

AST · строки 251–254

```
253 Возвращает ClothCollection->GetElements(ClothCollection->GetSimPosition2D())
```

<a id="sym-113682"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSimVertex3DLookup

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 256 · function

```
TConstArrayView<int32> UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSimVertex3DLookup() const
```

AST · строки 256–259

```
258 Возвращает ClothCollection->GetElements(ClothCollection->GetSimVertex3DLookup())
```

<a id="sym-113683"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSimImportVertexID

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 261 · function

```
TConstArrayView<int32> UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSimImportVertexID() const
```

AST · строки 261–264

```
263 Возвращает ClothCollection->GetElements(ClothCollection->GetSimImportVertexID())
```

<a id="sym-113684"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetNumSimVertices3D

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 266 · function

```
int32 UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetNumSimVertices3D() const
```

Возвращает результат ClothCollection->GetNumElements с аргументами ClothCollectionGroup::SimVertices3D. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 266–269

```
268 Возвращает ClothCollection->GetNumElements(ClothCollectionGroup::SimVertices3D)
```

<a id="sym-113685"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSimPosition3D

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 271 · function

```
TConstArrayView<FVector3f> UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSimPosition3D() const
```

AST · строки 271–274

```
273 Возвращает ClothCollection->GetElements(ClothCollection->GetSimPosition3D())
```

<a id="sym-113686"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetPreResizedSimPosition3D

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 276 · function

```
TConstArrayView<FVector3f> UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetPreResizedSimPosition3D() const
```

AST · строки 276–279

```
278 Возвращает ClothCollection->GetElements(ClothCollection->GetPreResizedSimPosition3D())
```

<a id="sym-113687"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSimNormal

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 281 · function

```
TConstArrayView<FVector3f> UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSimNormal() const
```

AST · строки 281–284

```
283 Возвращает ClothCollection->GetElements(ClothCollection->GetSimNormal())
```

<a id="sym-113688"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSimBoneIndices

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 286 · function

```
TConstArrayView<TArray<int32>> UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSimBoneIndices() const
```

AST · строки 286–289

```
288 Возвращает ClothCollection->GetElements(ClothCollection->GetSimBoneIndices())
```

<a id="sym-113689"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSimBoneWeights

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 291 · function

```
TConstArrayView<TArray<float>> UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSimBoneWeights() const
```

AST · строки 291–294

```
293 Возвращает ClothCollection->GetElements(ClothCollection->GetSimBoneWeights())
```

<a id="sym-113690"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetTetherKinematicIndex

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 296 · function

```
TConstArrayView<TArray<int32>> UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetTetherKinematicIndex() const
```

AST · строки 296–299

```
298 Возвращает ClothCollection->GetElements(ClothCollection->GetTetherKinematicIndex())
```

<a id="sym-113691"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetTetherReferenceLength

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 301 · function

```
TConstArrayView<TArray<float>> UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetTetherReferenceLength() const
```

AST · строки 301–304

```
303 Возвращает ClothCollection->GetElements(ClothCollection->GetTetherReferenceLength())
```

<a id="sym-113692"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSimVertex2DLookup

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 306 · function

```
TConstArrayView<TArray<int32>> UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSimVertex2DLookup() const
```

AST · строки 306–309

```
308 Возвращает ClothCollection->GetElements(ClothCollection->GetSimVertex2DLookup())
```

<a id="sym-113693"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSeamStitchLookup

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 311 · function

```
TConstArrayView<TArray<int32>> UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSeamStitchLookup() const
```

AST · строки 311–314

```
313 Возвращает ClothCollection->GetElements(ClothCollection->GetSeamStitchLookup())
```

<a id="sym-113694"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSimCustomResizingBlend

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 316 · function

```
TConstArrayView<float> UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSimCustomResizingBlend() const
```

AST · строки 316–319

```
318 Возвращает ClothCollection->GetElements(ClothCollection->GetSimCustomResizingBlend())
```

<a id="sym-113695"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetNumSimFaces

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 321 · function

```
int32 UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetNumSimFaces() const
```

Возвращает результат ClothCollection->GetNumElements с аргументами ClothCollectionGroup::SimFaces. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 321–324

```
323 Возвращает ClothCollection->GetNumElements(ClothCollectionGroup::SimFaces)
```

<a id="sym-113696"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSimIndices2D

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 326 · function

```
TConstArrayView<FIntVector3> UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSimIndices2D() const
```

AST · строки 326–329

```
328 Возвращает ClothCollection->GetElements(ClothCollection->GetSimIndices2D())
```

<a id="sym-113697"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSimIndices3D

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 331 · function

```
TConstArrayView<FIntVector3> UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSimIndices3D() const
```

AST · строки 331–334

```
333 Возвращает ClothCollection->GetElements(ClothCollection->GetSimIndices3D())
```

<a id="sym-113698"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetNumSimPatterns

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 336 · function

```
int32 UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetNumSimPatterns() const
```

Возвращает результат ClothCollection->GetNumElements с аргументами ClothCollectionGroup::SimPatterns. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 336–339

```
338 Возвращает ClothCollection->GetNumElements(ClothCollectionGroup::SimPatterns)
```

<a id="sym-113699"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSimPattern

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 341 · function

```
FCollectionClothSimPatternConstFacade UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSimPattern(int32 PatternIndex) const
```

Возвращает результат FCollectionClothSimPatternConstFacade с аргументами ClothCollection, PatternIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 341–344

```
343 Возвращает FCollectionClothSimPatternConstFacade(ClothCollection, PatternIndex)
```

<a id="sym-113700"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::FindSimPatternByVertex2D

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 346 · function

```
int32 UE::Chaos::ClothAsset::FCollectionClothConstFacade::FindSimPatternByVertex2D(int32 Vertex2DIndex) const
```

AST · строки 346–349

```
348 Возвращает ClothCollection->GetArrayIndexForContainedElement(ClothCollection->GetSimVertices2DStart(), ClothCollection->GetSimVertices2DEnd(), Vertex2DIndex)
```

<a id="sym-113701"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::FindSimPatternByFaceIndex

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 351 · function

```
int32 UE::Chaos::ClothAsset::FCollectionClothConstFacade::FindSimPatternByFaceIndex(int32 FaceIndex) const
```

AST · строки 351–354

```
353 Возвращает ClothCollection->GetArrayIndexForContainedElement(ClothCollection->GetSimFacesStart(), ClothCollection->GetSimFacesEnd(), FaceIndex)
```

<a id="sym-113702"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetNumSimMorphTargets

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 356 · function

```
int32 UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetNumSimMorphTargets() const
```

Возвращает результат ClothCollection->GetNumElements с аргументами ClothCollectionGroup::SimMorphTargets. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 356–359

```
358 Возвращает ClothCollection->GetNumElements(ClothCollectionGroup::SimMorphTargets)
```

<a id="sym-113703"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::FindSimMorphTargetIndexByName

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 361 · function

```
int32 UE::Chaos::ClothAsset::FCollectionClothConstFacade::FindSimMorphTargetIndexByName(const FString & MorphTargetName) const
```

AST · строки 361–372

```
363 Объявляет — TConstArrayView<FString> SimMorphTargetNames = GetSimMorphTargetName();
364 Цикл — for(int32 Index = 0; Index < SimMorphTargetNames.Num(); ++Index)
366   Если (SimMorphTargetNames[Index].Equals(MorphTargetName))
368     Возвращает Index
371 Возвращает INDEX_NONE
```

<a id="sym-113704"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSimMorphTarget

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 374 · function

```
FCollectionClothSimMorphTargetConstFacade UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSimMorphTarget(int32 MorphTargetIndex) const
```

Возвращает результат FCollectionClothSimMorphTargetConstFacade с аргументами ClothCollection, MorphTargetIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 374–377

```
376 Возвращает FCollectionClothSimMorphTargetConstFacade(ClothCollection, MorphTargetIndex)
```

<a id="sym-113705"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSimMorphTargetName

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 379 · function

```
TConstArrayView<FString> UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSimMorphTargetName() const
```

AST · строки 379–382

```
381 Возвращает ClothCollection->GetElements(ClothCollection->GetSimMorphTargetName())
```

<a id="sym-113706"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetNumSimMorphTargetVertices

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 384 · function

```
int32 UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetNumSimMorphTargetVertices() const
```

Возвращает результат ClothCollection->GetNumElements с аргументами ClothCollectionGroup::SimMorphTargetVertices. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 384–387

```
386 Возвращает ClothCollection->GetNumElements(ClothCollectionGroup::SimMorphTargetVertices)
```

<a id="sym-113707"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSimMorphTargetPositionDelta

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 389 · function

```
TConstArrayView<FVector3f> UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSimMorphTargetPositionDelta() const
```

AST · строки 389–392

```
391 Возвращает ClothCollection->GetElements(ClothCollection->GetSimMorphTargetPositionDelta())
```

<a id="sym-113708"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSimMorphTargetTangentZDelta

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 394 · function

```
TConstArrayView<FVector3f> UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSimMorphTargetTangentZDelta() const
```

AST · строки 394–397

```
396 Возвращает ClothCollection->GetElements(ClothCollection->GetSimMorphTargetTangentZDelta())
```

<a id="sym-113709"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSimMorphTargetSimVertex3DIndex

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 399 · function

```
TConstArrayView<int32> UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSimMorphTargetSimVertex3DIndex() const
```

AST · строки 399–402

```
401 Возвращает ClothCollection->GetElements(ClothCollection->GetSimMorphTargetSimVertex3DIndex())
```

<a id="sym-113710"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetNumSimAccessoryMeshes

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 404 · function

```
int32 UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetNumSimAccessoryMeshes() const
```

Возвращает результат ClothCollection->GetNumElements с аргументами ClothCollectionGroup::SimAccessoryMeshes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 404–407

```
406 Возвращает ClothCollection->GetNumElements(ClothCollectionGroup::SimAccessoryMeshes)
```

<a id="sym-113711"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::FindSimAccessoryMeshIndexByName

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 409 · function

```
int32 UE::Chaos::ClothAsset::FCollectionClothConstFacade::FindSimAccessoryMeshIndexByName(const FName & AccessoryMeshName) const
```

AST · строки 409–420

```
411 Объявляет — TConstArrayView<FName> SimAccessoryMeshNames = GetSimAccessoryMeshName();
412 Цикл — for (int32 Index = 0; Index < SimAccessoryMeshNames.Num(); ++Index)
414   Если (SimAccessoryMeshNames[Index] == AccessoryMeshName)
416     Возвращает Index
419 Возвращает INDEX_NONE
```

<a id="sym-113712"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSimAccessoryMesh

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 422 · function

```
FCollectionClothSimAccessoryMeshConstFacade UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSimAccessoryMesh(int32 MeshIndex) const
```

Возвращает результат FCollectionClothSimAccessoryMeshConstFacade с аргументами ClothCollection, MeshIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 422–425

```
424 Возвращает FCollectionClothSimAccessoryMeshConstFacade(ClothCollection, MeshIndex)
```

<a id="sym-113713"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSimAccessoryMeshName

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 427 · function

```
TConstArrayView<FName> UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSimAccessoryMeshName() const
```

AST · строки 427–430

```
429 Возвращает ClothCollection->GetElements(ClothCollection->GetSimAccessoryMeshName())
```

<a id="sym-113714"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSimAccessoryMeshPosition3DAttribute

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 432 · function

```
TConstArrayView<FName> UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSimAccessoryMeshPosition3DAttribute() const
```

AST · строки 432–435

```
434 Возвращает ClothCollection->GetElements(ClothCollection->GetSimAccessoryMeshPosition3DAttribute())
```

<a id="sym-113715"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSimAccessoryMeshNormalAttribute

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 437 · function

```
TConstArrayView<FName> UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSimAccessoryMeshNormalAttribute() const
```

AST · строки 437–440

```
439 Возвращает ClothCollection->GetElements(ClothCollection->GetSimAccessoryMeshNormalAttribute())
```

<a id="sym-113716"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSimAccessoryMeshBoneIndicesAttribute

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 442 · function

```
TConstArrayView<FName> UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSimAccessoryMeshBoneIndicesAttribute() const
```

AST · строки 442–445

```
444 Возвращает ClothCollection->GetElements(ClothCollection->GetSimAccessoryMeshBoneIndicesAttribute())
```

<a id="sym-113717"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSimAccessoryMeshBoneWeightsAttribute

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 447 · function

```
TConstArrayView<FName> UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSimAccessoryMeshBoneWeightsAttribute() const
```

AST · строки 447–450

```
449 Возвращает ClothCollection->GetElements(ClothCollection->GetSimAccessoryMeshBoneWeightsAttribute())
```

<a id="sym-113718"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetNumRenderPatterns

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 452 · function

```
int32 UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetNumRenderPatterns() const
```

Возвращает результат ClothCollection->GetNumElements с аргументами ClothCollectionGroup::RenderPatterns. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 452–455

```
454 Возвращает ClothCollection->GetNumElements(ClothCollectionGroup::RenderPatterns)
```

<a id="sym-113719"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetRenderPattern

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 457 · function

```
FCollectionClothRenderPatternConstFacade UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetRenderPattern(int32 PatternIndex) const
```

Возвращает результат FCollectionClothRenderPatternConstFacade с аргументами ClothCollection, PatternIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 457–460

```
459 Возвращает FCollectionClothRenderPatternConstFacade(ClothCollection, PatternIndex)
```

<a id="sym-113720"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetRenderDeformerNumInfluences

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 462 · function

```
TConstArrayView<int32> UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetRenderDeformerNumInfluences() const
```

AST · строки 462–465

```
464 Возвращает ClothCollection->GetElements(ClothCollection->GetRenderDeformerNumInfluences())
```

<a id="sym-113721"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetRenderMaterialSoftObjectPathName

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 467 · function

```
TConstArrayView<FSoftObjectPath> UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetRenderMaterialSoftObjectPathName() const
```

AST · строки 467–470

```
469 Возвращает ClothCollection->GetElements(ClothCollection->GetRenderMaterialSoftObjectPathName())
```

<a id="sym-113722"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::FindRenderPatternByVertex

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 472 · function

```
int32 UE::Chaos::ClothAsset::FCollectionClothConstFacade::FindRenderPatternByVertex(int32 VertexIndex) const
```

AST · строки 472–475

```
474 Возвращает ClothCollection->GetArrayIndexForContainedElement(ClothCollection->GetRenderVerticesStart(), ClothCollection->GetRenderVerticesEnd(), VertexIndex)
```

<a id="sym-113723"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::FindRenderPatternByFaceIndex

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 477 · function

```
int32 UE::Chaos::ClothAsset::FCollectionClothConstFacade::FindRenderPatternByFaceIndex(int32 FaceIndex) const
```

AST · строки 477–480

```
479 Возвращает ClothCollection->GetArrayIndexForContainedElement(ClothCollection->GetRenderFacesStart(), ClothCollection->GetRenderFacesEnd(), FaceIndex)
```

<a id="sym-113724"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetNumSeams

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 482 · function

```
int32 UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetNumSeams() const
```

Возвращает результат ClothCollection->GetNumElements с аргументами ClothCollectionGroup::Seams. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 482–485

```
484 Возвращает ClothCollection->GetNumElements(ClothCollectionGroup::Seams)
```

<a id="sym-113725"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSeam

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 487 · function

```
FCollectionClothSeamConstFacade UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetSeam(int32 SeamIndex) const
```

Возвращает результат FCollectionClothSeamConstFacade с аргументами ClothCollection, SeamIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 487–490

```
489 Возвращает FCollectionClothSeamConstFacade(ClothCollection, SeamIndex)
```

<a id="sym-113726"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetNumFabrics

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 492 · function

```
int32 UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetNumFabrics() const
```

Возвращает результат ClothCollection->GetNumElements с аргументами ClothCollectionGroup::Fabrics. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 492–495

```
494 Возвращает ClothCollection->GetNumElements(ClothCollectionGroup::Fabrics)
```

<a id="sym-113727"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetFabric

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 497 · function

```
FCollectionClothFabricConstFacade UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetFabric(int32 FabricIndex) const
```

Возвращает результат FCollectionClothFabricConstFacade с аргументами ClothCollection, FabricIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 497–500

```
499 Возвращает FCollectionClothFabricConstFacade(ClothCollection, FabricIndex)
```

<a id="sym-113728"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetNumRenderVertices

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 502 · function

```
int32 UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetNumRenderVertices() const
```

Возвращает результат ClothCollection->GetNumElements с аргументами ClothCollectionGroup::RenderVertices. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 502–505

```
504 Возвращает ClothCollection->GetNumElements(ClothCollectionGroup::RenderVertices)
```

<a id="sym-113729"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetRenderPosition

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 507 · function

```
TConstArrayView<FVector3f> UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetRenderPosition() const
```

AST · строки 507–510

```
509 Возвращает ClothCollection->GetElements(ClothCollection->GetRenderPosition())
```

<a id="sym-113730"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetRenderNormal

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 512 · function

```
TConstArrayView<FVector3f> UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetRenderNormal() const
```

AST · строки 512–515

```
514 Возвращает ClothCollection->GetElements(ClothCollection->GetRenderNormal())
```

<a id="sym-113731"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetRenderTangentU

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 517 · function

```
TConstArrayView<FVector3f> UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetRenderTangentU() const
```

AST · строки 517–520

```
519 Возвращает ClothCollection->GetElements(ClothCollection->GetRenderTangentU())
```

<a id="sym-113732"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetRenderTangentV

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 522 · function

```
TConstArrayView<FVector3f> UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetRenderTangentV() const
```

AST · строки 522–525

```
524 Возвращает ClothCollection->GetElements(ClothCollection->GetRenderTangentV())
```

<a id="sym-113733"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetRenderUVs

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 527 · function

```
TConstArrayView<TArray<FVector2f>> UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetRenderUVs() const
```

AST · строки 527–530

```
529 Возвращает ClothCollection->GetElements(ClothCollection->GetRenderUVs())
```

<a id="sym-113734"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetRenderColor

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 532 · function

```
TConstArrayView<FLinearColor> UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetRenderColor() const
```

AST · строки 532–535

```
534 Возвращает ClothCollection->GetElements(ClothCollection->GetRenderColor())
```

<a id="sym-113735"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetRenderBoneIndices

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 537 · function

```
TConstArrayView<TArray<int32>> UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetRenderBoneIndices() const
```

AST · строки 537–540

```
539 Возвращает ClothCollection->GetElements(ClothCollection->GetRenderBoneIndices())
```

<a id="sym-113736"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetRenderBoneWeights

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 542 · function

```
TConstArrayView<TArray<float>> UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetRenderBoneWeights() const
```

AST · строки 542–545

```
544 Возвращает ClothCollection->GetElements(ClothCollection->GetRenderBoneWeights())
```

<a id="sym-113737"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetRenderDeformerPositionBaryCoordsAndDist

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 547 · function

```
TConstArrayView<TArray<FVector4f>> UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetRenderDeformerPositionBaryCoordsAndDist() const
```

AST · строки 547–550

```
549 Возвращает ClothCollection->GetElements(ClothCollection->GetRenderDeformerPositionBaryCoordsAndDist())
```

<a id="sym-113738"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetRenderDeformerNormalBaryCoordsAndDist

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 552 · function

```
TConstArrayView<TArray<FVector4f>> UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetRenderDeformerNormalBaryCoordsAndDist() const
```

AST · строки 552–555

```
554 Возвращает ClothCollection->GetElements(ClothCollection->GetRenderDeformerNormalBaryCoordsAndDist())
```

<a id="sym-113739"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetRenderDeformerTangentBaryCoordsAndDist

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 557 · function

```
TConstArrayView<TArray<FVector4f>> UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetRenderDeformerTangentBaryCoordsAndDist() const
```

AST · строки 557–560

```
559 Возвращает ClothCollection->GetElements(ClothCollection->GetRenderDeformerTangentBaryCoordsAndDist())
```

<a id="sym-113740"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetRenderDeformerSimIndices3D

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 562 · function

```
TConstArrayView<TArray<FIntVector3>> UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetRenderDeformerSimIndices3D() const
```

AST · строки 562–565

```
564 Возвращает ClothCollection->GetElements(ClothCollection->GetRenderDeformerSimIndices3D())
```

<a id="sym-113741"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetRenderDeformerWeight

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 567 · function

```
TConstArrayView<TArray<float>> UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetRenderDeformerWeight() const
```

AST · строки 567–570

```
569 Возвращает ClothCollection->GetElements(ClothCollection->GetRenderDeformerWeight())
```

<a id="sym-113742"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetRenderDeformerSkinningBlend

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 572 · function

```
TConstArrayView<float> UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetRenderDeformerSkinningBlend() const
```

AST · строки 572–575

```
574 Возвращает ClothCollection->GetElements(ClothCollection->GetRenderDeformerSkinningBlend())
```

<a id="sym-113743"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetRenderCustomResizingBlend

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 577 · function

```
TConstArrayView<float> UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetRenderCustomResizingBlend() const
```

AST · строки 577–580

```
579 Возвращает ClothCollection->GetElements(ClothCollection->GetRenderCustomResizingBlend())
```

<a id="sym-113744"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetNumRenderFaces

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 582 · function

```
int32 UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetNumRenderFaces() const
```

Возвращает результат ClothCollection->GetNumElements с аргументами ClothCollectionGroup::RenderFaces. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 582–585

```
584 Возвращает ClothCollection->GetNumElements(ClothCollectionGroup::RenderFaces)
```

<a id="sym-113745"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetRenderIndices

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 587 · function

```
TConstArrayView<FIntVector3> UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetRenderIndices() const
```

AST · строки 587–590

```
589 Возвращает ClothCollection->GetElements(ClothCollection->GetRenderIndices())
```

<a id="sym-113746"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetNumCustomResizingRegions

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 592 · function

```
int32 UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetNumCustomResizingRegions() const
```

Возвращает результат ClothCollection->GetNumElements с аргументами ClothCollectionGroup::CustomResizingRegions. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 592–595

```
594 Возвращает ClothCollection->GetNumElements(ClothCollectionGroup::CustomResizingRegions)
```

<a id="sym-113747"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetCustomResizingRegionSet

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 597 · function

```
TConstArrayView<FString> UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetCustomResizingRegionSet() const
```

AST · строки 597–600

```
599 Возвращает ClothCollection->GetElements(ClothCollection->GetCustomResizingRegionSet())
```

<a id="sym-113748"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetCustomResizingRegionType

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 602 · function

```
TConstArrayView<int32> UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetCustomResizingRegionType() const
```

AST · строки 602–605

```
604 Возвращает ClothCollection->GetElements(ClothCollection->GetCustomResizingRegionType())
```

<a id="sym-113749"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::HasWeightMap

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 607 · function

```
bool UE::Chaos::ClothAsset::FCollectionClothConstFacade::HasWeightMap(const FName & Name) const
```

AST · строки 607–610

```
609 Возвращает ClothCollection->HasUserDefinedAttribute<float>(Name, ClothCollectionGroup::SimVertices3D)
```

<a id="sym-113750"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetWeightMapNames

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 612 · function

```
TArray<FName> UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetWeightMapNames() const
```

AST · строки 612–615

```
614 Возвращает ClothCollection->GetUserDefinedAttributeNames<float>(ClothCollectionGroup::SimVertices3D)
```

<a id="sym-113751"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetWeightMap

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 617 · function

```
TConstArrayView<float> UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetWeightMap(const FName & Name) const
```

AST · строки 617–620

```
619 Возвращает ClothCollection->GetElements(ClothCollection->GetUserDefinedAttribute<float>(Name, ClothCollectionGroup::SimVertices3D))
```

<a id="sym-113752"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::HasUserDefinedAttribute

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 624 · function

```
bool UE::Chaos::ClothAsset::FCollectionClothConstFacade::HasUserDefinedAttribute(const FName & Name,const FName & GroupName) const
```

AST · строки 624–627

```
626 Возвращает ClothCollection->HasUserDefinedAttribute<T>(Name, GroupName)
```

<a id="sym-113753"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::HasUserDefinedAttribute

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 628 · prototype

```
bool UE::Chaos::ClothAsset::FCollectionClothConstFacade::HasUserDefinedAttribute(const FName & Name,const FName & GroupName) const
```

[Разбор связанной реализации](symbols-0114.md#sym-113752)

<a id="sym-113754"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::HasUserDefinedAttribute

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 629 · prototype

```
bool UE::Chaos::ClothAsset::FCollectionClothConstFacade::HasUserDefinedAttribute(const FName & Name,const FName & GroupName) const
```

[Разбор связанной реализации](symbols-0114.md#sym-113752)

<a id="sym-113755"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::HasUserDefinedAttribute

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 630 · prototype

```
bool UE::Chaos::ClothAsset::FCollectionClothConstFacade::HasUserDefinedAttribute(const FName & Name,const FName & GroupName) const
```

[Разбор связанной реализации](symbols-0114.md#sym-113752)

<a id="sym-113756"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetUserDefinedAttributeNames

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 634 · function

```
bool FCollectionClothConstFacade::HasUserDefinedAttribute TArray<FName> UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetUserDefinedAttributeNames(const FName & GroupName) const
```

AST · строки 634–637

```
636 Возвращает ClothCollection->GetUserDefinedAttributeNames<T>(GroupName)
```

<a id="sym-113757"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetUserDefinedAttributeNames

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 638 · prototype

```
TArray UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetUserDefinedAttributeNames(const FName & GroupName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-113758"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetUserDefinedAttributeNames

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 639 · prototype

```
TArray UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetUserDefinedAttributeNames(const FName & GroupName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-113759"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetUserDefinedAttributeNames

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 640 · prototype

```
TArray UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetUserDefinedAttributeNames(const FName & GroupName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-113760"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetUserDefinedAttributeNames

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 641 · prototype

```
TArray UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetUserDefinedAttributeNames(const FName & GroupName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-113761"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetUserDefinedAttribute

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 644 · function

```
TConstArrayView<T> UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetUserDefinedAttribute(const FName & Name,const FName & GroupName) const
```

AST · строки 644–647

```
646 Возвращает ClothCollection->GetElements(ClothCollection->GetUserDefinedAttribute<T>(Name, GroupName))
```

<a id="sym-113762"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetUserDefinedAttribute

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 648 · prototype

```
TConstArrayView UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetUserDefinedAttribute(const FName & Name,const FName & GroupName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-113763"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetUserDefinedAttribute

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 649 · prototype

```
TConstArrayView UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetUserDefinedAttribute(const FName & Name,const FName & GroupName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-113764"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetUserDefinedAttribute

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 650 · prototype

```
TConstArrayView UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetUserDefinedAttribute(const FName & Name,const FName & GroupName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-113765"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetUserDefinedAttribute

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 651 · prototype

```
TConstArrayView UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetUserDefinedAttribute(const FName & Name,const FName & GroupName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-113766"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::IsValidClothCollectionGroupName

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 653 · function

```
bool UE::Chaos::ClothAsset::FCollectionClothConstFacade::IsValidClothCollectionGroupName(const FName & GroupName)
```

Возвращает результат FClothCollection::IsValidClothCollectionGroupName с аргументами GroupName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 653–656

```
655 Возвращает FClothCollection::IsValidClothCollectionGroupName(GroupName)
```

<a id="sym-113767"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetValidClothCollectionGroupName

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 658 · function

```
TArray<FName> UE::Chaos::ClothAsset::FCollectionClothConstFacade::GetValidClothCollectionGroupName()
```

Возвращает результат FClothCollection::GetValidClothCollectionGroupName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 658–661

```
660 Возвращает FClothCollection::GetValidClothCollectionGroupName()
```

<a id="sym-113768"></a>

## UE::Chaos::ClothAsset::FCollectionClothConstFacade::BuildSimulationMesh

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 663 · function

```
void UE::Chaos::ClothAsset::FCollectionClothConstFacade::BuildSimulationMesh(TArray<FVector3f> & Positions,TArray<FVector3f> & Normals,TArray<uint32> & Indices,TArray<FVector2f> & PatternsPositions,TArray<uint32> & PatternsIndices,TArray<uint32> & PatternToWeldedIndices,TArray<TArray<int32>> * OptionalWeldedToPatternIndices) const
```

AST · строки 663–701

```
666 Записывает в Positions значение GetSimPosition3D()
667 Записывает в Normals значение GetSimNormal()
668 Записывает в PatternsPositions значение GetSimPosition2D()
669 Записывает в PatternToWeldedIndices значение GetSimVertex3DLookup()
670 Если (OptionalWeldedToPatternIndices)
672   Записывает в *OptionalWeldedToPatternIndices значение GetSimVertex2DLookup()
675 Перебор — for (const FIntVector3& Face : GetSimIndices2D())
677   Вызывает PatternsIndices.Add(Face[0])
678   Вызывает PatternsIndices.Add(Face[1])
679   Вызывает PatternsIndices.Add(Face[2])
683 Вызывает PatternsIndices.Reset(GetNumSimFaces() * 3)
684 Вызывает Indices.Reset(GetNumSimFaces() * 3)
685 Цикл — for(int32 FaceIdx = 0; FaceIdx < GetNumSimFaces(); ++FaceIdx)
687   Объявляет — const FIntVector3 Face3D = GetSimIndices3D()[FaceIdx];
689   Если (Face3D[0] != Face3D[1] && Face3D[0] != Face3D[2] && Face3D[1] != Face3D[2])
691     Вызывает Indices.Add(Face3D[0])
692     Вызывает Indices.Add(Face3D[1])
693     Вызывает Indices.Add(Face3D[2])
695     Объявляет — const FIntVector3 Face2D = GetSimIndices2D()[FaceIdx];
696     Вызывает PatternsIndices.Add(Face2D[0])
697     Вызывает PatternsIndices.Add(Face2D[1])
698     Вызывает PatternsIndices.Add(Face2D[2])
```

<a id="sym-113769"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::FCollectionClothFacade

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 703 · function

```
UE::Chaos::ClothAsset::FCollectionClothFacade::FCollectionClothFacade(const TSharedRef<FManagedArrayCollection> & ManagedArrayCollection)
```

AST · строки 703–706

```
704 Инициализирует — : FCollectionClothConstFacade(MakeShared<FClothCollection>(ManagedArrayCollection))
705 Пустое тело функции.
```

<a id="sym-113770"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::FCollectionClothFacade

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 708 · function

```
UE::Chaos::ClothAsset::FCollectionClothFacade::FCollectionClothFacade(const TSharedRef<FClothCollection> & InClothCollection)
```

AST · строки 708–711

```
709 Инициализирует — : FCollectionClothConstFacade(InClothCollection)
710 Пустое тело функции.
```

<a id="sym-113771"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::DefineSchema

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 713 · function

```
void UE::Chaos::ClothAsset::FCollectionClothFacade::DefineSchema(EClothCollectionExtendedSchemas OptionalSchemas)
```

AST · строки 713–717

```
715 Вызывает GetClothCollection()->DefineSchema(OptionalSchemas)
716 Вызывает SetDefaults()
```

<a id="sym-113772"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::PostSerialize

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 719 · function

```
void UE::Chaos::ClothAsset::FCollectionClothFacade::PostSerialize(const FArchive & Ar)
```

AST · строки 719–722

```
721 Вызывает GetClothCollection()->PostSerialize(Ar)
```

<a id="sym-113773"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::Reset

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 724 · function

```
void UE::Chaos::ClothAsset::FCollectionClothFacade::Reset()
```

AST · строки 724–741

```
726 Вызывает GetClothCollection()->SetNumElements(0, ClothCollectionGroup::Lods)
727 Вызывает GetClothCollection()->SetNumElements(1, ClothCollectionGroup::Lods)
728 Вызывает RemoveAllSimVertices3D()
729 Вызывает SetNumSimPatterns(0)
730 Вызывает SetNumRenderPatterns(0)
731 Вызывает SetNumSeams(0)
732 Вызывает SetNumFabrics(0)
733 Если (HasSolverElement())
735   Вызывает GetClothCollection()->SetNumElements(0, ClothCollectionGroup::Solvers)
736   Вызывает GetClothCollection()->SetNumElements(1, ClothCollectionGroup::Solvers)
738 Вызывает SetNumSimMorphTargets(0)
739 Вызывает SetNumCustomResizingRegions(0)
740 Вызывает SetNumSimAccessoryMeshes(0)
```

<a id="sym-113774"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::Initialize

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 743 · function

```
void UE::Chaos::ClothAsset::FCollectionClothFacade::Initialize(const FCollectionClothConstFacade & Other)
```

AST · строки 743–757

```
745 Вызывает Reset()
748 Если (Other.IsValid(EClothCollectionExtendedSchemas::Solvers) && Other.HasSolverElement())
750   Вызывает SetSolverGravity(Other.GetSolverGravity())
751   Вызывает SetSolverAirDamping(Other.GetSolverAirDamping())
752   Вызывает SetSolverSubSteps(Other.GetSolverSubSteps())
753   Вызывает SetSolverTimeStep(Other.GetSolverTimeStep())
756 Вызывает Append(Other)
```

<a id="sym-113775"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::Append

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 759 · function

```
void UE::Chaos::ClothAsset::FCollectionClothFacade::Append(const FCollectionClothConstFacade & Other)
```

AST · строки 759–982

```
762 Ветка препроцессора — #if DO_ENSURE
763   Цикл — for (int32 SeamIndex = 0; SeamIndex < GetNumSeams(); ++SeamIndex)
765     Вызывает GetSeam(SeamIndex).ValidateSeam()
771 Если (GetPhysicsAssetSoftObjectPathName().IsNull())
773   Вызывает SetPhysicsAssetSoftObjectPathName(Other.GetPhysicsAssetSoftObjectPathName())
775 Если (GetSkeletalMeshSoftObjectPathName().IsNull())
777   Вызывает SetSkeletalMeshSoftObjectPathName(Other.GetSkeletalMeshSoftObjectPathName())
779 Если (GetReferenceBoneName() == NAME_None)
781   Вызывает SetReferenceBoneName(Other.GetReferenceBoneName())
783 Если (GetCopyAllUserAttributesToSimModel() == false)
785   Вызывает SetCopyAllUserAttributesToSimModel(Other.GetCopyAllUserAttributesToSimModel())
788 Объявляет — const bool bOtherHasResizingData = Other.IsValid(EClothCollectionExtendedSchemas::Resizing);
789 Если (bOtherHasResizingData)
791   Вызывает DefineSchema(EClothCollectionExtendedSchemas::Resizing)
801 Объявляет — const int32 StartNumSimVertices3D = GetNumSimVertices3D();
802 Объявляет — const int32 OtherNumSimVertices3D = Other.GetNumSimVertices3D();
803 Вызывает GetClothCollection()->SetNumElements(StartNumSimVertices3D + OtherNumSimVertices3D, ClothCollectionGroup::SimVertices3D)
804 Вызывает FClothCollection::CopyArrayViewData(GetSimPosition3D().Right(OtherNumSimVertices3D), Other.GetSimPosition3D())
805 Вызывает FClothCollection::CopyArrayViewData(GetSimNormal().Right(OtherNumSimVertices3D), Other.GetSimNormal())
806 Вызывает FClothCollection::CopyArrayViewData(GetSimBoneIndices().Right(OtherNumSimVertices3D), Other.GetSimBoneIndices())
807 Вызывает FClothCollection::CopyArrayViewData(GetSimBoneWeights().Right(OtherNumSimVertices3D), Other.GetSimBoneWeights())
808 Вызывает FClothCollection::CopyArrayViewDataAndApplyOffset(GetTetherKinematicIndex().Right(OtherNumSimVertices3D), Other.GetTetherKinematicIndex(), StartNumSimVertices3D)
809 Вызывает FClothCollection::CopyArrayViewData(GetTetherReferenceLength().Right(OtherNumSimVertices3D), Other.GetTetherReferenceLength())
810 Если (bOtherHasResizingData)
812   Вызывает FClothCollection::CopyArrayViewData(GetSimCustomResizingBlend().Right(OtherNumSimVertices3D), Other.GetSimCustomResizingBlend())
813   Вызывает FClothCollection::CopyArrayViewData(GetPreResizedSimPosition3D().Right(OtherNumSimVertices3D), Other.GetPreResizedSimPosition3D())
817 Объявляет — const int32 StartNumFabrics = GetNumFabrics();
818 Объявляет — const int32 OtherNumFabrics = Other.GetNumFabrics();
819 Вызывает SetNumFabrics(StartNumFabrics + OtherNumFabrics)
820 Цикл — for (int32 FabricIndex = 0; FabricIndex < OtherNumFabrics; ++FabricIndex)
822   Вызывает GetFabric(FabricIndex + StartNumFabrics).Initialize(Other.GetFabric(FabricIndex))
826 Объявляет — const bool bHadImportData = IsValid(EClothCollectionExtendedSchemas::Import);
827 Объявляет — const int32 StartNumSimVertices2D = GetNumSimVertices2D();
828 Объявляет — const int32 StartNumSimPatterns = GetNumSimPatterns();
829 Объявляет — const int32 OtherNumSimPatterns = Other.GetNumSimPatterns();
830 Вызывает SetNumSimPatterns(StartNumSimPatterns + OtherNumSimPatterns)
831 Цикл — for (int32 PatternIndex = 0; PatternIndex < OtherNumSimPatterns; ++PatternIndex)
833   Вызывает GetSimPattern(StartNumSimPatterns + PatternIndex).Initialize(Other.GetSimPattern(PatternIndex), StartNumSimVertices3D, StartNumFabrics)
835 Объявляет — const bool bOtherHasImportData = Other.IsValid(EClothCollectionExtendedSchemas::Import);
836 Если (bOtherHasImportData && !bHadImportData)
838   Вызывает DefineSchema(EClothCollectionExtendedSchemas::Import)
839   Объявляет — TArrayView<int32> ImportVertexID = GetSimImportVertexID();
840   Цикл — for (int32 Index = 0; Index < StartNumSimVertices2D; ++Index)
842     Записывает в ImportVertexID[Index] значение INDEX_NONE
847 Объявляет — const int32 StartNumSeamStitches = ClothCollection->GetNumElements(ClothCollectionGroup::SeamStitches);
848 Объявляет — const int32 StartNumSeams = GetNumSeams();
849 Объявляет — const int32 OtherNumSeams = Other.GetNumSeams();
850 Вызывает SetNumSeams(StartNumSeams + OtherNumSeams)
851 Цикл — for (int32 SeamIndex = 0; SeamIndex < OtherNumSeams; ++SeamIndex)
853   Вызывает Other.GetSeam(SeamIndex).ValidateSeam()
854   Вызывает GetSeam(SeamIndex + StartNumSeams).Initialize(Other.GetSeam(SeamIndex), StartNumSimVertices2D, StartNumSimVertices3D)
858 Вызывает FClothCollection::CopyArrayViewDataAndApplyOffset( GetClothCollection()->GetElements(GetClothCollection()->GetSimVertex2DLookup()).Right(OtherNumSimVertices3D), Other.GetSimVertex2DLookup(), StartNumSimVertices2D)
861 Вызывает FClothCollection::CopyArrayViewDataAndApplyOffset( GetClothCollection()->GetElements(GetClothCollection()->GetSeamStitchLookup()).Right(OtherNumSimVertices3D), Other.GetSeamStitchLookup(), StartNumSeamStitches)
865 Ветка препроцессора — #if DO_ENSURE
866   Цикл — for (int32 SeamIndex = 0; SeamIndex < OtherNumSeams; ++SeamIndex)
868     Вызывает GetSeam(SeamIndex + StartNumSeams).ValidateSeam()
873 Объявляет — const int32 StartNumSimMorphTargets = GetNumSimMorphTargets();
874 Объявляет — const int32 OtherNumSimMorphTargets = Other.GetNumSimMorphTargets();
875 Вызывает SetNumSimMorphTargets(StartNumSimMorphTargets + OtherNumSimMorphTargets)
876 Цикл — for (int32 TargetIndex = 0; TargetIndex < OtherNumSimMorphTargets; ++TargetIndex)
878   Вызывает GetSimMorphTarget(TargetIndex + StartNumSimMorphTargets).Initialize(Other.GetSimMorphTarget(TargetIndex), StartNumSimVertices3D)
882 Объявляет — const int32 StartNumRenderPatterns = GetNumRenderPatterns();
883 Объявляет — const int32 OtherNumRenderPatterns = Other.GetNumRenderPatterns();
884 Вызывает SetNumRenderPatterns(StartNumRenderPatterns + OtherNumRenderPatterns)
885 Цикл — for (int32 PatternIndex = 0; PatternIndex < OtherNumRenderPatterns; ++PatternIndex)
887   Вызывает GetRenderPattern(PatternIndex + StartNumRenderPatterns).Initialize(Other.GetRenderPattern(PatternIndex), StartNumSimVertices3D)
891 Если (bOtherHasResizingData)
893   Объявляет — const int32 StartNumResizingBindingGroups = GetNumCustomResizingRegions();
894   Объявляет — const int32 OtherNumResizingBindingGroups = Other.GetNumCustomResizingRegions();
895   Вызывает SetNumCustomResizingRegions(StartNumResizingBindingGroups + OtherNumResizingBindingGroups)
896   Вызывает FClothCollection::CopyArrayViewData(GetCustomResizingRegionSet().Right(OtherNumResizingBindingGroups), Other.GetCustomResizingRegionSet())
897   Вызывает FClothCollection::CopyArrayViewData(GetCustomResizingRegionType().Right(OtherNumResizingBindingGroups), Other.GetCustomResizingRegionType())
903 Объявляет — const int32 StartNumAccessoryMeshes = GetNumSimAccessoryMeshes();
904 Объявляет — const int32 OtherNumAccessoryMeshes = Other.GetNumSimAccessoryMeshes();
905 Объявляет — TConstArrayView<FName> OtherSimAccessoryMeshNames = Other.GetSimAccessoryMeshName();
906 Цикл — for (int32 ExistingMeshIndex = 0; ExistingMeshIndex < StartNumAccessoryMeshes; ++ExistingMeshIndex)
908   Объявляет — FCollectionClothSimAccessoryMeshFacade MeshFacade = GetSimAccessoryMesh(ExistingMeshIndex);
909   Объявляет — const int32 OtherMatchingMeshIndex = OtherSimAccessoryMeshNames.IndexOfByKey(MeshFacade.GetSimAccessoryMeshName());
910   Если (OtherMatchingMeshIndex != INDEX_NONE)
912     Объявляет — FCollectionClothSimAccessoryMeshConstFacade OtherMeshFacade = Other.GetSimAccessoryMesh(OtherMatchingMeshIndex);
913     Вызывает FClothCollection::CopyArrayViewData(MeshFacade.GetSimAccessoryMeshPosition3D().Right(OtherNumSimVertices3D), OtherMeshFacade.GetSimAccessoryMeshPosition3D())
914     Вызывает FClothCollection::CopyArrayViewData(MeshFacade.GetSimAccessoryMeshNormal().Right(OtherNumSimVertices3D), OtherMeshFacade.GetSimAccessoryMeshNormal())
915     Вызывает FClothCollection::CopyArrayViewData(MeshFacade.GetSimAccessoryMeshBoneIndices().Right(OtherNumSimVertices3D), OtherMeshFacade.GetSimAccessoryMeshBoneIndices())
916     Вызывает FClothCollection::CopyArrayViewData(MeshFacade.GetSimAccessoryMeshBoneWeights().Right(OtherNumSimVertices3D), OtherMeshFacade.GetSimAccessoryMeshBoneWeights())
918   Иначе
920     Вызывает FClothCollection::CopyArrayViewData(MeshFacade.GetSimAccessoryMeshPosition3D().Right(OtherNumSimVertices3D), Other.GetSimPosition3D())
921     Вызывает FClothCollection::CopyArrayViewData(MeshFacade.GetSimAccessoryMeshNormal().Right(OtherNumSimVertices3D), Other.GetSimNormal())
922     Вызывает FClothCollection::CopyArrayViewData(MeshFacade.GetSimAccessoryMeshBoneIndices().Right(OtherNumSimVertices3D), Other.GetSimBoneIndices())
923     Вызывает FClothCollection::CopyArrayViewData(MeshFacade.GetSimAccessoryMeshBoneWeights().Right(OtherNumSimVertices3D), Other.GetSimBoneWeights())
926 Цикл — for (int32 OtherMeshIndex = 0; OtherMeshIndex < OtherNumAccessoryMeshes; ++OtherMeshIndex)
928   Объявляет — FCollectionClothSimAccessoryMeshConstFacade OtherMeshFacade = Other.GetSimAccessoryMesh(OtherMeshIndex);
929   Объявляет — const int32 MatchingMeshIndex = GetSimAccessoryMeshName().IndexOfByKey(OtherMeshFacade.GetSimAccessoryMeshName());
930   Если (MatchingMeshIndex == INDEX_NONE)
932     Объявляет — FCollectionClothSimAccessoryMeshFacade MeshFacade = AddGetSimAccessoryMesh();
934     Вызывает MeshFacade.Initialize(OtherMeshFacade.GetSimAccessoryMeshName(), GetSimPosition3D(), GetSimNormal(), GetSimBoneIndices(), GetSimBoneWeights())
935     Вызывает FClothCollection::CopyArrayViewData(MeshFacade.GetSimAccessoryMeshPosition3D().Right(OtherNumSimVertices3D), OtherMeshFacade.GetSimAccessoryMeshPosition3D())
936     Вызывает FClothCollection::CopyArrayViewData(MeshFacade.GetSimAccessoryMeshNormal().Right(OtherNumSimVertices3D), OtherMeshFacade.GetSimAccessoryMeshNormal())
937     Вызывает FClothCollection::CopyArrayViewData(MeshFacade.GetSimAccessoryMeshBoneIndices().Right(OtherNumSimVertices3D), OtherMeshFacade.GetSimAccessoryMeshBoneIndices())
938     Вызывает FClothCollection::CopyArrayViewData(MeshFacade.GetSimAccessoryMeshBoneWeights().Right(OtherNumSimVertices3D), OtherMeshFacade.GetSimAccessoryMeshBoneWeights())
944 Объявляет — const TArray<FName> WeightMapNames = Other.GetWeightMapNames();
945 Перебор — for (const FName& WeightMapName : WeightMapNames)
947   Вызывает AddWeightMap(WeightMapName)
948   Вызывает FClothCollection::CopyArrayViewData(GetWeightMap(WeightMapName).Right(OtherNumSimVertices3D), Other.GetWeightMap(WeightMapName))
952 Объявляет — static const TArray<FName> ClothCollectionGroups = { ClothCollectionGroup::SimFaces, // Face int maps (self collision layers) ClothCollectionGroup::RenderPatterns, // RecomputeTangents ClothCollectionGroup::RenderVertices };
959 Перебор — for (const FName& Group : ClothCollectionGroups)
961   Объявляет — const int32 OtherNumElements = Other.ClothCollection->GetNumElements(Group);
963   Объявляет — const TArray<FName> IntAttributeNames = Other.GetUserDefinedAttributeNames<int32>(Group);
964   Перебор — for (const FName& AttributeName : IntAttributeNames)
966     Вызывает AddUserDefinedAttribute<int32>(AttributeName, Group)
967     Вызывает FClothCollection::CopyArrayViewData(GetUserDefinedAttribute<int32>(AttributeName, Group).Right(OtherNumElements), Other.GetUserDefinedAttribute<int32>(AttributeName, Group))
969   Объявляет — const TArray<FName> FloatAttributeNames = Other.GetUserDefinedAttributeNames<float>(Group);
970   Перебор — for (const FName& AttributeName : FloatAttributeNames)
972     Вызывает AddUserDefinedAttribute<float>(AttributeName, Group)
973     Вызывает FClothCollection::CopyArrayViewData(GetUserDefinedAttribute<float>(AttributeName, Group).Right(OtherNumElements), Other.GetUserDefinedAttribute<float>(AttributeName, Group))
975   Объявляет — const TArray<FName> VectorAttributeNames = Other.GetUserDefinedAttributeNames<FVector3f>(Group);
976   Перебор — for (const FName& AttributeName : VectorAttributeNames)
978     Вызывает AddUserDefinedAttribute<FVector3f>(AttributeName, Group)
979     Вызывает FClothCollection::CopyArrayViewData(GetUserDefinedAttribute<FVector3f>(AttributeName, Group).Right(OtherNumElements), Other.GetUserDefinedAttribute<FVector3f>(AttributeName, Group))
```

<a id="sym-113776"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::InitializeCookedOnly

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 984 · function

```
void UE::Chaos::ClothAsset::FCollectionClothFacade::InitializeCookedOnly(const FCollectionClothConstFacade & Other)
```

AST · строки 984–1009

```
986 Объявляет — constexpr bool bCookedOnly = true;
987 Вызывает SetNumSimMorphTargets(0, bCookedOnly)
990 Объявляет — const int32 OtherNumSimMorphTargets = Other.GetNumSimMorphTargets();
991 Вызывает SetNumSimMorphTargets(OtherNumSimMorphTargets, bCookedOnly)
992 Цикл — for (int32 TargetIndex = 0; TargetIndex < OtherNumSimMorphTargets; ++TargetIndex)
994   Вызывает GetSimMorphTarget(TargetIndex).Initialize(Other.GetSimMorphTarget(TargetIndex), 0)
998 Вызывает GetClothCollection()->SetNumElements(Other.GetNumSimVertices3D(), ClothCollectionGroup::SimVertices3D)
999 Вызывает FClothCollection::CopyArrayViewData(GetPreResizedSimPosition3D().Right(Other.GetNumSimVertices3D()), Other.GetPreResizedSimPosition3D())
1002 Вызывает SetNumSimAccessoryMeshes(0, bCookedOnly)
1003 Объявляет — const int32 OtherNumSimAccessoryMeshes = Other.GetNumSimAccessoryMeshes();
1004 Вызывает SetNumSimAccessoryMeshes(OtherNumSimAccessoryMeshes, bCookedOnly)
1005 Цикл — for (int32 MeshIndex = 0; MeshIndex < OtherNumSimAccessoryMeshes; ++MeshIndex)
1007   Вызывает GetSimAccessoryMesh(MeshIndex).Initialize(Other.GetSimAccessoryMesh(MeshIndex))
```

<a id="sym-113777"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::SetPhysicsAssetSoftObjectPathName

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 1011 · function

```
void UE::Chaos::ClothAsset::FCollectionClothFacade::SetPhysicsAssetSoftObjectPathName(const FSoftObjectPath & PathName)
```

AST · строки 1011–1017

```
1013 Если (ClothCollection->GetNumElements(ClothCollectionGroup::Lods) && GetClothCollection()->GetPhysicsAssetSoftObjectPathName())
1015   Записывает в (*GetClothCollection()->GetPhysicsAssetSoftObjectPathName())[0] значение PathName
```

<a id="sym-113778"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::SetSkeletalMeshSoftObjectPathName

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 1019 · function

```
void UE::Chaos::ClothAsset::FCollectionClothFacade::SetSkeletalMeshSoftObjectPathName(const FSoftObjectPath & PathName)
```

AST · строки 1019–1025

```
1021 Если (ClothCollection->GetNumElements(ClothCollectionGroup::Lods) && GetClothCollection()->GetSkeletalMeshSoftObjectPathName())
1023   Записывает в (*GetClothCollection()->GetSkeletalMeshSoftObjectPathName())[0] значение PathName
```

<a id="sym-113779"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::SetReferenceBoneName

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 1027 · function

```
void UE::Chaos::ClothAsset::FCollectionClothFacade::SetReferenceBoneName(const FName & BoneName)
```

AST · строки 1027–1033

```
1029 Если (ClothCollection->GetNumElements(ClothCollectionGroup::Lods))
1031   Записывает в (*GetClothCollection()->GetReferenceBoneName())[0] значение BoneName
```

<a id="sym-113780"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::SetCopyAllUserAttributesToSimModel

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 1035 · function

```
void UE::Chaos::ClothAsset::FCollectionClothFacade::SetCopyAllUserAttributesToSimModel(bool bValue)
```

AST · строки 1035–1041

```
1037 Если (ClothCollection->GetNumElements(ClothCollectionGroup::Lods) && GetClothCollection()->GetCopyAllUserAttributesToSimModel())
1039   Записывает в (*GetClothCollection()->GetCopyAllUserAttributesToSimModel())[0] значение bValue
```

<a id="sym-113781"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::SetSolverGravity

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 1043 · function

```
void UE::Chaos::ClothAsset::FCollectionClothFacade::SetSolverGravity(const FVector3f & SolverGravity)
```

AST · строки 1043–1050

```
1045 Если (!IsValid(EClothCollectionExtendedSchemas::Solvers))
1047   Вызывает DefineSchema(EClothCollectionExtendedSchemas::Solvers)
1049 Записывает в (*GetClothCollection()->GetSolverGravity())[0] значение SolverGravity
```

<a id="sym-113782"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::SetSolverAirDamping

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 1052 · function

```
void UE::Chaos::ClothAsset::FCollectionClothFacade::SetSolverAirDamping(const float SolverAirDamping)
```

AST · строки 1052–1059

```
1054 Если (!IsValid(EClothCollectionExtendedSchemas::Solvers))
1056   Вызывает DefineSchema(EClothCollectionExtendedSchemas::Solvers)
1058 Записывает в (*GetClothCollection()->GetSolverAirDamping())[0] значение SolverAirDamping
```

<a id="sym-113783"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::SetSolverTimeStep

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 1061 · function

```
void UE::Chaos::ClothAsset::FCollectionClothFacade::SetSolverTimeStep(const float SolverTimeStep)
```

AST · строки 1061–1068

```
1063 Если (!IsValid(EClothCollectionExtendedSchemas::Solvers))
1065   Вызывает DefineSchema(EClothCollectionExtendedSchemas::Solvers)
1067 Записывает в (*GetClothCollection()->GetSolverTimeStep())[0] значение SolverTimeStep
```

<a id="sym-113784"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::SetSolverSubSteps

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 1070 · function

```
void UE::Chaos::ClothAsset::FCollectionClothFacade::SetSolverSubSteps(const int32 SolverSubSteps)
```

AST · строки 1070–1077

```
1072 Если (!IsValid(EClothCollectionExtendedSchemas::Solvers))
1074   Вызывает DefineSchema(EClothCollectionExtendedSchemas::Solvers)
1076 Записывает в (*GetClothCollection()->GetSolverSubSteps())[0] значение SolverSubSteps
```

<a id="sym-113785"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::GetSimPosition2D

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 1079 · function

```
TArrayView<FVector2f> UE::Chaos::ClothAsset::FCollectionClothFacade::GetSimPosition2D()
```

AST · строки 1079–1082

```
1081 Возвращает GetClothCollection()->GetElements(GetClothCollection()->GetSimPosition2D())
```

<a id="sym-113786"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::GetSimVertex3DLookupPrivate

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 1084 · function

```
TArrayView<int32> UE::Chaos::ClothAsset::FCollectionClothFacade::GetSimVertex3DLookupPrivate()
```

AST · строки 1084–1087

```
1086 Возвращает GetClothCollection()->GetElements(GetClothCollection()->GetSimVertex3DLookup())
```

<a id="sym-113787"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::GetSimImportVertexID

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 1089 · function

```
TArrayView<int32> UE::Chaos::ClothAsset::FCollectionClothFacade::GetSimImportVertexID()
```

AST · строки 1089–1096

```
1091 Если (!IsValid(EClothCollectionExtendedSchemas::Import))
1093   Вызывает DefineSchema(EClothCollectionExtendedSchemas::Import)
1095 Возвращает GetClothCollection()->GetElements(GetClothCollection()->GetSimImportVertexID())
```

<a id="sym-113788"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::GetSimPosition3D

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 1098 · function

```
TArrayView<FVector3f> UE::Chaos::ClothAsset::FCollectionClothFacade::GetSimPosition3D()
```

AST · строки 1098–1101

```
1100 Возвращает GetClothCollection()->GetElements(GetClothCollection()->GetSimPosition3D())
```

<a id="sym-113789"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::GetPreResizedSimPosition3D

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 1103 · function

```
TArrayView<FVector3f> UE::Chaos::ClothAsset::FCollectionClothFacade::GetPreResizedSimPosition3D()
```

AST · строки 1103–1106

```
1105 Возвращает GetClothCollection()->GetElements(GetClothCollection()->GetPreResizedSimPosition3D())
```

<a id="sym-113790"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::GetSimNormal

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 1108 · function

```
TArrayView<FVector3f> UE::Chaos::ClothAsset::FCollectionClothFacade::GetSimNormal()
```

AST · строки 1108–1111

```
1110 Возвращает GetClothCollection()->GetElements(GetClothCollection()->GetSimNormal())
```

<a id="sym-113791"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::GetSimBoneIndices

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 1113 · function

```
TArrayView<TArray<int32>> UE::Chaos::ClothAsset::FCollectionClothFacade::GetSimBoneIndices()
```

AST · строки 1113–1116

```
1115 Возвращает GetClothCollection()->GetElements(GetClothCollection()->GetSimBoneIndices())
```

<a id="sym-113792"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::GetSimBoneWeights

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 1118 · function

```
TArrayView<TArray<float>> UE::Chaos::ClothAsset::FCollectionClothFacade::GetSimBoneWeights()
```

AST · строки 1118–1121

```
1120 Возвращает GetClothCollection()->GetElements(GetClothCollection()->GetSimBoneWeights())
```

<a id="sym-113793"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::GetTetherKinematicIndex

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 1123 · function

```
TArrayView<TArray<int32>> UE::Chaos::ClothAsset::FCollectionClothFacade::GetTetherKinematicIndex()
```

AST · строки 1123–1126

```
1125 Возвращает GetClothCollection()->GetElements(GetClothCollection()->GetTetherKinematicIndex())
```

<a id="sym-113794"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::GetTetherReferenceLength

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 1128 · function

```
TArrayView<TArray<float>> UE::Chaos::ClothAsset::FCollectionClothFacade::GetTetherReferenceLength()
```

AST · строки 1128–1131

```
1130 Возвращает GetClothCollection()->GetElements(GetClothCollection()->GetTetherReferenceLength())
```

<a id="sym-113795"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::GetSimCustomResizingBlend

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 1133 · function

```
TArrayView<float> UE::Chaos::ClothAsset::FCollectionClothFacade::GetSimCustomResizingBlend()
```

AST · строки 1133–1136

```
1135 Возвращает GetClothCollection()->GetElements(GetClothCollection()->GetSimCustomResizingBlend())
```

<a id="sym-113796"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::GetSeamStitchLookupPrivate

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 1138 · function

```
TArrayView<TArray<int32>> UE::Chaos::ClothAsset::FCollectionClothFacade::GetSeamStitchLookupPrivate()
```

AST · строки 1138–1141

```
1140 Возвращает GetClothCollection()->GetElements(GetClothCollection()->GetSeamStitchLookup())
```

<a id="sym-113797"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::GetSimVertex2DLookupPrivate

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 1143 · function

```
TArrayView<TArray<int32>> UE::Chaos::ClothAsset::FCollectionClothFacade::GetSimVertex2DLookupPrivate()
```

AST · строки 1143–1146

```
1145 Возвращает GetClothCollection()->GetElements(GetClothCollection()->GetSimVertex2DLookup())
```

<a id="sym-113798"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::RemoveSimVertices3D

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 1148 · function

```
void UE::Chaos::ClothAsset::FCollectionClothFacade::RemoveSimVertices3D(int32 InNumSimVertices)
```

AST · строки 1148–1153

```
1150 Объявляет — const int32 NumSimVertices = GetNumSimVertices3D();
1151 Вызывает check(InNumSimVertices >= NumSimVertices)
1152 Вызывает GetClothCollection()->SetNumElements(NumSimVertices - InNumSimVertices, ClothCollectionGroup::SimVertices3D)
```

<a id="sym-113799"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::RemoveSimVertices3D

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 1155 · function

```
void UE::Chaos::ClothAsset::FCollectionClothFacade::RemoveSimVertices3D(const TArray<int32> & SortedDeletionList)
```

AST · строки 1155–1158

```
1157 Вызывает GetClothCollection()->RemoveElements(ClothCollectionGroup::SimVertices3D, SortedDeletionList)
```

<a id="sym-113800"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::CompactSimVertex2DLookup

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 1160 · function

```
void UE::Chaos::ClothAsset::FCollectionClothFacade::CompactSimVertex2DLookup()
```

AST · строки 1160–1175

```
1162 Объявляет — TArrayView<TArray<int32>> SimVertex2DLookup = GetSimVertex2DLookupPrivate();
1163 Перебор — for (TArray<int32>& VertexLookup : SimVertex2DLookup)
1165   Цикл — for (int32 Idx = 0; Idx < VertexLookup.Num();)
1167     Если (VertexLookup[Idx] == INDEX_NONE)
1169       Вызывает VertexLookup.RemoveAtSwap(Idx)
1170       Переходит к следующей итерации — continue;
1172     Операция — ++Idx
```

<a id="sym-113801"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::CompactSeamStitchLookup

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 1177 · function

```
void UE::Chaos::ClothAsset::FCollectionClothFacade::CompactSeamStitchLookup()
```

AST · строки 1177–1192

```
1179 Объявляет — TArrayView<TArray<int32>> SeamStitchLookup = GetSeamStitchLookupPrivate();
1180 Перебор — for (TArray<int32>& StitchLookup : SeamStitchLookup)
1182   Цикл — for (int32 Idx = 0; Idx < StitchLookup.Num();)
1184     Если (StitchLookup[Idx] == INDEX_NONE)
1186       Вызывает StitchLookup.RemoveAtSwap(Idx)
1187       Переходит к следующей итерации — continue;
1189     Операция — ++Idx
```

<a id="sym-113802"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::GetSimIndices2D

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 1194 · function

```
TArrayView<FIntVector3> UE::Chaos::ClothAsset::FCollectionClothFacade::GetSimIndices2D()
```

AST · строки 1194–1197

```
1196 Возвращает GetClothCollection()->GetElements(GetClothCollection()->GetSimIndices2D())
```

<a id="sym-113803"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::GetSimIndices3D

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 1199 · function

```
TArrayView<FIntVector3> UE::Chaos::ClothAsset::FCollectionClothFacade::GetSimIndices3D()
```

AST · строки 1199–1202

```
1201 Возвращает GetClothCollection()->GetElements(GetClothCollection()->GetSimIndices3D())
```

<a id="sym-113804"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::SetNumSimPatterns

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 1204 · function

```
void UE::Chaos::ClothAsset::FCollectionClothFacade::SetNumSimPatterns(int32 InNumPatterns)
```

AST · строки 1204–1219

```
1206 Объявляет — const int32 NumPatterns = GetNumSimPatterns();
1208 Цикл — for (int32 PatternIndex = InNumPatterns; PatternIndex < NumPatterns; ++PatternIndex)
1210   Вызывает GetSimPattern(PatternIndex).Reset()
1213 Вызывает GetClothCollection()->SetNumElements(InNumPatterns, ClothCollectionGroup::SimPatterns)
1215 Цикл — for (int32 PatternIndex = NumPatterns; PatternIndex < InNumPatterns; ++PatternIndex)
1217   Вызывает GetSimPattern(PatternIndex).SetDefaults()
```

<a id="sym-113805"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::AddSimPattern

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 1221 · function

```
int32 UE::Chaos::ClothAsset::FCollectionClothFacade::AddSimPattern()
```

AST · строки 1221–1226

```
1223 Объявляет — const int32 PatternIndex = GetNumSimPatterns();
1224 Вызывает SetNumSimPatterns(PatternIndex + 1)
1225 Возвращает PatternIndex
```

<a id="sym-113806"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::GetSimPattern

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 1228 · function

```
FCollectionClothSimPatternFacade UE::Chaos::ClothAsset::FCollectionClothFacade::GetSimPattern(int32 PatternIndex)
```

AST · строки 1228–1231

```
1230 Возвращает FCollectionClothSimPatternFacade(GetClothCollection(), PatternIndex)
```

<a id="sym-113807"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::RemoveSimPatterns

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 1233 · function

```
void UE::Chaos::ClothAsset::FCollectionClothFacade::RemoveSimPatterns(const TArray<int32> & SortedDeletionList)
```

AST · строки 1233–1241

```
1235 Перебор — for (const int32 PatternToRemove : SortedDeletionList)
1237   Вызывает GetSimPattern(PatternToRemove).Reset()
1240 Вызывает GetClothCollection()->RemoveElements(ClothCollectionGroup::SimPatterns, SortedDeletionList)
```

<a id="sym-113808"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::SetNumSimMorphTargets

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 1243 · function

```
void UE::Chaos::ClothAsset::FCollectionClothFacade::SetNumSimMorphTargets(int32 InNumMorphTargets,bool bCookedOnly)
```

AST · строки 1243–1264

```
1245 Объявляет — const EClothCollectionExtendedSchemas OptionalSchemas = bCookedOnly ? EClothCollectionExtendedSchemas::CookedOnly : EClothCollectionExtendedSchemas::SimMorphTargets;
1246 Если (!IsValid(OptionalSchemas))
1248   Вызывает DefineSchema(OptionalSchemas)
1251 Объявляет — const int32 NumMorphTargets = GetNumSimMorphTargets();
1253 Цикл — for (int32 TargetIndex = InNumMorphTargets; TargetIndex < NumMorphTargets; ++TargetIndex)
1255   Вызывает GetSimMorphTarget(TargetIndex).Reset()
1258 Вызывает GetClothCollection()->SetNumElements(InNumMorphTargets, ClothCollectionGroup::SimMorphTargets)
1260 Цикл — for (int32 TargetIndex = NumMorphTargets; TargetIndex < InNumMorphTargets; ++TargetIndex)
1262   Вызывает GetSimMorphTarget(TargetIndex).SetDefaults()
```

<a id="sym-113809"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::AddSimMorphTarget

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 1266 · function

```
int32 UE::Chaos::ClothAsset::FCollectionClothFacade::AddSimMorphTarget()
```

AST · строки 1266–1271

```
1268 Объявляет — const int32 TargetIndex = GetNumSimMorphTargets();
1269 Вызывает SetNumSimMorphTargets(TargetIndex + 1)
1270 Возвращает TargetIndex
```

<a id="sym-113810"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::GetSimMorphTarget

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 1273 · function

```
FCollectionClothSimMorphTargetFacade UE::Chaos::ClothAsset::FCollectionClothFacade::GetSimMorphTarget(int32 MorphTargetIndex)
```

AST · строки 1273–1276

```
1275 Возвращает FCollectionClothSimMorphTargetFacade(GetClothCollection(), MorphTargetIndex)
```

<a id="sym-113811"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::RemoveSimMorphTargets

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 1278 · function

```
void UE::Chaos::ClothAsset::FCollectionClothFacade::RemoveSimMorphTargets(const TArray<int32> & SortedDeletionList)
```

AST · строки 1278–1285

```
1280 Перебор — for (const int32 TargetToRemove : SortedDeletionList)
1282   Вызывает GetSimMorphTarget(TargetToRemove).Reset()
1284 Вызывает GetClothCollection()->RemoveElements(ClothCollectionGroup::SimMorphTargets, SortedDeletionList)
```

<a id="sym-113812"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::CompactSimMorphTargets

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 1287 · function

```
void UE::Chaos::ClothAsset::FCollectionClothFacade::CompactSimMorphTargets()
```

AST · строки 1287–1300

```
1289 Объявляет — TArray<int32> SortedDeletionList;
1290 Цикл — for (int32 TargetIndex = 0; TargetIndex < GetNumSimMorphTargets(); ++TargetIndex)
1292   Объявляет — FCollectionClothSimMorphTargetFacade MorphTarget = GetSimMorphTarget(TargetIndex);
1293   Вызывает MorphTarget.Compact()
1294   Если (MorphTarget.IsEmpty())
1296     Вызывает SortedDeletionList.Add(TargetIndex)
1299 Вызывает RemoveSimMorphTargets(SortedDeletionList)
```

<a id="sym-113813"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::GetSimMorphTargetPositionDelta

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 1302 · function

```
TArrayView<FVector3f> UE::Chaos::ClothAsset::FCollectionClothFacade::GetSimMorphTargetPositionDelta()
```

AST · строки 1302–1305

```
1304 Возвращает GetClothCollection()->GetElements(GetClothCollection()->GetSimMorphTargetPositionDelta())
```

<a id="sym-113814"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::GetSimMorphTargetTangentZDelta

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 1307 · function

```
TArrayView<FVector3f> UE::Chaos::ClothAsset::FCollectionClothFacade::GetSimMorphTargetTangentZDelta()
```

AST · строки 1307–1310

```
1309 Возвращает GetClothCollection()->GetElements(GetClothCollection()->GetSimMorphTargetTangentZDelta())
```

<a id="sym-113815"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::GetSimMorphTargetSimVertex3DIndex

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 1312 · function

```
TArrayView<int32> UE::Chaos::ClothAsset::FCollectionClothFacade::GetSimMorphTargetSimVertex3DIndex()
```

AST · строки 1312–1315

```
1314 Возвращает GetClothCollection()->GetElements(GetClothCollection()->GetSimMorphTargetSimVertex3DIndex())
```

<a id="sym-113816"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::RemoveSimMorphTargetVertices3D

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 1317 · function

```
void UE::Chaos::ClothAsset::FCollectionClothFacade::RemoveSimMorphTargetVertices3D(const TArray<int32> & SortedDeletionList)
```

AST · строки 1317–1320

```
1319 Вызывает GetClothCollection()->RemoveElements(ClothCollectionGroup::SimMorphTargetVertices, SortedDeletionList)
```

<a id="sym-113817"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::SetNumSimAccessoryMeshes

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 1322 · function

```
void UE::Chaos::ClothAsset::FCollectionClothFacade::SetNumSimAccessoryMeshes(int32 InNumMeshes,bool bCookedOnly)
```

AST · строки 1322–1343

```
1324 Объявляет — const EClothCollectionExtendedSchemas OptionalSchemas = bCookedOnly ? EClothCollectionExtendedSchemas::CookedOnly : EClothCollectionExtendedSchemas::SimAccessoryMeshes;
1325 Если (!IsValid(OptionalSchemas))
1327   Вызывает DefineSchema(OptionalSchemas)
1330 Объявляет — const int32 NumMeshes = GetNumSimAccessoryMeshes();
1332 Цикл — for (int32 MeshIndex = InNumMeshes; MeshIndex < NumMeshes; ++MeshIndex)
1334   Вызывает GetSimAccessoryMesh(MeshIndex).Reset()
1337 Вызывает GetClothCollection()->SetNumElements(InNumMeshes, ClothCollectionGroup::SimAccessoryMeshes)
1339 Цикл — for (int32 MeshIndex = NumMeshes; MeshIndex < InNumMeshes; ++MeshIndex)
1341   Вызывает GetSimAccessoryMesh(MeshIndex).SetDefaults()
```

<a id="sym-113818"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::AddSimAccessoryMesh

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 1345 · function

```
int32 UE::Chaos::ClothAsset::FCollectionClothFacade::AddSimAccessoryMesh()
```

AST · строки 1345–1350

```
1347 Объявляет — const int32 MeshIndex = GetNumSimAccessoryMeshes();
1348 Вызывает SetNumSimAccessoryMeshes(MeshIndex + 1)
1349 Возвращает MeshIndex
```

<a id="sym-113819"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::GetSimAccessoryMesh

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 1352 · function

```
FCollectionClothSimAccessoryMeshFacade UE::Chaos::ClothAsset::FCollectionClothFacade::GetSimAccessoryMesh(int32 MeshIndex)
```

AST · строки 1352–1355

```
1354 Возвращает FCollectionClothSimAccessoryMeshFacade(GetClothCollection(), MeshIndex)
```

<a id="sym-113820"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::RemoveSimAccessoryMeshes

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 1357 · function

```
void UE::Chaos::ClothAsset::FCollectionClothFacade::RemoveSimAccessoryMeshes(const TArray<int32> & SortedDeletionList)
```

AST · строки 1357–1364

```
1359 Перебор — for (const int32 MeshToRemove : SortedDeletionList)
1361   Вызывает GetSimAccessoryMesh(MeshToRemove).Reset()
1363 Вызывает GetClothCollection()->RemoveElements(ClothCollectionGroup::SimAccessoryMeshes, SortedDeletionList)
```

<a id="sym-113821"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::GetSimAccessoryMeshName

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 1366 · function

```
TArrayView<FName> UE::Chaos::ClothAsset::FCollectionClothFacade::GetSimAccessoryMeshName()
```

AST · строки 1366–1369

```
1368 Возвращает GetClothCollection()->GetElements(GetClothCollection()->GetSimAccessoryMeshName())
```

<a id="sym-113822"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::GetSimAccessoryMeshPosition3DAttribute

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 1371 · function

```
TArrayView<FName> UE::Chaos::ClothAsset::FCollectionClothFacade::GetSimAccessoryMeshPosition3DAttribute()
```

AST · строки 1371–1374

```
1373 Возвращает GetClothCollection()->GetElements(GetClothCollection()->GetSimAccessoryMeshPosition3DAttribute())
```

<a id="sym-113823"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::GetSimAccessoryMeshNormalAttribute

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 1376 · function

```
TArrayView<FName> UE::Chaos::ClothAsset::FCollectionClothFacade::GetSimAccessoryMeshNormalAttribute()
```

AST · строки 1376–1379

```
1378 Возвращает GetClothCollection()->GetElements(GetClothCollection()->GetSimAccessoryMeshNormalAttribute())
```

<a id="sym-113824"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::GetSimAccessoryMeshBoneIndicesAttribute

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 1381 · function

```
TArrayView<FName> UE::Chaos::ClothAsset::FCollectionClothFacade::GetSimAccessoryMeshBoneIndicesAttribute()
```

AST · строки 1381–1384

```
1383 Возвращает GetClothCollection()->GetElements(GetClothCollection()->GetSimAccessoryMeshBoneIndicesAttribute())
```

<a id="sym-113825"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::GetSimAccessoryMeshBoneWeightsAttribute

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 1386 · function

```
TArrayView<FName> UE::Chaos::ClothAsset::FCollectionClothFacade::GetSimAccessoryMeshBoneWeightsAttribute()
```

AST · строки 1386–1389

```
1388 Возвращает GetClothCollection()->GetElements(GetClothCollection()->GetSimAccessoryMeshBoneWeightsAttribute())
```

<a id="sym-113826"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::SetNumRenderPatterns

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 1391 · function

```
void UE::Chaos::ClothAsset::FCollectionClothFacade::SetNumRenderPatterns(int32 InNumPatterns)
```

AST · строки 1391–1406

```
1393 Объявляет — const int32 NumPatterns = GetNumRenderPatterns();
1395 Цикл — for (int32 PatternIndex = InNumPatterns; PatternIndex < NumPatterns; ++PatternIndex)
1397   Вызывает GetRenderPattern(PatternIndex).Reset()
1400 Вызывает GetClothCollection()->SetNumElements(InNumPatterns, ClothCollectionGroup::RenderPatterns)
1402 Цикл — for (int32 PatternIndex = NumPatterns; PatternIndex < InNumPatterns; ++PatternIndex)
1404   Вызывает GetRenderPattern(PatternIndex).SetDefaults()
```

<a id="sym-113827"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::AddRenderPattern

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 1408 · function

```
int32 UE::Chaos::ClothAsset::FCollectionClothFacade::AddRenderPattern()
```

AST · строки 1408–1413

```
1410 Объявляет — const int32 PatternIndex = GetNumRenderPatterns();
1411 Вызывает SetNumRenderPatterns(PatternIndex + 1)
1412 Возвращает PatternIndex
```

<a id="sym-113828"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::GetRenderPattern

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 1415 · function

```
FCollectionClothRenderPatternFacade UE::Chaos::ClothAsset::FCollectionClothFacade::GetRenderPattern(int32 PatternIndex)
```

AST · строки 1415–1418

```
1417 Возвращает FCollectionClothRenderPatternFacade(GetClothCollection(), PatternIndex)
```

<a id="sym-113829"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::RemoveRenderPatterns

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 1420 · function

```
void UE::Chaos::ClothAsset::FCollectionClothFacade::RemoveRenderPatterns(const TArray<int32> & SortedDeletionList)
```

AST · строки 1420–1428

```
1422 Перебор — for (const int32 PatternToRemove : SortedDeletionList)
1424   Вызывает GetRenderPattern(PatternToRemove).Reset()
1427 Вызывает GetClothCollection()->RemoveElements(ClothCollectionGroup::RenderPatterns, SortedDeletionList)
```

<a id="sym-113830"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::GetRenderDeformerNumInfluences

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 1430 · function

```
TArrayView<int32> UE::Chaos::ClothAsset::FCollectionClothFacade::GetRenderDeformerNumInfluences()
```

AST · строки 1430–1433

```
1432 Возвращает GetClothCollection()->GetElements(GetClothCollection()->GetRenderDeformerNumInfluences())
```

<a id="sym-113831"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::GetRenderMaterialSoftObjectPathName

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 1435 · function

```
TArrayView<FSoftObjectPath> UE::Chaos::ClothAsset::FCollectionClothFacade::GetRenderMaterialSoftObjectPathName()
```

AST · строки 1435–1438

```
1437 Возвращает GetClothCollection()->GetElements(GetClothCollection()->GetRenderMaterialSoftObjectPathName())
```

<a id="sym-113832"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::SetNumSeams

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 1440 · function

```
void UE::Chaos::ClothAsset::FCollectionClothFacade::SetNumSeams(int32 InNumSeams)
```

AST · строки 1440–1455

```
1442 Объявляет — const int32 NumSeams = GetNumSeams();
1444 Цикл — for (int32 SeamIndex = InNumSeams; SeamIndex < NumSeams; ++SeamIndex)
1446   Вызывает GetSeam(SeamIndex).Reset()
1449 Вызывает GetClothCollection()->SetNumElements(InNumSeams, ClothCollectionGroup::Seams)
1451 Цикл — for (int32 SeamIndex = NumSeams; SeamIndex < InNumSeams; ++SeamIndex)
1453   Вызывает GetSeam(SeamIndex).SetDefaults()
```

<a id="sym-113833"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::AddSeam

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 1457 · function

```
int32 UE::Chaos::ClothAsset::FCollectionClothFacade::AddSeam()
```

AST · строки 1457–1462

```
1459 Объявляет — const int32 SeamIndex = GetNumSeams();
1460 Вызывает SetNumSeams(SeamIndex + 1)
1461 Возвращает SeamIndex
```

<a id="sym-113834"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::GetSeam

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 1464 · function

```
FCollectionClothSeamFacade UE::Chaos::ClothAsset::FCollectionClothFacade::GetSeam(int32 SeamIndex)
```

AST · строки 1464–1467

```
1466 Возвращает FCollectionClothSeamFacade(GetClothCollection(), SeamIndex)
```

<a id="sym-113835"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::RemoveSeams

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 1469 · function

```
void UE::Chaos::ClothAsset::FCollectionClothFacade::RemoveSeams(const TArray<int32> & SortedDeletionList)
```

AST · строки 1469–1476

```
1471 Перебор — for (const int32 SeamToRemove : SortedDeletionList)
1473   Вызывает GetSeam(SeamToRemove).Reset()
1475 Вызывает GetClothCollection()->RemoveElements(ClothCollectionGroup::Seams, SortedDeletionList)
```

<a id="sym-113836"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::SetNumFabrics

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 1478 · function

```
void UE::Chaos::ClothAsset::FCollectionClothFacade::SetNumFabrics(int32 InNumFabrics)
```

AST · строки 1478–1493

```
1480 Объявляет — const int32 NumFabrics = GetNumFabrics();
1482 Цикл — for (int32 FabricIndex = InNumFabrics; FabricIndex < NumFabrics; ++FabricIndex)
1484   Вызывает GetFabric(FabricIndex).Reset()
1487 Вызывает GetClothCollection()->SetNumElements(InNumFabrics, ClothCollectionGroup::Fabrics)
1489 Цикл — for (int32 FabricIndex = NumFabrics; FabricIndex < InNumFabrics; ++FabricIndex)
1491   Вызывает GetFabric(FabricIndex).SetDefaults()
```

<a id="sym-113837"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::AddFabric

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 1495 · function

```
int32 UE::Chaos::ClothAsset::FCollectionClothFacade::AddFabric()
```

AST · строки 1495–1500

```
1497 Объявляет — const int32 FabricIndex = GetNumFabrics();
1498 Вызывает SetNumFabrics(FabricIndex + 1)
1499 Возвращает FabricIndex
```

<a id="sym-113838"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::GetFabric

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 1502 · function

```
FCollectionClothFabricFacade UE::Chaos::ClothAsset::FCollectionClothFacade::GetFabric(int32 FabricIndex)
```

AST · строки 1502–1505

```
1504 Возвращает FCollectionClothFabricFacade(GetClothCollection(), FabricIndex)
```

<a id="sym-113839"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::RemoveFabrics

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 1507 · function

```
void UE::Chaos::ClothAsset::FCollectionClothFacade::RemoveFabrics(const TArray<int32> & SortedDeletionList)
```

AST · строки 1507–1514

```
1509 Перебор — for (const int32 FabricToRemove : SortedDeletionList)
1511   Вызывает GetFabric(FabricToRemove).Reset()
1513 Вызывает GetClothCollection()->RemoveElements(ClothCollectionGroup::Fabrics, SortedDeletionList)
```

<a id="sym-113840"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::GetRenderPosition

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 1517 · function

```
TArrayView<FVector3f> UE::Chaos::ClothAsset::FCollectionClothFacade::GetRenderPosition()
```

AST · строки 1517–1520

```
1519 Возвращает GetClothCollection()->GetElements(GetClothCollection()->GetRenderPosition())
```

<a id="sym-113841"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::GetRenderNormal

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 1522 · function

```
TArrayView<FVector3f> UE::Chaos::ClothAsset::FCollectionClothFacade::GetRenderNormal()
```

AST · строки 1522–1525

```
1524 Возвращает GetClothCollection()->GetElements(GetClothCollection()->GetRenderNormal())
```

<a id="sym-113842"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::GetRenderTangentU

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 1527 · function

```
TArrayView<FVector3f> UE::Chaos::ClothAsset::FCollectionClothFacade::GetRenderTangentU()
```

AST · строки 1527–1530

```
1529 Возвращает GetClothCollection()->GetElements(GetClothCollection()->GetRenderTangentU())
```

<a id="sym-113843"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::GetRenderTangentV

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 1532 · function

```
TArrayView<FVector3f> UE::Chaos::ClothAsset::FCollectionClothFacade::GetRenderTangentV()
```

AST · строки 1532–1535

```
1534 Возвращает GetClothCollection()->GetElements(GetClothCollection()->GetRenderTangentV())
```

<a id="sym-113844"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::GetRenderUVs

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 1537 · function

```
TArrayView<TArray<FVector2f>> UE::Chaos::ClothAsset::FCollectionClothFacade::GetRenderUVs()
```

AST · строки 1537–1540

```
1539 Возвращает GetClothCollection()->GetElements(GetClothCollection()->GetRenderUVs())
```

<a id="sym-113845"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::GetRenderColor

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 1542 · function

```
TArrayView<FLinearColor> UE::Chaos::ClothAsset::FCollectionClothFacade::GetRenderColor()
```

AST · строки 1542–1545

```
1544 Возвращает GetClothCollection()->GetElements(GetClothCollection()->GetRenderColor())
```

<a id="sym-113846"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::GetRenderBoneIndices

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 1547 · function

```
TArrayView<TArray<int32>> UE::Chaos::ClothAsset::FCollectionClothFacade::GetRenderBoneIndices()
```

AST · строки 1547–1550

```
1549 Возвращает GetClothCollection()->GetElements(GetClothCollection()->GetRenderBoneIndices())
```

<a id="sym-113847"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::GetRenderBoneWeights

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 1552 · function

```
TArrayView<TArray<float>> UE::Chaos::ClothAsset::FCollectionClothFacade::GetRenderBoneWeights()
```

AST · строки 1552–1555

```
1554 Возвращает GetClothCollection()->GetElements(GetClothCollection()->GetRenderBoneWeights())
```

<a id="sym-113848"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::GetRenderDeformerPositionBaryCoordsAndDist

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 1557 · function

```
TArrayView<TArray<FVector4f>> UE::Chaos::ClothAsset::FCollectionClothFacade::GetRenderDeformerPositionBaryCoordsAndDist()
```

AST · строки 1557–1560

```
1559 Возвращает GetClothCollection()->GetElements(GetClothCollection()->GetRenderDeformerPositionBaryCoordsAndDist())
```

<a id="sym-113849"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::GetRenderDeformerNormalBaryCoordsAndDist

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 1562 · function

```
TArrayView<TArray<FVector4f>> UE::Chaos::ClothAsset::FCollectionClothFacade::GetRenderDeformerNormalBaryCoordsAndDist()
```

AST · строки 1562–1565

```
1564 Возвращает GetClothCollection()->GetElements(GetClothCollection()->GetRenderDeformerNormalBaryCoordsAndDist())
```

<a id="sym-113850"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::GetRenderDeformerTangentBaryCoordsAndDist

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 1567 · function

```
TArrayView<TArray<FVector4f>> UE::Chaos::ClothAsset::FCollectionClothFacade::GetRenderDeformerTangentBaryCoordsAndDist()
```

AST · строки 1567–1570

```
1569 Возвращает GetClothCollection()->GetElements(GetClothCollection()->GetRenderDeformerTangentBaryCoordsAndDist())
```

<a id="sym-113851"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::GetRenderDeformerSimIndices3D

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 1572 · function

```
TArrayView<TArray<FIntVector3>> UE::Chaos::ClothAsset::FCollectionClothFacade::GetRenderDeformerSimIndices3D()
```

AST · строки 1572–1575

```
1574 Возвращает GetClothCollection()->GetElements(GetClothCollection()->GetRenderDeformerSimIndices3D())
```

<a id="sym-113852"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::GetRenderDeformerWeight

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 1577 · function

```
TArrayView<TArray<float>> UE::Chaos::ClothAsset::FCollectionClothFacade::GetRenderDeformerWeight()
```

AST · строки 1577–1580

```
1579 Возвращает GetClothCollection()->GetElements(GetClothCollection()->GetRenderDeformerWeight())
```

<a id="sym-113853"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::GetRenderDeformerSkinningBlend

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 1582 · function

```
TArrayView<float> UE::Chaos::ClothAsset::FCollectionClothFacade::GetRenderDeformerSkinningBlend()
```

AST · строки 1582–1585

```
1584 Возвращает GetClothCollection()->GetElements(GetClothCollection()->GetRenderDeformerSkinningBlend())
```

<a id="sym-113854"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::GetRenderCustomResizingBlend

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 1587 · function

```
TArrayView<float> UE::Chaos::ClothAsset::FCollectionClothFacade::GetRenderCustomResizingBlend()
```

AST · строки 1587–1590

```
1589 Возвращает GetClothCollection()->GetElements(GetClothCollection()->GetRenderCustomResizingBlend())
```

<a id="sym-113855"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::GetRenderIndices

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 1592 · function

```
TArrayView<FIntVector3> UE::Chaos::ClothAsset::FCollectionClothFacade::GetRenderIndices()
```

AST · строки 1592–1595

```
1594 Возвращает GetClothCollection()->GetElements(GetClothCollection()->GetRenderIndices())
```

<a id="sym-113856"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::SetNumCustomResizingRegions

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 1597 · function

```
void UE::Chaos::ClothAsset::FCollectionClothFacade::SetNumCustomResizingRegions(int32 InNumGroups)
```

AST · строки 1597–1612

```
1599 Если (!IsValid(EClothCollectionExtendedSchemas::Resizing))
1601   Вызывает DefineSchema(EClothCollectionExtendedSchemas::Resizing)
1604 Объявляет — const int32 NumGroups = GetNumCustomResizingRegions();
1606 Вызывает GetClothCollection()->SetNumElements(InNumGroups, ClothCollectionGroup::CustomResizingRegions)
1608 Цикл — for (int32 Index = NumGroups; Index < InNumGroups; ++Index)
1610   Записывает в GetCustomResizingRegionSet()[Index] значение FString()
```

<a id="sym-113857"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::GetCustomResizingRegionSet

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 1614 · function

```
TArrayView<FString> UE::Chaos::ClothAsset::FCollectionClothFacade::GetCustomResizingRegionSet()
```

AST · строки 1614–1617

```
1616 Возвращает GetClothCollection()->GetElements(GetClothCollection()->GetCustomResizingRegionSet())
```

<a id="sym-113858"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::GetCustomResizingRegionType

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 1619 · function

```
TArrayView<int32> UE::Chaos::ClothAsset::FCollectionClothFacade::GetCustomResizingRegionType()
```

AST · строки 1619–1622

```
1621 Возвращает GetClothCollection()->GetElements(GetClothCollection()->GetCustomResizingRegionType())
```

<a id="sym-113859"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::AddWeightMap

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 1624 · function

```
void UE::Chaos::ClothAsset::FCollectionClothFacade::AddWeightMap(const FName & Name)
```

AST · строки 1624–1628

```
1626 Вызывает check(IsValid())
1627 Вызывает GetClothCollection()->AddUserDefinedAttribute<float>(Name, ClothCollectionGroup::SimVertices3D)
```

<a id="sym-113860"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::RemoveWeightMap

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 1630 · function

```
void UE::Chaos::ClothAsset::FCollectionClothFacade::RemoveWeightMap(const FName & Name)
```

AST · строки 1630–1634

```
1632 Вызывает check(IsValid())
1633 Вызывает GetClothCollection()->RemoveUserDefinedAttribute(Name, ClothCollectionGroup::SimVertices3D)
```

<a id="sym-113861"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::GetWeightMap

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 1636 · function

```
TArrayView<float> UE::Chaos::ClothAsset::FCollectionClothFacade::GetWeightMap(const FName & Name)
```

AST · строки 1636–1639

```
1638 Возвращает GetClothCollection()->GetElements(GetClothCollection()->GetUserDefinedAttribute<float>(Name, ClothCollectionGroup::SimVertices3D))
```

<a id="sym-113862"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::AddUserDefinedAttribute

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 1642 · function

```
bool UE::Chaos::ClothAsset::FCollectionClothFacade::AddUserDefinedAttribute(const FName & Name,const FName & GroupName,const FName & GroupDependency)
```

AST · строки 1642–1646

```
1644 Вызывает check(IsValid())
1645 Возвращает GetClothCollection()->FindOrAddUserDefinedAttribute<T>(Name, GroupName, GroupDependency) != nullptr
```

<a id="sym-113863"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::AddUserDefinedAttribute

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 1647 · prototype

```
bool UE::Chaos::ClothAsset::FCollectionClothFacade::AddUserDefinedAttribute(const FName & Name,const FName & GroupName,const FName & GroupDependency)
```

[Разбор связанной реализации](symbols-0114.md#sym-113862)

<a id="sym-113864"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::AddUserDefinedAttribute

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 1648 · prototype

```
bool UE::Chaos::ClothAsset::FCollectionClothFacade::AddUserDefinedAttribute(const FName & Name,const FName & GroupName,const FName & GroupDependency)
```

[Разбор связанной реализации](symbols-0114.md#sym-113862)

<a id="sym-113865"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::AddUserDefinedAttribute

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 1649 · prototype

```
bool UE::Chaos::ClothAsset::FCollectionClothFacade::AddUserDefinedAttribute(const FName & Name,const FName & GroupName,const FName & GroupDependency)
```

[Разбор связанной реализации](symbols-0114.md#sym-113862)

<a id="sym-113866"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::RemoveUserDefinedAttribute

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 1652 · function

```
bool FCollectionClothFacade::AddUserDefinedAttribute void UE::Chaos::ClothAsset::FCollectionClothFacade::RemoveUserDefinedAttribute(const FName & Name,const FName & GroupName)
```

AST · строки 1652–1656

```
1654 Вызывает check(IsValid())
1655 Вызывает GetClothCollection()->RemoveUserDefinedAttribute(Name, GroupName)
```

<a id="sym-113867"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::GetUserDefinedAttribute

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 1659 · function

```
TArrayView<T> UE::Chaos::ClothAsset::FCollectionClothFacade::GetUserDefinedAttribute(const FName & Name,const FName & GroupName)
```

AST · строки 1659–1662

```
1661 Возвращает GetClothCollection()->GetElements(GetClothCollection()->GetUserDefinedAttribute<T>(Name, GroupName))
```

<a id="sym-113868"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::GetUserDefinedAttribute

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 1663 · prototype

```
TArrayView UE::Chaos::ClothAsset::FCollectionClothFacade::GetUserDefinedAttribute(const FName & Name,const FName & GroupName)
```

Реализация для этой записи пока не установлена.

<a id="sym-113869"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::GetUserDefinedAttribute

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 1664 · prototype

```
TArrayView UE::Chaos::ClothAsset::FCollectionClothFacade::GetUserDefinedAttribute(const FName & Name,const FName & GroupName)
```

Реализация для этой записи пока не установлена.

<a id="sym-113870"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::GetUserDefinedAttribute

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 1665 · prototype

```
TArrayView UE::Chaos::ClothAsset::FCollectionClothFacade::GetUserDefinedAttribute(const FName & Name,const FName & GroupName)
```

Реализация для этой записи пока не установлена.

<a id="sym-113871"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::GetUserDefinedAttribute

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 1666 · prototype

```
TArrayView UE::Chaos::ClothAsset::FCollectionClothFacade::GetUserDefinedAttribute(const FName & Name,const FName & GroupName)
```

Реализация для этой записи пока не установлена.

<a id="sym-113872"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::SetDefaults

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 1668 · function

```
void UE::Chaos::ClothAsset::FCollectionClothFacade::SetDefaults()
```

AST · строки 1668–1681

```
1670 Вызывает GetClothCollection()->SetNumElements(1, ClothCollectionGroup::Lods)
1672 Если (IsValid(EClothCollectionExtendedSchemas::Solvers))
1674   Вызывает GetClothCollection()->SetNumElements(1, ClothCollectionGroup::Solvers)
1676   Вызывает SetSolverGravity(FDefaultSolver::Gravity)
1677   Вызывает SetSolverAirDamping(FDefaultSolver::AirDamping)
1678   Вызывает SetSolverSubSteps(FDefaultSolver::SubSteps)
1679   Вызывает SetSolverTimeStep(FDefaultSolver::TimeStep)
```

<a id="sym-113873"></a>

## UE::Chaos::ClothAsset::FCollectionClothFacade::GetClothCollection

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothFacade.cpp, строка 1683 · function

```
TSharedRef<class FClothCollection> UE::Chaos::ClothAsset::FCollectionClothFacade::GetClothCollection()
```

AST · строки 1683–1686

```
1685 Возвращает StaticCastSharedRef<class FClothCollection>(ConstCastSharedRef<class FConstClothCollection>(ClothCollection))
```

<a id="sym-113874"></a>

## UE::Chaos::ClothAsset::FCollectionClothRenderPatternConstFacade::GetRenderDeformerNumInfluences

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothRenderPatternFacade.cpp, строка 11 · function

```
int32 UE::Chaos::ClothAsset::FCollectionClothRenderPatternConstFacade::GetRenderDeformerNumInfluences() const
```

AST · строки 11–15

```
13 Возвращает ClothCollection->GetRenderDeformerNumInfluences() && ClothCollection->GetNumElements(ClothCollectionGroup::RenderPatterns) > GetElementIndex() ? (*ClothCollection->GetRenderDeformerNumInfluences())[GetElementIndex()] : 0
```

<a id="sym-113875"></a>

## UE::Chaos::ClothAsset::FCollectionClothRenderPatternConstFacade::GetRenderMaterialSoftObjectPathName

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothRenderPatternFacade.cpp, строка 17 · function

```
const FSoftObjectPath & UE::Chaos::ClothAsset::FCollectionClothRenderPatternConstFacade::GetRenderMaterialSoftObjectPathName() const
```

Границы Ctags · строки 17–22

```
19 Объявляет — static const FSoftObjectPath EmptyString;
20 Возвращает ClothCollection->GetRenderMaterialSoftObjectPathName() && ClothCollection->GetNumElements(ClothCollectionGroup::RenderPatterns) > GetElementIndex() ? (*ClothCollection->GetRenderMaterialSoftObjectPathName())[GetElementIndex()] : EmptyString
```

<a id="sym-113876"></a>

## UE::Chaos::ClothAsset::FCollectionClothRenderPatternConstFacade::GetNumRenderVertices

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothRenderPatternFacade.cpp, строка 24 · function

```
int32 UE::Chaos::ClothAsset::FCollectionClothRenderPatternConstFacade::GetNumRenderVertices() const
```

AST · строки 24–30

```
26 Возвращает ClothCollection->GetNumElements( ClothCollection->GetRenderVerticesStart(), ClothCollection->GetRenderVerticesEnd(), GetElementIndex())
```

<a id="sym-113877"></a>

## UE::Chaos::ClothAsset::FCollectionClothRenderPatternConstFacade::GetRenderVerticesOffset

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothRenderPatternFacade.cpp, строка 32 · function

```
int32 UE::Chaos::ClothAsset::FCollectionClothRenderPatternConstFacade::GetRenderVerticesOffset() const
```

AST · строки 32–38

```
34 Возвращает ClothCollection->GetElementsOffset( ClothCollection->GetRenderVerticesStart(), GetBaseElementIndex(), GetElementIndex())
```

<a id="sym-113878"></a>

## UE::Chaos::ClothAsset::FCollectionClothRenderPatternConstFacade::GetRenderPosition

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothRenderPatternFacade.cpp, строка 40 · function

```
TConstArrayView<FVector3f> UE::Chaos::ClothAsset::FCollectionClothRenderPatternConstFacade::GetRenderPosition() const
```

AST · строки 40–47

```
42 Возвращает ClothCollection->GetElements( ClothCollection->GetRenderPosition(), ClothCollection->GetRenderVerticesStart(), ClothCollection->GetRenderVerticesEnd(), GetElementIndex())
```

<a id="sym-113879"></a>

## UE::Chaos::ClothAsset::FCollectionClothRenderPatternConstFacade::GetRenderNormal

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothRenderPatternFacade.cpp, строка 49 · function

```
TConstArrayView<FVector3f> UE::Chaos::ClothAsset::FCollectionClothRenderPatternConstFacade::GetRenderNormal() const
```

AST · строки 49–56

```
51 Возвращает ClothCollection->GetElements( ClothCollection->GetRenderNormal(), ClothCollection->GetRenderVerticesStart(), ClothCollection->GetRenderVerticesEnd(), GetElementIndex())
```

<a id="sym-113880"></a>

## UE::Chaos::ClothAsset::FCollectionClothRenderPatternConstFacade::GetRenderTangentU

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothRenderPatternFacade.cpp, строка 58 · function

```
TConstArrayView<FVector3f> UE::Chaos::ClothAsset::FCollectionClothRenderPatternConstFacade::GetRenderTangentU() const
```

AST · строки 58–65

```
60 Возвращает ClothCollection->GetElements( ClothCollection->GetRenderTangentU(), ClothCollection->GetRenderVerticesStart(), ClothCollection->GetRenderVerticesEnd(), GetElementIndex())
```

<a id="sym-113881"></a>

## UE::Chaos::ClothAsset::FCollectionClothRenderPatternConstFacade::GetRenderTangentV

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothRenderPatternFacade.cpp, строка 67 · function

```
TConstArrayView<FVector3f> UE::Chaos::ClothAsset::FCollectionClothRenderPatternConstFacade::GetRenderTangentV() const
```

AST · строки 67–74

```
69 Возвращает ClothCollection->GetElements( ClothCollection->GetRenderTangentV(), ClothCollection->GetRenderVerticesStart(), ClothCollection->GetRenderVerticesEnd(), GetElementIndex())
```

<a id="sym-113882"></a>

## UE::Chaos::ClothAsset::FCollectionClothRenderPatternConstFacade::GetRenderUVs

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothRenderPatternFacade.cpp, строка 76 · function

```
TConstArrayView<TArray<FVector2f>> UE::Chaos::ClothAsset::FCollectionClothRenderPatternConstFacade::GetRenderUVs() const
```

AST · строки 76–83

```
78 Возвращает ClothCollection->GetElements( ClothCollection->GetRenderUVs(), ClothCollection->GetRenderVerticesStart(), ClothCollection->GetRenderVerticesEnd(), GetElementIndex())
```

<a id="sym-113883"></a>

## UE::Chaos::ClothAsset::FCollectionClothRenderPatternConstFacade::GetRenderColor

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothRenderPatternFacade.cpp, строка 85 · function

```
TConstArrayView<FLinearColor> UE::Chaos::ClothAsset::FCollectionClothRenderPatternConstFacade::GetRenderColor() const
```

AST · строки 85–92

```
87 Возвращает ClothCollection->GetElements( ClothCollection->GetRenderColor(), ClothCollection->GetRenderVerticesStart(), ClothCollection->GetRenderVerticesEnd(), GetElementIndex())
```

<a id="sym-113884"></a>

## UE::Chaos::ClothAsset::FCollectionClothRenderPatternConstFacade::GetRenderBoneIndices

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothRenderPatternFacade.cpp, строка 94 · function

```
TConstArrayView<TArray<int32>> UE::Chaos::ClothAsset::FCollectionClothRenderPatternConstFacade::GetRenderBoneIndices() const
```

AST · строки 94–101

```
96 Возвращает ClothCollection->GetElements( ClothCollection->GetRenderBoneIndices(), ClothCollection->GetRenderVerticesStart(), ClothCollection->GetRenderVerticesEnd(), GetElementIndex())
```

<a id="sym-113885"></a>

## UE::Chaos::ClothAsset::FCollectionClothRenderPatternConstFacade::GetRenderBoneWeights

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothRenderPatternFacade.cpp, строка 103 · function

```
TConstArrayView<TArray<float>> UE::Chaos::ClothAsset::FCollectionClothRenderPatternConstFacade::GetRenderBoneWeights() const
```

AST · строки 103–110

```
105 Возвращает ClothCollection->GetElements( ClothCollection->GetRenderBoneWeights(), ClothCollection->GetRenderVerticesStart(), ClothCollection->GetRenderVerticesEnd(), GetElementIndex())
```

<a id="sym-113886"></a>

## UE::Chaos::ClothAsset::FCollectionClothRenderPatternConstFacade::GetRenderDeformerPositionBaryCoordsAndDist

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothRenderPatternFacade.cpp, строка 112 · function

```
TConstArrayView<TArray<FVector4f>> UE::Chaos::ClothAsset::FCollectionClothRenderPatternConstFacade::GetRenderDeformerPositionBaryCoordsAndDist() const
```

AST · строки 112–119

```
114 Возвращает ClothCollection->GetElements( ClothCollection->GetRenderDeformerPositionBaryCoordsAndDist(), ClothCollection->GetRenderVerticesStart(), ClothCollection->GetRenderVerticesEnd(), GetElementIndex())
```

<a id="sym-113887"></a>

## UE::Chaos::ClothAsset::FCollectionClothRenderPatternConstFacade::GetRenderDeformerNormalBaryCoordsAndDist

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothRenderPatternFacade.cpp, строка 121 · function

```
TConstArrayView<TArray<FVector4f>> UE::Chaos::ClothAsset::FCollectionClothRenderPatternConstFacade::GetRenderDeformerNormalBaryCoordsAndDist() const
```

AST · строки 121–128

```
123 Возвращает ClothCollection->GetElements( ClothCollection->GetRenderDeformerNormalBaryCoordsAndDist(), ClothCollection->GetRenderVerticesStart(), ClothCollection->GetRenderVerticesEnd(), GetElementIndex())
```

<a id="sym-113888"></a>

## UE::Chaos::ClothAsset::FCollectionClothRenderPatternConstFacade::GetRenderDeformerTangentBaryCoordsAndDist

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothRenderPatternFacade.cpp, строка 130 · function

```
TConstArrayView<TArray<FVector4f>> UE::Chaos::ClothAsset::FCollectionClothRenderPatternConstFacade::GetRenderDeformerTangentBaryCoordsAndDist() const
```

AST · строки 130–137

```
132 Возвращает ClothCollection->GetElements( ClothCollection->GetRenderDeformerTangentBaryCoordsAndDist(), ClothCollection->GetRenderVerticesStart(), ClothCollection->GetRenderVerticesEnd(), GetElementIndex())
```

<a id="sym-113889"></a>

## UE::Chaos::ClothAsset::FCollectionClothRenderPatternConstFacade::GetRenderDeformerSimIndices3D

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothRenderPatternFacade.cpp, строка 139 · function

```
TConstArrayView<TArray<FIntVector3>> UE::Chaos::ClothAsset::FCollectionClothRenderPatternConstFacade::GetRenderDeformerSimIndices3D() const
```

AST · строки 139–146

```
141 Возвращает ClothCollection->GetElements( ClothCollection->GetRenderDeformerSimIndices3D(), ClothCollection->GetRenderVerticesStart(), ClothCollection->GetRenderVerticesEnd(), GetElementIndex())
```

<a id="sym-113890"></a>

## UE::Chaos::ClothAsset::FCollectionClothRenderPatternConstFacade::GetRenderDeformerWeight

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothRenderPatternFacade.cpp, строка 148 · function

```
TConstArrayView<TArray<float>> UE::Chaos::ClothAsset::FCollectionClothRenderPatternConstFacade::GetRenderDeformerWeight() const
```

AST · строки 148–155

```
150 Возвращает ClothCollection->GetElements( ClothCollection->GetRenderDeformerWeight(), ClothCollection->GetRenderVerticesStart(), ClothCollection->GetRenderVerticesEnd(), GetElementIndex())
```

<a id="sym-113891"></a>

## UE::Chaos::ClothAsset::FCollectionClothRenderPatternConstFacade::GetRenderDeformerSkinningBlend

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothRenderPatternFacade.cpp, строка 157 · function

```
TConstArrayView<float> UE::Chaos::ClothAsset::FCollectionClothRenderPatternConstFacade::GetRenderDeformerSkinningBlend() const
```

AST · строки 157–164

```
159 Возвращает ClothCollection->GetElements( ClothCollection->GetRenderDeformerSkinningBlend(), ClothCollection->GetRenderVerticesStart(), ClothCollection->GetRenderVerticesEnd(), GetElementIndex())
```

<a id="sym-113892"></a>

## UE::Chaos::ClothAsset::FCollectionClothRenderPatternConstFacade::GetRenderCustomResizingBlend

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothRenderPatternFacade.cpp, строка 166 · function

```
TConstArrayView<float> UE::Chaos::ClothAsset::FCollectionClothRenderPatternConstFacade::GetRenderCustomResizingBlend() const
```

AST · строки 166–173

```
168 Возвращает ClothCollection->GetElements( ClothCollection->GetRenderCustomResizingBlend(), ClothCollection->GetRenderVerticesStart(), ClothCollection->GetRenderVerticesEnd(), GetElementIndex())
```

<a id="sym-113893"></a>

## UE::Chaos::ClothAsset::FCollectionClothRenderPatternConstFacade::GetNumRenderFaces

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothRenderPatternFacade.cpp, строка 175 · function

```
int32 UE::Chaos::ClothAsset::FCollectionClothRenderPatternConstFacade::GetNumRenderFaces() const
```

AST · строки 175–181

```
177 Возвращает ClothCollection->GetNumElements( ClothCollection->GetRenderFacesStart(), ClothCollection->GetRenderFacesEnd(), GetElementIndex())
```

<a id="sym-113894"></a>

## UE::Chaos::ClothAsset::FCollectionClothRenderPatternConstFacade::GetRenderFacesOffset

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothRenderPatternFacade.cpp, строка 183 · function

```
int32 UE::Chaos::ClothAsset::FCollectionClothRenderPatternConstFacade::GetRenderFacesOffset() const
```

AST · строки 183–189

```
185 Возвращает ClothCollection->GetElementsOffset( ClothCollection->GetRenderFacesStart(), GetBaseElementIndex(), GetElementIndex())
```

<a id="sym-113895"></a>

## UE::Chaos::ClothAsset::FCollectionClothRenderPatternConstFacade::GetRenderIndices

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothRenderPatternFacade.cpp, строка 191 · function

```
TConstArrayView<FIntVector3> UE::Chaos::ClothAsset::FCollectionClothRenderPatternConstFacade::GetRenderIndices() const
```

AST · строки 191–198

```
193 Возвращает ClothCollection->GetElements( ClothCollection->GetRenderIndices(), ClothCollection->GetRenderFacesStart(), ClothCollection->GetRenderFacesEnd(), GetElementIndex())
```

<a id="sym-113896"></a>

## UE::Chaos::ClothAsset::FCollectionClothRenderPatternConstFacade::IsEmpty

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothRenderPatternFacade.cpp, строка 200 · function

```
bool UE::Chaos::ClothAsset::FCollectionClothRenderPatternConstFacade::IsEmpty() const
```

AST · строки 200–203

```
202 Возвращает GetNumRenderVertices() == 0 && GetNumRenderFaces() == 0
```

<a id="sym-113897"></a>

## UE::Chaos::ClothAsset::FCollectionClothRenderPatternConstFacade::FCollectionClothRenderPatternConstFacade

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothRenderPatternFacade.cpp, строка 205 · function

```
UE::Chaos::ClothAsset::FCollectionClothRenderPatternConstFacade::FCollectionClothRenderPatternConstFacade(const TSharedRef<const FConstClothCollection> & ClothCollection,int32 InPatternIndex)
```

AST · строки 205–211

```
206 Инициализирует — : ClothCollection(ClothCollection) , PatternIndex(InPatternIndex)
209 Вызывает check(ClothCollection->IsValid())
210 Вызывает check(PatternIndex >= 0 && PatternIndex < ClothCollection->GetNumElements(ClothCollectionGroup::RenderPatterns))
```

<a id="sym-113898"></a>

## UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::Reset

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothRenderPatternFacade.cpp, строка 213 · function

```
void UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::Reset()
```

AST · строки 213–218

```
215 Вызывает SetNumRenderVertices(0)
216 Вызывает SetNumRenderFaces(0)
217 Вызывает SetDefaults()
```

<a id="sym-113899"></a>

## UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::Initialize

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothRenderPatternFacade.cpp, строка 220 · function

```
void UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::Initialize(const FCollectionClothRenderPatternConstFacade & Other,int32 SimVertex3DOffset)
```

AST · строки 220–258

```
222 Вызывает Reset()
225 Вызывает SetRenderDeformerNumInfluences(Other.GetRenderDeformerNumInfluences())
226 Вызывает SetRenderMaterialSoftObjectPathName(Other.GetRenderMaterialSoftObjectPathName())
229 Вызывает SetNumRenderVertices(Other.GetNumRenderVertices())
230 Вызывает FClothCollection::CopyArrayViewData(GetRenderPosition(), Other.GetRenderPosition())
231 Вызывает FClothCollection::CopyArrayViewData(GetRenderNormal(), Other.GetRenderNormal())
232 Вызывает FClothCollection::CopyArrayViewData(GetRenderTangentU(), Other.GetRenderTangentU())
233 Вызывает FClothCollection::CopyArrayViewData(GetRenderTangentV(), Other.GetRenderTangentV())
234 Вызывает FClothCollection::CopyArrayViewData(GetRenderUVs(), Other.GetRenderUVs())
235 Вызывает FClothCollection::CopyArrayViewData(GetRenderColor(), Other.GetRenderColor())
236 Вызывает FClothCollection::CopyArrayViewData(GetRenderBoneIndices(), Other.GetRenderBoneIndices())
237 Вызывает FClothCollection::CopyArrayViewData(GetRenderBoneWeights(), Other.GetRenderBoneWeights())
239 Если (GetClothCollection()->IsValid(EClothCollectionExtendedSchemas::RenderDeformer) && Other.ClothCollection->IsValid(EClothCollectionExtendedSchemas::RenderDeformer))
241   Вызывает FClothCollection::CopyArrayViewData(GetRenderDeformerPositionBaryCoordsAndDist(), Other.GetRenderDeformerPositionBaryCoordsAndDist())
242   Вызывает FClothCollection::CopyArrayViewData(GetRenderDeformerNormalBaryCoordsAndDist(), Other.GetRenderDeformerNormalBaryCoordsAndDist())
243   Вызывает FClothCollection::CopyArrayViewData(GetRenderDeformerTangentBaryCoordsAndDist(), Other.GetRenderDeformerTangentBaryCoordsAndDist())
244   Вызывает FClothCollection::CopyArrayViewDataAndApplyOffset(GetRenderDeformerSimIndices3D(), Other.GetRenderDeformerSimIndices3D(), FIntVector3(SimVertex3DOffset))
245   Вызывает FClothCollection::CopyArrayViewData(GetRenderDeformerWeight(), Other.GetRenderDeformerWeight())
246   Вызывает FClothCollection::CopyArrayViewData(GetRenderDeformerSkinningBlend(), Other.GetRenderDeformerSkinningBlend())
249 Если (GetClothCollection()->IsValid(EClothCollectionExtendedSchemas::Resizing) && Other.ClothCollection->IsValid(EClothCollectionExtendedSchemas::Resizing))
251   Вызывает FClothCollection::CopyArrayViewData(GetRenderCustomResizingBlend(), Other.GetRenderCustomResizingBlend())
255 Объявляет — const int32 RenderVertexOffset = GetRenderVerticesOffset() - Other.GetRenderVerticesOffset();
256 Вызывает SetNumRenderFaces(Other.GetNumRenderFaces())
257 Вызывает FClothCollection::CopyArrayViewDataAndApplyOffset(GetRenderIndices(), Other.GetRenderIndices(), FIntVector3(RenderVertexOffset))
```

<a id="sym-113900"></a>

## UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::SetRenderDeformerNumInfluences

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothRenderPatternFacade.cpp, строка 260 · function

```
void UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::SetRenderDeformerNumInfluences(int32 NumInfluences)
```

AST · строки 260–272

```
262 Вызывает check(NumInfluences >= 0)
263 Если (!GetClothCollection()->IsValid(EClothCollectionExtendedSchemas::RenderDeformer))
265   Если (NumInfluences == 0)
267     Завершает вызов без значения
269   Вызывает GetClothCollection()->DefineSchema(EClothCollectionExtendedSchemas::RenderDeformer)
271 Записывает в (*GetClothCollection()->GetRenderDeformerNumInfluences())[GetElementIndex()] значение NumInfluences
```

<a id="sym-113901"></a>

## UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::SetRenderMaterialSoftObjectPathName

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothRenderPatternFacade.cpp, строка 274 · function

```
void UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::SetRenderMaterialSoftObjectPathName(const FSoftObjectPath & PathName)
```

AST · строки 274–277

```
276 Записывает в (*GetClothCollection()->GetRenderMaterialSoftObjectPathName())[GetElementIndex()] значение PathName
```

<a id="sym-113902"></a>

## UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::SetNumRenderVertices

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothRenderPatternFacade.cpp, строка 279 · function

```
void UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::SetNumRenderVertices(int32 NumRenderVertices)
```

AST · строки 279–287

```
281 Вызывает GetClothCollection()->SetNumElements( NumRenderVertices, ClothCollectionGroup::RenderVertices, GetClothCollection()->GetRenderVerticesStart(), GetClothCollection()->GetRenderVerticesEnd(), GetElementIndex())
```

<a id="sym-113903"></a>

## UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::RemoveRenderVertices

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothRenderPatternFacade.cpp, строка 289 · function

```
void UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::RemoveRenderVertices(const TArray<int32> & SortedDeletionList)
```

AST · строки 289–305

```
291 Объявляет — TArray<int32> GlobalIndexSortedDeletionList;
292 Объявляет — const int32 Offset = GetRenderVerticesOffset();
293 Вызывает GlobalIndexSortedDeletionList.SetNumUninitialized(SortedDeletionList.Num())
294 Цикл — for (int32 Idx = 0; Idx < SortedDeletionList.Num(); ++Idx)
296   Записывает в GlobalIndexSortedDeletionList[Idx] значение SortedDeletionList[Idx] + Offset
299 Вызывает GetClothCollection()->RemoveElements( ClothCollectionGroup::RenderVertices, GlobalIndexSortedDeletionList, GetClothCollection()->GetRenderVerticesStart(), GetClothCollection()->GetRenderVerticesEnd(), GetElementIndex())
```

<a id="sym-113904"></a>

## UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::GetRenderPosition

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothRenderPatternFacade.cpp, строка 307 · function

```
TArrayView<FVector3f> UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::GetRenderPosition()
```

AST · строки 307–314

```
309 Возвращает GetClothCollection()->GetElements( GetClothCollection()->GetRenderPosition(), GetClothCollection()->GetRenderVerticesStart(), GetClothCollection()->GetRenderVerticesEnd(), GetElementIndex())
```

<a id="sym-113905"></a>

## UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::GetRenderNormal

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothRenderPatternFacade.cpp, строка 316 · function

```
TArrayView<FVector3f> UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::GetRenderNormal()
```

AST · строки 316–323

```
318 Возвращает GetClothCollection()->GetElements( GetClothCollection()->GetRenderNormal(), GetClothCollection()->GetRenderVerticesStart(), GetClothCollection()->GetRenderVerticesEnd(), GetElementIndex())
```

<a id="sym-113906"></a>

## UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::GetRenderTangentU

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothRenderPatternFacade.cpp, строка 325 · function

```
TArrayView<FVector3f> UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::GetRenderTangentU()
```

AST · строки 325–332

```
327 Возвращает GetClothCollection()->GetElements( GetClothCollection()->GetRenderTangentU(), GetClothCollection()->GetRenderVerticesStart(), GetClothCollection()->GetRenderVerticesEnd(), GetElementIndex())
```

<a id="sym-113907"></a>

## UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::GetRenderTangentV

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothRenderPatternFacade.cpp, строка 334 · function

```
TArrayView<FVector3f> UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::GetRenderTangentV()
```

AST · строки 334–341

```
336 Возвращает GetClothCollection()->GetElements( GetClothCollection()->GetRenderTangentV(), GetClothCollection()->GetRenderVerticesStart(), GetClothCollection()->GetRenderVerticesEnd(), GetElementIndex())
```

<a id="sym-113908"></a>

## UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::GetRenderUVs

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothRenderPatternFacade.cpp, строка 343 · function

```
TArrayView<TArray<FVector2f>> UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::GetRenderUVs()
```

AST · строки 343–350

```
345 Возвращает GetClothCollection()->GetElements( GetClothCollection()->GetRenderUVs(), GetClothCollection()->GetRenderVerticesStart(), GetClothCollection()->GetRenderVerticesEnd(), GetElementIndex())
```

<a id="sym-113909"></a>

## UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::GetRenderColor

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothRenderPatternFacade.cpp, строка 352 · function

```
TArrayView<FLinearColor> UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::GetRenderColor()
```

AST · строки 352–359

```
354 Возвращает GetClothCollection()->GetElements( GetClothCollection()->GetRenderColor(), GetClothCollection()->GetRenderVerticesStart(), GetClothCollection()->GetRenderVerticesEnd(), GetElementIndex())
```

<a id="sym-113910"></a>

## UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::GetRenderBoneIndices

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothRenderPatternFacade.cpp, строка 361 · function

```
TArrayView<TArray<int32>> UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::GetRenderBoneIndices()
```

AST · строки 361–368

```
363 Возвращает GetClothCollection()->GetElements( GetClothCollection()->GetRenderBoneIndices(), GetClothCollection()->GetRenderVerticesStart(), GetClothCollection()->GetRenderVerticesEnd(), GetElementIndex())
```

<a id="sym-113911"></a>

## UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::GetRenderBoneWeights

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothRenderPatternFacade.cpp, строка 370 · function

```
TArrayView<TArray<float>> UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::GetRenderBoneWeights()
```

AST · строки 370–377

```
372 Возвращает GetClothCollection()->GetElements( GetClothCollection()->GetRenderBoneWeights(), GetClothCollection()->GetRenderVerticesStart(), GetClothCollection()->GetRenderVerticesEnd(), GetElementIndex())
```

<a id="sym-113912"></a>

## UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::GetRenderDeformerPositionBaryCoordsAndDist

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothRenderPatternFacade.cpp, строка 379 · function

```
TArrayView<TArray<FVector4f>> UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::GetRenderDeformerPositionBaryCoordsAndDist()
```

AST · строки 379–386

```
381 Возвращает GetClothCollection()->GetElements( GetClothCollection()->GetRenderDeformerPositionBaryCoordsAndDist(), GetClothCollection()->GetRenderVerticesStart(), GetClothCollection()->GetRenderVerticesEnd(), GetElementIndex())
```

<a id="sym-113913"></a>

## UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::GetRenderDeformerNormalBaryCoordsAndDist

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothRenderPatternFacade.cpp, строка 388 · function

```
TArrayView<TArray<FVector4f>> UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::GetRenderDeformerNormalBaryCoordsAndDist()
```

AST · строки 388–395

```
390 Возвращает GetClothCollection()->GetElements( GetClothCollection()->GetRenderDeformerNormalBaryCoordsAndDist(), GetClothCollection()->GetRenderVerticesStart(), GetClothCollection()->GetRenderVerticesEnd(), GetElementIndex())
```

<a id="sym-113914"></a>

## UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::GetRenderDeformerTangentBaryCoordsAndDist

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothRenderPatternFacade.cpp, строка 397 · function

```
TArrayView<TArray<FVector4f>> UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::GetRenderDeformerTangentBaryCoordsAndDist()
```

AST · строки 397–404

```
399 Возвращает GetClothCollection()->GetElements( GetClothCollection()->GetRenderDeformerTangentBaryCoordsAndDist(), GetClothCollection()->GetRenderVerticesStart(), GetClothCollection()->GetRenderVerticesEnd(), GetElementIndex())
```

<a id="sym-113915"></a>

## UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::GetRenderDeformerSimIndices3D

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothRenderPatternFacade.cpp, строка 406 · function

```
TArrayView<TArray<FIntVector3>> UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::GetRenderDeformerSimIndices3D()
```

AST · строки 406–413

```
408 Возвращает GetClothCollection()->GetElements( GetClothCollection()->GetRenderDeformerSimIndices3D(), GetClothCollection()->GetRenderVerticesStart(), GetClothCollection()->GetRenderVerticesEnd(), GetElementIndex())
```

<a id="sym-113916"></a>

## UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::GetRenderDeformerWeight

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothRenderPatternFacade.cpp, строка 415 · function

```
TArrayView<TArray<float>> UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::GetRenderDeformerWeight()
```

AST · строки 415–422

```
417 Возвращает GetClothCollection()->GetElements( GetClothCollection()->GetRenderDeformerWeight(), GetClothCollection()->GetRenderVerticesStart(), GetClothCollection()->GetRenderVerticesEnd(), GetElementIndex())
```

<a id="sym-113917"></a>

## UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::GetRenderDeformerSkinningBlend

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothRenderPatternFacade.cpp, строка 424 · function

```
TArrayView<float> UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::GetRenderDeformerSkinningBlend()
```

AST · строки 424–431

```
426 Возвращает GetClothCollection()->GetElements( GetClothCollection()->GetRenderDeformerSkinningBlend(), GetClothCollection()->GetRenderVerticesStart(), GetClothCollection()->GetRenderVerticesEnd(), GetElementIndex())
```

<a id="sym-113918"></a>

## UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::GetRenderCustomResizingBlend

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothRenderPatternFacade.cpp, строка 433 · function

```
TArrayView<float> UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::GetRenderCustomResizingBlend()
```

AST · строки 433–440

```
435 Возвращает GetClothCollection()->GetElements( GetClothCollection()->GetRenderCustomResizingBlend(), GetClothCollection()->GetRenderVerticesStart(), GetClothCollection()->GetRenderVerticesEnd(), GetElementIndex())
```

<a id="sym-113919"></a>

## UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::SetNumRenderFaces

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothRenderPatternFacade.cpp, строка 442 · function

```
void UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::SetNumRenderFaces(int32 NumRenderFaces)
```

AST · строки 442–450

```
444 Вызывает GetClothCollection()->SetNumElements( NumRenderFaces, ClothCollectionGroup::RenderFaces, GetClothCollection()->GetRenderFacesStart(), GetClothCollection()->GetRenderFacesEnd(), GetElementIndex())
```

<a id="sym-113920"></a>

## UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::RemoveRenderFaces

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothRenderPatternFacade.cpp, строка 452 · function

```
void UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::RemoveRenderFaces(const TArray<int32> & SortedDeletionList)
```

AST · строки 452–468

```
454 Объявляет — TArray<int32> GlobalIndexSortedDeletionList;
455 Объявляет — const int32 Offset = GetRenderFacesOffset();
456 Вызывает GlobalIndexSortedDeletionList.SetNumUninitialized(SortedDeletionList.Num())
457 Цикл — for (int32 Idx = 0; Idx < SortedDeletionList.Num(); ++Idx)
459   Записывает в GlobalIndexSortedDeletionList[Idx] значение SortedDeletionList[Idx] + Offset
462 Вызывает GetClothCollection()->RemoveElements( ClothCollectionGroup::RenderFaces, GlobalIndexSortedDeletionList, GetClothCollection()->GetRenderFacesStart(), GetClothCollection()->GetRenderFacesEnd(), GetElementIndex())
```

<a id="sym-113921"></a>

## UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::GetRenderIndices

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothRenderPatternFacade.cpp, строка 470 · function

```
TArrayView<FIntVector3> UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::GetRenderIndices()
```

AST · строки 470–477

```
472 Возвращает GetClothCollection()->GetElements( GetClothCollection()->GetRenderIndices(), GetClothCollection()->GetRenderFacesStart(), GetClothCollection()->GetRenderFacesEnd(), GetElementIndex())
```

<a id="sym-113922"></a>

## UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::FCollectionClothRenderPatternFacade

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothRenderPatternFacade.cpp, строка 479 · function

```
UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::FCollectionClothRenderPatternFacade(const TSharedRef<FClothCollection> & ClothCollection,int32 InPatternIndex)
```

AST · строки 479–482

```
480 Инициализирует — : FCollectionClothRenderPatternConstFacade(ClothCollection, InPatternIndex)
481 Пустое тело функции.
```

<a id="sym-113923"></a>

## UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::SetDefaults

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothRenderPatternFacade.cpp, строка 484 · function

```
void UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::SetDefaults()
```

AST · строки 484–492

```
486 Объявляет — const int32 ElementIndex = GetElementIndex();
488 Записывает в (*GetClothCollection()->GetRenderVerticesStart())[ElementIndex] значение INDEX_NONE
489 Записывает в (*GetClothCollection()->GetRenderVerticesEnd())[ElementIndex] значение INDEX_NONE
490 Записывает в (*GetClothCollection()->GetRenderFacesStart())[ElementIndex] значение INDEX_NONE
491 Записывает в (*GetClothCollection()->GetRenderFacesEnd())[ElementIndex] значение INDEX_NONE
```

<a id="sym-113924"></a>

## UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::GetClothCollection

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothRenderPatternFacade.cpp, строка 494 · function

```
TSharedRef<class FClothCollection> UE::Chaos::ClothAsset::FCollectionClothRenderPatternFacade::GetClothCollection()
```

AST · строки 494–497

```
496 Возвращает StaticCastSharedRef<class FClothCollection>(ConstCastSharedRef<class FConstClothCollection>(ClothCollection))
```

<a id="sym-113925"></a>

## UE::Chaos::ClothAsset::Private::WeldingMappedValue

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSeamFacade.cpp, строка 23 · function

```
int32 UE::Chaos::ClothAsset::Private::WeldingMappedValue(const TMap<int32,int32> & WeldingMap,int32 Index)
```

AST · строки 23–31

```
25 Объявляет — const int32* Value = WeldingMap.Find(Index);
26 Если (!Value)
28   Возвращает Index
30 Возвращает *Value
```

<a id="sym-113926"></a>

## UE::Chaos::ClothAsset::Private::UpdateWeldingMap

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSeamFacade.cpp, строка 33 · function

```
void UE::Chaos::ClothAsset::Private::UpdateWeldingMap(TMap<int32,int32> & WeldingMap,TMap<int32,FWeldingGroup> & WeldingGroups,int32 Index0,int32 Index1,const TConstArrayView<TArray<int32>> & SimVertex2DLookup)
```

AST · строки 33–103

```
36 Объявляет — int32 Key0 = WeldingMappedValue(WeldingMap, Index0);
37 Объявляет — int32 Key1 = WeldingMappedValue(WeldingMap, Index1);
39 Объявляет — auto CountValidIndices = [](const TArray<int32>& Indices) { int32 Count = 0; for (int32 Index : Indices) { if (Index != INDEX_NONE) { ++Count; } } return Count; };
54 Если (Key0 != Key1)
57   Если (Key0 > Key1)
59     Вызывает Swap(Key0, Key1)
60     Вызывает Swap(Index0, Index1)
64   Объявляет — FWeldingGroup* WeldingGroup0 = WeldingGroups.Find(Key0);
65   Если (!WeldingGroup0)
68     Вызывает check(Key0 == Index0)
69     Объявляет — const int32 Weight0 = CountValidIndices(SimVertex2DLookup[Index0]);
70     Вызывает check(Weight0 > 0)
71     Записывает в WeldingGroup0 значение &WeldingGroups.Add(Key0)
72     Вызывает WeldingGroup0->Add({ Index0, Weight0 })
76   Если (FWeldingGroup* const WeldingGroup1 = WeldingGroups.Find(Key1))
79     Перебор — for (TPair<int32, int32>& IndexAndWeight : *WeldingGroup1)
81       Записывает в WeldingMap.FindOrAdd(IndexAndWeight.Get<0>()) значение Key0
85     Вызывает WeldingGroup0->Append(*WeldingGroup1)
88     Вызывает WeldingGroups.Remove(Key1)
91     Вызывает check(WeldingGroup0->Contains(Key0) && WeldingGroup0->Contains(Key1))
93   Иначе
96     Вызывает check(Key1 == Index1)
97     Объявляет — const int32 Weight1 = CountValidIndices(SimVertex2DLookup[Index1]);
98     Вызывает check(Weight1 > 0)
99     Вызывает WeldingMap.Add(Index1, Key0)
100     Вызывает WeldingGroup0->Add({ Index1, Weight1 })
```

<a id="sym-113927"></a>

## UE::Chaos::ClothAsset::Private::UpdateWeldingMap::__anon306ac1560102

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSeamFacade.cpp, строка 40 · function

```
UE::Chaos::ClothAsset::Private::UpdateWeldingMap::__anon306ac1560102(const TArray<int32>& Indices)
```

Лямбда AST · строки 40–50

```
39 Захват лямбды — []
41 Объявляет — int32 Count = 0;
42 Перебор — for (int32 Index : Indices)
44   Если (Index != INDEX_NONE)
46     Операция — ++Count
49 Возвращает Count
```

<a id="sym-113928"></a>

## UE::Chaos::ClothAsset::Private::UpdateWeldingLookups

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSeamFacade.cpp, строка 106 · function

```
void UE::Chaos::ClothAsset::Private::UpdateWeldingLookups(const TMap<int32,FWeldingGroup> & WeldingGroups,const TArrayView<int32> & SimVertex3DLookup,const TArrayView<TArray<int32>> & ReverseLookup)
```

AST · строки 106–126

```
108 Цикл — for (TMap<int32, FWeldingGroup>::TConstIterator GroupIter = WeldingGroups.CreateConstIterator(); GroupIter; ++GroupIter)
110   Объявляет — const int32 PrimaryIndex3D = GroupIter.Key();
111   Объявляет — TArray<int32>& PrimaryReverseLookup = ReverseLookup[PrimaryIndex3D];
112   Перебор — for (const TPair<int32, int32>& IndexAndWeight : GroupIter.Value())
114     Объявляет — const TArray<int32>& MergingReverseLookup = ReverseLookup[IndexAndWeight.Get<0>()];
115     Перебор — for (const int32 ReverseIndex : MergingReverseLookup)
117       Если (ReverseIndex != INDEX_NONE)
120         Записывает в SimVertex3DLookup[ReverseIndex] значение PrimaryIndex3D
121         Вызывает PrimaryReverseLookup.AddUnique(ReverseIndex)
```

<a id="sym-113929"></a>

## UE::Chaos::ClothAsset::Private::WeldByWeightedAverage

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSeamFacade.cpp, строка 129 · function

```
void UE::Chaos::ClothAsset::Private::WeldByWeightedAverage(const TMap<int32,FWeldingGroup> & WeldingGroups,const TArrayView<T> & Values)
```

AST · строки 129–143

```
131 Цикл — for (TMap<int32, FWeldingGroup>::TConstIterator GroupIter = WeldingGroups.CreateConstIterator(); GroupIter; ++GroupIter)
133   Объявляет — T WeldedValue(0);
134   Объявляет — int32 SourceCount = 0;
135   Перебор — for (const TPair<int32, int32>& IndexAndWeight : GroupIter.Value())
137     Обновляет WeldedValue операцией += с Values[IndexAndWeight.Get<0>()] * IndexAndWeight.Get<1>()
138     Обновляет SourceCount операцией += с IndexAndWeight.Get<1>()
140   Вызывает check(SourceCount > 0)
141   Записывает в Values[GroupIter.Key()] значение WeldedValue / (float)SourceCount
```

<a id="sym-113930"></a>

## UE::Chaos::ClothAsset::Private::WeldNormals

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSeamFacade.cpp, строка 145 · function

```
void UE::Chaos::ClothAsset::Private::WeldNormals(const TMap<int32,FWeldingGroup> & WeldingGroups,const TArrayView<FVector3f> & Normals)
```

AST · строки 145–156

```
147 Цикл — for (TMap<int32, FWeldingGroup>::TConstIterator GroupIter = WeldingGroups.CreateConstIterator(); GroupIter; ++GroupIter)
149   Объявляет — FVector3f WeldedNormal(0);
150   Перебор — for (const TPair<int32, int32>& IndexAndWeight : GroupIter.Value())
152     Обновляет WeldedNormal операцией += с Normals[IndexAndWeight.Get<0>()] * IndexAndWeight.Get<1>()
154   Записывает в Normals[GroupIter.Key()] значение WeldedNormal.GetSafeNormal(UE_SMALL_NUMBER, FVector3f::XAxisVector)
```

<a id="sym-113931"></a>

## UE::Chaos::ClothAsset::Private::WeldIndexAndFloatArrays

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSeamFacade.cpp, строка 159 · function

```
void UE::Chaos::ClothAsset::Private::WeldIndexAndFloatArrays(const TMap<int32,FWeldingGroup> & WeldingGroups,TArrayView<TArray<int32>> IndicesArray,TArrayView<TArray<float>> FloatsArray,FCompareFunc CompareFunc)
```

AST · строки 159–218

```
161 Цикл — for (TMap<int32, FWeldingGroup>::TConstIterator GroupIter = WeldingGroups.CreateConstIterator(); GroupIter; ++GroupIter)
163   Объявляет — TMap<int32, TPair<float, int32>> WeldedData;
164   Перебор — for (const TPair<int32, int32>& IndexAndWeight : GroupIter.Value())
166     Объявляет — const TArray<int32>& Indices = IndicesArray[IndexAndWeight.Get<0>()];
167     Объявляет — const TArray<float>& Floats = FloatsArray[IndexAndWeight.Get<0>()];
168     Вызывает check(Indices.Num() == Floats.Num())
169     Цикл — for (int32 Idx = 0; Idx < Indices.Num(); ++Idx)
171       Объявляет — TPair<float, int32>& WeightedFloat = WeldedData.FindOrAdd(Indices[Idx]);
172       Обновляет WeightedFloat.Get<0>() операцией += с Floats[Idx] * IndexAndWeight.Get<1>()
173       Обновляет WeightedFloat.Get<1>() операцией += с IndexAndWeight.Get<1>()
176   Объявляет — TArray<int32>& IndicesToWrite = IndicesArray[GroupIter.Key()];
177   Объявляет — TArray<float>& FloatsToWrite = FloatsArray[GroupIter.Key()];
178   Вызывает IndicesToWrite.Reset(WeldedData.Num())
179   Вызывает FloatsToWrite.Reset(WeldedData.Num())
180   Объявляет — float FloatsSum = 0.f;
181   Цикл — for (TMap<int32, TPair<float, int32>>::TConstIterator WeldedDataIter = WeldedData.CreateConstIterator(); WeldedDataIter; ++WeldedDataIter)
183     Вызывает check(WeldedDataIter.Value().Get<1>() > 0)
184     Вызывает IndicesToWrite.Add(WeldedDataIter.Key())
185     Объявляет — const float FloatVal = WeldedDataIter.Value().Get<0>() / (float)WeldedDataIter.Value().Get<1>();
186     Вызывает FloatsToWrite.Add(FloatVal)
187     Обновляет FloatsSum операцией += с FloatVal
189   Если (IndicesToWrite.Num() > MaxNumElements)
191     Объявляет — TArray<TPair<float, int32>> SortableData;
192     Вызывает SortableData.Reserve(IndicesToWrite.Num())
193     Цикл — for (int32 Idx = 0; Idx < IndicesToWrite.Num(); ++Idx)
195       Вызывает SortableData.Emplace(FloatsToWrite[Idx], IndicesToWrite[Idx])
197     Вызывает SortableData.Sort(CompareFunc)
198     Вызывает IndicesToWrite.SetNum(MaxNumElements)
199     Вызывает FloatsToWrite.SetNum(MaxNumElements)
200     Записывает в FloatsSum значение 0.f
201     Цикл — for (int32 Idx = 0; Idx < MaxNumElements; ++Idx)
203       Записывает в IndicesToWrite[Idx] значение SortableData[Idx].Get<1>()
204       Записывает в FloatsToWrite[Idx] значение SortableData[Idx].Get<0>()
205       Обновляет FloatsSum операцией += с SortableData[Idx].Get<0>()
209   Если (bNormalizeFloats)
211     Объявляет — const float FloatsSumRecip = FloatsSum > UE_SMALL_NUMBER ? 1.f / FloatsSum : 0.f;
212     Перебор — for (float& Float : FloatsToWrite)
214       Обновляет Float операцией *= с FloatsSumRecip
```

<a id="sym-113932"></a>

## UE::Chaos::ClothAsset::Private::WeldTethers

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSeamFacade.cpp, строка 220 · function

```
void UE::Chaos::ClothAsset::Private::WeldTethers(const TMap<int32,int32> & WeldingMap,const TMap<int32,FWeldingGroup> & WeldingGroups,TArrayView<TArray<int32>> TetherKinematicIndices,TArrayView<TArray<float>> TetherReferenceLengths)
```

AST · строки 220–270

```
226 Вызывает check(TetherKinematicIndices.Num() == TetherReferenceLengths.Num())
227 Объявляет — const int32 NumVertices = TetherKinematicIndices.Num();
228 Цикл — for (int32 VertexIndex = 0; VertexIndex < NumVertices; ++VertexIndex)
230   Объявляет — TArray<int32>& Indices = TetherKinematicIndices[VertexIndex];
231   Объявляет — TArray<float>& Lengths = TetherReferenceLengths[VertexIndex];
233   Вызывает check(Indices.Num() == Lengths.Num())
234   Объявляет — const int32 NumTethers = Indices.Num();
236   Цикл — for (int32 TetherIndex = NumTethers - 1; TetherIndex >= 0; --TetherIndex)
238     Если (Indices[TetherIndex] == INDEX_NONE)
240       Вызывает Indices.RemoveAtSwap(TetherIndex)
241       Вызывает Lengths.RemoveAtSwap(TetherIndex)
242       Переходит к следующей итерации — continue;
244     Объявляет — const int32 MappedIndex = WeldingMappedValue(WeldingMap, Indices[TetherIndex]);
245     Если (MappedIndex != Indices[TetherIndex])
248       Объявляет — const int32 MappedTetherIndex = Indices.Find(MappedIndex);
249       Если (MappedTetherIndex == INDEX_NONE)
252         Записывает в Indices[TetherIndex] значение MappedIndex
253         Переходит к следующей итерации — continue;
256       Объявляет — const FWeldingGroup& WeldingGroup = WeldingGroups.FindChecked(MappedIndex);
257       Объявляет — const int32 WeightOrig = WeldingGroup.FindChecked(Indices[TetherIndex]);
258       Объявляет — const int32 WeightMapped = WeldingGroup.FindChecked(MappedIndex);
259       Вызывает check(WeightOrig + WeightMapped > 0)
260       Записывает в Lengths[MappedTetherIndex] значение (Lengths[TetherIndex] * WeightOrig + Lengths[MappedTetherIndex] * WeightMapped) / (WeightOrig + WeightMapped)
261       Вызывает Indices.RemoveAtSwap(TetherIndex)
262       Вызывает Lengths.RemoveAtSwap(TetherIndex)
268 Вызывает WeldIndexAndFloatArrays<false, FClothCollection::MaxNumTetherAttachments>(WeldingGroups, TetherKinematicIndices, TetherReferenceLengths, [](const TPair<float, int32>& A, const TPair<float, int32>& B) { return A < B; })
```

<a id="sym-113933"></a>

## UE::Chaos::ClothAsset::Private::WeldTethers::__anon306ac1560202

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSeamFacade.cpp, строка 269 · function

```
UE::Chaos::ClothAsset::Private::WeldTethers::__anon306ac1560202(const TPair<float, int32>& A, const TPair<float, int32>& B)
```

Лямбда AST · строки 269–269

```
269 Захват лямбды — []
269 Возвращает A < B
```

<a id="sym-113934"></a>

## UE::Chaos::ClothAsset::Private::UpdateSplittingGroup

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSeamFacade.cpp, строка 283 · function

```
void UE::Chaos::ClothAsset::Private::UpdateSplittingGroup(TArray<FSplittingGroup> & SplittingGroup,const int32 VertexIndex3D,const TArray<int32> & RemainingStitches,const TConstArrayView<FIntVector2> & SeamStitch2DEndIndices,const TArray<int32> & SimVertex2DLookup)
```

AST · строки 283–349

```
287 Перебор — for (const int32 RemainingStitch : RemainingStitches)
289   Если (RemainingStitch != INDEX_NONE)
291     Объявляет — const FIntVector2& Global2DEndPoints = SeamStitch2DEndIndices[RemainingStitch];
292     Объявляет — int32 FirstExistingGroup = INDEX_NONE;
293     Цикл — for(int32 GrpIdx = 0; GrpIdx < SplittingGroup.Num(); ++GrpIdx)
295       Объявляет — FSplittingGroup& Group = SplittingGroup[GrpIdx];
296       Если (Group.Vertex2Ds.Contains(Global2DEndPoints[0]) || Group.Vertex2Ds.Contains(Global2DEndPoints[1]))
299         Вызывает Group.Vertex2Ds.Add(Global2DEndPoints[0])
300         Вызывает Group.Vertex2Ds.Add(Global2DEndPoints[1])
301         Вызывает Group.SeamStitches.Add(RemainingStitch)
303         Если (FirstExistingGroup != INDEX_NONE)
306           Объявляет — FSplittingGroup& OtherGroup = SplittingGroup[FirstExistingGroup];
307           Вызывает Group.SeamStitches.Append(OtherGroup.SeamStitches)
308           Вызывает Group.Vertex2Ds.Append(OtherGroup.Vertex2Ds)
309           Вызывает SplittingGroup.RemoveAtSwap(FirstExistingGroup)
310           Выходит из ближайшего цикла или switch — break;
312         Иначе
314           Записывает в FirstExistingGroup значение GrpIdx
318     Если (FirstExistingGroup == INDEX_NONE)
321       Объявляет — FSplittingGroup& NewGroup = SplittingGroup.AddDefaulted_GetRef();
322       Вызывает NewGroup.Vertex2Ds.Add(Global2DEndPoints[0])
323       Вызывает NewGroup.Vertex2Ds.Add(Global2DEndPoints[1])
324       Вызывает NewGroup.SeamStitches.Add(RemainingStitch)
330 Перебор — for (const int32 Vertex2D : SimVertex2DLookup)
332   Если (Vertex2D != INDEX_NONE)
334     Объявляет — bool bFoundExistingGroup = false;
335     Перебор — for (FSplittingGroup& Group : SplittingGroup)
337       Если (Group.Vertex2Ds.Contains(Vertex2D))
339         Записывает в bFoundExistingGroup значение true
340         Выходит из ближайшего цикла или switch — break;
343     Если (!bFoundExistingGroup)
345       Вызывает SplittingGroup.AddDefaulted_GetRef().Vertex2Ds.Add(Vertex2D)
```

<a id="sym-113935"></a>

## UE::Chaos::ClothAsset::Private::UpdateVertexLookupsAfterSplitting

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSeamFacade.cpp, строка 351 · function

```
void UE::Chaos::ClothAsset::Private::UpdateVertexLookupsAfterSplitting(const FSplittingGroups & SplittingGroups,TArrayView<int32> SimVertex3DLookup,TArrayView<TArray<int32>> SimVertex2DLookup)
```

AST · строки 351–364

```
353 Цикл — for (FSplittingGroups::TConstIterator GroupIter = SplittingGroups.CreateConstIterator(); GroupIter; ++GroupIter)
355   Перебор — for (const FSplittingGroup& Group : GroupIter.Value())
357     Записывает в SimVertex2DLookup[Group.NewVertex3DIndex] значение Group.Vertex2Ds.Array()
358     Перебор — for (const int32 Vertex2D : SimVertex2DLookup[Group.NewVertex3DIndex])
360       Записывает в SimVertex3DLookup[Vertex2D] значение Group.NewVertex3DIndex
```

<a id="sym-113936"></a>

## UE::Chaos::ClothAsset::Private::UpdateSeamStitchLookupsAfterSplitting

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSeamFacade.cpp, строка 366 · function

```
void UE::Chaos::ClothAsset::Private::UpdateSeamStitchLookupsAfterSplitting(const FSplittingGroups & SplittingGroups,TArrayView<int32> SeamStitch3DIndex,TArrayView<TArray<int32>> SeamStitchLookup)
```

AST · строки 366–379

```
368 Цикл — for (FSplittingGroups::TConstIterator GroupIter = SplittingGroups.CreateConstIterator(); GroupIter; ++GroupIter)
370   Перебор — for (const FSplittingGroup& Group : GroupIter.Value())
372     Записывает в SeamStitchLookup[Group.NewVertex3DIndex] значение Group.SeamStitches.Array()
373     Перебор — for (const int32 SeamStitch : SeamStitchLookup[Group.NewVertex3DIndex])
375       Записывает в SeamStitch3DIndex[SeamStitch] значение Group.NewVertex3DIndex
```

<a id="sym-113937"></a>

## UE::Chaos::ClothAsset::Private::SplitCopyVertexData

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSeamFacade.cpp, строка 383 · function

```
void UE::Chaos::ClothAsset::Private::SplitCopyVertexData(const FSplittingGroups & SplittingGroups,TArrayView<T> Values)
```

AST · строки 383–393

```
385 Цикл — for (FSplittingGroups::TConstIterator GroupIter = SplittingGroups.CreateConstIterator(); GroupIter; ++GroupIter)
387   Объявляет — const T& OrigValue = Values[GroupIter.Key()];
388   Цикл — for (int32 GroupIdx = 1; GroupIdx < GroupIter.Value().Num(); ++GroupIdx)
390     Записывает в Values[GroupIter.Value()[GroupIdx].NewVertex3DIndex] значение OrigValue
```

<a id="sym-113938"></a>

## UE::Chaos::ClothAsset::Private::SplitTethers

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSeamFacade.cpp, строка 395 · function

```
void UE::Chaos::ClothAsset::Private::SplitTethers(const FSplittingGroups & SplittingGroups,TArrayView<TArray<int32>> TetherKinematicIndices,TArrayView<TArray<float>> TetherReferenceLengths)
```

AST · строки 395–455

```
398 Вызывает check(TetherKinematicIndices.Num() == TetherReferenceLengths.Num())
399 Объявляет — const int32 NumVertices = TetherKinematicIndices.Num();
400 Цикл — for (int32 VertexIndex = 0; VertexIndex < NumVertices; ++VertexIndex)
402   Объявляет — TArray<int32>& Indices = TetherKinematicIndices[VertexIndex];
403   Объявляет — TArray<float>& Lengths = TetherReferenceLengths[VertexIndex];
405   Вызывает check(Indices.Num() == Lengths.Num())
406   Объявляет — const int32 NumTethers = Indices.Num();
408   Цикл — for (int32 TetherIndex = NumTethers - 1; TetherIndex >= 0; --TetherIndex)
410     Если (Indices[TetherIndex] == INDEX_NONE)
412       Вызывает Indices.RemoveAtSwap(TetherIndex)
413       Вызывает Lengths.RemoveAtSwap(TetherIndex)
414       Переходит к следующей итерации — continue;
417     Если (const TArray<FSplittingGroup>* SplittingGroup = SplittingGroups.Find(Indices[TetherIndex]))
419       Вызывает check(SplittingGroup->Num() > 1)
421       Вызывает Indices.Reserve(Indices.Num() + SplittingGroup->Num() - 1)
422       Вызывает Lengths.Reserve(Indices.Num() + SplittingGroup->Num() - 1)
423       Объявляет — const float Length = Lengths[TetherIndex];
424       Цикл — for (int32 GroupIdx = 1; GroupIdx < SplittingGroup->Num(); ++GroupIdx)
426         Вызывает Indices.Add((*SplittingGroup)[GroupIdx].NewVertex3DIndex)
427         Вызывает Lengths.Add(Length)
432   Если (Indices.Num() > FClothCollection::MaxNumTetherAttachments)
435     Объявляет — TArray<TPair<float, int32>> SortableData;
436     Вызывает SortableData.Reserve(Indices.Num())
437     Цикл — for (int32 Idx = 0; Idx < Indices.Num(); ++Idx)
439       Вызывает SortableData.Emplace(Lengths[Idx], Indices[Idx])
441     Вызывает SortableData.Sort([](const TPair<float, int32>& A, const TPair<float, int32>& B) { return A < B; })
442     Вызывает Indices.SetNum(FClothCollection::MaxNumTetherAttachments)
443     Вызывает Lengths.SetNum(FClothCollection::MaxNumTetherAttachments)
444     Цикл — for (int32 Idx = 0; Idx < FClothCollection::MaxNumTetherAttachments; ++Idx)
446       Записывает в Indices[Idx] значение SortableData[Idx].Get<1>()
447       Записывает в Lengths[Idx] значение SortableData[Idx].Get<0>()
453 Вызывает SplitCopyVertexData(SplittingGroups, TetherKinematicIndices)
454 Вызывает SplitCopyVertexData(SplittingGroups, TetherReferenceLengths)
```

<a id="sym-113939"></a>

## UE::Chaos::ClothAsset::Private::SplitTethers::__anon306ac1560302

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSeamFacade.cpp, строка 441 · function

```
UE::Chaos::ClothAsset::Private::SplitTethers::__anon306ac1560302(const TPair<float, int32>& A, const TPair<float, int32>& B)
```

Лямбда AST · строки 441–441

```
441 Захват лямбды — []
441 Возвращает A < B
```

<a id="sym-113940"></a>

## UE::Chaos::ClothAsset::Private::UpdateSimIndicesAfterSplitting

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSeamFacade.cpp, строка 457 · function

```
void UE::Chaos::ClothAsset::Private::UpdateSimIndicesAfterSplitting(const TConstArrayView<FIntVector3> & SimIndices2D,const TConstArrayView<int32> & SimVertex3DLookup,TArrayView<FIntVector3> SimIndices3D)
```

AST · строки 457–467

```
460 Вызывает check(SimIndices2D.Num() == SimIndices3D.Num())
461 Цикл — for (int32 FaceIndex = 0; FaceIndex < SimIndices3D.Num(); ++FaceIndex)
463   Записывает в SimIndices3D[FaceIndex][0] значение SimIndices2D[FaceIndex][0] == INDEX_NONE ? INDEX_NONE : SimVertex3DLookup[SimIndices2D[FaceIndex][0]]
464   Записывает в SimIndices3D[FaceIndex][1] значение SimIndices2D[FaceIndex][1] == INDEX_NONE ? INDEX_NONE : SimVertex3DLookup[SimIndices2D[FaceIndex][1]]
465   Записывает в SimIndices3D[FaceIndex][2] значение SimIndices2D[FaceIndex][2] == INDEX_NONE ? INDEX_NONE : SimVertex3DLookup[SimIndices2D[FaceIndex][2]]
```

<a id="sym-113941"></a>

## UE::Chaos::ClothAsset::Private::BuildStitchGroupsForVertex3D

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSeamFacade.cpp, строка 470 · function

```
TArray<TSet<int32>> UE::Chaos::ClothAsset::Private::BuildStitchGroupsForVertex3D(const TArray<int32> & StitchLookup,const TArray<int32> & Vertex2DLookup,const TArrayView<FIntVector2> & AllEnds,const int32 OurIndex,bool & bFoundOtherInvalidStitches)
```

AST · строки 470–556

```
472 Записывает в bFoundOtherInvalidStitches значение false
473 Объявляет — TArray<TSet<int32>> Vertex2DGroups;
474 Перебор — for (int32 OtherStitchIndex : StitchLookup)
476   Если (OtherStitchIndex == OurIndex || OtherStitchIndex == INDEX_NONE)
479     Переходит к следующей итерации — continue;
481   Объявляет — const FIntVector2& OtherStitchEnds = AllEnds[OtherStitchIndex];
482   Если (OtherStitchEnds[0] == INDEX_NONE || OtherStitchEnds[1] == INDEX_NONE)
484     Записывает в bFoundOtherInvalidStitches значение true
485     Переходит к следующей итерации — continue;
487   Объявляет — int32 GroupIndex0 = INDEX_NONE;
488   Объявляет — int32 GroupIndex1 = INDEX_NONE;
489   Цикл — for (int32 GroupIndex = 0; GroupIndex < Vertex2DGroups.Num(); ++GroupIndex)
491     Если (Vertex2DGroups[GroupIndex].Contains(OtherStitchEnds[0]))
493       Записывает в GroupIndex0 значение GroupIndex
495     Если (Vertex2DGroups[GroupIndex].Contains(OtherStitchEnds[1]))
497       Записывает в GroupIndex1 значение GroupIndex
499     Иначе
501       Переходит к следующей итерации — continue;
503     Если (GroupIndex0 != INDEX_NONE && GroupIndex1 != INDEX_NONE)
505       Выходит из ближайшего цикла или switch — break;
509   Если (GroupIndex0 == INDEX_NONE)
511     Если (GroupIndex1 == INDEX_NONE)
514       Вызывает Vertex2DGroups.Emplace(TSet<int32>({ OtherStitchEnds[0], OtherStitchEnds[1]}))
516     Иначе
519       Вызывает Vertex2DGroups[GroupIndex1].Add(OtherStitchEnds[0])
522   Иначе
522     Если (GroupIndex1 == INDEX_NONE)
524       Вызывает Vertex2DGroups[GroupIndex0].Add(OtherStitchEnds[1])
526     Иначе
529       Вызывает Vertex2DGroups[GroupIndex0].Append(Vertex2DGroups[GroupIndex1])
530       Вызывает Vertex2DGroups.RemoveAtSwap(GroupIndex1)
535 Перебор — for (const int32 Vertex2D : Vertex2DLookup)
537   Если (Vertex2D == INDEX_NONE)
539     Переходит к следующей итерации — continue;
541   Объявляет — bool bFoundInGroup = false;
542   Перебор — for (const TSet<int32>& Group : Vertex2DGroups)
544     Если (Group.Contains(Vertex2D))
546       Записывает в bFoundInGroup значение true
547       Выходит из ближайшего цикла или switch — break;
550   Если (!bFoundInGroup)
552     Вызывает Vertex2DGroups.Emplace(TSet<int32>({ Vertex2D }))
555 Возвращает Vertex2DGroups
```

<a id="sym-113942"></a>

## UE::Chaos::ClothAsset::Private::GenerateRemainderStitchesAfterCleanup

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSeamFacade.cpp, строка 558 · function

```
TArray<FIntVector2> UE::Chaos::ClothAsset::Private::GenerateRemainderStitchesAfterCleanup(const TArray<TSet<int32>> & Vertex2DGroups)
```

AST · строки 558–578

```
560 Объявляет — TArray<FIntVector2> Stitches;
561 Если (Vertex2DGroups.Num() > 1)
563   Вызывает Stitches.Reserve(Vertex2DGroups.Num() - 1)
564   Объявляет — FIntVector2* Stitch = &Stitches.AddDefaulted_GetRef();
565   Записывает в (*Stitch)[0] значение *Vertex2DGroups[0].CreateConstIterator()
566   Цикл — for (int32 GroupIndex = 1; GroupIndex < Vertex2DGroups.Num(); ++GroupIndex)
568     Записывает в (*Stitch)[1] значение *Vertex2DGroups[GroupIndex].CreateConstIterator()
569     Если (GroupIndex < Vertex2DGroups.Num() - 1)
571       Объявляет — const int32 NextEnd = (*Stitch)[1];
572       Записывает в Stitch значение &Stitches.AddDefaulted_GetRef()
573       Записывает в (*Stitch)[0] значение NextEnd
577 Возвращает Stitches
```

<a id="sym-113943"></a>

## UE::Chaos::ClothAsset::FCollectionClothSeamConstFacade::GetNumSeamStitches

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSeamFacade.cpp, строка 581 · function

```
int32 UE::Chaos::ClothAsset::FCollectionClothSeamConstFacade::GetNumSeamStitches() const
```

AST · строки 581–587

```
583 Возвращает ClothCollection->GetNumElements( ClothCollection->GetSeamStitchStart(), ClothCollection->GetSeamStitchEnd(), GetElementIndex())
```

<a id="sym-113944"></a>

## UE::Chaos::ClothAsset::FCollectionClothSeamConstFacade::GetSeamStitchesOffset

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSeamFacade.cpp, строка 589 · function

```
int32 UE::Chaos::ClothAsset::FCollectionClothSeamConstFacade::GetSeamStitchesOffset() const
```

AST · строки 589–595

```
591 Возвращает ClothCollection->GetElementsOffset( ClothCollection->GetSeamStitchStart(), GetBaseElementIndex(), GetElementIndex())
```

<a id="sym-113945"></a>

## UE::Chaos::ClothAsset::FCollectionClothSeamConstFacade::GetSeamStitch2DEndIndices

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSeamFacade.cpp, строка 597 · function

```
TConstArrayView<FIntVector2> UE::Chaos::ClothAsset::FCollectionClothSeamConstFacade::GetSeamStitch2DEndIndices() const
```

AST · строки 597–604

```
599 Возвращает ClothCollection->GetElements( ClothCollection->GetSeamStitch2DEndIndices(), ClothCollection->GetSeamStitchStart(), ClothCollection->GetSeamStitchEnd(), GetElementIndex())
```

<a id="sym-113946"></a>

## UE::Chaos::ClothAsset::FCollectionClothSeamConstFacade::GetSeamStitch3DIndex

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSeamFacade.cpp, строка 606 · function

```
TConstArrayView<int32> UE::Chaos::ClothAsset::FCollectionClothSeamConstFacade::GetSeamStitch3DIndex() const
```

AST · строки 606–613

```
608 Возвращает ClothCollection->GetElements( ClothCollection->GetSeamStitch3DIndex(), ClothCollection->GetSeamStitchStart(), ClothCollection->GetSeamStitchEnd(), GetElementIndex())
```

<a id="sym-113947"></a>

## UE::Chaos::ClothAsset::FCollectionClothSeamConstFacade::ValidateSeam

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSeamFacade.cpp, строка 615 · function

```
void UE::Chaos::ClothAsset::FCollectionClothSeamConstFacade::ValidateSeam() const
```

AST · строки 615–644

```
617 Ветка препроцессора — #if DO_ENSURE
618   Если (bEnableSeamChecks)
620     Объявляет — FCollectionClothConstFacade Cloth(ClothCollection);
621     Объявляет — TConstArrayView<FIntVector2> Ends = GetSeamStitch2DEndIndices();
622     Объявляет — TConstArrayView<int32> Index3D = GetSeamStitch3DIndex();
623     Объявляет — TConstArrayView<TArray<int32>> Lookup2D = Cloth.GetSimVertex2DLookup();
624     Объявляет — TConstArrayView<TArray<int32>> StitchLookup = Cloth.GetSeamStitchLookup();
625     Объявляет — TConstArrayView<int32> Lookup3D = Cloth.GetSimVertex3DLookup();
627     Объявляет — const int32 StitchOffset = GetSeamStitchesOffset();
628     Цикл — for (int32 StitchIndex = 0; StitchIndex < GetNumSeamStitches(); ++StitchIndex)
630       Если (Ends[StitchIndex][0] != INDEX_NONE && Ends[StitchIndex][1] != INDEX_NONE)
632         Если (Index3D[StitchIndex] != INDEX_NONE)
634           Вызывает ensureAlways(StitchLookup[Index3D[StitchIndex]].Contains(StitchOffset + StitchIndex))
635           Вызывает ensureAlways(Lookup2D[Index3D[StitchIndex]].Contains(Ends[StitchIndex][0]))
636           Вызывает ensureAlways(Lookup2D[Index3D[StitchIndex]].Contains(Ends[StitchIndex][1]))
637           Вызывает ensureAlways(Lookup3D[Ends[StitchIndex][0]] == Index3D[StitchIndex])
638           Вызывает ensureAlways(Lookup3D[Ends[StitchIndex][1]] == Index3D[StitchIndex])
```

<a id="sym-113948"></a>

## UE::Chaos::ClothAsset::FCollectionClothSeamConstFacade::FCollectionClothSeamConstFacade

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSeamFacade.cpp, строка 646 · function

```
UE::Chaos::ClothAsset::FCollectionClothSeamConstFacade::FCollectionClothSeamConstFacade(const TSharedRef<const FConstClothCollection> & ClothCollection,int32 SeamIndex)
```

AST · строки 646–652

```
647 Инициализирует — : ClothCollection(ClothCollection) , SeamIndex(SeamIndex)
650 Вызывает check(ClothCollection->IsValid())
651 Вызывает check(SeamIndex >= 0 && SeamIndex < ClothCollection->GetNumElements(ClothCollectionGroup::Seams))
```

<a id="sym-113949"></a>

## UE::Chaos::ClothAsset::FCollectionClothSeamFacade::Reset

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSeamFacade.cpp, строка 654 · function

```
void UE::Chaos::ClothAsset::FCollectionClothSeamFacade::Reset()
```

AST · строки 654–777

```
656 Объявляет — using namespace Private;
658 Объявляет — const int32 OrigNumSeamStitches = GetNumSeamStitches();
661 Если (OrigNumSeamStitches > 0)
663   Объявляет — FCollectionClothFacade Cloth(GetClothCollection());
665   Объявляет — const int32 GlobalSeamStitchesOffset = GetSeamStitchesOffset();
666   Объявляет — const TArrayView<int32> SeamStitch3DIndex = GetSeamStitch3DIndex();
668   Объявляет — const TArrayView<TArray<int32>> SeamStitchLookup = Cloth.GetSeamStitchLookupPrivate();
669   Объявляет — const TConstArrayView<FIntVector2> GlobalSeamStitch2DEndIndices = ClothCollection->GetElements(ClothCollection->GetSeamStitch2DEndIndices());
670   Объявляет — const TConstArrayView<TArray<int32>> SimVertex2DLookup = Cloth.GetSimVertex2DLookup();
672   Объявляет — const int32 OrigNumSimVertices3D = Cloth.GetNumSimVertices3D();
673   Объявляет — int32 NumNewSimVertices3D = 0;
675   Объявляет — FSplittingGroups SplittingGroups;
678   Цикл — for (int32 StitchIndex = 0; StitchIndex < OrigNumSeamStitches; ++StitchIndex)
680     Объявляет — const int32 VertexIndex3D = SeamStitch3DIndex[StitchIndex];
681     Если (VertexIndex3D != INDEX_NONE)
684       Вызывает verify(SeamStitchLookup[VertexIndex3D].RemoveSwap(StitchIndex + GlobalSeamStitchesOffset) == 1)
687       Вызывает SplittingGroups.FindOrAdd(VertexIndex3D)
692   Цикл — for (FSplittingGroups::TIterator GroupIter = SplittingGroups.CreateIterator(); GroupIter; ++GroupIter)
694     Объявляет — const int32 VertexIndex3D = GroupIter.Key();
696     Вызывает UpdateSplittingGroup(GroupIter.Value(), GroupIter.Key(), SeamStitchLookup[VertexIndex3D], GlobalSeamStitch2DEndIndices, SimVertex2DLookup[VertexIndex3D])
698     Вызывает check(GroupIter.Value().Num() > 0)
700     Если (GroupIter.Value().Num() == 1)
703       Вызывает GroupIter.RemoveCurrent()
704       Переходит к следующей итерации — continue;
707     Записывает в GroupIter.Value()[0].NewVertex3DIndex значение VertexIndex3D
708     Цикл — for (int32 GroupIdx = 1; GroupIdx < GroupIter.Value().Num(); ++GroupIdx)
710       Записывает в GroupIter.Value()[GroupIdx].NewVertex3DIndex значение OrigNumSimVertices3D + NumNewSimVertices3D++
714   Если (NumNewSimVertices3D > 0)
721     Вызывает GetClothCollection()->SetNumElements(OrigNumSimVertices3D + NumNewSimVertices3D, ClothCollectionGroup::SimVertices3D)
724     Вызывает UpdateVertexLookupsAfterSplitting(SplittingGroups, Cloth.GetSimVertex3DLookupPrivate(), Cloth.GetSimVertex2DLookupPrivate())
727     Вызывает UpdateSeamStitchLookupsAfterSplitting(SplittingGroups, GetClothCollection()->GetElements(GetClothCollection()->GetSeamStitch3DIndex()), Cloth.GetSeamStitchLookupPrivate())
730     Вызывает SplitCopyVertexData(SplittingGroups, Cloth.GetSimPosition3D())
733     Вызывает SplitCopyVertexData(SplittingGroups, Cloth.GetSimNormal())
736     Вызывает SplitCopyVertexData(SplittingGroups, Cloth.GetSimBoneIndices())
739     Вызывает SplitCopyVertexData(SplittingGroups, Cloth.GetSimBoneWeights())
742     Вызывает SplitTethers(SplittingGroups, Cloth.GetTetherKinematicIndex(), Cloth.GetTetherReferenceLength())
745     Цикл — for (int32 AccessoryMeshIndex = 0; AccessoryMeshIndex < Cloth.GetNumSimAccessoryMeshes(); ++AccessoryMeshIndex)
747       Объявляет — FCollectionClothSimAccessoryMeshFacade AccessoryMesh = Cloth.GetSimAccessoryMesh(AccessoryMeshIndex);
750       Вызывает SplitCopyVertexData(SplittingGroups, AccessoryMesh.GetSimAccessoryMeshPosition3D())
753       Вызывает SplitCopyVertexData(SplittingGroups, AccessoryMesh.GetSimAccessoryMeshNormal())
756       Вызывает SplitCopyVertexData(SplittingGroups, AccessoryMesh.GetSimAccessoryMeshBoneIndices())
759       Вызывает SplitCopyVertexData(SplittingGroups, AccessoryMesh.GetSimAccessoryMeshBoneWeights())
764     Вызывает UpdateSimIndicesAfterSplitting(Cloth.GetSimIndices2D(), Cloth.GetSimVertex3DLookup(), Cloth.GetSimIndices3D())
767     Объявляет — const TArray<FName> WeightMapNames = Cloth.GetWeightMapNames();
768     Перебор — for (const FName& WeightMapName : WeightMapNames)
770       Вызывает SplitCopyVertexData(SplittingGroups, Cloth.GetWeightMap(WeightMapName))
775 Вызывает SetNumSeamStitches(0)
776 Вызывает SetDefaults()
```

<a id="sym-113950"></a>

## UE::Chaos::ClothAsset::FCollectionClothSeamFacade::Initialize

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSeamFacade.cpp, строка 779 · function

```
void UE::Chaos::ClothAsset::FCollectionClothSeamFacade::Initialize(TConstArrayView<FIntVector2> InStitches)
```

AST · строки 779–922

```
781 Объявляет — using namespace Private;
783 Вызывает Reset()
785 Объявляет — FCollectionClothFacade Cloth(GetClothCollection());
786 Объявляет — const int32 NumSimVertices2D = Cloth.GetNumSimVertices2D();
788 Объявляет — TArray<FIntVector2> Stitches;
789 Вызывает Stitches.Reserve(InStitches.Num())
790 Перебор — for (FIntVector2 Stitch : InStitches)
792   Если (Stitch[0] >= 0 && Stitch[1] >= 0 && Stitch[0] < NumSimVertices2D && Stitch[1] < NumSimVertices2D && Stitch[0] != Stitch[1])
796     Вызывает Stitches.Add(Stitch)
800 Объявляет — const int32 NumStitches = Stitches.Num();
802 Вызывает SetNumSeamStitches(NumStitches)
804 Объявляет — const TArrayView<FIntVector2> SeamStitch2DEndIndices = GetSeamStitch2DEndIndices();
805 Объявляет — const TArrayView<int32> SeamStitch3DIndex = GetSeamStitch3DIndex();
807 Объявляет — const TConstArrayView<int32> SimVertex3DLookup = Cloth.GetSimVertex3DLookup();
808 Объявляет — const TConstArrayView<TArray<int32>> SimVertex2DLookup = Cloth.GetSimVertex2DLookup();
812 Объявляет — TMap<int32, int32> WeldingMap;
813 Вызывает WeldingMap.Reserve(NumStitches)
818 Объявляет — TMap<int32, FWeldingGroup> WeldingGroups;
819 Цикл — for (int32 StitchIndex = 0; StitchIndex < NumStitches; ++StitchIndex)
821   Объявляет — const FIntVector2& Stitch = Stitches[StitchIndex];
822   Объявляет — const FIntVector2 Curr3DIndices(SimVertex3DLookup[Stitch[0]], SimVertex3DLookup[Stitch[1]]);
825   Записывает в SeamStitch2DEndIndices[StitchIndex] значение Stitch
826   Записывает в SeamStitch3DIndex[StitchIndex] значение Curr3DIndices[0]
828   Вызывает UpdateWeldingMap(WeldingMap, WeldingGroups, Curr3DIndices[0], Curr3DIndices[1], SimVertex2DLookup)
833 Объявляет — const int32 StitchOffset = GetSeamStitchesOffset();
834 Объявляет — TArrayView<TArray<int32>> SeamStitchLookup = Cloth.GetSeamStitchLookupPrivate();
835 Цикл — for (int32 StitchIndex = 0; StitchIndex < NumStitches; ++StitchIndex)
837   Записывает в SeamStitch3DIndex[StitchIndex] значение WeldingMappedValue(WeldingMap, SeamStitch3DIndex[StitchIndex])
838   Вызывает SeamStitchLookup[SeamStitch3DIndex[StitchIndex]].Add(StitchOffset + StitchIndex)
841 Если (WeldingMap.IsEmpty())
844   Завершает вызов без значения
848 Вызывает UpdateWeldingLookups(WeldingGroups, Cloth.GetSimVertex3DLookupPrivate(), Cloth.GetSimVertex2DLookupPrivate())
851 Вызывает UpdateWeldingLookups(WeldingGroups, GetClothCollection()->GetElements(GetClothCollection()->GetSeamStitch3DIndex()), Cloth.GetSeamStitchLookupPrivate())
854 Вызывает WeldByWeightedAverage(WeldingGroups, Cloth.GetSimPosition3D())
857 Вызывает WeldNormals(WeldingGroups, Cloth.GetSimNormal())
860 Вызывает WeldIndexAndFloatArrays<true, FClothCollection::MaxNumBoneInfluences>(WeldingGroups, Cloth.GetSimBoneIndices(), Cloth.GetSimBoneWeights(), [](const TPair<float, int32>& A, const TPair<float, int32>& B) { return A > B; })
864 Вызывает WeldTethers(WeldingMap, WeldingGroups, Cloth.GetTetherKinematicIndex(), Cloth.GetTetherReferenceLength())
867 Цикл — for (int32 AccessoryMeshIndex = 0; AccessoryMeshIndex < Cloth.GetNumSimAccessoryMeshes(); ++AccessoryMeshIndex)
869   Объявляет — FCollectionClothSimAccessoryMeshFacade AccessoryMesh = Cloth.GetSimAccessoryMesh(AccessoryMeshIndex);
872   Вызывает WeldByWeightedAverage(WeldingGroups, AccessoryMesh.GetSimAccessoryMeshPosition3D())
875   Вызывает WeldNormals(WeldingGroups, AccessoryMesh.GetSimAccessoryMeshNormal())
878   Вызывает WeldIndexAndFloatArrays<true, FClothCollection::MaxNumBoneInfluences>(WeldingGroups, AccessoryMesh.GetSimAccessoryMeshBoneIndices(), AccessoryMesh.GetSimAccessoryMeshBoneWeights(), [](const TPair<float, int32>& A, const TPair<float, int32>& B) { return A > B; })
884 Перебор — for (FIntVector3& Index3D : Cloth.GetSimIndices3D())
886   Записывает в Index3D[0] значение WeldingMappedValue(WeldingMap, Index3D[0])
887   Записывает в Index3D[1] значение WeldingMappedValue(WeldingMap, Index3D[1])
888   Записывает в Index3D[2] значение WeldingMappedValue(WeldingMap, Index3D[2])
892 Перебор — for (TArray<FIntVector3>& SimIndices3D : Cloth.GetRenderDeformerSimIndices3D())
894   Перебор — for (FIntVector3& Index3D : SimIndices3D)
896     Записывает в Index3D[0] значение WeldingMappedValue(WeldingMap, Index3D[0])
897     Записывает в Index3D[1] значение WeldingMappedValue(WeldingMap, Index3D[1])
898     Записывает в Index3D[2] значение WeldingMappedValue(WeldingMap, Index3D[2])
903 Объявляет — const TArray<FName> WeightMapNames = Cloth.GetWeightMapNames();
904 Перебор — for (const FName& WeightMapName : WeightMapNames)
906   Вызывает WeldByWeightedAverage(WeldingGroups, Cloth.GetWeightMap(WeightMapName))
910 Объявляет — TArray<int32> VerticesToRemove;
911 Цикл — for (TMap<int32, int32>::TConstIterator WeldingMapIter = WeldingMap.CreateConstIterator(); WeldingMapIter; ++WeldingMapIter)
913   Если (WeldingMapIter.Key() != WeldingMapIter.Value())
915     Вызывает VerticesToRemove.Add(WeldingMapIter.Key())
918 Вызывает VerticesToRemove.Sort()
919 Вызывает GetClothCollection()->RemoveElements(ClothCollectionGroup::SimVertices3D, VerticesToRemove)
921 Вызывает ValidateSeam()
```

<a id="sym-113951"></a>

## UE::Chaos::ClothAsset::FCollectionClothSeamFacade::Initialize::__anon306ac1560402

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSeamFacade.cpp, строка 861 · function

```
UE::Chaos::ClothAsset::FCollectionClothSeamFacade::Initialize::__anon306ac1560402(const TPair<float, int32>& A, const TPair<float, int32>& B)
```

Лямбда AST · строки 861–861

```
861 Захват лямбды — []
861 Возвращает A > B
```

<a id="sym-113952"></a>

## UE::Chaos::ClothAsset::FCollectionClothSeamFacade::Initialize::__anon306ac1560502

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSeamFacade.cpp, строка 879 · function

```
UE::Chaos::ClothAsset::FCollectionClothSeamFacade::Initialize::__anon306ac1560502(const TPair<float, int32>& A, const TPair<float, int32>& B)
```

Лямбда AST · строки 879–879

```
879 Захват лямбды — []
879 Возвращает A > B
```

<a id="sym-113953"></a>

## UE::Chaos::ClothAsset::FCollectionClothSeamFacade::Initialize

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSeamFacade.cpp, строка 924 · function

```
void UE::Chaos::ClothAsset::FCollectionClothSeamFacade::Initialize(const FCollectionClothSeamConstFacade & Other,const int32 SimVertex2DOffset,const int32 SimVertex3DOffset)
```

AST · строки 924–929

```
926 Вызывает SetNumSeamStitches(Other.GetNumSeamStitches())
927 Вызывает FClothCollection::CopyArrayViewDataAndApplyOffset(GetSeamStitch2DEndIndices(), Other.GetSeamStitch2DEndIndices(), FIntVector2(SimVertex2DOffset))
928 Вызывает FClothCollection::CopyArrayViewDataAndApplyOffset(GetSeamStitch3DIndex(), Other.GetSeamStitch3DIndex(), SimVertex3DOffset)
```

<a id="sym-113954"></a>

## UE::Chaos::ClothAsset::FCollectionClothSeamFacade::CleanupAndCompact

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSeamFacade.cpp, строка 931 · function

```
void UE::Chaos::ClothAsset::FCollectionClothSeamFacade::CleanupAndCompact()
```

AST · строки 931–1068

```
933 Объявляет — FCollectionClothFacade Cloth(GetClothCollection());
934 Объявляет — TArrayView<FIntVector2> AllEnds = GetClothCollection()->GetElements(GetClothCollection()->GetSeamStitch2DEndIndices());
935 Объявляет — TArrayView<int32> Index3D = GetSeamStitch3DIndex();
936 Объявляет — TConstArrayView<TArray<int32>> SimVertex2DLookup = Cloth.GetSimVertex2DLookup();
937 Объявляет — TConstArrayView<int32> Lookup3D = Cloth.GetSimVertex3DLookup();
938 Объявляет — TArrayView<TArray<int32>> SeamStitchLookup = Cloth.GetSeamStitchLookupPrivate();
940 Объявляет — const int32 StitchOffset = GetSeamStitchesOffset();
941 Объявляет — TArray<int32> StitchesToRemoveGlobal;
942 Операция — struct FNewStitches { int32 Vertex3D; TArray<FIntVector2> StitchEnds; FNewStitches(int32 InVertex3D, TArray<FIntVector2>&& InStitchEnds) : Vertex3D(InVertex3D), StitchEnds(MoveTemp(InStitchEnds)) {} }
950 Объявляет — TArray<FNewStitches> NewStitchesToAdd;
951 Цикл — for (int32 StitchIndex = 0; StitchIndex < GetNumSeamStitches(); ++StitchIndex)
953   Если (Index3D[StitchIndex] == INDEX_NONE)
956     Вызывает StitchesToRemoveGlobal.Add(StitchIndex + StitchOffset)
957     Переходит к следующей итерации — continue;
960   Объявляет — FIntVector2& StitchEnds = AllEnds[StitchIndex + StitchOffset];
961   Если (StitchEnds[0] == INDEX_NONE || StitchEnds[1] == INDEX_NONE)
964     Объявляет — bool bFoundOtherInvalidStitches = false;
965     Объявляет — TArray<TSet<int32>> Vertex2DGroups = Private::BuildStitchGroupsForVertex3D(SeamStitchLookup[Index3D[StitchIndex]], SimVertex2DLookup[Index3D[StitchIndex]], AllEnds, StitchIndex + StitchOffset, bFoundOtherInvalidStitches);
967     Если (Vertex2DGroups.Num() < 2)
970       Вызывает StitchesToRemoveGlobal.Add(StitchIndex + StitchOffset)
971       Переходит к следующей итерации — continue;
974     Если (StitchEnds[1] != INDEX_NONE)
977       Записывает в StitchEnds[0] значение StitchEnds[1]
978       Записывает в StitchEnds[1] значение INDEX_NONE
981     Объявляет — int32 GroupIndex0 = INDEX_NONE;
982     Если (StitchEnds[0] != INDEX_NONE)
985       Цикл — for (int32 GroupIndex = 0; GroupIndex < Vertex2DGroups.Num(); ++GroupIndex)
987         Если (Vertex2DGroups[GroupIndex].Contains(StitchEnds[0]))
989           Записывает в GroupIndex0 значение GroupIndex
990           Выходит из ближайшего цикла или switch — break;
994     Иначе
996       Записывает в GroupIndex0 значение 0
997       Записывает в StitchEnds[0] значение *Vertex2DGroups[GroupIndex0].CreateConstIterator()
999     Вызывает check(GroupIndex0 != INDEX_NONE)
1000     Объявляет — const int32 GroupIndex1 = GroupIndex0 == 0 ? 1 : 0;
1001     Записывает в StitchEnds[1] значение *Vertex2DGroups[GroupIndex1].CreateConstIterator()
1003     Если (Vertex2DGroups.Num() > 2 && !bFoundOtherInvalidStitches)
1005       Вызывает Vertex2DGroups[GroupIndex0].Append(Vertex2DGroups[GroupIndex1])
1006       Вызывает Vertex2DGroups.RemoveAtSwap(GroupIndex1)
1009       Вызывает NewStitchesToAdd.Emplace(Index3D[StitchIndex], Private::GenerateRemainderStitchesAfterCleanup(Vertex2DGroups))
1015 Объявляет — int32 NumStitchesToAdd = 0;
1016 Перебор — for (const FNewStitches& NewStitches : NewStitchesToAdd)
1018   Обновляет NumStitchesToAdd операцией += с NewStitches.StitchEnds.Num()
1022 Объявляет — const int32 OrigNumStitches = GetNumSeamStitches();
1023 Если (NumStitchesToAdd > StitchesToRemoveGlobal.Num())
1025   Вызывает SetNumSeamStitches(OrigNumStitches + NumStitchesToAdd - StitchesToRemoveGlobal.Num())
1027   Записывает в AllEnds значение GetClothCollection()->GetElements(GetClothCollection()->GetSeamStitch2DEndIndices())
1028   Записывает в Index3D значение GetSeamStitch3DIndex()
1031 Объявляет — int32 NewStitchIndex = OrigNumStitches;
1032 Перебор — for (const FNewStitches& NewStitches : NewStitchesToAdd)
1034   Перебор — for (const FIntVector2& StitchEnds : NewStitches.StitchEnds)
1036     Если (StitchesToRemoveGlobal.Num() > 0)
1038       Объявляет — const int32 RecycledStitchIndex = StitchesToRemoveGlobal.Pop() - StitchOffset;
1039       Если (Index3D[RecycledStitchIndex] != INDEX_NONE)
1042         Вызывает SeamStitchLookup[Index3D[RecycledStitchIndex]].Remove(RecycledStitchIndex)
1044       Записывает в Index3D[RecycledStitchIndex] значение NewStitches.Vertex3D
1045       Записывает в AllEnds[RecycledStitchIndex + StitchOffset] значение StitchEnds
1046       Вызывает SeamStitchLookup[NewStitches.Vertex3D].Add(RecycledStitchIndex + StitchOffset)
1048     Иначе
1050       Записывает в Index3D[NewStitchIndex] значение NewStitches.Vertex3D
1051       Записывает в AllEnds[NewStitchIndex + StitchOffset] значение StitchEnds
1052       Вызывает SeamStitchLookup[NewStitches.Vertex3D].Add(NewStitchIndex + StitchOffset)
1053       Операция — ++NewStitchIndex
1057 Вызывает check(NewStitchIndex == GetNumSeamStitches())
1059 Если (!StitchesToRemoveGlobal.IsEmpty())
1061   Вызывает GetClothCollection()->RemoveElements( ClothCollectionGroup::SeamStitches, StitchesToRemoveGlobal, GetClothCollection()->GetSeamStitchStart(), GetClothCollection()->GetSeamStitchEnd(), GetElementIndex())
```

<a id="sym-113955"></a>

## UE::Chaos::ClothAsset::FCollectionClothSeamFacade::CleanupAndCompact::FNewStitches::FNewStitches

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSeamFacade.cpp, строка 946 · function

```
UE::Chaos::ClothAsset::FCollectionClothSeamFacade::CleanupAndCompact::FNewStitches::FNewStitches(int32 InVertex3D,TArray<FIntVector2> && InStitchEnds)
```

AST · строки 946–948

```
947 Инициализирует — : Vertex3D(InVertex3D), StitchEnds(MoveTemp(InStitchEnds))
948 Пустое тело функции.
```

<a id="sym-113956"></a>

## UE::Chaos::ClothAsset::FCollectionClothSeamFacade::SetNumSeamStitches

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSeamFacade.cpp, строка 1070 · function

```
void UE::Chaos::ClothAsset::FCollectionClothSeamFacade::SetNumSeamStitches(int32 NumStitches)
```

AST · строки 1070–1078

```
1072 Вызывает GetClothCollection()->SetNumElements( NumStitches, ClothCollectionGroup::SeamStitches, GetClothCollection()->GetSeamStitchStart(), GetClothCollection()->GetSeamStitchEnd(), GetElementIndex())
```

<a id="sym-113957"></a>

## UE::Chaos::ClothAsset::FCollectionClothSeamFacade::GetSeamStitch2DEndIndices

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSeamFacade.cpp, строка 1080 · function

```
TArrayView<FIntVector2> UE::Chaos::ClothAsset::FCollectionClothSeamFacade::GetSeamStitch2DEndIndices()
```

AST · строки 1080–1087

```
1082 Возвращает GetClothCollection()->GetElements( GetClothCollection()->GetSeamStitch2DEndIndices(), GetClothCollection()->GetSeamStitchStart(), GetClothCollection()->GetSeamStitchEnd(), GetElementIndex())
```

<a id="sym-113958"></a>

## UE::Chaos::ClothAsset::FCollectionClothSeamFacade::GetSeamStitch3DIndex

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSeamFacade.cpp, строка 1089 · function

```
TArrayView<int32> UE::Chaos::ClothAsset::FCollectionClothSeamFacade::GetSeamStitch3DIndex()
```

AST · строки 1089–1096

```
1091 Возвращает GetClothCollection()->GetElements( GetClothCollection()->GetSeamStitch3DIndex(), GetClothCollection()->GetSeamStitchStart(), GetClothCollection()->GetSeamStitchEnd(), GetElementIndex())
```

<a id="sym-113959"></a>

## UE::Chaos::ClothAsset::FCollectionClothSeamFacade::FCollectionClothSeamFacade

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSeamFacade.cpp, строка 1098 · function

```
UE::Chaos::ClothAsset::FCollectionClothSeamFacade::FCollectionClothSeamFacade(const TSharedRef<FClothCollection> & ClothCollection,int32 InSeamIndex)
```

AST · строки 1098–1101

```
1099 Инициализирует — : FCollectionClothSeamConstFacade(ClothCollection, InSeamIndex)
1100 Пустое тело функции.
```

<a id="sym-113960"></a>

## UE::Chaos::ClothAsset::FCollectionClothSeamFacade::SetDefaults

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSeamFacade.cpp, строка 1103 · function

```
void UE::Chaos::ClothAsset::FCollectionClothSeamFacade::SetDefaults()
```

AST · строки 1103–1109

```
1105 Объявляет — const int32 ElementIndex = GetElementIndex();
1107 Записывает в (*GetClothCollection()->GetSeamStitchStart())[ElementIndex] значение INDEX_NONE
1108 Записывает в (*GetClothCollection()->GetSeamStitchEnd())[ElementIndex] значение INDEX_NONE
```

<a id="sym-113961"></a>

## UE::Chaos::ClothAsset::FCollectionClothSeamFacade::GetClothCollection

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSeamFacade.cpp, строка 1111 · function

```
TSharedRef<class FClothCollection> UE::Chaos::ClothAsset::FCollectionClothSeamFacade::GetClothCollection()
```

AST · строки 1111–1114

```
1113 Возвращает StaticCastSharedRef<class FClothCollection>(ConstCastSharedRef<class FConstClothCollection>(ClothCollection))
```

<a id="sym-113962"></a>

## UE::Chaos::ClothAsset::FCollectionClothSelectionConstFacade::FCollectionClothSelectionConstFacade

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSelectionFacade.cpp, строка 19 · function

```
UE::Chaos::ClothAsset::FCollectionClothSelectionConstFacade::FCollectionClothSelectionConstFacade(const TSharedRef<const FManagedArrayCollection> & InManagedArrayCollection)
```

AST · строки 19–22

```
19 Инициализирует — : ManagedArrayCollection(ConstCastSharedRef<FManagedArrayCollection>(InManagedArrayCollection))
21 Пустое тело функции.
```

<a id="sym-113963"></a>

## UE::Chaos::ClothAsset::FCollectionClothSelectionConstFacade::IsValid

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSelectionFacade.cpp, строка 24 · function

```
bool UE::Chaos::ClothAsset::FCollectionClothSelectionConstFacade::IsValid() const
```

AST · строки 24–28

```
26 Возвращает ManagedArrayCollection->HasGroup(Private::SelectionGroup) && ManagedArrayCollection->NumElements(Private::SelectionGroup) == 1
```

<a id="sym-113964"></a>

## UE::Chaos::ClothAsset::FCollectionClothSelectionConstFacade::GetNumSelections

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSelectionFacade.cpp, строка 30 · function

```
int32 UE::Chaos::ClothAsset::FCollectionClothSelectionConstFacade::GetNumSelections() const
```

Возвращает результат ManagedArrayCollection->NumAttributes с аргументами Private::SelectionGroup. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает ManagedArrayCollection->NumAttributes(Private::SelectionGroup)
```

<a id="sym-113965"></a>

## UE::Chaos::ClothAsset::FCollectionClothSelectionConstFacade::GetNames

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSelectionFacade.cpp, строка 35 · function

```
TArray<FName> UE::Chaos::ClothAsset::FCollectionClothSelectionConstFacade::GetNames() const
```

Возвращает результат ManagedArrayCollection->AttributeNames с аргументами Private::SelectionGroup. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает ManagedArrayCollection->AttributeNames(Private::SelectionGroup)
```

<a id="sym-113966"></a>

## UE::Chaos::ClothAsset::FCollectionClothSelectionConstFacade::HasSelection

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSelectionFacade.cpp, строка 40 · function

```
bool UE::Chaos::ClothAsset::FCollectionClothSelectionConstFacade::HasSelection(const FName & Name) const
```

AST · строки 40–43

```
42 Возвращает IsValid() && ManagedArrayCollection->HasAttribute(Name, Private::SelectionGroup)
```

<a id="sym-113967"></a>

## UE::Chaos::ClothAsset::FCollectionClothSelectionConstFacade::GetSelectionGroup

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSelectionFacade.cpp, строка 45 · function

```
FName UE::Chaos::ClothAsset::FCollectionClothSelectionConstFacade::GetSelectionGroup(const FName & Name) const
```

AST · строки 45–50

```
47 Вызывает check(IsValid())
48 Вызывает check(HasSelection(Name))
49 Возвращает ManagedArrayCollection->GetDependency(Name, Private::SelectionGroup)
```

<a id="sym-113968"></a>

## UE::Chaos::ClothAsset::FCollectionClothSelectionConstFacade::GetSelectionSet

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSelectionFacade.cpp, строка 52 · function

```
const TSet<int32> & UE::Chaos::ClothAsset::FCollectionClothSelectionConstFacade::GetSelectionSet(const FName & Name) const
```

Границы Ctags · строки 52–58

```
54 Вызывает check(IsValid())
55 Объявляет — const TManagedArray<TSet<int32>>* const Selection = ManagedArrayCollection->FindAttributeTyped<TSet<int32>>(Name, Private::SelectionGroup);
56 Вызывает check(Selection)
57 Возвращает *Selection->GetData()
```

<a id="sym-113969"></a>

## UE::Chaos::ClothAsset::FCollectionClothSelectionConstFacade::FindSelectionSet

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSelectionFacade.cpp, строка 60 · function

```
const TSet<int32> * UE::Chaos::ClothAsset::FCollectionClothSelectionConstFacade::FindSelectionSet(const FName & Name) const
```

AST · строки 60–65

```
62 Вызывает check(IsValid())
63 Объявляет — const TManagedArray<TSet<int32>>* const Selection = ManagedArrayCollection->FindAttributeTyped<TSet<int32>>(Name, Private::SelectionGroup);
64 Возвращает Selection ? Selection->GetData() : nullptr
```

<a id="sym-113970"></a>

## UE::Chaos::ClothAsset::FCollectionClothSelectionConstFacade::HasSelectionSecondarySet

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSelectionFacade.cpp, строка 67 · function

```
bool UE::Chaos::ClothAsset::FCollectionClothSelectionConstFacade::HasSelectionSecondarySet(const FName & Name) const
```

AST · строки 67–77

```
69 Если (!IsValid())
71   Возвращает false
73 Объявляет — const bool bPrimaryAttributeExists = ManagedArrayCollection->HasAttribute(Name, Private::SelectionGroup);
74 Объявляет — const bool bSecondaryAttributeExists = ManagedArrayCollection->HasAttribute(Name, Private::SelectionSecondaryGroup);
75 Вызывает checkf(bPrimaryAttributeExists || !bSecondaryAttributeExists, TEXT("FCollectionClothSelectionConstFacade: Secondary Selection found with no matching Primary attribute"))
76 Возвращает bPrimaryAttributeExists && bSecondaryAttributeExists
```

<a id="sym-113971"></a>

## UE::Chaos::ClothAsset::FCollectionClothSelectionConstFacade::GetSelectionSecondaryGroup

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSelectionFacade.cpp, строка 79 · function

```
FName UE::Chaos::ClothAsset::FCollectionClothSelectionConstFacade::GetSelectionSecondaryGroup(const FName & Name) const
```

AST с фрагментами · строки 79–86

```
81 Вызывает check(IsValid())
82 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS check(HasSelectionSecondarySet(Name));
84 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS return ManagedArrayCollection->GetDependency(Name, Private::SelectionSecondaryGroup);
```

<a id="sym-113972"></a>

## UE::Chaos::ClothAsset::FCollectionClothSelectionConstFacade::GetSelectionSecondarySet

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSelectionFacade.cpp, строка 88 · function

```
const TSet<int32> & UE::Chaos::ClothAsset::FCollectionClothSelectionConstFacade::GetSelectionSecondarySet(const FName & Name) const
```

Границы Ctags · строки 88–96

```
90 Вызывает check(IsValid())
91 Вызывает check(ManagedArrayCollection->HasAttribute(Name, Private::SelectionGroup))
93 Объявляет — const TManagedArray<TSet<int32>>* const Selection = ManagedArrayCollection->FindAttributeTyped<TSet<int32>>(Name, Private::SelectionSecondaryGroup);
94 Вызывает check(Selection)
95 Возвращает *Selection->GetData()
```

<a id="sym-113973"></a>

## UE::Chaos::ClothAsset::FCollectionClothSelectionConstFacade::FindSelectionSecondarySet

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSelectionFacade.cpp, строка 98 · function

```
const TSet<int32> * UE::Chaos::ClothAsset::FCollectionClothSelectionConstFacade::FindSelectionSecondarySet(const FName & Name) const
```

AST · строки 98–107

```
100 Вызывает check(IsValid())
101 Объявляет — const bool bPrimaryAttributeExists = ManagedArrayCollection->HasAttribute(Name, Private::SelectionGroup);
102 Объявляет — const TManagedArray<TSet<int32>>* const SecondarySelection = ManagedArrayCollection->FindAttributeTyped<TSet<int32>>(Name, Private::SelectionSecondaryGroup);
104 Вызывает checkf(bPrimaryAttributeExists || !SecondarySelection, TEXT("FCollectionClothSelectionConstFacade: Secondary Selection found with no matching Primary attribute"))
106 Возвращает SecondarySelection ? SecondarySelection->GetData() : nullptr
```

<a id="sym-113974"></a>

## UE::Chaos::ClothAsset::FCollectionClothSelectionFacade::FCollectionClothSelectionFacade

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSelectionFacade.cpp, строка 112 · function

```
UE::Chaos::ClothAsset::FCollectionClothSelectionFacade::FCollectionClothSelectionFacade(const TSharedRef<FManagedArrayCollection> & ManagedArrayCollection)
```

AST · строки 112–114

```
112 Инициализирует — : FCollectionClothSelectionConstFacade(ManagedArrayCollection)
114 Пустое тело функции.
```

<a id="sym-113975"></a>

## UE::Chaos::ClothAsset::FCollectionClothSelectionFacade::FCollectionClothSelectionFacade

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSelectionFacade.cpp, строка 117 · function

```
UE::Chaos::ClothAsset::FCollectionClothSelectionFacade::FCollectionClothSelectionFacade(const TSharedRef<const FManagedArrayCollection> & ManagedArrayCollection)
```

AST · строки 117–119

```
117 Инициализирует — : FCollectionClothSelectionConstFacade(ManagedArrayCollection)
119 Пустое тело функции.
```

<a id="sym-113976"></a>

## UE::Chaos::ClothAsset::FCollectionClothSelectionFacade::DefineSchema

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSelectionFacade.cpp, строка 121 · function

```
void UE::Chaos::ClothAsset::FCollectionClothSelectionFacade::DefineSchema()
```

AST · строки 121–142

```
123 Объявляет — auto InitSelectionGroup = [this](const FName& SelectionGroupName) { if (!ManagedArrayCollection->HasGroup(SelectionGroupName)) { ManagedArrayCollection->AddGroup(SelectionGroupName); } const int32 NumElements = ManagedArrayCollection->NumElements(SelectionGroupName); if (NumElements > 1) { ManagedArrayCollection->RemoveElements(SelectionGroupName, NumElements - 1, 1); } else if (NumElements == 0) { ManagedArrayCollection->AddElements(1, SelectionGroupName); } };
140 Вызывает InitSelectionGroup(Private::SelectionGroup)
141 Вызывает InitSelectionGroup(Private::SelectionSecondaryGroup)
```

<a id="sym-113977"></a>

## UE::Chaos::ClothAsset::FCollectionClothSelectionFacade::DefineSchema::__anonb0b8be760102

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSelectionFacade.cpp, строка 124 · function

```
UE::Chaos::ClothAsset::FCollectionClothSelectionFacade::DefineSchema::__anonb0b8be760102(const FName& SelectionGroupName)
```

Лямбда AST · строки 124–138

```
123 Захват лямбды — [this]
125 Если (!ManagedArrayCollection->HasGroup(SelectionGroupName))
127   Вызывает ManagedArrayCollection->AddGroup(SelectionGroupName)
129 Объявляет — const int32 NumElements = ManagedArrayCollection->NumElements(SelectionGroupName);
130 Если (NumElements > 1)
132   Вызывает ManagedArrayCollection->RemoveElements(SelectionGroupName, NumElements - 1, 1)
134 Иначе
134   Если (NumElements == 0)
136     Вызывает ManagedArrayCollection->AddElements(1, SelectionGroupName)
```

<a id="sym-113978"></a>

## UE::Chaos::ClothAsset::FCollectionClothSelectionFacade::AppendWithOffsets

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSelectionFacade.cpp, строка 144 · function

```
void UE::Chaos::ClothAsset::FCollectionClothSelectionFacade::AppendWithOffsets(const FCollectionClothSelectionConstFacade & Other,bool bOverwriteExistingIfMismatched,const TMap<FName,int32> & GroupOffsets)
```

AST · строки 144–194

```
146 Если (Other.IsValid())
148   Объявляет — const int32 NumInSelections = Other.GetNumSelections();
149   Объявляет — const TArray<FName> InSelectionNames = Other.GetNames();
150   Цикл — for (int32 InSelectionIndex = 0; InSelectionIndex < NumInSelections; ++InSelectionIndex)
152     Объявляет — const FName& SelectionName = InSelectionNames[InSelectionIndex];
153     Объявляет — const FName OtherGroupName = Other.GetSelectionGroup(SelectionName);
154     Объявляет — const TSet<int32>& OtherSet = Other.GetSelectionSet(SelectionName);
155     Объявляет — TSet<int32> OffsetSetIfNeeded;
156     Объявляет — const TSet<int32>* OtherSetWithOffset = &OtherSet;
157     Если (const int32* const Offset = GroupOffsets.Find(OtherGroupName))
159       Если (*Offset != 0)
161         Вызывает OffsetSetIfNeeded.Reserve(OtherSet.Num())
162         Перебор — for (const int32 OrigIndex : OtherSet)
164           Вызывает OffsetSetIfNeeded.Emplace(OrigIndex + *Offset)
166         Записывает в OtherSetWithOffset значение &OffsetSetIfNeeded
170     Вызывает check(OtherSetWithOffset)
171     Если (HasSelection(SelectionName))
173       Если (GetSelectionGroup(SelectionName) == OtherGroupName)
175         Объявляет — TSet<int32>& UnionedSet = GetSelectionSet(SelectionName);
177         Вызывает UnionedSet.Append(*OtherSetWithOffset)
178         Переходит к следующей итерации — continue;
180       Если (!bOverwriteExistingIfMismatched)
182         Переходит к следующей итерации — continue;
186     Если (!IsValid())
188       Вызывает DefineSchema()
191     Записывает в FindOrAddSelectionSet(SelectionName, OtherGroupName) значение *OtherSetWithOffset
```

<a id="sym-113979"></a>

## UE::Chaos::ClothAsset::FCollectionClothSelectionFacade::GetSelectionSet

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSelectionFacade.cpp, строка 196 · function

```
TSet<int32> & UE::Chaos::ClothAsset::FCollectionClothSelectionFacade::GetSelectionSet(const FName & Name)
```

Границы Ctags · строки 196–202

```
198 Вызывает check(IsValid())
199 Объявляет — TManagedArray<TSet<int32>>* const Selection = ManagedArrayCollection->FindAttributeTyped<TSet<int32>>(Name, Private::SelectionGroup);
200 Вызывает check(Selection)
201 Возвращает *Selection->GetData()
```

<a id="sym-113980"></a>

## UE::Chaos::ClothAsset::FCollectionClothSelectionFacade::FindSelectionSet

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSelectionFacade.cpp, строка 204 · function

```
TSet<int32> * UE::Chaos::ClothAsset::FCollectionClothSelectionFacade::FindSelectionSet(const FName & Name)
```

AST · строки 204–209

```
206 Вызывает check(IsValid())
207 Объявляет — TManagedArray<TSet<int32>>* const Selection = ManagedArrayCollection->FindAttributeTyped<TSet<int32>>(Name, Private::SelectionGroup);
208 Возвращает Selection ? Selection->GetData() : nullptr
```

<a id="sym-113981"></a>

## UE::Chaos::ClothAsset::FCollectionClothSelectionFacade::RemoveSelectionSet

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSelectionFacade.cpp, строка 211 · function

```
void UE::Chaos::ClothAsset::FCollectionClothSelectionFacade::RemoveSelectionSet(const FName & Name)
```

AST · строки 211–215

```
213 Вызывает check(IsValid())
214 Вызывает ManagedArrayCollection->RemoveAttribute(Name, Private::SelectionGroup)
```

<a id="sym-113982"></a>

## UE::Chaos::ClothAsset::FCollectionClothSelectionFacade::GetSelectionSecondarySet

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSelectionFacade.cpp, строка 218 · function

```
TSet<int32> & UE::Chaos::ClothAsset::FCollectionClothSelectionFacade::GetSelectionSecondarySet(const FName & Name)
```

Границы Ctags · строки 218–226

```
220 Вызывает check(IsValid())
221 Вызывает check(ManagedArrayCollection->FindAttributeTyped<TSet<int32>>(Name, Private::SelectionGroup) != nullptr)
223 Объявляет — TManagedArray<TSet<int32>>* const Selection = ManagedArrayCollection->FindAttributeTyped<TSet<int32>>(Name, Private::SelectionSecondaryGroup);
224 Вызывает check(Selection)
225 Возвращает *Selection->GetData()
```

<a id="sym-113983"></a>

## UE::Chaos::ClothAsset::FCollectionClothSelectionFacade::FindSelectionSecondarySet

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSelectionFacade.cpp, строка 228 · function

```
TSet<int32> * UE::Chaos::ClothAsset::FCollectionClothSelectionFacade::FindSelectionSecondarySet(const FName & Name)
```

AST · строки 228–238

```
230 Вызывает check(IsValid())
231 Объявляет — const bool bPrimaryAttributeExists = ManagedArrayCollection->HasAttribute(Name, Private::SelectionGroup);
233 Объявляет — TManagedArray<TSet<int32>>* const SecondarySelection = ManagedArrayCollection->FindAttributeTyped<TSet<int32>>(Name, Private::SelectionSecondaryGroup);
235 Вызывает checkf(bPrimaryAttributeExists || !SecondarySelection, TEXT("FCollectionClothSelectionFacade: Secondary Selection found with no Primary attribute"))
237 Возвращает SecondarySelection ? SecondarySelection->GetData() : nullptr
```

<a id="sym-113984"></a>

## UE::Chaos::ClothAsset::FCollectionClothSelectionFacade::RemoveSelectionSecondarySet

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSelectionFacade.cpp, строка 240 · function

```
void UE::Chaos::ClothAsset::FCollectionClothSelectionFacade::RemoveSelectionSecondarySet(const FName & Name)
```

AST · строки 240–244

```
242 Вызывает check(IsValid())
243 Вызывает ManagedArrayCollection->RemoveAttribute(Name, Private::SelectionSecondaryGroup)
```

<a id="sym-113985"></a>

## UE::Chaos::ClothAsset::FCollectionClothSelectionFacade::FindOrAddSelectionSetInternal

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSelectionFacade.cpp, строка 247 · function

```
TSet<int32> & UE::Chaos::ClothAsset::FCollectionClothSelectionFacade::FindOrAddSelectionSetInternal(const FName & Name,const FName & GroupName,const FName & SelectionGroupName)
```

Границы Ctags · строки 247–276

```
249 Вызывает check(IsValid())
250 Вызывает ensure(GroupName != NAME_None && Name != NAME_None)
251 Объявляет — constexpr bool bAllowCircularDependency = false;
253 Объявляет — TManagedArray<TSet<int32>>* Selection = ManagedArrayCollection->FindAttributeTyped<TSet<int32>>(Name, SelectionGroupName);
254 Если (Selection)
256   Вызывает check(Selection->Num() == 1)
259   Если (ManagedArrayCollection->GetDependency(Name, SelectionGroupName) != GroupName)
261     Вызывает ManagedArrayCollection->SetDependency(Name, SelectionGroupName, GroupName, bAllowCircularDependency)
262     Вызывает (*Selection)[0].Reset()
265 Иначе
268   Объявляет — constexpr bool bSaved = true;
269   Объявляет — const FManagedArrayCollection::FConstructionParameters GroupDependency(GroupName, bSaved, bAllowCircularDependency);
270   Записывает в Selection значение &ManagedArrayCollection->AddAttribute<TSet<int32>>(Name, SelectionGroupName, GroupDependency)
272   Вызывает check(Selection->Num() == 1)
275 Возвращает (*Selection)[0]
```

<a id="sym-113986"></a>

## UE::Chaos::ClothAsset::FCollectionClothSelectionFacade::FindOrAddSelectionSet

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSelectionFacade.cpp, строка 279 · function

```
TSet<int32> & UE::Chaos::ClothAsset::FCollectionClothSelectionFacade::FindOrAddSelectionSet(const FName & Name,const FName & GroupName)
```

Возвращает результат FindOrAddSelectionSetInternal с аргументами Name, GroupName, Private::SelectionGroup. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 279–282

```
281 Возвращает FindOrAddSelectionSetInternal(Name, GroupName, Private::SelectionGroup)
```

<a id="sym-113987"></a>

## UE::Chaos::ClothAsset::FCollectionClothSelectionFacade::FindOrAddSelectionSecondarySet

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSelectionFacade.cpp, строка 284 · function

```
TSet<int32> & UE::Chaos::ClothAsset::FCollectionClothSelectionFacade::FindOrAddSelectionSecondarySet(const FName & Name,const FName & GroupName)
```

Границы Ctags · строки 284–288

```
286 Вызывает checkf(HasSelection(Name), TEXT("FCollectionClothSelectionFacade: Can't add a Secondary Selection with no matching Primary attribute"))
287 Возвращает FindOrAddSelectionSetInternal(Name, GroupName, Private::SelectionSecondaryGroup)
```

<a id="sym-113988"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimAccessoryMeshConstFacade::GetSimAccessoryMeshName

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSimAccessoryMeshFacade.cpp, строка 9 · function

```
FName UE::Chaos::ClothAsset::FCollectionClothSimAccessoryMeshConstFacade::GetSimAccessoryMeshName() const
```

AST · строки 9–13

```
11 Возвращает ClothCollection->GetSimAccessoryMeshName() && ClothCollection->GetNumElements(ClothCollectionGroup::SimAccessoryMeshes) > GetElementIndex() ? (*ClothCollection->GetSimAccessoryMeshName())[GetElementIndex()] : NAME_None
```

<a id="sym-113989"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimAccessoryMeshConstFacade::GetSimAccessoryMeshPosition3DAttribute

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSimAccessoryMeshFacade.cpp, строка 15 · function

```
FName UE::Chaos::ClothAsset::FCollectionClothSimAccessoryMeshConstFacade::GetSimAccessoryMeshPosition3DAttribute() const
```

AST · строки 15–19

```
17 Возвращает ClothCollection->GetSimAccessoryMeshPosition3DAttribute() && ClothCollection->GetNumElements(ClothCollectionGroup::SimAccessoryMeshes) > GetElementIndex() ? (*ClothCollection->GetSimAccessoryMeshPosition3DAttribute())[GetElementIndex()] : NAME_None
```

<a id="sym-113990"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimAccessoryMeshConstFacade::GetSimAccessoryMeshNormalAttribute

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSimAccessoryMeshFacade.cpp, строка 21 · function

```
FName UE::Chaos::ClothAsset::FCollectionClothSimAccessoryMeshConstFacade::GetSimAccessoryMeshNormalAttribute() const
```

AST · строки 21–25

```
23 Возвращает ClothCollection->GetSimAccessoryMeshNormalAttribute() && ClothCollection->GetNumElements(ClothCollectionGroup::SimAccessoryMeshes) > GetElementIndex() ? (*ClothCollection->GetSimAccessoryMeshNormalAttribute())[GetElementIndex()] : NAME_None
```

<a id="sym-113991"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimAccessoryMeshConstFacade::GetSimAccessoryMeshBoneIndicesAttribute

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSimAccessoryMeshFacade.cpp, строка 27 · function

```
FName UE::Chaos::ClothAsset::FCollectionClothSimAccessoryMeshConstFacade::GetSimAccessoryMeshBoneIndicesAttribute() const
```

AST · строки 27–31

```
29 Возвращает ClothCollection->GetSimAccessoryMeshBoneIndicesAttribute() && ClothCollection->GetNumElements(ClothCollectionGroup::SimAccessoryMeshes) > GetElementIndex() ? (*ClothCollection->GetSimAccessoryMeshBoneIndicesAttribute())[GetElementIndex()] : NAME_None
```

<a id="sym-113992"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimAccessoryMeshConstFacade::GetSimAccessoryMeshBoneWeightsAttribute

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSimAccessoryMeshFacade.cpp, строка 33 · function

```
FName UE::Chaos::ClothAsset::FCollectionClothSimAccessoryMeshConstFacade::GetSimAccessoryMeshBoneWeightsAttribute() const
```

AST · строки 33–37

```
35 Возвращает ClothCollection->GetSimAccessoryMeshBoneWeightsAttribute() && ClothCollection->GetNumElements(ClothCollectionGroup::SimAccessoryMeshes) > GetElementIndex() ? (*ClothCollection->GetSimAccessoryMeshBoneWeightsAttribute())[GetElementIndex()] : NAME_None
```

<a id="sym-113993"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimAccessoryMeshConstFacade::GetSimAccessoryMeshPosition3D

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSimAccessoryMeshFacade.cpp, строка 39 · function

```
TConstArrayView<FVector3f> UE::Chaos::ClothAsset::FCollectionClothSimAccessoryMeshConstFacade::GetSimAccessoryMeshPosition3D() const
```

AST · строки 39–42

```
41 Возвращает ClothCollection->GetElements(ClothCollection->GetSimAccessoryMeshPosition3D(GetSimAccessoryMeshPosition3DAttribute()))
```

<a id="sym-113994"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimAccessoryMeshConstFacade::GetSimAccessoryMeshNormal

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSimAccessoryMeshFacade.cpp, строка 44 · function

```
TConstArrayView<FVector3f> UE::Chaos::ClothAsset::FCollectionClothSimAccessoryMeshConstFacade::GetSimAccessoryMeshNormal() const
```

AST · строки 44–47

```
46 Возвращает ClothCollection->GetElements(ClothCollection->GetSimAccessoryMeshNormal(GetSimAccessoryMeshNormalAttribute()))
```

<a id="sym-113995"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimAccessoryMeshConstFacade::GetSimAccessoryMeshBoneIndices

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSimAccessoryMeshFacade.cpp, строка 49 · function

```
TConstArrayView<TArray<int32>> UE::Chaos::ClothAsset::FCollectionClothSimAccessoryMeshConstFacade::GetSimAccessoryMeshBoneIndices() const
```

AST · строки 49–52

```
51 Возвращает ClothCollection->GetElements(ClothCollection->GetSimAccessoryMeshBoneIndices(GetSimAccessoryMeshBoneIndicesAttribute()))
```

<a id="sym-113996"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimAccessoryMeshConstFacade::GetSimAccessoryMeshBoneWeights

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSimAccessoryMeshFacade.cpp, строка 54 · function

```
TConstArrayView<TArray<float>> UE::Chaos::ClothAsset::FCollectionClothSimAccessoryMeshConstFacade::GetSimAccessoryMeshBoneWeights() const
```

AST · строки 54–57

```
56 Возвращает ClothCollection->GetElements(ClothCollection->GetSimAccessoryMeshBoneWeights(GetSimAccessoryMeshBoneWeightsAttribute()))
```

<a id="sym-113997"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimAccessoryMeshConstFacade::FCollectionClothSimAccessoryMeshConstFacade

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSimAccessoryMeshFacade.cpp, строка 59 · function

```
UE::Chaos::ClothAsset::FCollectionClothSimAccessoryMeshConstFacade::FCollectionClothSimAccessoryMeshConstFacade(const TSharedRef<const FConstClothCollection> & ClothCollection,int32 InMeshIndex)
```

AST · строки 59–65

```
60 Инициализирует — : ClothCollection(ClothCollection) , MeshIndex(InMeshIndex)
63 Вызывает check(ClothCollection->IsValid(EClothCollectionExtendedSchemas::CookedOnly) || ClothCollection->IsValid(EClothCollectionExtendedSchemas::SimAccessoryMeshes))
64 Вызывает check(MeshIndex >= 0 && MeshIndex < ClothCollection->GetNumElements(ClothCollectionGroup::SimAccessoryMeshes))
```

<a id="sym-113998"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimAccessoryMeshFacade::Reset

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSimAccessoryMeshFacade.cpp, строка 67 · function

```
void UE::Chaos::ClothAsset::FCollectionClothSimAccessoryMeshFacade::Reset()
```

AST · строки 67–71

```
69 Вызывает SetSimAccessoryMeshName(NAME_None)
70 Вызывает ClearDynamicAttributes()
```

<a id="sym-113999"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimAccessoryMeshFacade::Initialize

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSimAccessoryMeshFacade.cpp, строка 73 · function

```
void UE::Chaos::ClothAsset::FCollectionClothSimAccessoryMeshFacade::Initialize(const FCollectionClothSimAccessoryMeshConstFacade & Other)
```

AST · строки 73–85

```
75 Вызывает GenerateDynamicAttributesIfNecessary()
78 Вызывает SetSimAccessoryMeshName(Other.GetSimAccessoryMeshName())
81 Вызывает FClothCollection::CopyArrayViewData(GetSimAccessoryMeshPosition3D(), Other.GetSimAccessoryMeshPosition3D())
82 Вызывает FClothCollection::CopyArrayViewData(GetSimAccessoryMeshNormal(), Other.GetSimAccessoryMeshNormal())
83 Вызывает FClothCollection::CopyArrayViewData(GetSimAccessoryMeshBoneIndices(), Other.GetSimAccessoryMeshBoneIndices())
84 Вызывает FClothCollection::CopyArrayViewData(GetSimAccessoryMeshBoneWeights(), Other.GetSimAccessoryMeshBoneWeights())
```

<a id="sym-114000"></a>

## UE::Chaos::ClothAsset::FCollectionClothSimAccessoryMeshFacade::Initialize

Plugins/ChaosClothAsset/Source/ChaosClothAsset/Private/ChaosClothAsset/CollectionClothSimAccessoryMeshFacade.cpp, строка 87 · function

```
void UE::Chaos::ClothAsset::FCollectionClothSimAccessoryMeshFacade::Initialize(const FName & Name,const TConstArrayView<FVector3f> & Positions,const TConstArrayView<FVector3f> & Normals,const TConstArrayView<TArray<int32>> & BoneIndices,const TConstArrayView<TArray<float>> & BoneWeights)
```

AST · строки 87–105

```
89 Объявляет — const int32 NumExpectedVertices = ClothCollection->GetNumElements(ClothCollectionGroup::SimVertices3D);
90 Вызывает check(Positions.Num() == NumExpectedVertices)
91 Вызывает check(Normals.Num() == NumExpectedVertices)
92 Вызывает check(BoneIndices.Num() == NumExpectedVertices)
93 Вызывает check(BoneWeights.Num() == NumExpectedVertices)
95 Вызывает GenerateDynamicAttributesIfNecessary()
98 Вызывает SetSimAccessoryMeshName(Name)
101 Вызывает FClothCollection::CopyArrayViewData(GetSimAccessoryMeshPosition3D(), Positions)
102 Вызывает FClothCollection::CopyArrayViewData(GetSimAccessoryMeshNormal(), Normals)
103 Вызывает FClothCollection::CopyArrayViewData(GetSimAccessoryMeshBoneIndices(), BoneIndices)
104 Вызывает FClothCollection::CopyArrayViewData(GetSimAccessoryMeshBoneWeights(), BoneWeights)
```

