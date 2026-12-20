# Записи 1409001–1410000

[По модулям](README.md) · [Предыдущий том](symbols-1409.md) · [Следующий том](symbols-1411.md)

<a id="sym-1409001"></a>

## Chaos::FSpatialAccelerationCacheHandle::HasBoundingBox

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 229 · function

```
bool Chaos::FSpatialAccelerationCacheHandle::HasBoundingBox() const
```

Возвращает результат Cache->HasBounds с аргументами EntryIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 229–232

```
231 Возвращает Cache->HasBounds(EntryIdx)
```

<a id="sym-1409002"></a>

## Chaos::FSpatialAccelerationCacheHandle::BoundingBox

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 234 · function

```
const FAABB3 & Chaos::FSpatialAccelerationCacheHandle::BoundingBox() const
```

Возвращает результат Cache->Bounds с аргументами EntryIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 234–237

```
236 Возвращает Cache->Bounds(EntryIdx)
```

<a id="sym-1409003"></a>

## Chaos::FSpatialAccelerationCacheHandle::LightWeightDisabled

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 239 · function

```
bool Chaos::FSpatialAccelerationCacheHandle::LightWeightDisabled() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 239–239

```
239 Возвращает false
```

<a id="sym-1409004"></a>

## Chaos::ISpatialAccelerationCollectionFactory::CreateEmptyCollection

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 257 · prototype

```
TUniquePtr<ISpatialAccelerationCollection<FAccelerationStructureHandle,FReal,3>> Chaos::ISpatialAccelerationCollectionFactory::CreateEmptyCollection()
```

Явное объявление · строки 257–257

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1409005"></a>

## Chaos::ISpatialAccelerationCollectionFactory::IsBucketTimeSliced

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 260 · prototype

```
bool Chaos::ISpatialAccelerationCollectionFactory::IsBucketTimeSliced(uint16 BucketIdx) const
```

Явное объявление · строки 260–260

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1409006"></a>

## Chaos::ISpatialAccelerationCollectionFactory::CreateAccelerationPerBucket_Threaded

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 263 · prototype

```
TUniquePtr<ISpatialAcceleration<FAccelerationStructureHandle,FReal,3>> Chaos::ISpatialAccelerationCollectionFactory::CreateAccelerationPerBucket_Threaded(const TConstParticleView<FSpatialAccelerationCache> & Particles,uint16 BucketIdx,bool ForceFullBuild,bool bDynamicTree,bool bBuildOverlapCache)
```

Явное объявление · строки 263–263

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1409007"></a>

## Chaos::ISpatialAccelerationCollectionFactory::GetActiveBucketsMask

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 266 · prototype

```
uint8 Chaos::ISpatialAccelerationCollectionFactory::GetActiveBucketsMask() const
```

Явное объявление · строки 266–266

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1409008"></a>

## Chaos::ISpatialAccelerationCollectionFactory::Serialize

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 269 · prototype

```
void Chaos::ISpatialAccelerationCollectionFactory::Serialize(TUniquePtr<ISpatialAccelerationCollection<FAccelerationStructureHandle,FReal,3>> & Ptr,FChaosArchive & Ar)
```

Явное объявление · строки 269–269

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1409009"></a>

## Chaos::ISpatialAccelerationCollectionFactory::~ISpatialAccelerationCollectionFactory

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 271 · prototype

```
Chaos::ISpatialAccelerationCollectionFactory::~ISpatialAccelerationCollectionFactory()
```

Явное объявление · строки 271–271

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1409010"></a>

## Chaos::FPBDRigidsEvolutionBase::FPBDRigidsEvolutionBase

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 286 · prototype

```
Chaos::FPBDRigidsEvolutionBase::FPBDRigidsEvolutionBase(FPBDRigidsSOAs & InParticles,THandleArray<FChaosPhysicsMaterial> & InSolverPhysicsMaterials,bool InIsSingleThreaded=false)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397934)

<a id="sym-1409011"></a>

## Chaos::FPBDRigidsEvolutionBase::~FPBDRigidsEvolutionBase

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 287 · prototype

```
Chaos::FPBDRigidsEvolutionBase::~FPBDRigidsEvolutionBase()
```

[Разбор связанной реализации](symbols-1398.md#sym-1397935)

<a id="sym-1409012"></a>

## Chaos::FPBDRigidsEvolutionBase::CreateStaticParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 289 · function

```
TArray<FGeometryParticleHandle * > Chaos::FPBDRigidsEvolutionBase::CreateStaticParticles(int32 NumParticles,const FUniqueIdx * ExistingIndices=nullptr,const FGeometryParticleParameters & Params=FGeometryParticleParameters ())
```

AST · строки 289–297

```
291 Объявляет — auto NewParticles = Particles.CreateStaticParticles(NumParticles, ExistingIndices, Params);
292 Перебор — for (auto& Particle : NewParticles)
294   Вызывает DirtyParticle(*Particle)
296 Возвращает NewParticles
```

<a id="sym-1409013"></a>

## Chaos::FPBDRigidsEvolutionBase::CreateKinematicParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 299 · function

```
TArray<FKinematicGeometryParticleHandle * > Chaos::FPBDRigidsEvolutionBase::CreateKinematicParticles(int32 NumParticles,const FUniqueIdx * ExistingIndices=nullptr,const FKinematicGeometryParticleParameters & Params=FKinematicGeometryParticleParameters ())
```

AST · строки 299–307

```
301 Объявляет — auto NewParticles = Particles.CreateKinematicParticles(NumParticles, ExistingIndices, Params);
302 Перебор — for (auto& Particle : NewParticles)
304   Вызывает DirtyParticle(*Particle)
306 Возвращает NewParticles
```

<a id="sym-1409014"></a>

## Chaos::FPBDRigidsEvolutionBase::CreateDynamicParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 309 · function

```
TArray<FPBDRigidParticleHandle * > Chaos::FPBDRigidsEvolutionBase::CreateDynamicParticles(int32 NumParticles,const FUniqueIdx * ExistingIndices=nullptr,const FPBDRigidParticleParameters & Params=FPBDRigidParticleParameters ())
```

AST · строки 309–317

```
311 Объявляет — auto NewParticles = Particles.CreateDynamicParticles(NumParticles, ExistingIndices, Params);
312 Перебор — for (auto& Particle : NewParticles)
314   Вызывает DirtyParticle(*Particle)
316 Возвращает NewParticles
```

<a id="sym-1409015"></a>

## Chaos::FPBDRigidsEvolutionBase::CreateClusteredParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 319 · function

```
TArray<TPBDRigidClusteredParticleHandle<FReal,3> * > Chaos::FPBDRigidsEvolutionBase::CreateClusteredParticles(int32 NumParticles,const FUniqueIdx * ExistingIndices=nullptr,const FPBDRigidParticleParameters & Params=FPBDRigidParticleParameters ())
```

AST · строки 319–327

```
321 Объявляет — auto NewParticles = Particles.CreateClusteredParticles(NumParticles, ExistingIndices, Params);
322 Перебор — for (auto& Particle : NewParticles)
324   Вызывает DirtyParticle(*Particle)
326 Возвращает NewParticles
```

<a id="sym-1409016"></a>

## Chaos::FPBDRigidsEvolutionBase::CreateGeometryCollectionParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 329 · function

```
TArray<TPBDGeometryCollectionParticleHandle<FReal,3> * > Chaos::FPBDRigidsEvolutionBase::CreateGeometryCollectionParticles(int32 NumParticles,const FUniqueIdx * ExistingIndices=nullptr,const FPBDRigidParticleParameters & Params=FPBDRigidParticleParameters ())
```

AST · строки 329–337

```
331 Объявляет — auto NewParticles = Particles.CreateGeometryCollectionParticles(NumParticles, ExistingIndices, Params);
332 Перебор — for (auto& Particle : NewParticles)
334   Вызывает DirtyParticle(*Particle)
336 Возвращает NewParticles
```

<a id="sym-1409017"></a>

## Chaos::FPBDRigidsEvolutionBase::AddForceFunction

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 339 · function

```
void Chaos::FPBDRigidsEvolutionBase::AddForceFunction(FForceRule ForceFunction)
```

Передаёт управление ForceRules.Add с аргументами ForceFunction. Сам вызов записан как отдельная инструкция.

AST · строки 339–339

```
339 Вызывает ForceRules.Add(ForceFunction)
```

<a id="sym-1409018"></a>

## Chaos::FPBDRigidsEvolutionBase::AddImpulseFunction

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 340 · function

```
void Chaos::FPBDRigidsEvolutionBase::AddImpulseFunction(FForceRule ImpulseFunction)
```

Передаёт управление ImpulseRules.Add с аргументами ImpulseFunction. Сам вызов записан как отдельная инструкция.

AST · строки 340–340

```
340 Вызывает ImpulseRules.Add(ImpulseFunction)
```

<a id="sym-1409019"></a>

## Chaos::FPBDRigidsEvolutionBase::SetParticleUpdatePositionFunction

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 341 · function

```
void Chaos::FPBDRigidsEvolutionBase::SetParticleUpdatePositionFunction(FUpdatePositionRule ParticleUpdate)
```

Выполняет присваивание ParticleUpdatePosition из ParticleUpdate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 341–341

```
341 Записывает в ParticleUpdatePosition значение ParticleUpdate
```

<a id="sym-1409020"></a>

## Chaos::FPBDRigidsEvolutionBase::SetCaptureRewindDataFunction

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 342 · function

```
void Chaos::FPBDRigidsEvolutionBase::SetCaptureRewindDataFunction(FCaptureRewindRule Rule)
```

Выполняет присваивание CaptureRewindData из Rule. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 342–342

```
342 Записывает в CaptureRewindData значение Rule
```

<a id="sym-1409021"></a>

## Chaos::FPBDRigidsEvolutionBase::SetCaptureRewindKinematicTargetFunction

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 343 · function

```
void Chaos::FPBDRigidsEvolutionBase::SetCaptureRewindKinematicTargetFunction(FCaptureRewindKinematicTargetRule Rule)
```

Выполняет присваивание CaptureRewindKinematicTarget из Rule. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 343–343

```
343 Записывает в CaptureRewindKinematicTarget значение Rule
```

<a id="sym-1409022"></a>

## Chaos::FPBDRigidsEvolutionBase::GetParticleHandles

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 345 · function

```
TGeometryParticleHandles<FReal,3> & Chaos::FPBDRigidsEvolutionBase::GetParticleHandles()
```

Возвращает результат Particles.GetParticleHandles без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 345–345

```
345 Возвращает Particles.GetParticleHandles()
```

<a id="sym-1409023"></a>

## Chaos::FPBDRigidsEvolutionBase::GetParticleHandles

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 346 · function

```
const TGeometryParticleHandles<FReal,3> & Chaos::FPBDRigidsEvolutionBase::GetParticleHandles() const
```

Возвращает результат Particles.GetParticleHandles без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 346–346

```
346 Возвращает Particles.GetParticleHandles()
```

<a id="sym-1409024"></a>

## Chaos::FPBDRigidsEvolutionBase::GetParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 348 · function

```
FPBDRigidsSOAs & Chaos::FPBDRigidsEvolutionBase::GetParticles()
```

Границы Ctags · строки 348–348

```
348 Возвращает Particles
```

<a id="sym-1409025"></a>

## Chaos::FPBDRigidsEvolutionBase::GetParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 349 · function

```
const FPBDRigidsSOAs & Chaos::FPBDRigidsEvolutionBase::GetParticles() const
```

Границы Ctags · строки 349–349

```
349 Возвращает Particles
```

<a id="sym-1409026"></a>

## Chaos::FPBDRigidsEvolutionBase::ResetCollisions

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 353 · function

```
void Chaos::FPBDRigidsEvolutionBase::ResetCollisions()
```

Границы Ctags · строки 353–353

```
353 Пустое тело функции.
```

<a id="sym-1409027"></a>

## Chaos::FPBDRigidsEvolutionBase::AddConstraintContainer

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 359 · function

```
void Chaos::FPBDRigidsEvolutionBase::AddConstraintContainer(FPBDConstraintContainer & InContainer,const int32 Priority=0)
```

AST · строки 359–366

```
361 Объявляет — const int32 ContainerId = ConstraintContainers.Add(&InContainer);
362 Вызывает InContainer.SetContainerId(ContainerId)
364 Вызывает GetIslandManager().AddConstraintContainer(InContainer)
365 Вызывает IslandGroupManager.AddConstraintContainer(InContainer, Priority)
```

<a id="sym-1409028"></a>

## Chaos::FPBDRigidsEvolutionBase::SetNumPositionIterations

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 371 · function

```
void Chaos::FPBDRigidsEvolutionBase::SetNumPositionIterations(int32 InNumIterations)
```

Передаёт управление IslandGroupManager.SetNumPositionIterations с аргументами InNumIterations. Сам вызов записан как отдельная инструкция.

AST · строки 371–374

```
373 Вызывает IslandGroupManager.SetNumPositionIterations(InNumIterations)
```

<a id="sym-1409029"></a>

## Chaos::FPBDRigidsEvolutionBase::GetNumPositionIterations

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 379 · function

```
int32 Chaos::FPBDRigidsEvolutionBase::GetNumPositionIterations() const
```

AST · строки 379–382

```
381 Возвращает IslandGroupManager.GetIterationSettings().GetNumPositionIterations()
```

<a id="sym-1409030"></a>

## Chaos::FPBDRigidsEvolutionBase::SetNumVelocityIterations

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 387 · function

```
void Chaos::FPBDRigidsEvolutionBase::SetNumVelocityIterations(int32 InNumIterations)
```

Передаёт управление IslandGroupManager.SetNumVelocityIterations с аргументами InNumIterations. Сам вызов записан как отдельная инструкция.

AST · строки 387–390

```
389 Вызывает IslandGroupManager.SetNumVelocityIterations(InNumIterations)
```

<a id="sym-1409031"></a>

## Chaos::FPBDRigidsEvolutionBase::GetNumVelocityIterations

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 395 · function

```
int32 Chaos::FPBDRigidsEvolutionBase::GetNumVelocityIterations() const
```

AST · строки 395–398

```
397 Возвращает IslandGroupManager.GetIterationSettings().GetNumVelocityIterations()
```

<a id="sym-1409032"></a>

## Chaos::FPBDRigidsEvolutionBase::SetNumProjectionIterations

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 403 · function

```
void Chaos::FPBDRigidsEvolutionBase::SetNumProjectionIterations(int32 InNumIterations)
```

Передаёт управление IslandGroupManager.SetNumProjectionIterations с аргументами InNumIterations. Сам вызов записан как отдельная инструкция.

AST · строки 403–406

```
405 Вызывает IslandGroupManager.SetNumProjectionIterations(InNumIterations)
```

<a id="sym-1409033"></a>

## Chaos::FPBDRigidsEvolutionBase::GetNumProjectionIterations

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 411 · function

```
int32 Chaos::FPBDRigidsEvolutionBase::GetNumProjectionIterations() const
```

AST · строки 411–414

```
413 Возвращает IslandGroupManager.GetIterationSettings().GetNumProjectionIterations()
```

<a id="sym-1409034"></a>

## Chaos::FPBDRigidsEvolutionBase::RegisterParticle

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 421 · function

```
void Chaos::FPBDRigidsEvolutionBase::RegisterParticle(FGeometryParticleHandle * Particle)
```

AST · строки 421–437

```
425 Если (FPBDRigidParticleHandle* Rigid = Particle->CastToRigidParticle())
427   Если (Rigid->IsDynamic() && !Rigid->Disabled())
429     Вызывает IslandManager.AddParticle(Particle)
433 Вызывает CVD_TRACE_PARTICLE(Particle)
436 Вызывает DirtyParticle(*Particle)
```

<a id="sym-1409035"></a>

## Chaos::FPBDRigidsEvolutionBase::EnableParticle

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 443 · function

```
void Chaos::FPBDRigidsEvolutionBase::EnableParticle(FGeometryParticleHandle * Particle)
```

AST · строки 443–449

```
445 Вызывает Particles.EnableParticle(Particle)
446 Вызывает EnableConstraints(Particle)
447 Вызывает IslandManager.AddParticle(Particle)
448 Вызывает DirtyParticle(*Particle, EPendingSpatialDataOperation::Add)
```

<a id="sym-1409036"></a>

## Chaos::FPBDRigidsEvolutionBase::DisableParticle

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 454 · function

```
void Chaos::FPBDRigidsEvolutionBase::DisableParticle(FGeometryParticleHandle * Particle)
```

AST · строки 454–477

```
456 Ветка препроцессора — #if CHAOS_EVOLUTION_COLLISION_TESTMODE
457   Вызывает TestModeParticleDisabled(Particle)
462 Вызывает IslandManager.RemoveParticle(Particle)
464 Вызывает RemoveParticleFromAccelerationStructure(*Particle)
465 Вызывает Particles.DisableParticle(Particle)
466 Вызывает DisableConstraints(Particle)
467 Вызывает DestroyTransientConstraints(Particle)
469 Если (FPBDRigidParticleHandle* Rigid = Particle->CastToRigidParticle())
473   Вызывает Rigid->ClearIsMovingKinematic()
476 Вызывает CVD_TRACE_PARTICLE(Particle)
```

<a id="sym-1409037"></a>

## Chaos::FPBDRigidsEvolutionBase::InvalidateParticle

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 482 · function

```
void Chaos::FPBDRigidsEvolutionBase::InvalidateParticle(FGeometryParticleHandle * Particle)
```

AST · строки 482–490

```
485 Вызывает IslandManager.RemoveParticleConstraints(Particle)
489 Вызывает DestroyTransientConstraints(Particle)
```

<a id="sym-1409038"></a>

## Chaos::FPBDRigidsEvolutionBase::FlushExternalAccelerationQueue

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 492 · prototype

```
void Chaos::FPBDRigidsEvolutionBase::FlushExternalAccelerationQueue(FAccelerationStructure & Acceleration,FPendingSpatialDataQueue & ExternalQueue)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397950)

<a id="sym-1409039"></a>

## Chaos::FPBDRigidsEvolutionBase::DisableParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 494 · function

```
void Chaos::FPBDRigidsEvolutionBase::DisableParticles(TSet<FGeometryParticleHandle * > & ParticlesIn)
```

AST · строки 494–500

```
496 Перебор — for (FGeometryParticleHandle* Particle : ParticlesIn)
498   Вызывает DisableParticle(Particle)
```

<a id="sym-1409040"></a>

## Chaos::FPBDRigidsEvolutionBase::IsADisableCluster

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 503 · function

```
bool Chaos::FPBDRigidsEvolutionBase::IsADisableCluster(TGeometryParticleHandleImp<FReal,3,bPersistent> & Particle)
```

AST · строки 503–554

```
505 Объявляет — const TPBDRigidParticleHandleImp<FReal, 3, bPersistent>* AsRigid = Particle.CastToRigidParticle();
506 Если (AsRigid && AsRigid->Disabled())
508   Объявляет — TPBDRigidClusteredParticleHandleImp<FReal, 3, bPersistent>* AsClustered = Particle.CastToClustered();
510   Если (AsClustered)
517     Если (FPBDRigidParticleHandle* ClusterParentBase = AsClustered->ClusterIds().Id)
519       Если (Chaos::TPBDRigidClusteredParticleHandle<FReal, 3>*ClusterParent = ClusterParentBase->CastToClustered())
521         Если (!ClusterParent->InternalCluster())
523           Возвращает true
529         Если (ClusterParent->PhysicsProxy() != Particle.PhysicsProxy())
531           Возвращает true
534       Иначе
537         Вызывает ensure(false)
538         Возвращает true
541     Иначе
544       Возвращает true
547   Иначе
550     Возвращает true
553 Возвращает false
```

<a id="sym-1409041"></a>

## Chaos::FPBDRigidsEvolutionBase::DirtyParticle

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 557 · function

```
void Chaos::FPBDRigidsEvolutionBase::DirtyParticle(TGeometryParticleHandleImp<FReal,3,bPersistent> & Particle,const EPendingSpatialDataOperation Op=EPendingSpatialDataOperation::Update)
```

AST · строки 557–581

```
559 Вызывает ensure(Op != EPendingSpatialDataOperation::Delete)
561 Если (IsADisableCluster(Particle))
563   Завершает вызов без значения
567 Если (Particle.HasCollision() || ForceNoCollisionIntoSQ)
570   Объявляет — const FUniqueIdx UniqueIdx = Particle.UniqueIdx();
571   Объявляет — FPendingSpatialData& PendingData = InternalAccelerationQueue.Add(0, UniqueIdx);
572   Записывает в PendingData.Operation значение Op
573   Записывает в PendingData.AccelerationHandle значение FAccelerationStructureHandle(Particle)
574   Записывает в PendingData.SpatialIdx значение Particle.SpatialIdx()
577   Объявляет — FPendingSpatialData& AsyncSpatialData = AsyncAccelerationQueue.FindOrAdd(UniqueIdx);
578   Записывает в AsyncSpatialData значение PendingData
```

<a id="sym-1409042"></a>

## Chaos::FPBDRigidsEvolutionBase::DirtyParticleAsync

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 584 · function

```
void Chaos::FPBDRigidsEvolutionBase::DirtyParticleAsync(TGeometryParticleHandleImp<FReal,3,bPersistent> & Particle,const EPendingSpatialDataOperation Op=EPendingSpatialDataOperation::Update)
```

AST · строки 584–607

```
586 Вызывает ensure(Op != EPendingSpatialDataOperation::Delete)
588 Если (IsADisableCluster(Particle))
590   Завершает вызов без значения
594 Если (Particle.HasCollision() || ForceNoCollisionIntoSQ)
597   Объявляет — const FUniqueIdx UniqueIdx = Particle.UniqueIdx();
600   Объявляет — FPendingSpatialData& AsyncSpatialData = AsyncAccelerationQueue.FindOrAdd(UniqueIdx);
601   Записывает в AsyncSpatialData.Operation значение Op
602   Записывает в AsyncSpatialData.AccelerationHandle значение FAccelerationStructureHandle(Particle)
603   Записывает в AsyncSpatialData.SpatialIdx значение Particle.SpatialIdx()
```

<a id="sym-1409043"></a>

## Chaos::FPBDRigidsEvolutionBase::DestroyParticle

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 609 · function

```
void Chaos::FPBDRigidsEvolutionBase::DestroyParticle(FGeometryParticleHandle * Particle)
```

AST · строки 609–625

```
611 Ветка препроцессора — #if CHAOS_EVOLUTION_COLLISION_TESTMODE
612   Вызывает TestModeParticleDisabled(Particle)
615 Если (MRewindData)
617   Вызывает MRewindData->RemoveObject(Particle)
620 Вызывает RemoveParticleFromAccelerationStructure(*Particle)
621 Вызывает DisconnectPersistentConstraints(TSet<FGeometryParticleHandle*>({ Particle }))
622 Вызывает DestroyTransientConstraints(Particle)
623 Вызывает IslandManager.RemoveParticle(Particle)
624 Вызывает Particles.DestroyParticle(Particle)
```

<a id="sym-1409044"></a>

## Chaos::FPBDRigidsEvolutionBase::ReserveParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 630 · function

```
void Chaos::FPBDRigidsEvolutionBase::ReserveParticles(const int32 Num)
```

AST · строки 630–636

```
632 Если (const int32 NumNew = IslandManager.ReserveParticles(Num))
634   Вызывает AsyncAccelerationQueue.PendingData.Reserve(AsyncAccelerationQueue.Num() + NumNew)
```

<a id="sym-1409045"></a>

## Chaos::FPBDRigidsEvolutionBase::SetParticleObjectState

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 638 · prototype

```
void Chaos::FPBDRigidsEvolutionBase::SetParticleObjectState(FPBDRigidParticleHandle * Particle,EObjectStateType ObjectState)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397967)

<a id="sym-1409046"></a>

## Chaos::FPBDRigidsEvolutionBase::SetParticlesObjectState

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 641 · prototype

```
void Chaos::FPBDRigidsEvolutionBase::SetParticlesObjectState(TArrayView<FPBDRigidParticleHandle * > Particles,const EObjectStateType ObjectState,const bool bUpdateViews)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397963)

Комментарий исходника

```
Change the object state for a list of particles
```

<a id="sym-1409047"></a>

## Chaos::FPBDRigidsEvolutionBase::WakeParticle

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 644 · prototype

```
void Chaos::FPBDRigidsEvolutionBase::WakeParticle(FPBDRigidParticleHandle * Particle)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397968)

Комментарий исходника

```
Wake a dynamic particle and reset sleep counters for its island
```

<a id="sym-1409048"></a>

## Chaos::FPBDRigidsEvolutionBase::SetParticleSleepType

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 646 · prototype

```
void Chaos::FPBDRigidsEvolutionBase::SetParticleSleepType(FPBDRigidParticleHandle * Particle,ESleepType InSleepType)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397969)

<a id="sym-1409049"></a>

## Chaos::FPBDRigidsEvolutionBase::DisableParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 648 · prototype

```
void Chaos::FPBDRigidsEvolutionBase::DisableParticles(const TSet<FGeometryParticleHandle * > & InParticles)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397970)

<a id="sym-1409050"></a>

## Chaos::FPBDRigidsEvolutionBase::RemoveConstraintFromConstraintGraph

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 651 · function

```
void Chaos::FPBDRigidsEvolutionBase::RemoveConstraintFromConstraintGraph(FConstraintHandle * ConstraintHandle)
```

AST · строки 651–657

```
653 Если (ConstraintHandle->IsInConstraintGraph())
655   Вызывает IslandManager.RemoveConstraint(ConstraintHandle)
```

<a id="sym-1409051"></a>

## Chaos::FPBDRigidsEvolutionBase::RemoveConstraintsFromConstraintGraph

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 660 · function

```
void Chaos::FPBDRigidsEvolutionBase::RemoveConstraintsFromConstraintGraph(const FConstraintHandleArray & Constraints)
```

AST · строки 660–666

```
662 Перебор — for (FConstraintHandle* ConstraintHandle : Constraints)
664   Вызывает RemoveConstraintFromConstraintGraph(ConstraintHandle)
```

<a id="sym-1409052"></a>

## Chaos::FPBDRigidsEvolutionBase::DisconnectConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 675 · function

```
void Chaos::FPBDRigidsEvolutionBase::DisconnectConstraints(const TSet<FGeometryParticleHandle * > & RemovedParticles)
```

Передаёт управление DisconnectPersistentConstraints с аргументами RemovedParticles. Сам вызов записан как отдельная инструкция.

AST · строки 675–675

```
675 Вызывает DisconnectPersistentConstraints(RemovedParticles)
```

<a id="sym-1409053"></a>

## Chaos::FPBDRigidsEvolutionBase::DisconnectPersistentConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 676 · function

```
void Chaos::FPBDRigidsEvolutionBase::DisconnectPersistentConstraints(const TSet<FGeometryParticleHandle * > & RemovedParticles)
```

AST · строки 676–688

```
678 Перебор — for (FPBDConstraintContainer* Container : ConstraintContainers)
680   Вызывает Container->DisconnectConstraints(RemovedParticles)
683 Перебор — for (FGeometryParticleHandle* ParticleHandle : RemovedParticles)
685   Вызывает RemoveConstraintsFromConstraintGraph(ParticleHandle->ParticleConstraints())
686   Вызывает ParticleHandle->ParticleConstraints().Reset()
```

<a id="sym-1409054"></a>

## Chaos::FPBDRigidsEvolutionBase::DisableConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 697 · function

```
void Chaos::FPBDRigidsEvolutionBase::DisableConstraints(FGeometryParticleHandle * ParticleHandle)
```

AST · строки 697–705

```
699 Перебор — for (FPBDConstraintContainer* Container : ConstraintContainers)
701   Вызывает Container->OnDisableParticle(ParticleHandle)
704 Вызывает RemoveConstraintsFromConstraintGraph(ParticleHandle->ParticleConstraints())
```

<a id="sym-1409055"></a>

## Chaos::FPBDRigidsEvolutionBase::EnableConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 711 · function

```
void Chaos::FPBDRigidsEvolutionBase::EnableConstraints(FGeometryParticleHandle * ParticleHandle)
```

AST · строки 711–717

```
713 Перебор — for (FPBDConstraintContainer* Container : ConstraintContainers)
715   Вызывает Container->OnEnableParticle(ParticleHandle)
```

<a id="sym-1409056"></a>

## Chaos::FPBDRigidsEvolutionBase::ResetConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 722 · function

```
void Chaos::FPBDRigidsEvolutionBase::ResetConstraints()
```

AST · строки 722–742

```
725 Вызывает GetIslandManager().Reset()
731 Перебор — for (auto& Particle : Particles.GetAllParticlesView())
733   Вызывает Particle.ParticleConstraints().Reset()
734   Вызывает Particle.ParticleCollisions().Reset()
738 Перебор — for (FPBDConstraintContainer* Container : ConstraintContainers)
740   Вызывает Container->ResetConstraints()
```

<a id="sym-1409057"></a>

## Chaos::FPBDRigidsEvolutionBase::DestroyTransientConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 747 · function

```
void Chaos::FPBDRigidsEvolutionBase::DestroyTransientConstraints(FGeometryParticleHandle * Particle)
```

AST · строки 747–747

```
747 Пустое тело функции.
```

<a id="sym-1409058"></a>

## Chaos::FPBDRigidsEvolutionBase::DestroyTransientConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 748 · function

```
void Chaos::FPBDRigidsEvolutionBase::DestroyTransientConstraints()
```

AST · строки 748–748

```
748 Пустое тело функции.
```

<a id="sym-1409059"></a>

## Chaos::FPBDRigidsEvolutionBase::GetNonDisabledClusteredView

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 750 · function

```
const TParticleView<FPBDRigidClusteredParticles> & Chaos::FPBDRigidsEvolutionBase::GetNonDisabledClusteredView() const
```

Возвращает результат Particles.GetNonDisabledClusteredView без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 750–750

```
750 Возвращает Particles.GetNonDisabledClusteredView()
```

<a id="sym-1409060"></a>

## Chaos::FPBDRigidsEvolutionBase::GetPhysicsMaterial

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 752 · function

```
TSerializablePtr<FChaosPhysicsMaterial> Chaos::FPBDRigidsEvolutionBase::GetPhysicsMaterial(const FGeometryParticleHandle * Particle) const
```

Возвращает результат Particle->AuxilaryValue с аргументами PhysicsMaterials. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 752–752

```
752 Возвращает Particle->AuxilaryValue(PhysicsMaterials)
```

<a id="sym-1409061"></a>

## Chaos::FPBDRigidsEvolutionBase::GetFirstPhysicsMaterial

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 754 · prototype

```
const FChaosPhysicsMaterial * Chaos::FPBDRigidsEvolutionBase::GetFirstPhysicsMaterial(const FGeometryParticleHandle * Particle) const
```

[Разбор связанной реализации](symbols-1398.md#sym-1397972)

<a id="sym-1409062"></a>

## Chaos::FPBDRigidsEvolutionBase::GetPerParticlePhysicsMaterial

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 756 · function

```
const TUniquePtr<FChaosPhysicsMaterial> & Chaos::FPBDRigidsEvolutionBase::GetPerParticlePhysicsMaterial(const FGeometryParticleHandle * Particle) const
```

Возвращает результат Particle->AuxilaryValue с аргументами PerParticlePhysicsMaterials. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 756–756

```
756 Возвращает Particle->AuxilaryValue(PerParticlePhysicsMaterials)
```

<a id="sym-1409063"></a>

## Chaos::FPBDRigidsEvolutionBase::SetPerParticlePhysicsMaterial

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 758 · function

```
void Chaos::FPBDRigidsEvolutionBase::SetPerParticlePhysicsMaterial(FGeometryParticleHandle * Particle,TUniquePtr<FChaosPhysicsMaterial> & InMaterial)
```

AST · строки 758–762

```
760 Записывает в Particle->AuxilaryValue(PerParticlePhysicsMaterials) значение MoveTemp(InMaterial)
761 Вызывает IslandManager.UpdateParticleMaterial(Particle)
```

<a id="sym-1409064"></a>

## Chaos::FPBDRigidsEvolutionBase::SetPhysicsMaterial

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 764 · function

```
void Chaos::FPBDRigidsEvolutionBase::SetPhysicsMaterial(FGeometryParticleHandle * Particle,TSerializablePtr<FChaosPhysicsMaterial> InMaterial)
```

AST · строки 764–769

```
766 Вызывает check(!Particle->AuxilaryValue(PerParticlePhysicsMaterials))
767 Записывает в Particle->AuxilaryValue(PhysicsMaterials) значение InMaterial
768 Вызывает IslandManager.UpdateParticleMaterial(Particle)
```

<a id="sym-1409065"></a>

## Chaos::FPBDRigidsEvolutionBase::PrepareTick

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 771 · function

```
void Chaos::FPBDRigidsEvolutionBase::PrepareTick()
```

AST · строки 771–777

```
773 Перебор — for (FPBDConstraintContainer* Container : ConstraintContainers)
775   Вызывает Container->PrepareTick()
```

<a id="sym-1409066"></a>

## Chaos::FPBDRigidsEvolutionBase::UnprepareTick

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 779 · function

```
void Chaos::FPBDRigidsEvolutionBase::UnprepareTick()
```

AST · строки 779–785

```
781 Перебор — for (FPBDConstraintContainer* Container : ConstraintContainers)
783   Вызывает Container->UnprepareTick()
```

<a id="sym-1409067"></a>

## Chaos::FPBDRigidsEvolutionBase::ApplyKinematicTargets

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 787 · function

```
void Chaos::FPBDRigidsEvolutionBase::ApplyKinematicTargets(const FReal Dt,const FReal StepFraction)
```

AST · строки 787–787

```
787 Пустое тело функции.
```

<a id="sym-1409068"></a>

## Chaos::FPBDRigidsEvolutionBase::UpdateExternalAccelerationStructure_External

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 791 · prototype

```
void Chaos::FPBDRigidsEvolutionBase::UpdateExternalAccelerationStructure_External(ISpatialAccelerationCollection<FAccelerationStructureHandle,FReal,3> * & ExternalStructure,FPendingSpatialDataQueue & PendingExternal)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397957)

Комментарий исходника

```
Make a copy of the acceleration structure to allow for external modification.
This is needed for supporting sync operations on SQ structure from game thread. You probably want to go through solver which maintains PendingExternal
```

<a id="sym-1409069"></a>

## Chaos::FPBDRigidsEvolutionBase::GetSpatialAcceleration

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 793 · function

```
ISpatialAccelerationCollection<FAccelerationStructureHandle,FReal,3> * Chaos::FPBDRigidsEvolutionBase::GetSpatialAcceleration()
```

AST · строки 793–793

```
793 Возвращает InternalAcceleration
```

<a id="sym-1409070"></a>

## Chaos::FPBDRigidsEvolutionBase::FlushSpatialAcceleration

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 796 · prototype

```
void Chaos::FPBDRigidsEvolutionBase::FlushSpatialAcceleration()
```

[Разбор связанной реализации](symbols-1398.md#sym-1397958)

Комментарий исходника

```
Perform a blocking flush of the spatial acceleration structure for situations where we aren't simulating but must have an up to date structure
```

<a id="sym-1409071"></a>

## Chaos::FPBDRigidsEvolutionBase::RebuildSpatialAccelerationForPerfTest

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 799 · prototype

```
void Chaos::FPBDRigidsEvolutionBase::RebuildSpatialAccelerationForPerfTest()
```

[Разбор связанной реализации](symbols-1398.md#sym-1397959)

Комментарий исходника

```
Rebuilds the spatial acceleration from scratch. This should only be used for perf testing
```

<a id="sym-1409072"></a>

## Chaos::FPBDRigidsEvolutionBase::ComputeIntermediateSpatialAcceleration

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 802 · prototype

```
void Chaos::FPBDRigidsEvolutionBase::ComputeIntermediateSpatialAcceleration(bool bBlock=false)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397954)

Комментарий исходника

```
Ticks computation of acceleration structures. Normally handled by Advance, but if not advancing can be called to incrementally build structures.
```

<a id="sym-1409073"></a>

## Chaos::FPBDRigidsEvolutionBase::GetConstraintGraph

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 805 · function

```
const Private::FPBDIslandManager & Chaos::FPBDRigidsEvolutionBase::GetConstraintGraph() const
```

Границы Ctags · строки 805–805

```
805 Возвращает IslandManager
```

<a id="sym-1409074"></a>

## Chaos::FPBDRigidsEvolutionBase::GetConstraintGraph

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 807 · function

```
Private::FPBDIslandManager & Chaos::FPBDRigidsEvolutionBase::GetConstraintGraph()
```

Границы Ctags · строки 807–807

```
807 Возвращает IslandManager
```

<a id="sym-1409075"></a>

## Chaos::FPBDRigidsEvolutionBase::GetIslandManager

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 809 · function

```
Private::FPBDIslandManager & Chaos::FPBDRigidsEvolutionBase::GetIslandManager()
```

Границы Ctags · строки 809–809

```
809 Возвращает IslandManager
```

<a id="sym-1409076"></a>

## Chaos::FPBDRigidsEvolutionBase::GetIslandManager

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 810 · function

```
const Private::FPBDIslandManager & Chaos::FPBDRigidsEvolutionBase::GetIslandManager() const
```

Границы Ctags · строки 810–810

```
810 Возвращает IslandManager
```

<a id="sym-1409077"></a>

## Chaos::FPBDRigidsEvolutionBase::GetIslandGroupManager

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 811 · function

```
const Private::FPBDIslandGroupManager & Chaos::FPBDRigidsEvolutionBase::GetIslandGroupManager() const
```

Границы Ctags · строки 811–811

```
811 Возвращает IslandGroupManager
```

<a id="sym-1409078"></a>

## Chaos::FPBDRigidsEvolutionBase::SetResim

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 814 · function

```
void Chaos::FPBDRigidsEvolutionBase::SetResim(bool bInResim)
```

Выполняет присваивание bIsResim из bInResim. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 814–814

```
814 Записывает в bIsResim значение bInResim
```

<a id="sym-1409079"></a>

## Chaos::FPBDRigidsEvolutionBase::IsResimming

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 815 · function

```
const bool Chaos::FPBDRigidsEvolutionBase::IsResimming() const
```

AST · строки 815–815

```
815 Возвращает bIsResim
```

<a id="sym-1409080"></a>

## Chaos::FPBDRigidsEvolutionBase::SetReset

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 817 · function

```
void Chaos::FPBDRigidsEvolutionBase::SetReset(bool bInReset)
```

Выполняет присваивание bIsReset из bInReset. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 817–817

```
817 Записывает в bIsReset значение bInReset
```

<a id="sym-1409081"></a>

## Chaos::FPBDRigidsEvolutionBase::IsResetting

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 818 · function

```
const bool Chaos::FPBDRigidsEvolutionBase::IsResetting() const
```

AST · строки 818–818

```
818 Возвращает bIsReset
```

<a id="sym-1409082"></a>

## Chaos::FPBDRigidsEvolutionBase::Serialize

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 820 · prototype

```
void Chaos::FPBDRigidsEvolutionBase::Serialize(FChaosArchive & Ar)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397962)

<a id="sym-1409083"></a>

## Chaos::FPBDRigidsEvolutionBase::GenerateUniqueIdx

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 822 · function

```
FUniqueIdx Chaos::FPBDRigidsEvolutionBase::GenerateUniqueIdx()
```

AST с фрагментами · строки 822–834

```
825 Объявляет — FUniqueIdx Result;
828 Операция — UE_AUTORTFM_OPEN { Result = Particles.GetUniqueIndices().GenerateUniqueIdx(); }
831 Вызывает AutoRTFM::OnAbort([this, Result] { this->ReleaseUniqueIdx(Result); })
833 Возвращает Result
```

<a id="sym-1409084"></a>

## Chaos::FPBDRigidsEvolutionBase::GenerateUniqueIdx::__anone327cc700402

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 831 · function

```
Chaos::FPBDRigidsEvolutionBase::GenerateUniqueIdx::__anone327cc700402
```

Лямбда AST · строки 831–831

```
831 Захват лямбды — [this, Result]
831 Вызывает this->ReleaseUniqueIdx(Result)
```

<a id="sym-1409085"></a>

## Chaos::FPBDRigidsEvolutionBase::ReleaseUniqueIdx

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 836 · function

```
void Chaos::FPBDRigidsEvolutionBase::ReleaseUniqueIdx(FUniqueIdx UniqueIdx)
```

Передаёт управление UniqueIndicesPendingRelease.Add с аргументами UniqueIdx. Сам вызов записан как отдельная инструкция.

AST · строки 836–839

```
838 Вызывает UniqueIndicesPendingRelease.Add(UniqueIdx)
```

<a id="sym-1409086"></a>

## Chaos::FPBDRigidsEvolutionBase::IsUniqueIndexPendingRelease

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 841 · function

```
bool Chaos::FPBDRigidsEvolutionBase::IsUniqueIndexPendingRelease(FUniqueIdx UniqueIdx) const
```

AST · строки 841–844

```
843 Возвращает UniqueIndicesPendingRelease.Contains(UniqueIdx) || PendingReleaseIndices.Contains(UniqueIdx)
```

<a id="sym-1409087"></a>

## Chaos::FPBDRigidsEvolutionBase::KillSafeAsyncTasks

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 846 · function

```
void Chaos::FPBDRigidsEvolutionBase::KillSafeAsyncTasks()
```

AST · строки 846–852

```
848 Если (AccelerationStructureTaskComplete.GetReference() && !AccelerationStructureTaskComplete->IsComplete() && bAccelerationStructureTaskSignalKill != nullptr)
850   Записывает в *bAccelerationStructureTaskSignalKill значение true
```

<a id="sym-1409088"></a>

## Chaos::FPBDRigidsEvolutionBase::AreAnyTasksPending

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 854 · function

```
bool Chaos::FPBDRigidsEvolutionBase::AreAnyTasksPending() const
```

AST · строки 854–858

```
856 Возвращает AccelerationStructureTaskComplete.GetReference() && !AccelerationStructureTaskComplete->IsComplete() && (bAccelerationStructureTaskSignalKill == nullptr || bAccelerationStructureTaskStarted == nullptr || *bAccelerationStructureTaskSignalKill == false || *bAccelerationStructureTaskStarted == true)
```

<a id="sym-1409089"></a>

## Chaos::FPBDRigidsEvolutionBase::SetCanStartAsyncTasks

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 860 · function

```
void Chaos::FPBDRigidsEvolutionBase::SetCanStartAsyncTasks(bool bInCanStartAsyncTasks)
```

Выполняет присваивание bCanStartAsyncTasks из bInCanStartAsyncTasks. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 860–863

```
862 Записывает в bCanStartAsyncTasks значение bInCanStartAsyncTasks
```

<a id="sym-1409090"></a>

## Chaos::FPBDRigidsEvolutionBase::SetRewindData

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 865 · function

```
void Chaos::FPBDRigidsEvolutionBase::SetRewindData(FRewindData * RewindData)
```

Выполняет присваивание MRewindData из RewindData. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 865–868

```
867 Записывает в MRewindData значение RewindData
```

<a id="sym-1409091"></a>

## Chaos::FPBDRigidsEvolutionBase::GetRewindData

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 870 · function

```
FRewindData * Chaos::FPBDRigidsEvolutionBase::GetRewindData()
```

AST · строки 870–873

```
872 Возвращает MRewindData
```

<a id="sym-1409092"></a>

## Chaos::FPBDRigidsEvolutionBase::DisableParticleWithRemovalEvent

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 875 · prototype

```
void Chaos::FPBDRigidsEvolutionBase::DisableParticleWithRemovalEvent(FGeometryParticleHandle * Particle)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397971)

<a id="sym-1409093"></a>

## Chaos::FPBDRigidsEvolutionBase::GetAllRemovals

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 876 · function

```
const TArray<FRemovalData> & Chaos::FPBDRigidsEvolutionBase::GetAllRemovals()
```

Границы Ctags · строки 876–876

```
876 Возвращает MAllRemovals
```

<a id="sym-1409094"></a>

## Chaos::FPBDRigidsEvolutionBase::ResetAllRemovals

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 877 · function

```
void Chaos::FPBDRigidsEvolutionBase::ResetAllRemovals()
```

Передаёт управление MAllRemovals.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 877–877

```
877 Вызывает MAllRemovals.Reset()
```

<a id="sym-1409095"></a>

## Chaos::FPBDRigidsEvolutionBase::SetName

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 879 · function

```
void Chaos::FPBDRigidsEvolutionBase::SetName(const FString & InName)
```

AST · строки 879–879

```
879 Записывает в EvolutionName значение FSharedDebugName(InName)
```

<a id="sym-1409096"></a>

## Chaos::FPBDRigidsEvolutionBase::GetName

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 880 · function

```
const FString & Chaos::FPBDRigidsEvolutionBase::GetName() const
```

Возвращает результат EvolutionName.Value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 880–880

```
880 Возвращает EvolutionName.Value()
```

<a id="sym-1409097"></a>

## Chaos::FPBDRigidsEvolutionBase::WaitIntegrationComplete

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 883 · function

```
UE_INTERNAL void Chaos::FPBDRigidsEvolutionBase::WaitIntegrationComplete()
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 883–883

```
883 Вызывает check(false)
```

<a id="sym-1409098"></a>

## Chaos::FPBDRigidsEvolutionBase::NumConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 886 · function

```
int32 Chaos::FPBDRigidsEvolutionBase::NumConstraints() const
```

AST · строки 886–894

```
888 Объявляет — int32 NumConstraints = 0;
889 Перебор — for (const FPBDConstraintContainer* Container : ConstraintContainers)
891   Обновляет NumConstraints операцией += с Container->GetNumConstraints()
893 Возвращает NumConstraints
```

<a id="sym-1409099"></a>

## Chaos::FPBDRigidsEvolutionBase::RemoveParticleFromAccelerationStructure

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 898 · function

```
void Chaos::FPBDRigidsEvolutionBase::RemoveParticleFromAccelerationStructure(TGeometryParticleHandleImp<FReal,3,bPersistent> & ParticleHandle)
```

AST · строки 898–915

```
902 Объявляет — const FUniqueIdx UniqueIdx = ParticleHandle.UniqueIdx();
903 Объявляет — FPendingSpatialData& SpatialData = AsyncAccelerationQueue.FindOrAdd(UniqueIdx, EPendingSpatialDataOperation::Delete);
905 Записывает в SpatialData.Operation значение EPendingSpatialDataOperation::Delete
906 Записывает в SpatialData.SpatialIdx значение ParticleHandle.SpatialIdx()
907 Записывает в SpatialData.AccelerationHandle значение FAccelerationStructureHandle(ParticleHandle)
910 Вызывает InternalAccelerationQueue.Remove(UniqueIdx)
914 Вызывает InternalAcceleration->RemoveElementFrom(SpatialData.AccelerationHandle, SpatialData.SpatialIdx)
```

<a id="sym-1409100"></a>

## Chaos::FPBDRigidsEvolutionBase::UpdateConstraintPositionBasedState

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 920 · function

```
void Chaos::FPBDRigidsEvolutionBase::UpdateConstraintPositionBasedState(FReal Dt)
```

AST · строки 920–929

```
925 Перебор — for (FPBDConstraintContainer* ConstraintContainer : ConstraintContainers)
927   Вызывает ConstraintContainer->UpdatePositionBasedState(Dt)
```

<a id="sym-1409101"></a>

## Chaos::FPBDRigidsEvolutionBase::CreateConstraintGraph

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 931 · function

```
void Chaos::FPBDRigidsEvolutionBase::CreateConstraintGraph()
```

AST · строки 931–947

```
935 Вызывает IslandManager.UpdateParticles()
943 Перебор — for (FPBDConstraintContainer* ConstraintContainer : ConstraintContainers)
945   Вызывает ConstraintContainer->AddConstraintsToGraph(GetIslandManager())
```

<a id="sym-1409102"></a>

## Chaos::FPBDRigidsEvolutionBase::CreateIslands

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 949 · function

```
void Chaos::FPBDRigidsEvolutionBase::CreateIslands()
```

Передаёт управление IslandManager.UpdateIslands без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 949–953

```
952 Вызывает IslandManager.UpdateIslands()
```

<a id="sym-1409103"></a>

## Chaos::FPBDRigidsEvolutionBase::PruneInternalPendingData

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 955 · prototype

```
void Chaos::FPBDRigidsEvolutionBase::PruneInternalPendingData(FAccelerationStructure & AccelerationStructure)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397945)

<a id="sym-1409104"></a>

## Chaos::FPBDRigidsEvolutionBase::FlushInternalAccelerationQueue

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 956 · prototype

```
void Chaos::FPBDRigidsEvolutionBase::FlushInternalAccelerationQueue()
```

[Разбор связанной реализации](symbols-1398.md#sym-1397947)

<a id="sym-1409105"></a>

## Chaos::FPBDRigidsEvolutionBase::FlushAsyncAccelerationQueue

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 957 · prototype

```
void Chaos::FPBDRigidsEvolutionBase::FlushAsyncAccelerationQueue()
```

[Разбор связанной реализации](symbols-1398.md#sym-1397948)

<a id="sym-1409106"></a>

## Chaos::FPBDRigidsEvolutionBase::WaitOnAccelerationStructure

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 958 · prototype

```
void Chaos::FPBDRigidsEvolutionBase::WaitOnAccelerationStructure()
```

[Разбор связанной реализации](symbols-1398.md#sym-1397951)

<a id="sym-1409107"></a>

## Chaos::FPBDRigidsEvolutionBase::CopyUnBuiltDynamicAccelerationStructures

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 959 · prototype

```
void Chaos::FPBDRigidsEvolutionBase::CopyUnBuiltDynamicAccelerationStructures(const TMap<FSpatialAccelerationIdx,TUniquePtr<FSpatialAccelerationCache>> & SpatialAccelerationCache,FAccelerationStructure * InternalAcceleration,FAccelerationStructure * AsyncInternalAcceleration,FAccelerationStructure * AsyncExternalAcceleration)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397955)

<a id="sym-1409108"></a>

## Chaos::FPBDRigidsEvolutionBase::CopyPristineAccelerationStructures

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 960 · prototype

```
void Chaos::FPBDRigidsEvolutionBase::CopyPristineAccelerationStructures(const TMap<FSpatialAccelerationIdx,TUniquePtr<FSpatialAccelerationCache>> & SpatialAccelerationCache,FAccelerationStructure * FromStructure,FAccelerationStructure * ToStructure,bool CheckPristine)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397956)

<a id="sym-1409109"></a>

## Chaos::FPBDRigidsEvolutionBase::ApplyParticlePendingData

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 1035 · prototype

```
void Chaos::FPBDRigidsEvolutionBase::ApplyParticlePendingData(const FPendingSpatialData & PendingData,FAccelerationStructure & SpatialAcceleration,bool bUpdateCache,bool bUpdateDynamicTrees)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397944)

<a id="sym-1409110"></a>

## Chaos::FPBDRigidsEvolutionBase::FChaosAccelerationStructureTask::FChaosAccelerationStructureTask

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 1040 · prototype

```
Chaos::FPBDRigidsEvolutionBase::FChaosAccelerationStructureTask::FChaosAccelerationStructureTask(ISpatialAccelerationCollectionFactory & InSpatialCollectionFactory,const TMap<FSpatialAccelerationIdx,TUniquePtr<FSpatialAccelerationCache>> & InSpatialAccelerationCache,FAccelerationStructure * InInternalAccelerationStructure,FAccelerationStructure * InExternalAccelerationStructure,bool InForceFullBuild,bool InIsSingleThreaded,bool bNeedsReset,std::atomic<bool> ** bOutStarted,std::atomic<bool> ** bOutKillTask)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397936)

<a id="sym-1409111"></a>

## Chaos::FPBDRigidsEvolutionBase::FChaosAccelerationStructureTask::GetStatId

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 1049 · prototype

```
TStatId Chaos::FPBDRigidsEvolutionBase::FChaosAccelerationStructureTask::GetStatId()
```

[Разбор связанной реализации](symbols-1398.md#sym-1397937)

<a id="sym-1409112"></a>

## Chaos::FPBDRigidsEvolutionBase::FChaosAccelerationStructureTask::GetDesiredThread

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 1050 · prototype

```
ENamedThreads::Type Chaos::FPBDRigidsEvolutionBase::FChaosAccelerationStructureTask::GetDesiredThread()
```

[Разбор связанной реализации](symbols-1398.md#sym-1397938)

<a id="sym-1409113"></a>

## Chaos::FPBDRigidsEvolutionBase::FChaosAccelerationStructureTask::GetSubsequentsMode

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 1051 · prototype

```
ESubsequentsMode::Type Chaos::FPBDRigidsEvolutionBase::FChaosAccelerationStructureTask::GetSubsequentsMode()
```

[Разбор связанной реализации](symbols-1398.md#sym-1397939)

<a id="sym-1409114"></a>

## Chaos::FPBDRigidsEvolutionBase::FChaosAccelerationStructureTask::DoTask

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 1052 · prototype

```
void Chaos::FPBDRigidsEvolutionBase::FChaosAccelerationStructureTask::DoTask(ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397943)

<a id="sym-1409115"></a>

## Chaos::FPBDRigidsEvolutionBase::FChaosAccelerationStructureTask::UpdateStructure

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 1065 · prototype

```
void Chaos::FPBDRigidsEvolutionBase::FChaosAccelerationStructureTask::UpdateStructure(FAccelerationStructure * AccelerationStructure,FAccelerationStructure * CopyToAccelerationStructure=nullptr)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397941)

<a id="sym-1409116"></a>

## Chaos::FPBDRigidsEvolutionBase::GetFreeSpatialAcceleration_Internal

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 1073 · prototype

```
FAccelerationStructure * Chaos::FPBDRigidsEvolutionBase::GetFreeSpatialAcceleration_Internal()
```

[Разбор связанной реализации](symbols-1398.md#sym-1397952)

<a id="sym-1409117"></a>

## Chaos::FPBDRigidsEvolutionBase::FreeSpatialAcceleration_External

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 1074 · prototype

```
void Chaos::FPBDRigidsEvolutionBase::FreeSpatialAcceleration_External(FAccelerationStructure * Structure)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397953)

<a id="sym-1409118"></a>

## Chaos::FPBDRigidsEvolutionBase::ReleaseIdx

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 1076 · prototype

```
void Chaos::FPBDRigidsEvolutionBase::ReleaseIdx(FUniqueIdx Idx)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397960)

<a id="sym-1409119"></a>

## Chaos::FPBDRigidsEvolutionBase::ReleasePendingIndices

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 1077 · prototype

```
void Chaos::FPBDRigidsEvolutionBase::ReleasePendingIndices()
```

[Разбор связанной реализации](symbols-1398.md#sym-1397961)

<a id="sym-1409120"></a>

## Chaos::FPBDRigidsEvolutionBase::TestModeStep

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 1088 · prototype

```
void Chaos::FPBDRigidsEvolutionBase::TestModeStep()
```

[Разбор связанной реализации](symbols-1398.md#sym-1397973)

Комментарий исходника

```
Test Mode for Collision issues (resets particle positions every tick for repeatable testing)
```

<a id="sym-1409121"></a>

## Chaos::FPBDRigidsEvolutionBase::TestModeParticleDisabled

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 1089 · prototype

```
void Chaos::FPBDRigidsEvolutionBase::TestModeParticleDisabled(FGeometryParticleHandle * Particle)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397974)

<a id="sym-1409122"></a>

## Chaos::FPBDRigidsEvolutionBase::TestModeSaveParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 1090 · prototype

```
void Chaos::FPBDRigidsEvolutionBase::TestModeSaveParticles()
```

[Разбор связанной реализации](symbols-1398.md#sym-1397975)

<a id="sym-1409123"></a>

## Chaos::FPBDRigidsEvolutionBase::TestModeSaveParticle

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 1091 · prototype

```
void Chaos::FPBDRigidsEvolutionBase::TestModeSaveParticle(FGeometryParticleHandle * Particle)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397976)

<a id="sym-1409124"></a>

## Chaos::FPBDRigidsEvolutionBase::TestModeUpdateSavedParticle

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 1092 · prototype

```
void Chaos::FPBDRigidsEvolutionBase::TestModeUpdateSavedParticle(FGeometryParticleHandle * Particle)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397977)

<a id="sym-1409125"></a>

## Chaos::FPBDRigidsEvolutionBase::TestModeRestoreParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 1093 · prototype

```
void Chaos::FPBDRigidsEvolutionBase::TestModeRestoreParticles()
```

[Разбор связанной реализации](symbols-1398.md#sym-1397978)

<a id="sym-1409126"></a>

## Chaos::FPBDRigidsEvolutionBase::TestModeRestoreParticle

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolution.h, строка 1094 · prototype

```
void Chaos::FPBDRigidsEvolutionBase::TestModeRestoreParticle(FGeometryParticleHandle * Particle)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397979)

<a id="sym-1409127"></a>

## Chaos::FPBDRigidsEvolutionGBF::FPBDRigidsEvolutionGBF

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolutionGBF.h, строка 72 · prototype

```
Chaos::FPBDRigidsEvolutionGBF::FPBDRigidsEvolutionGBF(FPBDRigidsSOAs & InParticles,THandleArray<FChaosPhysicsMaterial> & SolverPhysicsMaterials,const TArray<ISimCallbackObject * > * InMidPhaseModifiers=nullptr,const TArray<ISimCallbackObject * > * InCCDModifiers=nullptr,const TArray<ISimCallbackObject * > * InStrainModifiers=nullptr,const TArray<ISimCallbackObject * > * InCollisionModifiers=nullptr,bool InIsSingleThreaded=false)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398010)

<a id="sym-1409128"></a>

## Chaos::FPBDRigidsEvolutionGBF::~FPBDRigidsEvolutionGBF

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolutionGBF.h, строка 80 · prototype

```
Chaos::FPBDRigidsEvolutionGBF::~FPBDRigidsEvolutionGBF()
```

[Разбор связанной реализации](symbols-1399.md#sym-1398015)

<a id="sym-1409129"></a>

## Chaos::FPBDRigidsEvolutionGBF::SetName

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolutionGBF.h, строка 82 · function

```
void Chaos::FPBDRigidsEvolutionGBF::SetName(const FString & InName)
```

AST · строки 82–86

```
84 Вызывает FPBDRigidsEvolutionBase::SetName(InName)
85 Вызывает CollisionConstraints.SetName(EvolutionName)
```

<a id="sym-1409130"></a>

## Chaos::FPBDRigidsEvolutionGBF::SetPreIntegrateCallback

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolutionGBF.h, строка 88 · function

```
void Chaos::FPBDRigidsEvolutionGBF::SetPreIntegrateCallback(const FPBDRigidsEvolutionCallback & Cb)
```

Выполняет присваивание PreIntegrateCallback из Cb. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 88–91

```
90 Записывает в PreIntegrateCallback значение Cb
```

<a id="sym-1409131"></a>

## Chaos::FPBDRigidsEvolutionGBF::SetPostIntegrateCallback

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolutionGBF.h, строка 93 · function

```
void Chaos::FPBDRigidsEvolutionGBF::SetPostIntegrateCallback(const FPBDRigidsEvolutionCallback & Cb)
```

Выполняет присваивание PostIntegrateCallback из Cb. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 93–96

```
95 Записывает в PostIntegrateCallback значение Cb
```

<a id="sym-1409132"></a>

## Chaos::FPBDRigidsEvolutionGBF::SetPreSolveCallback

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolutionGBF.h, строка 98 · function

```
void Chaos::FPBDRigidsEvolutionGBF::SetPreSolveCallback(const FPBDRigidsEvolutionCallback & Cb)
```

Выполняет присваивание PreSolveCallback из Cb. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 98–101

```
100 Записывает в PreSolveCallback значение Cb
```

<a id="sym-1409133"></a>

## Chaos::FPBDRigidsEvolutionGBF::SetPostSolveCallback

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolutionGBF.h, строка 103 · function

```
void Chaos::FPBDRigidsEvolutionGBF::SetPostSolveCallback(const FPBDRigidsEvolutionCallback & Cb)
```

Выполняет присваивание PostSolveCallback из Cb. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 103–106

```
105 Записывает в PostSolveCallback значение Cb
```

<a id="sym-1409134"></a>

## Chaos::FPBDRigidsEvolutionGBF::SetPostDetectCollisionsCallback

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolutionGBF.h, строка 108 · function

```
void Chaos::FPBDRigidsEvolutionGBF::SetPostDetectCollisionsCallback(const FPBDRigidsEvolutionCallback & Cb)
```

Выполняет присваивание PostDetectCollisionsCallback из Cb. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 108–111

```
110 Записывает в PostDetectCollisionsCallback значение Cb
```

<a id="sym-1409135"></a>

## Chaos::FPBDRigidsEvolutionGBF::SetPreApplyCallback

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolutionGBF.h, строка 114 · function

```
void Chaos::FPBDRigidsEvolutionGBF::SetPreApplyCallback(const FPBDRigidsEvolutionCallback & Cb)
```

Передаёт управление SetPreSolveCallback с аргументами Cb. Сам вызов записан как отдельная инструкция.

AST · строки 114–114

```
114 Вызывает SetPreSolveCallback(Cb)
```

<a id="sym-1409136"></a>

## Chaos::FPBDRigidsEvolutionGBF::SetInternalParticleInitilizationFunction

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolutionGBF.h, строка 116 · function

```
void Chaos::FPBDRigidsEvolutionGBF::SetInternalParticleInitilizationFunction(const FPBDRigidsEvolutionInternalHandleCallback & Cb)
```

Выполняет присваивание InternalParticleInitilization из Cb. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 116–119

```
118 Записывает в InternalParticleInitilization значение Cb
```

<a id="sym-1409137"></a>

## Chaos::FPBDRigidsEvolutionGBF::DoInternalParticleInitilization

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolutionGBF.h, строка 121 · function

```
void Chaos::FPBDRigidsEvolutionGBF::DoInternalParticleInitilization(const FGeometryParticleHandle * OldParticle,FGeometryParticleHandle * NewParticle)
```

AST · строки 121–127

```
123 Если (InternalParticleInitilization)
125   Вызывает InternalParticleInitilization(OldParticle, NewParticle)
```

<a id="sym-1409138"></a>

## Chaos::FPBDRigidsEvolutionGBF::SetIsDeterministic

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolutionGBF.h, строка 129 · prototype

```
void Chaos::FPBDRigidsEvolutionGBF::SetIsDeterministic(const bool bInIsDeterministic)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398007)

<a id="sym-1409139"></a>

## Chaos::FPBDRigidsEvolutionGBF::SetShockPropagationIterations

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolutionGBF.h, строка 131 · prototype

```
void Chaos::FPBDRigidsEvolutionGBF::SetShockPropagationIterations(const int32 InPositionIts,const int32 InVelocityIts)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398008)

<a id="sym-1409140"></a>

## Chaos::FPBDRigidsEvolutionGBF::Advance

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolutionGBF.h, строка 133 · prototype

```
void Chaos::FPBDRigidsEvolutionGBF::Advance(const FReal Dt,const FReal MaxStepDt,const int32 MaxSteps)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397987)

<a id="sym-1409141"></a>

## Chaos::FPBDRigidsEvolutionGBF::AdvanceOneTimeStep

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolutionGBF.h, строка 134 · prototype

```
void Chaos::FPBDRigidsEvolutionGBF::AdvanceOneTimeStep(const FReal dt,const FSubStepInfo & SubStepInfo=FSubStepInfo ())
```

[Разбор связанной реализации](symbols-1398.md#sym-1397988)

<a id="sym-1409142"></a>

## Chaos::FPBDRigidsEvolutionGBF::GetCollisionConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolutionGBF.h, строка 136 · function

```
FCollisionConstraints & Chaos::FPBDRigidsEvolutionGBF::GetCollisionConstraints()
```

Границы Ctags · строки 136–136

```
136 Возвращает CollisionConstraints
```

<a id="sym-1409143"></a>

## Chaos::FPBDRigidsEvolutionGBF::GetCollisionConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolutionGBF.h, строка 137 · function

```
const FCollisionConstraints & Chaos::FPBDRigidsEvolutionGBF::GetCollisionConstraints() const
```

Границы Ctags · строки 137–137

```
137 Возвращает CollisionConstraints
```

<a id="sym-1409144"></a>

## Chaos::FPBDRigidsEvolutionGBF::GetCollisionDetector

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolutionGBF.h, строка 139 · function

```
FCollisionDetector & Chaos::FPBDRigidsEvolutionGBF::GetCollisionDetector()
```

Границы Ctags · строки 139–139

```
139 Возвращает CollisionDetector
```

<a id="sym-1409145"></a>

## Chaos::FPBDRigidsEvolutionGBF::GetCollisionDetector

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolutionGBF.h, строка 140 · function

```
const FCollisionDetector & Chaos::FPBDRigidsEvolutionGBF::GetCollisionDetector() const
```

Границы Ctags · строки 140–140

```
140 Возвращает CollisionDetector
```

<a id="sym-1409146"></a>

## Chaos::FPBDRigidsEvolutionGBF::GetGravityForces

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolutionGBF.h, строка 142 · function

```
FGravityForces & Chaos::FPBDRigidsEvolutionGBF::GetGravityForces()
```

Границы Ctags · строки 142–142

```
142 Возвращает GravityForces
```

<a id="sym-1409147"></a>

## Chaos::FPBDRigidsEvolutionGBF::GetGravityForces

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolutionGBF.h, строка 143 · function

```
const FGravityForces & Chaos::FPBDRigidsEvolutionGBF::GetGravityForces() const
```

Границы Ctags · строки 143–143

```
143 Возвращает GravityForces
```

<a id="sym-1409148"></a>

## Chaos::FPBDRigidsEvolutionGBF::GetRigidClustering

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolutionGBF.h, строка 145 · function

```
const FRigidClustering & Chaos::FPBDRigidsEvolutionGBF::GetRigidClustering() const
```

Границы Ctags · строки 145–145

```
145 Возвращает Clustering
```

<a id="sym-1409149"></a>

## Chaos::FPBDRigidsEvolutionGBF::GetRigidClustering

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolutionGBF.h, строка 146 · function

```
FRigidClustering & Chaos::FPBDRigidsEvolutionGBF::GetRigidClustering()
```

Границы Ctags · строки 146–146

```
146 Возвращает Clustering
```

<a id="sym-1409150"></a>

## Chaos::FPBDRigidsEvolutionGBF::GetJointConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolutionGBF.h, строка 149 · function

```
FPBDJointConstraints & Chaos::FPBDRigidsEvolutionGBF::GetJointConstraints()
```

Границы Ctags · строки 149–149

```
149 Возвращает JointConstraints.LinearConstraints
```

<a id="sym-1409151"></a>

## Chaos::FPBDRigidsEvolutionGBF::GetJointConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolutionGBF.h, строка 151 · function

```
const FPBDJointConstraints & Chaos::FPBDRigidsEvolutionGBF::GetJointConstraints() const
```

Границы Ctags · строки 151–151

```
151 Возвращает JointConstraints.LinearConstraints
```

<a id="sym-1409152"></a>

## Chaos::FPBDRigidsEvolutionGBF::GetJointCombinedConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolutionGBF.h, строка 153 · function

```
FJointConstraints & Chaos::FPBDRigidsEvolutionGBF::GetJointCombinedConstraints()
```

Границы Ctags · строки 153–153

```
153 Возвращает JointConstraints
```

<a id="sym-1409153"></a>

## Chaos::FPBDRigidsEvolutionGBF::GetJointCombinedConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolutionGBF.h, строка 154 · function

```
const FJointConstraints & Chaos::FPBDRigidsEvolutionGBF::GetJointCombinedConstraints() const
```

Границы Ctags · строки 154–154

```
154 Возвращает JointConstraints
```

<a id="sym-1409154"></a>

## Chaos::FPBDRigidsEvolutionGBF::GetSuspensionConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolutionGBF.h, строка 156 · function

```
FPBDSuspensionConstraints & Chaos::FPBDRigidsEvolutionGBF::GetSuspensionConstraints()
```

Границы Ctags · строки 156–156

```
156 Возвращает SuspensionConstraints
```

<a id="sym-1409155"></a>

## Chaos::FPBDRigidsEvolutionGBF::GetSuspensionConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolutionGBF.h, строка 157 · function

```
const FPBDSuspensionConstraints & Chaos::FPBDRigidsEvolutionGBF::GetSuspensionConstraints() const
```

Границы Ctags · строки 157–157

```
157 Возвращает SuspensionConstraints
```

<a id="sym-1409156"></a>

## Chaos::FPBDRigidsEvolutionGBF::GetCharacterGroundConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolutionGBF.h, строка 159 · function

```
FCharacterGroundConstraintContainer & Chaos::FPBDRigidsEvolutionGBF::GetCharacterGroundConstraints()
```

Границы Ctags · строки 159–159

```
159 Возвращает CharacterGroundConstraints
```

<a id="sym-1409157"></a>

## Chaos::FPBDRigidsEvolutionGBF::GetCharacterGroundConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolutionGBF.h, строка 160 · function

```
const FCharacterGroundConstraintContainer & Chaos::FPBDRigidsEvolutionGBF::GetCharacterGroundConstraints() const
```

Границы Ctags · строки 160–160

```
160 Возвращает CharacterGroundConstraints
```

<a id="sym-1409158"></a>

## Chaos::FPBDRigidsEvolutionGBF::SetParticleTransform

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolutionGBF.h, строка 172 · prototype

```
void Chaos::FPBDRigidsEvolutionGBF::SetParticleTransform(FGeometryParticleHandle * InParticle,const FVec3 & InPos,const FRotation3 & InRot,const bool bIsTeleport,const bool bWakeUp=true)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398026)

Комментарий исходника

```
User has moved a particle
Does not change velocity.
Will wake the particle if this is a move (i.e., bIsTeleport is false)
```

<a id="sym-1409159"></a>

## Chaos::FPBDRigidsEvolutionGBF::SetParticleTransformSwept

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolutionGBF.h, строка 179 · prototype

```
void Chaos::FPBDRigidsEvolutionGBF::SetParticleTransformSwept(FGeometryParticleHandle * InParticle,const FVec3 & InPos,const FRotation3 & InRot,const bool bIsTeleport)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398027)

Комментарий исходника

```
Move a particle to a new location with a sweep and stop and the first opposing contact.
Does not change velocity.
Will wake the particle if this is a move (i.e., bIsTeleport is false)
```

<a id="sym-1409160"></a>

## Chaos::FPBDRigidsEvolutionGBF::SetParticleKinematicTarget

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolutionGBF.h, строка 186 · prototype

```
bool Chaos::FPBDRigidsEvolutionGBF::SetParticleKinematicTarget(FGeometryParticleHandle * ParticleHandle,const FKinematicTarget & NewKinematicTarget)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398028)

Комментарий исходника

```
Set the kinematic target for a particle. This will exist for only one tick - a new target must be set for the next tick if required.
If called on a dynamic object, is equivalent to SetParticleTransform with bIsTeleport=false
Returns true if the particle has been added to the moving kinematic particles list or the the active list.
```

<a id="sym-1409161"></a>

## Chaos::FPBDRigidsEvolutionGBF::ApplyParticleTransformCorrectionDelta

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolutionGBF.h, строка 197 · prototype

```
void Chaos::FPBDRigidsEvolutionGBF::ApplyParticleTransformCorrectionDelta(FGeometryParticleHandle * InParticle,const FVec3 & InPosDelta,const FVec3 & InRotDelta,const bool bApplyToConnectedBodies,const bool bInRecalculateFrictionOnConnectedBodies=true,const TArray<FParticleID> & ExcludeConnections=TArray<FParticleID> ())
```

[Разбор связанной реализации](symbols-1399.md#sym-1398033)

Комментарий исходника

```
[EXPERIMENTAL] Apply a momentumless correction to the particle transform, usually as a result of a server correction.
This will shift the particle by the supplied delta and handle updating of friction anchors or anything else that might prevent or undo the shift.
If bApplyToConnectedBodies is true, any particle attached by a joint with locked linear limits will also get moved.
NOTE: must be called prior to Integrate() to be effective.
NOTE: be careful with bApplyToConnectedBodies - only one particle in the connected graph should have ApplyParticleTransformCorrectionDelta called on 
it, otherwise you will get multiple particles trying to recorrect each other leading to very strange behaviour.
Use @param ExcludeConnections to exclude particles from being corrected, this includes particles connected to the excluded particle as long as they are not connected to a non-excluded particle.
```

<a id="sym-1409162"></a>

## Chaos::FPBDRigidsEvolutionGBF::ApplyParticleTransformCorrection

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolutionGBF.h, строка 202 · prototype

```
void Chaos::FPBDRigidsEvolutionGBF::ApplyParticleTransformCorrection(FGeometryParticleHandle * InParticle,const FVec3 & InPos,const FRotation3 & InRot,const bool bApplyToConnectedBodies,const bool bInRecalculateFrictionOnConnectedBodies=true,const TArray<FParticleID> & ExcludeConnections=TArray<FParticleID> ())
```

[Разбор связанной реализации](symbols-1399.md#sym-1398034)

Комментарий исходника

```
[EXPERIMENTAL] Similar to ApplyParticleTransformCorrectionDelta, but supplied an absolute transform to jump to. This is used for snaps.
```

<a id="sym-1409163"></a>

## Chaos::FPBDRigidsEvolutionGBF::ApplySleepOnConnectedParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolutionGBF.h, строка 207 · prototype

```
void Chaos::FPBDRigidsEvolutionGBF::ApplySleepOnConnectedParticles(FGeometryParticleHandle * InParticle)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398037)

Комментарий исходника

```
[EXPERIMENTAL] Apply sleep state on connected particles that are dynamic
```

<a id="sym-1409164"></a>

## Chaos::FPBDRigidsEvolutionGBF::OnParticleMoved

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolutionGBF.h, строка 212 · prototype

```
void Chaos::FPBDRigidsEvolutionGBF::OnParticleMoved(FGeometryParticleHandle * InParticle,const FVec3 & PrevX,const FRotation3 & PrevR,const bool bIsTeleport,const bool bWakeUp=true)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398029)

Комментарий исходника

```
Called when a particle is moved. We need to reset some friction properties, sleeping properties, etc
```

<a id="sym-1409165"></a>

## Chaos::FPBDRigidsEvolutionGBF::SetParticleVelocities

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolutionGBF.h, строка 217 · prototype

```
void Chaos::FPBDRigidsEvolutionGBF::SetParticleVelocities(FGeometryParticleHandle * InParticle,const FVec3 & InV,const FVec3f & InW)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398041)

Комментарий исходника

```
User has changed particle velocity or angular velocity
```

<a id="sym-1409166"></a>

## Chaos::FPBDRigidsEvolutionGBF::SetParticleDynamics

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolutionGBF.h, строка 222 · prototype

```
void Chaos::FPBDRigidsEvolutionGBF::SetParticleDynamics(FPBDRigidParticleHandle * Rigid,const FParticleDynamics & Dynamics)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398031)

Комментарий исходника

```
User has changed particle dynamics
```

<a id="sym-1409167"></a>

## Chaos::FPBDRigidsEvolutionGBF::SetParticleMassProps

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolutionGBF.h, строка 227 · prototype

```
void Chaos::FPBDRigidsEvolutionGBF::SetParticleMassProps(FPBDRigidParticleHandle * Rigid,const FParticleMassProps & MassProperties)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398032)

Комментарий исходника

```
User has changed particle mass properties
```

<a id="sym-1409168"></a>

## Chaos::FPBDRigidsEvolutionGBF::ReloadParticlesCache

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolutionGBF.h, строка 232 · prototype

```
void Chaos::FPBDRigidsEvolutionGBF::ReloadParticlesCache()
```

[Разбор связанной реализации](symbols-1398.md#sym-1397990)

Комментарий исходника

```
Reload the particles cache for all particles where appropriate
```

<a id="sym-1409169"></a>

## Chaos::FPBDRigidsEvolutionGBF::DestroyParticleCollisionsInAllocator

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolutionGBF.h, строка 234 · prototype

```
void Chaos::FPBDRigidsEvolutionGBF::DestroyParticleCollisionsInAllocator(FGeometryParticleHandle * Particle)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398023)

<a id="sym-1409170"></a>

## Chaos::FPBDRigidsEvolutionGBF::DestroyTransientConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolutionGBF.h, строка 236 · prototype

```
void Chaos::FPBDRigidsEvolutionGBF::DestroyTransientConstraints(FGeometryParticleHandle * Particle)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398024)

<a id="sym-1409171"></a>

## Chaos::FPBDRigidsEvolutionGBF::DestroyTransientConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolutionGBF.h, строка 237 · prototype

```
void Chaos::FPBDRigidsEvolutionGBF::DestroyTransientConstraints()
```

[Разбор связанной реализации](symbols-1399.md#sym-1398025)

<a id="sym-1409172"></a>

## Chaos::FPBDRigidsEvolutionGBF::ResetCollisions

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolutionGBF.h, строка 241 · prototype

```
void Chaos::FPBDRigidsEvolutionGBF::ResetCollisions()
```

[Разбор связанной реализации](symbols-1399.md#sym-1398009)

Комментарий исходника

```
Reset the collisions warm starting when resimulate. Ideally we should store
that in the RewindData history but probably too expensive for now
```

<a id="sym-1409173"></a>

## Chaos::FPBDRigidsEvolutionGBF::EndFrame

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolutionGBF.h, строка 243 · function

```
void Chaos::FPBDRigidsEvolutionGBF::EndFrame(FReal Dt)
```

AST · строки 243–249

```
245 Вызывает Particles.GetNonDisabledDynamicView().ParallelFor([&](auto& Particle, int32 Index) { Particle.Acceleration() = FVec3(0); Particle.AngularAcceleration() = FVec3(0); })
```

<a id="sym-1409174"></a>

## Chaos::FPBDRigidsEvolutionGBF::EndFrame::__anond79274bf0102

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolutionGBF.h, строка 245 · function

```
Chaos::FPBDRigidsEvolutionGBF::EndFrame::__anond79274bf0102(auto& Particle, int32 Index)
```

Лямбда AST · строки 245–248

```
245 Захват лямбды — [&]
246 Записывает в Particle.Acceleration() значение FVec3(0)
247 Записывает в Particle.AngularAcceleration() значение FVec3(0)
```

<a id="sym-1409175"></a>

## Chaos::FPBDRigidsEvolutionGBF::ParticleMaterialChanged

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolutionGBF.h, строка 252 · prototype

```
void Chaos::FPBDRigidsEvolutionGBF::ParticleMaterialChanged(FGeometryParticleHandle * Particle)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398042)

Комментарий исходника

```
Called when a the material changes one or more shapes on a particle. Required because collisions cache material properties
```

<a id="sym-1409176"></a>

## Chaos::FPBDRigidsEvolutionGBF::GetFirstClusteredPhysicsMaterial

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolutionGBF.h, строка 254 · prototype

```
const FChaosPhysicsMaterial * Chaos::FPBDRigidsEvolutionGBF::GetFirstClusteredPhysicsMaterial(const FGeometryParticleHandle * Particle) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398044)

<a id="sym-1409177"></a>

## Chaos::FPBDRigidsEvolutionGBF::Integrate

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolutionGBF.h, строка 256 · prototype

```
void Chaos::FPBDRigidsEvolutionGBF::Integrate(FReal Dt)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397996)

<a id="sym-1409178"></a>

## Chaos::FPBDRigidsEvolutionGBF::ApplyKinematicTargets

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolutionGBF.h, строка 258 · prototype

```
void Chaos::FPBDRigidsEvolutionGBF::ApplyKinematicTargets(const FReal Dt,const FReal StepFraction)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397999)

<a id="sym-1409179"></a>

## Chaos::FPBDRigidsEvolutionGBF::Serialize

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolutionGBF.h, строка 260 · prototype

```
void Chaos::FPBDRigidsEvolutionGBF::Serialize(FChaosArchive & Ar)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398016)

<a id="sym-1409180"></a>

## Chaos::FPBDRigidsEvolutionGBF::CreateExternalResimCache

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolutionGBF.h, строка 262 · prototype

```
TUniquePtr<IResimCacheBase> Chaos::FPBDRigidsEvolutionGBF::CreateExternalResimCache() const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398017)

<a id="sym-1409181"></a>

## Chaos::FPBDRigidsEvolutionGBF::SetCurrentStepResimCache

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolutionGBF.h, строка 263 · prototype

```
void Chaos::FPBDRigidsEvolutionGBF::SetCurrentStepResimCache(IResimCacheBase * InCurrentStepResimCache)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398018)

<a id="sym-1409182"></a>

## Chaos::FPBDRigidsEvolutionGBF::GetBroadPhase

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolutionGBF.h, строка 265 · function

```
FSpatialAccelerationBroadPhase & Chaos::FPBDRigidsEvolutionGBF::GetBroadPhase()
```

Границы Ctags · строки 265–265

```
265 Возвращает BroadPhase
```

<a id="sym-1409183"></a>

## Chaos::FPBDRigidsEvolutionGBF::CreateJointConstraint

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolutionGBF.h, строка 268 · prototype

```
FPBDJointConstraintHandle * Chaos::FPBDRigidsEvolutionGBF::CreateJointConstraint(const FParticlePair & InParticlePair,const FPBDJointSettings & InJointSettings)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398019)

Комментарий исходника

```
Create a joint constraint connecting two particles
```

<a id="sym-1409184"></a>

## Chaos::FPBDRigidsEvolutionGBF::DestroyJointConstraint

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolutionGBF.h, строка 271 · prototype

```
void Chaos::FPBDRigidsEvolutionGBF::DestroyJointConstraint(FPBDJointConstraintHandle * InJointHandle)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398020)

Комментарий исходника

```
Destroy a joint constraint
```

<a id="sym-1409185"></a>

## Chaos::FPBDRigidsEvolutionGBF::SetJointConstraintSettings

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolutionGBF.h, строка 275 · prototype

```
FPBDJointConstraintHandle * Chaos::FPBDRigidsEvolutionGBF::SetJointConstraintSettings(FPBDJointConstraintHandle * InJointHandle,const FPBDJointSettings & InJointSettings)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398021)

Комментарий исходника

```
Change the settings of a joint constraint.
NOTE: May recreate the joint which would change the handle pointer. (Currently only when changing linear/non-linear solver type)
```

<a id="sym-1409186"></a>

## Chaos::FPBDRigidsEvolutionGBF::TransferJointConstraintCollisions

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolutionGBF.h, строка 277 · prototype

```
void Chaos::FPBDRigidsEvolutionGBF::TransferJointConstraintCollisions()
```

[Разбор связанной реализации](symbols-1399.md#sym-1398022)

<a id="sym-1409187"></a>

## Chaos::FPBDRigidsEvolutionGBF::ResetVSmoothFromForces

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolutionGBF.h, строка 281 · function

```
void Chaos::FPBDRigidsEvolutionGBF::ResetVSmoothFromForces(TPBDRigidParticleHandleImp<FReal,3,bPersistent> & Particle)
```

AST · строки 281–298

```
283 Объявляет — const FReal SmoothRate = FMath::Clamp(CVars::SmoothedPositionLerpRate, 0.0f, 1.0f);
287 Объявляет — FReal FakeDT = (FReal)1. / (FReal)30.;
288 Если (Particle.LinearImpulseVelocity().IsNearlyZero() == false || Particle.Acceleration().IsNearlyZero() == false)
290   Объявляет — const FVec3 PredictedLinearVelocity = Particle.GetV() + Particle.Acceleration() * FakeDT + Particle.LinearImpulseVelocity();
291   Записывает в Particle.VSmooth() значение FMath::Lerp(Particle.VSmooth(), PredictedLinearVelocity, SmoothRate)
293 Если (Particle.AngularImpulseVelocity().IsNearlyZero() == false || Particle.AngularAcceleration().IsNearlyZero() == false)
295   Объявляет — const FVec3 PredictedAngularVelocity = Particle.GetW() + Particle.AngularAcceleration() * FakeDT + Particle.AngularImpulseVelocity();
296   Записывает в Particle.WSmooth() значение FMath::Lerp(Particle.WSmooth(), PredictedAngularVelocity, SmoothRate)
```

<a id="sym-1409188"></a>

## Chaos::FPBDRigidsEvolutionGBF::Integrate

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolutionGBF.h, строка 302 · function

```
void Chaos::FPBDRigidsEvolutionGBF::Integrate(const TParticleView & InParticles,FReal Dt)
```

Передаёт управление Integrate с аргументами Dt. Сам вызов записан как отдельная инструкция.

AST · строки 302–302

```
302 Вызывает Integrate(Dt)
```

<a id="sym-1409189"></a>

## Chaos::FPBDRigidsEvolutionGBF::WaitIntegrationComplete

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolutionGBF.h, строка 305 · prototype

```
UE_INTERNAL void Chaos::FPBDRigidsEvolutionGBF::WaitIntegrationComplete()
```

Комментарий исходника

```
Internal used only
```

<a id="sym-1409190"></a>

## Chaos::FPBDRigidsEvolutionGBF::AdvanceOneTimeStepImpl

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolutionGBF.h, строка 309 · prototype

```
void Chaos::FPBDRigidsEvolutionGBF::AdvanceOneTimeStepImpl(const FReal Dt,const FSubStepInfo & SubStepInfo)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397994)

<a id="sym-1409191"></a>

## Chaos::FPBDRigidsEvolutionGBF::ApplyMidPhaseModifier

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolutionGBF.h, строка 311 · prototype

```
void Chaos::FPBDRigidsEvolutionGBF::ApplyMidPhaseModifier(FReal Dt)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398006)

<a id="sym-1409192"></a>

## Chaos::FPBDRigidsEvolutionGBF::ApplyParticleTransformCorrectionImpl

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolutionGBF.h, строка 314 · prototype

```
void Chaos::FPBDRigidsEvolutionGBF::ApplyParticleTransformCorrectionImpl(FGeometryParticleHandle * InParticle,const FRigidTransform3 & InTransform,const bool bInRecalculateFriction=true)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398035)

Комментарий исходника

```
Update the particle transform and fix collision anchors (used by client corrections)
```

<a id="sym-1409193"></a>

## Chaos::FPBDRigidsEvolutionGBF::GetConnectedParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolutionGBF.h, строка 318 · prototype

```
TArray<FGeometryParticleHandle * > Chaos::FPBDRigidsEvolutionGBF::GetConnectedParticles(FGeometryParticleHandle * InParticle,const TArray<FParticleID> & ExcludeConnections=TArray<FParticleID> ())
```

[Разбор связанной реализации](symbols-1399.md#sym-1398038)

Комментарий исходника

```
Get all the particles that are connected to InParticle by a joint with locked position limits
Use @param ExcludeConnections to exclude particles, this includes particles connected to the excluded particle as long as they are not connected to a non-excluded particle.
```

<a id="sym-1409194"></a>

## Chaos::FPBDRigidsEvolutionGBF::UpdateInertiaConditioning

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolutionGBF.h, строка 320 · prototype

```
void Chaos::FPBDRigidsEvolutionGBF::UpdateInertiaConditioning()
```

[Разбор связанной реализации](symbols-1399.md#sym-1398045)

<a id="sym-1409195"></a>

## Chaos::FPBDRigidsEvolutionGBF::GetCurrentStepResimCache

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolutionGBF.h, строка 322 · function

```
FEvolutionResimCache * Chaos::FPBDRigidsEvolutionGBF::GetCurrentStepResimCache()
```

AST · строки 322–325

```
324 Возвращает CurrentStepResimCacheImp
```

<a id="sym-1409196"></a>

## Chaos::FPBDRigidsEvolutionGBF::UpdateCollisionSolverType

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolutionGBF.h, строка 327 · prototype

```
void Chaos::FPBDRigidsEvolutionGBF::UpdateCollisionSolverType()
```

[Разбор связанной реализации](symbols-1398.md#sym-1397993)

<a id="sym-1409197"></a>

## Chaos::FPBDRigidsEvolutionGBF::DispatchKinematicTargetsTasks

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolutionGBF.h, строка 330 · prototype

```
void Chaos::FPBDRigidsEvolutionGBF::DispatchKinematicTargetsTasks(int32 DispatchBatchIndex,int32 NumParticles,FReal Dt,FReal StepFraction,bool IsLastStep,LambdaType ReturnHandle)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398004)

<a id="sym-1409198"></a>

## Chaos::FPBDRigidsEvolutionGBF::TestModeResetCollisions

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolutionGBF.h, строка 364 · prototype

```
void Chaos::FPBDRigidsEvolutionGBF::TestModeResetCollisions()
```

[Разбор связанной реализации](symbols-1399.md#sym-1398046)

<a id="sym-1409199"></a>

## Chaos::FPBDRigidsEvolutionGBF::SetDebugDrawScene

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsEvolutionGBF.h, строка 369 · prototype

```
void Chaos::FPBDRigidsEvolutionGBF::SetDebugDrawScene(const ChaosDD::Private::FChaosDDScenePtr & InCDDScene)
```

[Разбор связанной реализации](symbols-1398.md#sym-1397989)

<a id="sym-1409200"></a>

## Chaos::Private::ReorderParticleView

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 21 · function

```
void Chaos::Private::ReorderParticleView(TArrayView<FPBDRigidParticleHandle * > & ParticlesView,const CategoryFunc & CategoryTrigger,int32 & CategoryOffset)
```

AST · строки 21–35

```
23 Объявляет — const int32 NumParticles = ParticlesView.Num();
24 Цикл — for (int32 ParticleIndex = CategoryOffset; ParticleIndex < NumParticles; ++ParticleIndex)
26   Если (CategoryTrigger(ParticlesView[ParticleIndex]))
28     Если (ParticleIndex != CategoryOffset)
30       Вызывает Swap(ParticlesView[ParticleIndex], ParticlesView[CategoryOffset])
32     Операция — ++CategoryOffset
```

<a id="sym-1409201"></a>

## Chaos::GetParticleDebugName

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 41 · function

```
const FString & Chaos::GetParticleDebugName(const TParticleType & Particle)
```

Границы Ctags · строки 41–49

```
43 Ветка препроцессора — #if CHAOS_DEBUG_NAME
44   Возвращает *Particle.DebugName()
45   Ветка препроцессора — #else
46     Объявляет — static const FString SNoDebugNames = "<UNKNOWN>";
47     Возвращает SNoDebugNames
```

<a id="sym-1409202"></a>

## Chaos::IParticleUniqueIndices::~IParticleUniqueIndices

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 54 · prototype

```
Chaos::IParticleUniqueIndices::~IParticleUniqueIndices()
```

Явное объявление · строки 54–54

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1409203"></a>

## Chaos::IParticleUniqueIndices::GenerateUniqueIdx

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 55 · prototype

```
FUniqueIdx Chaos::IParticleUniqueIndices::GenerateUniqueIdx()
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1409204"></a>

## Chaos::IParticleUniqueIndices::ReleaseIdx

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 56 · prototype

```
void Chaos::IParticleUniqueIndices::ReleaseIdx(FUniqueIdx Unique)
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1409205"></a>

## Chaos::FParticleUniqueIndicesMultithreaded::FParticleUniqueIndicesMultithreaded

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 62 · function

```
Chaos::FParticleUniqueIndicesMultithreaded::FParticleUniqueIndicesMultithreaded()
```

AST · строки 62–67

```
63 Инициализирует — : Block(0)
66 Вызывает AddPageAndAcquireNextId(/*bAcquireNextId = */ false)
```

<a id="sym-1409206"></a>

## Chaos::FParticleUniqueIndicesMultithreaded::GenerateUniqueIdx

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 69 · function

```
FUniqueIdx Chaos::FParticleUniqueIndicesMultithreaded::GenerateUniqueIdx()
```

AST · строки 69–93

```
71 Цикл с условием — while(true)
73   Если (FUniqueIdx* Idx = FreeIndices.Pop())
75     Возвращает *Idx
80   Если (FPlatformAtomics::InterlockedCompareExchange(&Block,1,0) == 0)
83     Объявляет — FUniqueIdx RetIdx = FUniqueIdx(AddPageAndAcquireNextId(/*bAcquireNextId =*/ true));
86     Цикл с условием — while(FPlatformAtomics::InterlockedCompareExchange(&Block,0,1) != 1)
90     Возвращает RetIdx
```

<a id="sym-1409207"></a>

## Chaos::FParticleUniqueIndicesMultithreaded::ReleaseIdx

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 95 · function

```
void Chaos::FParticleUniqueIndicesMultithreaded::ReleaseIdx(FUniqueIdx Unique)
```

AST · строки 95–102

```
97 Вызывает ensure(Unique.IsValid())
98 Объявляет — int32 PageIdx = Unique.Idx / IndicesPerPage;
99 Объявляет — int32 Entry = Unique.Idx % IndicesPerPage;
100 Объявляет — FUniqueIdxPage& Page = *Pages[PageIdx];
101 Вызывает FreeIndices.Push(&Page.Indices[Entry])
```

<a id="sym-1409208"></a>

## Chaos::FParticleUniqueIndicesMultithreaded::~FParticleUniqueIndicesMultithreaded

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 104 · function

```
Chaos::FParticleUniqueIndicesMultithreaded::~FParticleUniqueIndicesMultithreaded()
```

AST · строки 104–110

```
107 Цикл с условием — while(FreeIndices.Pop())
```

<a id="sym-1409209"></a>

## Chaos::FParticleUniqueIndicesMultithreaded::AddPageAndAcquireNextId

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 114 · function

```
int32 Chaos::FParticleUniqueIndicesMultithreaded::AddPageAndAcquireNextId(bool bAcquireNextIdx)
```

AST · строки 114–131

```
117 Объявляет — TUniquePtr<FUniqueIdxPage> Page = MakeUnique<FUniqueIdxPage>();
118 Объявляет — const int32 PageIdx = Pages.Num();
119 Объявляет — int32 FirstIdxInPage = PageIdx * IndicesPerPage;
120 Записывает в Page->Indices[0] значение FUniqueIdx(FirstIdxInPage)
123 Цикл — for(int32 Count = bAcquireNextIdx ? 1 : 0; Count < IndicesPerPage; Count++)
125   Записывает в Page->Indices[Count] значение FUniqueIdx(FirstIdxInPage + Count)
126   Вызывает FreeIndices.Push(&Page->Indices[Count])
129 Вызывает Pages.Emplace(MoveTemp(Page))
130 Возвращает bAcquireNextIdx ? FirstIdxInPage : INDEX_NONE
```

<a id="sym-1409210"></a>

## Chaos::TParticleMapArray::TParticleMapArray

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 154 · function

```
Chaos::TParticleMapArray::TParticleMapArray()
```

AST · строки 154–157

```
155 Инициализирует — : ContainerListMask(EGeometryParticleListMask::None)
156 Пустое тело функции.
```

<a id="sym-1409211"></a>

## Chaos::TParticleMapArray::Reset

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 159 · function

```
void Chaos::TParticleMapArray::Reset()
```

AST · строки 159–163

```
161 Вызывает ParticleToIndex.Reset()
162 Вызывает ParticleArray.Reset()
```

<a id="sym-1409212"></a>

## Chaos::TParticleMapArray::Contains

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 165 · function

```
bool Chaos::TParticleMapArray::Contains(const TParticleType * Particle) const
```

Возвращает результат ParticleToIndex.Contains с аргументами Particle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 165–168

```
167 Возвращает ParticleToIndex.Contains(Particle)
```

<a id="sym-1409213"></a>

## Chaos::TParticleMapArray::HasValidType

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 171 · function

```
bool Chaos::TParticleMapArray::HasValidType(FPBDRigidParticleHandle * ParticleHandle)
```

AST · строки 171–174

```
173 Возвращает ParticleHandle && (ParticleHandle->GetParticleType() >= TParticleType::StaticType())
```

<a id="sym-1409214"></a>

## Chaos::TParticleMapArray::Insert

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 177 · function

```
void Chaos::TParticleMapArray::Insert(const TArrayView<FPBDRigidParticleHandle * > & ParticlesToInsert)
```

AST · строки 177–209

```
179 Если (ParticlesToInsert.IsEmpty())
181   Завершает вызов без значения
183 Объявляет — TArray<bool> Contains;
184 Вызывает Contains.AddZeroed(ParticlesToInsert.Num())
187 Объявляет — int32 NextIdx = ParticleArray.Num();
188 Цикл — for (int32 Idx = 0; Idx < ParticlesToInsert.Num(); ++Idx)
190   Если (HasValidType(ParticlesToInsert[Idx]))
192     Объявляет — TParticleType* Particle = static_cast<TParticleType*>(ParticlesToInsert[Idx]);
193     Записывает в Contains[Idx] значение ParticleToIndex.Contains(Particle)
194     Если (!Contains[Idx])
196       Вызывает ParticleToIndex.Add(Particle, NextIdx++)
200 Вызывает ParticleArray.Reserve(ParticleArray.Num() + NextIdx - ParticleArray.Num())
201 Цикл — for (int32 Idx = 0; Idx < ParticlesToInsert.Num(); ++Idx)
203   Если (!Contains[Idx] && HasValidType(ParticlesToInsert[Idx]))
205     Объявляет — TParticleType* Particle = static_cast<TParticleType*>(ParticlesToInsert[Idx]);
206     Вызывает ParticleArray.Add(Particle)
```

<a id="sym-1409215"></a>

## Chaos::TParticleMapArray::Insert

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 211 · function

```
void Chaos::TParticleMapArray::Insert(TParticleType * Particle)
```

AST · строки 211–218

```
213 Если (ParticleToIndex.Contains(Particle) == false)
215   Вызывает ParticleToIndex.Add(Particle, ParticleArray.Num())
216   Вызывает ParticleArray.Add(Particle)
```

<a id="sym-1409216"></a>

## Chaos::TParticleMapArray::Remove

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 221 · function

```
void Chaos::TParticleMapArray::Remove(const TArrayView<FPBDRigidParticleHandle * > & ParticlesToRemove)
```

AST · строки 221–246

```
223 Если (ParticlesToRemove.IsEmpty())
225   Завершает вызов без значения
227 Цикл — for (int32 Idx = 0; Idx < ParticlesToRemove.Num(); ++Idx)
229   Если (HasValidType(ParticlesToRemove[Idx]))
231     Объявляет — const TParticleType* Particle = static_cast<TParticleType*>(ParticlesToRemove[Idx]);
232     Если (int32* IdxPtr = ParticleToIndex.Find(Particle))
234       Объявляет — int32 ParticleIdx = *IdxPtr;
235       Вызывает ParticleArray.RemoveAtSwap(ParticleIdx, EAllowShrinking::No)
236       Если (ParticleIdx < ParticleArray.Num())
239         Записывает в ParticleToIndex[ParticleArray[ParticleIdx]] значение ParticleIdx
241       Вызывает ParticleToIndex.Remove(Particle)
245 Вызывает ParticleArray.Shrink()
```

<a id="sym-1409217"></a>

## Chaos::TParticleMapArray::Remove

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 248 · function

```
void Chaos::TParticleMapArray::Remove(TParticleType * Particle)
```

AST · строки 248–261

```
250 Если (int32* IdxPtr = ParticleToIndex.Find(Particle))
252   Объявляет — int32 Idx = *IdxPtr;
253   Вызывает ParticleArray.RemoveAtSwap(Idx)
254   Если (Idx < ParticleArray.Num())
257     Записывает в ParticleToIndex[ParticleArray[Idx]] значение Idx
259   Вызывает ParticleToIndex.Remove(Particle)
```

<a id="sym-1409218"></a>

## Chaos::TParticleMapArray::Serialize

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 263 · function

```
void Chaos::TParticleMapArray::Serialize(FChaosArchive & Ar)
```

AST · строки 263–273

```
265 Объявляет — TArray<TSerializablePtr<TParticleType>>& SerializableArray = AsAlwaysSerializableArray(ParticleArray);
266 Операция — Ar << SerializableArray
268 Объявляет — int32 Idx = 0;
269 Перебор — for (auto Particle : ParticleArray)
271   Вызывает ParticleToIndex.Add(Particle, Idx++)
```

<a id="sym-1409219"></a>

## Chaos::TParticleMapArray::GetArray

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 275 · function

```
const TArray<TParticleType * > & Chaos::TParticleMapArray::GetArray() const
```

Границы Ctags · строки 275–275

```
275 Возвращает ParticleArray
```

<a id="sym-1409220"></a>

## Chaos::TParticleMapArray::GetArray

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 276 · function

```
TArray<TParticleType * > & Chaos::TParticleMapArray::GetArray()
```

Границы Ctags · строки 276–276

```
276 Возвращает ParticleArray
```

<a id="sym-1409221"></a>

## Chaos::TParticleMapArray::SetContainerListMask

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 278 · function

```
void Chaos::TParticleMapArray::SetContainerListMask(const EGeometryParticleListMask InMask)
```

Выполняет присваивание ContainerListMask из InMask. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 278–278

```
278 Записывает в ContainerListMask значение InMask
```

<a id="sym-1409222"></a>

## Chaos::TParticleMapArray::GetContainerListMask

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 279 · function

```
EGeometryParticleListMask Chaos::TParticleMapArray::GetContainerListMask() const
```

AST · строки 279–279

```
279 Возвращает ContainerListMask
```

<a id="sym-1409223"></a>

## Chaos::TParticleArray::TParticleArray

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 296 · function

```
Chaos::TParticleArray::TParticleArray()
```

AST · строки 296–299

```
297 Инициализирует — : ContainerListMask(EGeometryParticleListMask::None)
298 Пустое тело функции.
```

<a id="sym-1409224"></a>

## Chaos::TParticleArray::Reset

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 301 · function

```
void Chaos::TParticleArray::Reset()
```

Передаёт управление ParticleArray.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 301–304

```
303 Вызывает ParticleArray.Reset()
```

<a id="sym-1409225"></a>

## Chaos::TParticleArray::Contains

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 306 · function

```
bool Chaos::TParticleArray::Contains(const TParticleType * Particle) const
```

Возвращает результат ParticleArray.Contains с аргументами Particle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 306–309

```
308 Возвращает ParticleArray.Contains(Particle)
```

<a id="sym-1409226"></a>

## Chaos::TParticleArray::Insert

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 311 · function

```
void Chaos::TParticleArray::Insert(TParticleType * Particle)
```

Передаёт управление ParticleArray.Add с аргументами Particle. Сам вызов записан как отдельная инструкция.

AST · строки 311–314

```
313 Вызывает ParticleArray.Add(Particle)
```

<a id="sym-1409227"></a>

## Chaos::TParticleArray::Remove

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 316 · function

```
void Chaos::TParticleArray::Remove(TParticleType * Particle)
```

Передаёт управление ParticleArray.Remove с аргументами Particle. Сам вызов записан как отдельная инструкция.

AST · строки 316–319

```
318 Вызывает ParticleArray.Remove(Particle)
```

<a id="sym-1409228"></a>

## Chaos::TParticleArray::GetArray

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 321 · function

```
const TArray<TParticleType * > & Chaos::TParticleArray::GetArray() const
```

Границы Ctags · строки 321–321

```
321 Возвращает ParticleArray
```

<a id="sym-1409229"></a>

## Chaos::TParticleArray::GetArray

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 322 · function

```
TArray<TParticleType * > & Chaos::TParticleArray::GetArray()
```

Границы Ctags · строки 322–322

```
322 Возвращает ParticleArray
```

<a id="sym-1409230"></a>

## Chaos::TParticleArray::SetContainerListMask

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 324 · function

```
void Chaos::TParticleArray::SetContainerListMask(const EGeometryParticleListMask InMask)
```

Выполняет присваивание ContainerListMask из InMask. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 324–324

```
324 Записывает в ContainerListMask значение InMask
```

<a id="sym-1409231"></a>

## Chaos::TParticleArray::GetContainerListMask

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 325 · function

```
EGeometryParticleListMask Chaos::TParticleArray::GetContainerListMask() const
```

AST · строки 325–325

```
325 Возвращает ContainerListMask
```

<a id="sym-1409232"></a>

## Chaos::FPBDRigidsSOAs::FPBDRigidsSOAs

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 335 · function

```
Chaos::FPBDRigidsSOAs::FPBDRigidsSOAs(IParticleUniqueIndices & InUniqueIndices)
```

AST · строки 335–359

```
336 Инициализирует — : UniqueIndices(InUniqueIndices)
338 Ветка препроцессора — #if CHAOS_DETERMINISTIC
339   Записывает в BiggestParticleID значение 0
342 Записывает в StaticParticles значение MakeUnique<FGeometryParticles>()
343 Записывает в StaticDisabledParticles значение MakeUnique<FGeometryParticles>()
345 Записывает в KinematicParticles значение MakeUnique<FKinematicGeometryParticles>()
346 Записывает в KinematicDisabledParticles значение MakeUnique<FKinematicGeometryParticles>()
348 Записывает в DynamicDisabledParticles значение MakeUnique<FPBDRigidParticles>()
349 Записывает в DynamicParticles значение MakeUnique<FPBDRigidParticles>()
350 Записывает в DynamicKinematicParticles значение MakeUnique<FPBDRigidParticles>()
352 Записывает в ClusteredParticles значение MakeUnique<FPBDRigidClusteredParticles>()
354 Записывает в GeometryCollectionParticles значение MakeUnique<TPBDGeometryCollectionParticles<FReal, 3>>()
356 Вызывает SetContainerListMasks()
358 Вызывает UpdateViews()
```

<a id="sym-1409233"></a>

## Chaos::FPBDRigidsSOAs::FPBDRigidsSOAs

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 361 · prototype

```
Chaos::FPBDRigidsSOAs::FPBDRigidsSOAs(const FPBDRigidsSOAs &)
```

Явное объявление · строки 361–361

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1409234"></a>

## Chaos::FPBDRigidsSOAs::FPBDRigidsSOAs

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 362 · prototype

```
Chaos::FPBDRigidsSOAs::FPBDRigidsSOAs(FPBDRigidsSOAs && Other)
```

Явное объявление · строки 362–362

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1409235"></a>

## Chaos::FPBDRigidsSOAs::~FPBDRigidsSOAs

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 364 · function

```
Chaos::FPBDRigidsSOAs::~FPBDRigidsSOAs()
```

AST · строки 364–369

```
367 Записывает в ClusteredParticles->RemoveParticleBehavior() значение ERemoveParticleBehavior::RemoveAtSwap
368 Записывает в GeometryCollectionParticles->RemoveParticleBehavior() значение ERemoveParticleBehavior::RemoveAtSwap
```

<a id="sym-1409236"></a>

## Chaos::FPBDRigidsSOAs::Reset

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 371 · function

```
void Chaos::FPBDRigidsSOAs::Reset()
```

Передаёт управление check с аргументами 0. Сам вызов записан как отдельная инструкция.

AST · строки 371–374

```
373 Вызывает check(0)
```

<a id="sym-1409237"></a>

## Chaos::FPBDRigidsSOAs::ShrinkArrays

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 376 · function

```
void Chaos::FPBDRigidsSOAs::ShrinkArrays(const float MaxSlackFraction,const int32 MinSlack)
```

AST · строки 376–391

```
378 Вызывает StaticParticles->ShrinkArrays(MaxSlackFraction, MinSlack)
379 Вызывает StaticDisabledParticles->ShrinkArrays(MaxSlackFraction, MinSlack)
381 Вызывает KinematicParticles->ShrinkArrays(MaxSlackFraction, MinSlack)
382 Вызывает KinematicDisabledParticles->ShrinkArrays(MaxSlackFraction, MinSlack)
384 Вызывает DynamicDisabledParticles->ShrinkArrays(MaxSlackFraction, MinSlack)
385 Вызывает DynamicParticles->ShrinkArrays(MaxSlackFraction, MinSlack)
386 Вызывает DynamicKinematicParticles->ShrinkArrays(MaxSlackFraction, MinSlack)
388 Вызывает ClusteredParticles->ShrinkArrays(MaxSlackFraction, MinSlack)
390 Вызывает GeometryCollectionParticles->ShrinkArrays(MaxSlackFraction, MinSlack)
```

<a id="sym-1409238"></a>

## Chaos::FPBDRigidsSOAs::UpdateDirtyViews

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 393 · function

```
void Chaos::FPBDRigidsSOAs::UpdateDirtyViews()
```

Передаёт управление UpdateViews без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 393–397

```
396 Вызывает UpdateViews()
```

<a id="sym-1409239"></a>

## Chaos::FPBDRigidsSOAs::CreateStaticParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 399 · function

```
TArray<FGeometryParticleHandle * > Chaos::FPBDRigidsSOAs::CreateStaticParticles(int32 NumParticles,const FUniqueIdx * ExistingIndices=nullptr,const FGeometryParticleParameters & Params=FGeometryParticleParameters ())
```

AST · строки 399–406

```
401 Вызывает LLM_SCOPE_BYNAME(TEXT("Physics/StaticParticles"))
403 Объявляет — auto Results = CreateParticlesHelper<FGeometryParticleHandle>(NumParticles, ExistingIndices, Params.bDisabled ? StaticDisabledParticles : StaticParticles, Params);
404 Вызывает UpdateViews()
405 Возвращает Results
```

<a id="sym-1409240"></a>

## Chaos::FPBDRigidsSOAs::CreateKinematicParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 407 · function

```
TArray<FKinematicGeometryParticleHandle * > Chaos::FPBDRigidsSOAs::CreateKinematicParticles(int32 NumParticles,const FUniqueIdx * ExistingIndices=nullptr,const FKinematicGeometryParticleParameters & Params=FKinematicGeometryParticleParameters ())
```

AST · строки 407–414

```
409 Вызывает LLM_SCOPE_BYNAME(TEXT("Physics/KinematicParticles"))
411 Объявляет — auto Results = CreateParticlesHelper<FKinematicGeometryParticleHandle>(NumParticles, ExistingIndices, Params.bDisabled ? KinematicDisabledParticles : KinematicParticles, Params);
412 Вызывает UpdateViews()
413 Возвращает Results
```

<a id="sym-1409241"></a>

## Chaos::FPBDRigidsSOAs::CreateDynamicParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 415 · function

```
TArray<FPBDRigidParticleHandle * > Chaos::FPBDRigidsSOAs::CreateDynamicParticles(int32 NumParticles,const FUniqueIdx * ExistingIndices=nullptr,const FPBDRigidParticleParameters & Params=FPBDRigidParticleParameters ())
```

AST · строки 415–427

```
417 Вызывает LLM_SCOPE_BYNAME(TEXT("Physics/DynamicParticles"))
419 Объявляет — auto Results = CreateParticlesHelper<FPBDRigidParticleHandle>(NumParticles, ExistingIndices, Params.bDisabled ? DynamicDisabledParticles : DynamicParticles, Params);
419 Операция — ;
421 Если (!Params.bStartSleeping)
423   Вызывает AddToActiveArray(Results)
425 Вызывает UpdateViews()
426 Возвращает Results
```

<a id="sym-1409242"></a>

## Chaos::FPBDRigidsSOAs::CreateGeometryCollectionParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 428 · function

```
TArray<TPBDGeometryCollectionParticleHandle<FReal,3> * > Chaos::FPBDRigidsSOAs::CreateGeometryCollectionParticles(int32 NumParticles,const FUniqueIdx * ExistingIndices=nullptr,const FPBDRigidParticleParameters & Params=FPBDRigidParticleParameters ())
```

AST · строки 428–454

```
430 Вызывает LLM_SCOPE_BYNAME(TEXT("Physics/GeometryCollectionParticles"))
432 Объявляет — TArray<TPBDGeometryCollectionParticleHandle<FReal, 3>*> Results = CreateParticlesHelper<TPBDGeometryCollectionParticleHandle<FReal, 3>>( NumParticles, ExistingIndices, GeometryCollectionParticles, Params);
434 Перебор — for (auto* Handle : Results)
436   Если (Params.bStartSleeping)
438     Вызывает Handle->SetObjectStateLowLevel(Chaos::EObjectStateType::Sleeping)
439     Вызывает Handle->SetSleeping(true)
441   Иначе
443     Вызывает Handle->SetObjectStateLowLevel(Chaos::EObjectStateType::Dynamic)
444     Вызывает Handle->SetSleeping(false)
446   Если (!Params.bDisabled)
448     Вызывает InsertGeometryCollectionParticle(Handle)
451 Вызывает UpdateViews()
453 Возвращает Results
```

<a id="sym-1409243"></a>

## Chaos::FPBDRigidsSOAs::CreateClusteredParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 457 · function

```
TArray<FPBDRigidClusteredParticleHandle * > Chaos::FPBDRigidsSOAs::CreateClusteredParticles(int32 NumParticles,const FUniqueIdx * ExistingIndices=nullptr,const FPBDRigidParticleParameters & Params=FPBDRigidParticleParameters ())
```

AST · строки 457–476

```
459 Вызывает LLM_SCOPE_BYNAME(TEXT("Physics/ClusteredParticles"))
461 Объявляет — auto NewClustered = CreateParticlesHelper<FPBDRigidClusteredParticleHandle>(NumParticles, ExistingIndices, ClusteredParticles, Params);
463 Если (!Params.bDisabled)
465   Вызывает InsertClusteredParticles(NewClustered)
468 Если (!Params.bStartSleeping)
470   Вызывает AddToActiveArray(reinterpret_cast<TArray<FPBDRigidParticleHandle*>&>(NewClustered))
473 Вызывает UpdateViews()
475 Возвращает NewClustered
```

<a id="sym-1409244"></a>

## Chaos::FPBDRigidsSOAs::ClearTransientDirty

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 478 · function

```
void Chaos::FPBDRigidsSOAs::ClearTransientDirty()
```

Передаёт управление TransientDirtyMapArray.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 478–481

```
480 Вызывает TransientDirtyMapArray.Reset()
```

<a id="sym-1409245"></a>

## Chaos::FPBDRigidsSOAs::MarkTransientDirtyParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 482 · function

```
void Chaos::FPBDRigidsSOAs::MarkTransientDirtyParticles(TArrayView<FPBDRigidParticleHandle * > & RigidParticles,const bool bUpdateViews=true)
```

AST · строки 482–510

```
484 Если (!RigidParticles.IsEmpty())
486   Объявляет — int32 ParticleOffset = 0;
489   Вызывает Private::ReorderParticleView(RigidParticles, [this](FPBDRigidParticleHandle* RigidParticle) -> bool { return (!ActiveParticlesMapArray.Contains(RigidParticle) && !MovingKinematicsMapArray.Contains(RigidParticle));},ParticleOffset)
492   Объявляет — const int32 NumTransients = ParticleOffset;
493   Если (NumTransients > 0)
496     Объявляет — TArrayView<FPBDRigidParticleHandle*> TransientParticles(&RigidParticles[0], NumTransients);
497     Вызывает AddToList(TransientParticles, TransientDirtyMapArray)
499     Перебор — for (FPBDRigidParticleHandle* Particle : TransientParticles)
501       Вызывает CheckParticleViewMask(Particle)
504     Если (bUpdateViews)
506       Вызывает UpdateViews()
```

<a id="sym-1409246"></a>

## Chaos::FPBDRigidsSOAs::MarkTransientDirtyParticles::__anon6e480f010102

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 490 · function

```
bool Chaos::FPBDRigidsSOAs::MarkTransientDirtyParticles::__anon6e480f010102(FPBDRigidParticleHandle* RigidParticle)
```

Лямбда AST · строки 490–490

```
489 Захват лямбды — [this]
490 Возвращает (!ActiveParticlesMapArray.Contains(RigidParticle) && !MovingKinematicsMapArray.Contains(RigidParticle))
```

<a id="sym-1409247"></a>

## Chaos::FPBDRigidsSOAs::MarkTransientDirtyParticle

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 515 · function

```
void Chaos::FPBDRigidsSOAs::MarkTransientDirtyParticle(FGeometryParticleHandle * GeometryParticle,const bool bUpdateViews=true)
```

AST · строки 515–522

```
517 Если (FPBDRigidParticleHandle* RigidParticle = GeometryParticle->CastToRigidParticle())
519   Объявляет — TArrayView<FPBDRigidParticleHandle*> RigidParticles(&RigidParticle, 1);
520   Вызывает MarkTransientDirtyParticles(RigidParticles, bUpdateViews)
```

<a id="sym-1409248"></a>

## Chaos::FPBDRigidsSOAs::DestroyParticle

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 524 · function

```
void Chaos::FPBDRigidsSOAs::DestroyParticle(FGeometryParticleHandle * Particle)
```

AST · строки 524–575

```
526 Если (bResimulating)
528   Вызывает RemoveFromList(Particle, ResimStaticParticles)
529   Объявляет — FKinematicGeometryParticleHandle* Kinematic = Particle->CastToKinematicParticle();
530   Если (Kinematic)
532     Вызывает RemoveFromList(Kinematic, ResimKinematicParticles)
536 Вызывает CVD_TRACE_PARTICLE_DESTROYED(Particle)
538 Объявляет — auto PBDRigid = Particle->CastToRigidParticle();
539 Если (PBDRigid)
541   Если (bResimulating)
543     Вызывает RemoveFromList(PBDRigid, ResimDynamicParticles)
544     Вызывает RemoveFromList(PBDRigid, ResimDynamicKinematicParticles)
547   Вызывает RemoveFromActiveArray(PBDRigid, /*bStillDirty=*/ false)
548   Вызывает RemoveFromList(PBDRigid, MovingKinematicsMapArray)
550   Если (TPBDGeometryCollectionParticleHandle<FReal, 3>* GCHandle = Particle->CastToGeometryCollection())
552     Вызывает RemoveGeometryCollectionParticle(GCHandle)
554   Иначе
554     Если (FPBDRigidClusteredParticleHandle* PBDRigidClustered = Particle->CastToClustered())
556       Вызывает RemoveClusteredParticle(PBDRigidClustered)
561   Вызывает GetDynamicParticles().GetSleepDataLock().WriteLock()
562   Объявляет — TArray<TSleepData<FReal, 3>>& SleepData = GetDynamicParticles().GetSleepData();
564   Вызывает SleepData.RemoveAllSwap([Particle](TSleepData<FReal, 3>& Entry) { return Entry.Particle == Particle; })
569   Вызывает GetDynamicParticles().GetSleepDataLock().WriteUnlock()
572 Вызывает ParticleHandles.DestroyHandleSwap(Particle)
574 Вызывает UpdateViews()
```

<a id="sym-1409249"></a>

## Chaos::FPBDRigidsSOAs::DestroyParticle::__anon6e480f010202

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 565 · function

```
Chaos::FPBDRigidsSOAs::DestroyParticle::__anon6e480f010202(TSleepData<FReal, 3>& Entry)
```

Лямбда AST · строки 565–567

```
564 Захват лямбды — [Particle]
566 Возвращает Entry.Particle == Particle
```

<a id="sym-1409250"></a>

## Chaos::FPBDRigidsSOAs::DisableParticle

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 580 · function

```
void Chaos::FPBDRigidsSOAs::DisableParticle(FGeometryParticleHandle * Particle)
```

AST · строки 580–625

```
585 Если (auto PBDRigid = Particle->CastToRigidParticle())
587   Вызывает PBDRigid->SetDisabled(true)
588   Вызывает PBDRigid->SetVf(FVec3f(0))
589   Вызывает PBDRigid->SetWf(FVec3f(0))
591   Если (TPBDGeometryCollectionParticleHandle<FReal, 3>* PBDRigidGC = Particle->CastToGeometryCollection())
593     Вызывает RemoveGeometryCollectionParticle(PBDRigidGC)
595   Иначе
595     Если (FPBDRigidClusteredParticleHandle* PBDRigidClustered = Particle->CastToClustered())
597       Вызывает RemoveClusteredParticle(PBDRigidClustered)
599     Иначе
601       Вызывает SetDynamicParticleSOA(PBDRigid)
606   Вызывает RemoveFromActiveArray(PBDRigid, /*bStillDirty=*/false)
607   Если (CVars::bRemoveParticleFromMovingKinematicsOnDisable)
609     Вызывает RemoveFromList(PBDRigid, MovingKinematicsMapArray)
613 Иначе
613   Если (Particle->CastToKinematicParticle())
615     Вызывает Particle->MoveToSOA(*KinematicDisabledParticles)
617   Иначе
619     Вызывает Particle->MoveToSOA(*StaticDisabledParticles)
622 Вызывает CheckParticleViewMask(Particle)
624 Вызывает UpdateViews()
```

<a id="sym-1409251"></a>

## Chaos::FPBDRigidsSOAs::EnableParticle

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 627 · function

```
void Chaos::FPBDRigidsSOAs::EnableParticle(FGeometryParticleHandle * Particle)
```

AST · строки 627–669

```
632 Если (auto PBDRigid = Particle->CastToRigidParticle())
634   Вызывает PBDRigid->SetDisabled(false)
638   Если (TPBDGeometryCollectionParticleHandle<FReal, 3>* PBDRigidGC = Particle->CastToGeometryCollection())
640     Вызывает RemoveGeometryCollectionParticle(PBDRigidGC)
641     Вызывает InsertGeometryCollectionParticle(PBDRigidGC)
643   Иначе
643     Если (FPBDRigidClusteredParticleHandle* PBDRigidClustered = Particle->CastToClustered())
645       Вызывает InsertClusteredParticle(PBDRigidClustered)
647     Иначе
649       Вызывает SetDynamicParticleSOA(PBDRigid)
652   Если (!PBDRigid->Sleeping() && Particle->ObjectState() == EObjectStateType::Dynamic)
654     Вызывает AddToActiveArray(PBDRigid)
657 Иначе
657   Если (Particle->CastToKinematicParticle())
659     Вызывает Particle->MoveToSOA(*KinematicParticles)
661   Иначе
663     Вызывает Particle->MoveToSOA(*StaticParticles)
666 Вызывает CheckParticleViewMask(Particle)
668 Вызывает UpdateViews()
```

<a id="sym-1409252"></a>

## Chaos::FPBDRigidsSOAs::ActivateParticle

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 674 · function

```
void Chaos::FPBDRigidsSOAs::ActivateParticle(FGeometryParticleHandle * Particle,const bool DeferUpdateViews=false)
```

AST · строки 674–704

```
676 Если (auto PBDRigid = Particle->CastToRigidParticle())
678   Если (PBDRigid->ObjectState() == EObjectStateType::Sleeping || PBDRigid->ObjectState() == EObjectStateType::Dynamic)
681     Если (ensure(!PBDRigid->Disabled()))
684       Вызывает PBDRigid->SetSleeping(false)
685       Вызывает PBDRigid->SetObjectStateLowLevel(EObjectStateType::Dynamic)
687       Если (TPBDGeometryCollectionParticleHandle<FReal, 3>* PBDRigidGC = Particle->CastToGeometryCollection())
689         Вызывает RemoveGeometryCollectionParticle(PBDRigidGC)
690         Вызывает InsertGeometryCollectionParticle(PBDRigidGC)
692       Вызывает check(PBDRigid->ObjectState() == EObjectStateType::Dynamic)
693       Вызывает AddToActiveArray(PBDRigid)
695       Вызывает CheckParticleViewMask(Particle)
697       Если (!DeferUpdateViews)
699         Вызывает UpdateViews()
```

<a id="sym-1409253"></a>

## Chaos::FPBDRigidsSOAs::ActivateParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 709 · function

```
void Chaos::FPBDRigidsSOAs::ActivateParticles(const TArray<FGeometryParticleHandle * > & Particles)
```

AST · строки 709–717

```
711 Перебор — for (auto Particle : Particles)
713   Вызывает ActivateParticle(Particle, true)
716 Вызывает UpdateViews()
```

<a id="sym-1409254"></a>

## Chaos::FPBDRigidsSOAs::DeactivateParticle

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 725 · function

```
void Chaos::FPBDRigidsSOAs::DeactivateParticle(FGeometryParticleHandle * Particle,const bool DeferUpdateViews=false)
```

AST · строки 725–756

```
729 Если (auto PBDRigid = Particle->CastToRigidParticle())
731   Если (PBDRigid->ObjectState() == EObjectStateType::Dynamic || PBDRigid->ObjectState() == EObjectStateType::Sleeping)
734     Если (ensure(!PBDRigid->Disabled()))
737       Вызывает PBDRigid->SetSleeping(true)
738       Вызывает PBDRigid->SetObjectStateLowLevel(EObjectStateType::Sleeping)
740       Если (TPBDGeometryCollectionParticleHandle<FReal, 3>* PBDRigidGC = Particle->CastToGeometryCollection())
742         Вызывает RemoveGeometryCollectionParticle(PBDRigidGC)
743         Вызывает InsertGeometryCollectionParticle(PBDRigidGC)
745       Вызывает RemoveFromActiveArray(PBDRigid, /*bStillDirty=*/true)
747       Вызывает CheckParticleViewMask(Particle)
749       Если (!DeferUpdateViews)
751         Вызывает UpdateViews()
```

<a id="sym-1409255"></a>

## Chaos::FPBDRigidsSOAs::DeactivateParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 761 · function

```
void Chaos::FPBDRigidsSOAs::DeactivateParticles(const TArray<FGeometryParticleHandle * > & Particles)
```

AST · строки 761–768

```
763 Перебор — for (auto Particle : Particles)
765   Вызывает DeactivateParticle(Particle, true)
767 Вызывает UpdateViews()
```

<a id="sym-1409256"></a>

## Chaos::FPBDRigidsSOAs::RebuildViews

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 773 · function

```
void Chaos::FPBDRigidsSOAs::RebuildViews()
```

Передаёт управление UpdateViews без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 773–776

```
775 Вызывает UpdateViews()
```

<a id="sym-1409257"></a>

## Chaos::FPBDRigidsSOAs::MoveParticlesToSOA

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 779 · function

```
void Chaos::FPBDRigidsSOAs::MoveParticlesToSOA(TArrayView<FPBDRigidParticleHandle * > & RigidParticles,TGeometryParticles<T,d> & ToSOA)
```

AST с фрагментами · строки 779–843

```
781 Если (!RigidParticles.IsEmpty() && RigidParticles[0])
783   Объявляет — int32 ParticleOffset = 0;
784   Объявляет — TGeometryParticles<T, d>* FromSOA = RigidParticles[0]->GeometryParticles;
787   Объявляет — TArray<int32> ParticleIndices;
788   Вызывает ParticleIndices.Init(0, RigidParticles.Num())
790   Цикл с условием — while (ParticleOffset < RigidParticles.Num())
792     Объявляет — const uint32 PreviousOffset = ParticleOffset;
796     Вызывает Private::ReorderParticleView(RigidParticles, [&FromSOA](FPBDRigidParticleHandle* RigidParticle) -> bool { return RigidParticle && (RigidParticle->GeometryParticles == FromSOA); }, ParticleOffset)
801     Если (FromSOA != &ToSOA)
804       Цикл — for (int32 ViewIndex = PreviousOffset; ViewIndex < ParticleOffset; ++ViewIndex)
806         Записывает в ParticleIndices[ViewIndex] значение RigidParticles[ViewIndex]->ParticleIdx
809       Объявляет — const int32 NumParticles = ParticleOffset - PreviousOffset;
810       Объявляет — TArrayView<int32> IndicesView(&ParticleIndices[PreviousOffset], NumParticles);
813       Объявляет — uint32 OffsetIndex = ToSOA.Size();
814       Вызывает FromSOA->MoveToOtherParticles(IndicesView, ToSOA)
815       Вызывает check(ToSOA.Size() == (OffsetIndex + NumParticles))
818       Перебор — for(int32 GeometryIndex : IndicesView)
821         Если (static_cast<uint32>(GeometryIndex) < FromSOA->Size())
823           Записывает в FromSOA->Handle(GeometryIndex)->ParticleIdx значение GeometryIndex
826         Если (OffsetIndex < ToSOA.Size())
828           Записывает в ToSOA.Handle(OffsetIndex)->ParticleIdx значение OffsetIndex
829           Записывает в ToSOA.Handle(OffsetIndex)->GeometryParticles значение &ToSOA
831           Обновляет ToSOA.ListMask(OffsetIndex) операцией &= с ~FromSOA->GetContainerListMask()
832           Обновляет ToSOA.ListMask(OffsetIndex) операцией |= с ToSOA.GetContainerListMask()
834         Операция — ++OffsetIndex
837     Если (ParticleOffset < RigidParticles.Num())
839       Записывает в FromSOA значение RigidParticles[ParticleOffset]->GeometryParticles
```

<a id="sym-1409258"></a>

## Chaos::FPBDRigidsSOAs::MoveParticlesToSOA::__anon6e480f010302

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 797 · function

```
bool Chaos::FPBDRigidsSOAs::MoveParticlesToSOA::__anon6e480f010302(FPBDRigidParticleHandle* RigidParticle)
```

Лямбда AST · строки 797–799

```
796 Захват лямбды — [&FromSOA]
798 Возвращает RigidParticle && (RigidParticle->GeometryParticles == FromSOA)
```

<a id="sym-1409259"></a>

## Chaos::FPBDRigidsSOAs::UpdateActiveParticlesSOA

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 846 · function

```
void Chaos::FPBDRigidsSOAs::UpdateActiveParticlesSOA(TArrayView<FPBDRigidParticleHandle * > & RigidParticles,const EObjectStateType ObjectState,int32 & ParticleOffset)
```

AST · строки 846–884

```
848 Записывает в ParticleOffset значение 0
851 Вызывает Private::ReorderParticleView(RigidParticles, [](FPBDRigidParticleHandle* RigidParticle) -> bool { return RigidParticle && RigidParticle->Disabled(); },ParticleOffset)
854 Объявляет — const int32 NumDisabled = ParticleOffset;
855 Если (NumDisabled > 0)
857   Объявляет — TArrayView<FPBDRigidParticleHandle*> DisabledParticles(&RigidParticles[0], NumDisabled);
859   Вызывает RemoveFromActiveArray(DisabledParticles, /*bStillDirty=*/ false)
860   Если (CVars::bRemoveParticleFromMovingKinematicsOnDisable)
862     Вызывает RemoveFromList(DisabledParticles, MovingKinematicsMapArray)
866 Объявляет — const int32 NumEnabled= RigidParticles.Num()-ParticleOffset;
867 Если (NumEnabled > 0)
869   Объявляет — TArrayView<FPBDRigidParticleHandle*> EnabledParticles(&RigidParticles[ParticleOffset], NumEnabled);
870   Если (ObjectState != EObjectStateType::Dynamic)
872     Вызывает RemoveFromActiveArray(EnabledParticles, /*bStillDirty=*/true)
874   Иначе
876     Вызывает AddToActiveArray(EnabledParticles)
879   Если (ObjectState != EObjectStateType::Kinematic)
881     Вызывает RemoveFromList(EnabledParticles, MovingKinematicsMapArray)
```

<a id="sym-1409260"></a>

## Chaos::FPBDRigidsSOAs::UpdateActiveParticlesSOA::__anon6e480f010402

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 852 · function

```
bool Chaos::FPBDRigidsSOAs::UpdateActiveParticlesSOA::__anon6e480f010402(FPBDRigidParticleHandle* RigidParticle)
```

Лямбда AST · строки 852–852

```
851 Захват лямбды — []
852 Возвращает RigidParticle && RigidParticle->Disabled()
```

<a id="sym-1409261"></a>

## Chaos::FPBDRigidsSOAs::PostMoveParticlesSOA

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 886 · function

```
void Chaos::FPBDRigidsSOAs::PostMoveParticlesSOA(TArrayView<FPBDRigidParticleHandle * > & RigidParticles,const bool bUpdateViews)
```

AST · строки 886–899

```
889 Перебор — for(FPBDRigidParticleHandle* RigidParticle : RigidParticles)
891   Вызывает CheckParticleViewMask(RigidParticle)
895 Если (bUpdateViews)
897   Вызывает UpdateViews()
```

<a id="sym-1409262"></a>

## Chaos::FPBDRigidsSOAs::SetDynamicParticlesSOA

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 902 · function

```
void Chaos::FPBDRigidsSOAs::SetDynamicParticlesSOA(TArrayView<FPBDRigidParticleHandle * > & RigidParticles,const EObjectStateType ObjectState,const bool bUpdateViews)
```

AST · строки 902–945

```
904 Объявляет — int32 ParticleOffset = 0;
907 Вызывает UpdateActiveParticlesSOA(RigidParticles, ObjectState, ParticleOffset)
909 Объявляет — const int32 NumDisabled = ParticleOffset;
910 Если (NumDisabled > 0)
913   Объявляет — TArrayView<FPBDRigidParticleHandle*> DisabledParticles(&RigidParticles[0], NumDisabled);
914   Вызывает MoveParticlesToSOA(DisabledParticles, *DynamicDisabledParticles)
917 Объявляет — const int32 NumEnabled = RigidParticles.Num()-ParticleOffset;
918 Если (NumEnabled > 0)
920   Объявляет — TArrayView<FPBDRigidParticleHandle*> EnabledParticles(&RigidParticles[ParticleOffset], NumEnabled);
922   Выбор ветви — switch (ObjectState)
924     Ветка EObjectStateType::Kinematic
925       Вызывает MoveParticlesToSOA(EnabledParticles, *DynamicKinematicParticles)
926       Если (bResimulating)
928         Вызывает RemoveFromList(EnabledParticles, ResimDynamicParticles)
929         Вызывает AddToList(EnabledParticles, ResimDynamicKinematicParticles)
931       Выходит из ближайшего цикла или switch — break;
933     Ветка EObjectStateType::Dynamic
934     Ветка default
935       Вызывает MoveParticlesToSOA(EnabledParticles, *DynamicParticles)
936       Если (bResimulating)
938         Вызывает RemoveFromList(EnabledParticles, ResimDynamicKinematicParticles)
939         Вызывает AddToList(EnabledParticles, ResimDynamicParticles)
941       Выходит из ближайшего цикла или switch — break;
944 Вызывает PostMoveParticlesSOA(RigidParticles, bUpdateViews)
```

<a id="sym-1409263"></a>

## Chaos::FPBDRigidsSOAs::SetDynamicParticleSOA

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 948 · function

```
void Chaos::FPBDRigidsSOAs::SetDynamicParticleSOA(FPBDRigidParticleHandle * RigidParticle)
```

AST · строки 948–955

```
950 Если (RigidParticle)
952   Объявляет — TArrayView<FPBDRigidParticleHandle*> RigidParticles(&RigidParticle, 1);
953   Вызывает SetDynamicParticlesSOA(RigidParticles, RigidParticle->ObjectState(), true)
```

<a id="sym-1409264"></a>

## Chaos::FPBDRigidsSOAs::UpdateClusteredParticlesSOA

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 958 · function

```
void Chaos::FPBDRigidsSOAs::UpdateClusteredParticlesSOA(TArrayView<FPBDRigidParticleHandle * > & RigidParticles,const EObjectStateType ObjectState,SOAType & ClusteredSOA,int32 & ParticleOffset)
```

AST · строки 958–971

```
961 Вызывает MoveParticlesToSOA(RigidParticles, ClusteredSOA)
963 Если (bResimulating)
965   Вызывает RemoveFromList(RigidParticles, ResimDynamicKinematicParticles)
966   Вызывает AddToList(RigidParticles, ResimDynamicParticles)
969 Записывает в ParticleOffset значение 0
970 Вызывает UpdateActiveParticlesSOA(RigidParticles, ObjectState, ParticleOffset)
```

<a id="sym-1409265"></a>

## Chaos::FPBDRigidsSOAs::SetClusteredParticlesSOA

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 974 · function

```
void Chaos::FPBDRigidsSOAs::SetClusteredParticlesSOA(TArrayView<FPBDRigidParticleHandle * > & RigidParticles,const EObjectStateType ObjectState,const bool bUpdateViews,const bool bIsSleeping=false)
```

AST · строки 974–1012

```
976 Объявляет — int32 ParticleOffset = 0;
979 Вызывает Private::ReorderParticleView(RigidParticles, [](FPBDRigidParticleHandle* RigidParticle) -> bool { return RigidParticle && (RigidParticle->CastToGeometryCollection() != nullptr);}, ParticleOffset)
982 Объявляет — const int32 NumGeometryCollection = ParticleOffset;
983 Если (NumGeometryCollection)
985   Объявляет — TArrayView<FPBDRigidParticleHandle*> GCParticles(&RigidParticles[0], NumGeometryCollection);
986   Вызывает UpdateClusteredParticlesSOA(GCParticles, ObjectState, *GeometryCollectionParticles, ParticleOffset)
987   Вызывает RemoveGeometryCollectionParticles(GCParticles)
989   Объявляет — const int32 NumEnabled = GCParticles.Num() - ParticleOffset;
990   Если (NumEnabled > 0)
992     Объявляет — TArrayView<FPBDRigidParticleHandle*> EnabledParticles(&GCParticles[ParticleOffset], NumEnabled);
993     Вызывает InsertGeometryCollectionParticles(EnabledParticles, false, false, ObjectState)
997 Объявляет — const int32 NumClustered = RigidParticles.Num()-NumGeometryCollection;
998 Если (NumClustered)
1000   Объявляет — TArrayView<FPBDRigidParticleHandle*> CLParticles(&RigidParticles[NumGeometryCollection], NumClustered);
1001   Вызывает UpdateClusteredParticlesSOA(CLParticles, ObjectState, *ClusteredParticles, ParticleOffset)
1002   Вызывает RemoveClusteredParticles(CLParticles)
1004   Объявляет — const int32 NumEnabled = CLParticles.Num() - ParticleOffset;
1005   Если (NumEnabled > 0)
1007     Объявляет — TArrayView<FPBDRigidParticleHandle*> EnabledParticles(&CLParticles[ParticleOffset], NumEnabled);
1008     Вызывает InsertClusteredParticles(EnabledParticles, false, ObjectState)
1011 Вызывает PostMoveParticlesSOA(RigidParticles, bUpdateViews)
```

<a id="sym-1409266"></a>

## Chaos::FPBDRigidsSOAs::SetClusteredParticlesSOA::__anon6e480f010502

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 980 · function

```
bool Chaos::FPBDRigidsSOAs::SetClusteredParticlesSOA::__anon6e480f010502(FPBDRigidParticleHandle* RigidParticle)
```

Лямбда AST · строки 980–980

```
979 Захват лямбды — []
980 Возвращает RigidParticle && (RigidParticle->CastToGeometryCollection() != nullptr)
```

<a id="sym-1409267"></a>

## Chaos::FPBDRigidsSOAs::SetClusteredParticleSOA

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 1014 · function

```
void Chaos::FPBDRigidsSOAs::SetClusteredParticleSOA(FPBDRigidClusteredParticleHandle * ClusteredParticle)
```

AST · строки 1014–1020

```
1016 Объявляет — FPBDRigidParticleHandle* RigidParticle = static_cast<FPBDRigidParticleHandle*>(ClusteredParticle);
1017 Объявляет — TArrayView<FPBDRigidParticleHandle*> RigidParticles(&RigidParticle, 1);
1019 Вызывает SetClusteredParticlesSOA(RigidParticles, ClusteredParticle->ObjectState(), true, ClusteredParticle->Sleeping())
```

<a id="sym-1409268"></a>

## Chaos::FPBDRigidsSOAs::MarkMovingKinematic

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 1022 · function

```
void Chaos::FPBDRigidsSOAs::MarkMovingKinematic(FKinematicGeometryParticleHandle * Particle)
```

AST · строки 1022–1032

```
1024 Если (FPBDRigidParticleHandle* Rigid = Particle->CastToRigidParticle())
1026   Вызывает AddToList(Rigid, MovingKinematicsMapArray)
1028   Вызывает RemoveFromList(Rigid, TransientDirtyMapArray)
1030   Вызывает CheckParticleViewMask(Particle)
```

<a id="sym-1409269"></a>

## Chaos::FPBDRigidsSOAs::UpdateAllMovingKinematic

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 1034 · function

```
void Chaos::FPBDRigidsSOAs::UpdateAllMovingKinematic(const bool bUpdateViews=true)
```

AST · строки 1034–1060

```
1039 Объявляет — int32 Index = 0;
1040 Цикл с условием — while (Index < MovingKinematicsMapArray.GetArray().Num())
1042   Если (MovingKinematicsMapArray.GetArray()[Index]->KinematicTarget().GetMode() == EKinematicTargetMode::None)
1045     Объявляет — FPBDRigidParticleHandle* Rigid = MovingKinematicsMapArray.GetArray()[Index];
1046     Вызывает RemoveFromList(Rigid, MovingKinematicsMapArray)
1051     Вызывает MarkTransientDirtyParticle(Rigid, bUpdateViews)
1053     Вызывает CheckParticleViewMask(Rigid)
1055   Иначе
1057     Операция — ++Index
```

<a id="sym-1409270"></a>

## Chaos::FPBDRigidsSOAs::Serialize

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 1062 · function

```
void Chaos::FPBDRigidsSOAs::Serialize(FChaosArchive & Ar)
```

AST · строки 1062–1126

```
1064 Объявляет — static const FName SOAsName = "PBDRigidsSOAs";
1065 Объявляет — FChaosArchiveScopedMemory ScopedMemory(Ar, SOAsName, false);
1067 Вызывает ParticleHandles.Serialize(Ar)
1069 Операция — Ar << StaticParticles
1070 Операция — Ar << StaticDisabledParticles
1071 Операция — Ar << KinematicParticles
1072 Операция — Ar << KinematicDisabledParticles
1073 Операция — Ar << DynamicParticles
1074 Операция — Ar << DynamicDisabledParticles
1079 Вызывает Ar.UsingCustomVersion(FExternalPhysicsCustomObjectVersion::GUID)
1080 Если (Ar.CustomVer(FExternalPhysicsCustomObjectVersion::GUID) >= FExternalPhysicsCustomObjectVersion::AddDynamicKinematicSOA)
1082   Операция — Ar << DynamicKinematicParticles
1087 Объявляет — auto AssignIdxHelper = [&](const auto& Particles) { for(uint32 ParticleIdx = 0; ParticleIdx < Particles->Size(); ++ParticleIdx) { FUniqueIdx Unique = UniqueIndices.GenerateUniqueIdx(); Particles->UniqueIdx(ParticleIdx) = Unique; Particles->GTGeometryParticle(ParticleIdx)->SetUniqueIdx(Unique); } };
1097 Вызывает AssignIdxHelper(StaticParticles)
1098 Вызывает AssignIdxHelper(StaticDisabledParticles)
1099 Вызывает AssignIdxHelper(KinematicParticles)
1100 Вызывает AssignIdxHelper(DynamicParticles)
1101 Вызывает AssignIdxHelper(DynamicParticles)
1102 Вызывает AssignIdxHelper(DynamicDisabledParticles)
1107 Вызывает ensure(ClusteredParticles->Size() == 0)
1109 Операция — Ar << GeometryCollectionParticles
1111 Вызывает ActiveParticlesMapArray.Serialize(Ar)
1117 Если (Ar.IsLoading())
1119   Вызывает SetContainerListMasks()
1123 Вызывает UpdateViews()
```

<a id="sym-1409271"></a>

## Chaos::FPBDRigidsSOAs::Serialize::__anon6e480f010602

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 1088 · function

```
Chaos::FPBDRigidsSOAs::Serialize::__anon6e480f010602(const auto& Particles)
```

Лямбда AST · строки 1088–1095

```
1087 Захват лямбды — [&]
1089 Цикл — for(uint32 ParticleIdx = 0; ParticleIdx < Particles->Size(); ++ParticleIdx)
1091   Объявляет — FUniqueIdx Unique = UniqueIndices.GenerateUniqueIdx();
1092   Записывает в Particles->UniqueIdx(ParticleIdx) значение Unique
1093   Вызывает Particles->GTGeometryParticle(ParticleIdx)->SetUniqueIdx(Unique)
```

<a id="sym-1409272"></a>

## Chaos::FPBDRigidsSOAs::GetNonDisabledView

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 1129 · function

```
const TParticleView<FGeometryParticles> & Chaos::FPBDRigidsSOAs::GetNonDisabledView() const
```

Границы Ctags · строки 1129–1129

```
1129 Возвращает NonDisabledView
```

<a id="sym-1409273"></a>

## Chaos::FPBDRigidsSOAs::GetNonDisabledDynamicView

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 1131 · function

```
const TParticleView<FPBDRigidParticles> & Chaos::FPBDRigidsSOAs::GetNonDisabledDynamicView() const
```

Границы Ctags · строки 1131–1131

```
1131 Возвращает NonDisabledDynamicView
```

<a id="sym-1409274"></a>

## Chaos::FPBDRigidsSOAs::GetNonDisabledClusteredView

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 1133 · function

```
const TParticleView<FPBDRigidClusteredParticles> & Chaos::FPBDRigidsSOAs::GetNonDisabledClusteredView() const
```

Границы Ctags · строки 1133–1133

```
1133 Возвращает NonDisabledClusteredView
```

<a id="sym-1409275"></a>

## Chaos::FPBDRigidsSOAs::GetActiveParticlesView

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 1135 · function

```
const TParticleView<FPBDRigidParticles> & Chaos::FPBDRigidsSOAs::GetActiveParticlesView() const
```

Границы Ctags · строки 1135–1135

```
1135 Возвращает ActiveParticlesView
```

<a id="sym-1409276"></a>

## Chaos::FPBDRigidsSOAs::GetActiveParticlesView

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 1136 · function

```
TParticleView<FPBDRigidParticles> & Chaos::FPBDRigidsSOAs::GetActiveParticlesView()
```

Границы Ctags · строки 1136–1136

```
1136 Возвращает ActiveParticlesView
```

<a id="sym-1409277"></a>

## Chaos::FPBDRigidsSOAs::GetActiveParticlesArray

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 1138 · function

```
const TArray<FPBDRigidParticleHandle * > & Chaos::FPBDRigidsSOAs::GetActiveParticlesArray() const
```

Возвращает результат ActiveParticlesMapArray.GetArray без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1138–1138

```
1138 Возвращает ActiveParticlesMapArray.GetArray()
```

<a id="sym-1409278"></a>

## Chaos::FPBDRigidsSOAs::GetDirtyParticlesView

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 1140 · function

```
const TParticleView<FPBDRigidParticles> & Chaos::FPBDRigidsSOAs::GetDirtyParticlesView() const
```

Границы Ctags · строки 1140–1140

```
1140 Возвращает DirtyParticlesView
```

<a id="sym-1409279"></a>

## Chaos::FPBDRigidsSOAs::GetDirtyParticlesView

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 1141 · function

```
TParticleView<FPBDRigidParticles> & Chaos::FPBDRigidsSOAs::GetDirtyParticlesView()
```

Границы Ctags · строки 1141–1141

```
1141 Возвращает DirtyParticlesView
```

<a id="sym-1409280"></a>

## Chaos::FPBDRigidsSOAs::GetAllParticlesView

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 1143 · function

```
const TParticleView<FGeometryParticles> & Chaos::FPBDRigidsSOAs::GetAllParticlesView() const
```

Границы Ctags · строки 1143–1143

```
1143 Возвращает AllParticlesView
```

<a id="sym-1409281"></a>

## Chaos::FPBDRigidsSOAs::GetActiveKinematicParticlesView

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 1146 · function

```
const TParticleView<FKinematicGeometryParticles> & Chaos::FPBDRigidsSOAs::GetActiveKinematicParticlesView() const
```

Границы Ctags · строки 1146–1146

```
1146 Возвращает ActiveKinematicParticlesView
```

<a id="sym-1409282"></a>

## Chaos::FPBDRigidsSOAs::GetActiveKinematicParticlesView

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 1147 · function

```
TParticleView<FKinematicGeometryParticles> & Chaos::FPBDRigidsSOAs::GetActiveKinematicParticlesView()
```

Границы Ctags · строки 1147–1147

```
1147 Возвращает ActiveKinematicParticlesView
```

<a id="sym-1409283"></a>

## Chaos::FPBDRigidsSOAs::GetActiveMovingKinematicParticlesView

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 1149 · function

```
const TParticleView<FPBDRigidParticles> & Chaos::FPBDRigidsSOAs::GetActiveMovingKinematicParticlesView() const
```

Границы Ctags · строки 1149–1149

```
1149 Возвращает ActiveMovingKinematicParticlesView
```

<a id="sym-1409284"></a>

## Chaos::FPBDRigidsSOAs::GetActiveMovingKinematicParticlesView

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 1150 · function

```
TParticleView<FPBDRigidParticles> & Chaos::FPBDRigidsSOAs::GetActiveMovingKinematicParticlesView()
```

Границы Ctags · строки 1150–1150

```
1150 Возвращает ActiveMovingKinematicParticlesView
```

<a id="sym-1409285"></a>

## Chaos::FPBDRigidsSOAs::GetActiveStaticParticlesView

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 1152 · function

```
const TParticleView<FGeometryParticles> & Chaos::FPBDRigidsSOAs::GetActiveStaticParticlesView() const
```

Границы Ctags · строки 1152–1152

```
1152 Возвращает ActiveStaticParticlesView
```

<a id="sym-1409286"></a>

## Chaos::FPBDRigidsSOAs::GetActiveStaticParticlesView

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 1153 · function

```
TParticleView<FGeometryParticles> & Chaos::FPBDRigidsSOAs::GetActiveStaticParticlesView()
```

Границы Ctags · строки 1153–1153

```
1153 Возвращает ActiveStaticParticlesView
```

<a id="sym-1409287"></a>

## Chaos::FPBDRigidsSOAs::GetActiveDynamicMovingKinematicParticlesView

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 1155 · function

```
const TParticleView<FPBDRigidParticles> & Chaos::FPBDRigidsSOAs::GetActiveDynamicMovingKinematicParticlesView() const
```

Границы Ctags · строки 1155–1155

```
1155 Возвращает ActiveDynamicMovingKinematicParticlesView
```

<a id="sym-1409288"></a>

## Chaos::FPBDRigidsSOAs::GetActiveDynamicMovingKinematicParticlesView

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 1156 · function

```
TParticleView<FPBDRigidParticles> & Chaos::FPBDRigidsSOAs::GetActiveDynamicMovingKinematicParticlesView()
```

Границы Ctags · строки 1156–1156

```
1156 Возвращает ActiveDynamicMovingKinematicParticlesView
```

<a id="sym-1409289"></a>

## Chaos::FPBDRigidsSOAs::GetParticleHandles

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 1158 · function

```
const TGeometryParticleHandles<FReal,3> & Chaos::FPBDRigidsSOAs::GetParticleHandles() const
```

Границы Ctags · строки 1158–1158

```
1158 Возвращает ParticleHandles
```

<a id="sym-1409290"></a>

## Chaos::FPBDRigidsSOAs::GetParticleHandles

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 1159 · function

```
TGeometryParticleHandles<FReal,3> & Chaos::FPBDRigidsSOAs::GetParticleHandles()
```

Границы Ctags · строки 1159–1159

```
1159 Возвращает ParticleHandles
```

<a id="sym-1409291"></a>

## Chaos::FPBDRigidsSOAs::GetDynamicParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 1161 · function

```
const FPBDRigidParticles & Chaos::FPBDRigidsSOAs::GetDynamicParticles() const
```

Границы Ctags · строки 1161–1161

```
1161 Возвращает *DynamicParticles
```

<a id="sym-1409292"></a>

## Chaos::FPBDRigidsSOAs::GetDynamicParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 1162 · function

```
FPBDRigidParticles & Chaos::FPBDRigidsSOAs::GetDynamicParticles()
```

Границы Ctags · строки 1162–1162

```
1162 Возвращает *DynamicParticles
```

<a id="sym-1409293"></a>

## Chaos::FPBDRigidsSOAs::GetDynamicKinematicParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 1164 · function

```
const FPBDRigidParticles & Chaos::FPBDRigidsSOAs::GetDynamicKinematicParticles() const
```

Границы Ctags · строки 1164–1164

```
1164 Возвращает *DynamicKinematicParticles
```

<a id="sym-1409294"></a>

## Chaos::FPBDRigidsSOAs::GetDynamicKinematicParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 1165 · function

```
FPBDRigidParticles & Chaos::FPBDRigidsSOAs::GetDynamicKinematicParticles()
```

Границы Ctags · строки 1165–1165

```
1165 Возвращает *DynamicKinematicParticles
```

<a id="sym-1409295"></a>

## Chaos::FPBDRigidsSOAs::GetDynamicDisabledParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 1168 · function

```
const FPBDRigidParticles & Chaos::FPBDRigidsSOAs::GetDynamicDisabledParticles() const
```

Границы Ctags · строки 1168–1168

```
1168 Возвращает *DynamicDisabledParticles
```

<a id="sym-1409296"></a>

## Chaos::FPBDRigidsSOAs::GetDynamicDisabledParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 1169 · function

```
FPBDRigidParticles & Chaos::FPBDRigidsSOAs::GetDynamicDisabledParticles()
```

Границы Ctags · строки 1169–1169

```
1169 Возвращает *DynamicDisabledParticles
```

<a id="sym-1409297"></a>

## Chaos::FPBDRigidsSOAs::GetNonDisabledStaticParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 1171 · function

```
const FGeometryParticles & Chaos::FPBDRigidsSOAs::GetNonDisabledStaticParticles() const
```

Границы Ctags · строки 1171–1171

```
1171 Возвращает *StaticParticles
```

<a id="sym-1409298"></a>

## Chaos::FPBDRigidsSOAs::GetNonDisabledStaticParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 1172 · function

```
FGeometryParticles & Chaos::FPBDRigidsSOAs::GetNonDisabledStaticParticles()
```

Границы Ctags · строки 1172–1172

```
1172 Возвращает *StaticParticles
```

<a id="sym-1409299"></a>

## Chaos::FPBDRigidsSOAs::GetGeometryCollectionParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 1174 · function

```
const TPBDGeometryCollectionParticles<FReal,3> & Chaos::FPBDRigidsSOAs::GetGeometryCollectionParticles() const
```

Границы Ctags · строки 1174–1174

```
1174 Возвращает *GeometryCollectionParticles
```

<a id="sym-1409300"></a>

## Chaos::FPBDRigidsSOAs::GetGeometryCollectionParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 1175 · function

```
TPBDGeometryCollectionParticles<FReal,3> & Chaos::FPBDRigidsSOAs::GetGeometryCollectionParticles()
```

Границы Ctags · строки 1175–1175

```
1175 Возвращает *GeometryCollectionParticles
```

<a id="sym-1409301"></a>

## Chaos::FPBDRigidsSOAs::GetSleepingGeometryCollectionArray

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 1177 · function

```
const TArray<FPBDGeometryCollectionParticleHandle * > & Chaos::FPBDRigidsSOAs::GetSleepingGeometryCollectionArray() const
```

Возвращает результат SleepingGeometryCollectionArray.GetArray без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1177–1177

```
1177 Возвращает SleepingGeometryCollectionArray.GetArray()
```

<a id="sym-1409302"></a>

## Chaos::FPBDRigidsSOAs::GetDynamicGeometryCollectionArray

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 1178 · function

```
const TArray<FPBDGeometryCollectionParticleHandle * > & Chaos::FPBDRigidsSOAs::GetDynamicGeometryCollectionArray() const
```

Возвращает результат DynamicGeometryCollectionArray.GetArray без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1178–1178

```
1178 Возвращает DynamicGeometryCollectionArray.GetArray()
```

<a id="sym-1409303"></a>

## Chaos::FPBDRigidsSOAs::InsertGeometryCollectionParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 1180 · function

```
void Chaos::FPBDRigidsSOAs::InsertGeometryCollectionParticles(const TArrayView<FPBDRigidParticleHandle * > & RigidParticles,const bool bIsDisabled,const bool bIsSleeping,const EObjectStateType ObjectState)
```

AST · строки 1180–1206

```
1182 Если (!bIsDisabled)
1184   Объявляет — const Chaos::EObjectStateType State = bIsSleeping ? Chaos::EObjectStateType::Sleeping : ObjectState;
1185   Выбор ветви — switch (State)
1187     Ветка EObjectStateType::Uninitialized
1188       Вызывает ensure(false)
1189       Выходит из ближайшего цикла или switch — break;
1190     Ветка EObjectStateType::Static
1191       Вызывает AddToList(RigidParticles, StaticGeometryCollectionArray)
1192       Выходит из ближайшего цикла или switch — break;
1193     Ветка EObjectStateType::Kinematic
1194       Вызывает AddToList(RigidParticles, KinematicGeometryCollectionArray)
1195       Выходит из ближайшего цикла или switch — break;
1196     Ветка EObjectStateType::Dynamic
1197       Вызывает AddToList(RigidParticles, DynamicGeometryCollectionArray)
1198       Выходит из ближайшего цикла или switch — break;
1199     Ветка EObjectStateType::Sleeping
1200       Вызывает AddToList(RigidParticles, SleepingGeometryCollectionArray)
1201       Выходит из ближайшего цикла или switch — break;
1202     Ветка default
1203       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1409304"></a>

## Chaos::FPBDRigidsSOAs::InsertGeometryCollectionParticle

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 1208 · function

```
void Chaos::FPBDRigidsSOAs::InsertGeometryCollectionParticle(TPBDGeometryCollectionParticleHandle<FReal,3> * GCParticle)
```

AST · строки 1208–1213

```
1210 Объявляет — FPBDRigidParticleHandle* RigidParticle = static_cast<FPBDRigidParticleHandle*>(GCParticle);
1211 Вызывает InsertGeometryCollectionParticles(MakeArrayView<FPBDRigidParticleHandle*>(&RigidParticle, 1), GCParticle->Disabled(), GCParticle->Sleeping(), GCParticle->ObjectState())
```

<a id="sym-1409305"></a>

## Chaos::FPBDRigidsSOAs::RemoveGeometryCollectionParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 1215 · function

```
void Chaos::FPBDRigidsSOAs::RemoveGeometryCollectionParticles(const TArrayView<FPBDRigidParticleHandle * > & GCParticles)
```

AST · строки 1215–1221

```
1217 Вызывает RemoveFromList(GCParticles, StaticGeometryCollectionArray)
1218 Вызывает RemoveFromList(GCParticles, KinematicGeometryCollectionArray)
1219 Вызывает RemoveFromList(GCParticles, SleepingGeometryCollectionArray)
1220 Вызывает RemoveFromList(GCParticles, DynamicGeometryCollectionArray)
```

<a id="sym-1409306"></a>

## Chaos::FPBDRigidsSOAs::RemoveGeometryCollectionParticle

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 1223 · function

```
void Chaos::FPBDRigidsSOAs::RemoveGeometryCollectionParticle(TPBDGeometryCollectionParticleHandle<FReal,3> * GCParticle)
```

AST · строки 1223–1227

```
1225 Объявляет — FPBDRigidParticleHandle* RigidParticle = static_cast<FPBDRigidParticleHandle*>(GCParticle);
1226 Вызывает RemoveGeometryCollectionParticles(MakeArrayView<FPBDRigidParticleHandle*>(&RigidParticle, 1))
```

<a id="sym-1409307"></a>

## Chaos::FPBDRigidsSOAs::GetClusteredParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 1229 · function

```
const auto & Chaos::FPBDRigidsSOAs::GetClusteredParticles() const
```

Границы Ctags · строки 1229–1229

```
1229 Возвращает *ClusteredParticles
```

<a id="sym-1409308"></a>

## Chaos::FPBDRigidsSOAs::GetClusteredParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 1230 · function

```
auto & Chaos::FPBDRigidsSOAs::GetClusteredParticles()
```

Границы Ctags · строки 1230–1230

```
1230 Возвращает *ClusteredParticles
```

<a id="sym-1409309"></a>

## Chaos::FPBDRigidsSOAs::GetUniqueIndices

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 1232 · function

```
auto & Chaos::FPBDRigidsSOAs::GetUniqueIndices()
```

Границы Ctags · строки 1232–1232

```
1232 Возвращает UniqueIndices
```

<a id="sym-1409310"></a>

## Chaos::FPBDRigidsSOAs::CheckListMasks

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 1235 · prototype

```
void Chaos::FPBDRigidsSOAs::CheckListMasks()
```

[Разбор связанной реализации](symbols-1399.md#sym-1398049)

Комментарий исходника

```
Check that the particles in each of the particle lists have their ListMask sett appropriately
```

<a id="sym-1409311"></a>

## Chaos::FPBDRigidsSOAs::CheckViewMasks

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 1238 · prototype

```
void Chaos::FPBDRigidsSOAs::CheckViewMasks()
```

[Разбор связанной реализации](symbols-1399.md#sym-1398050)

Комментарий исходника

```
Check that no particles are in multiple lists that contribute to a single view
```

<a id="sym-1409312"></a>

## Chaos::FPBDRigidsSOAs::SetContainerListMasks

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 1251 · prototype

```
void Chaos::FPBDRigidsSOAs::SetContainerListMasks()
```

[Разбор связанной реализации](symbols-1399.md#sym-1398048)

Комментарий исходника

```
Initialize the list mask for all particle containers and lists
```

<a id="sym-1409313"></a>

## Chaos::FPBDRigidsSOAs::AddToList

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 1255 · function

```
void Chaos::FPBDRigidsSOAs::AddToList(const TArrayView<TParticleHandleType * > Particles,TListType & List)
```

AST · строки 1255–1264

```
1257 Вызывает check(List.GetContainerListMask() != EGeometryParticleListMask::None)
1259 Перебор — for (TParticleHandleType* Particle : Particles)
1261   Вызывает Particle->AddToLists(List.GetContainerListMask())
1263 Вызывает List.Insert(Particles)
```

<a id="sym-1409314"></a>

## Chaos::FPBDRigidsSOAs::AddToList

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 1268 · function

```
void Chaos::FPBDRigidsSOAs::AddToList(TParticleHandleType * Particle,TListType & List)
```

AST · строки 1268–1271

```
1270 Вызывает AddToList(MakeArrayView<TParticleHandleType*>(&Particle, 1), List)
```

<a id="sym-1409315"></a>

## Chaos::FPBDRigidsSOAs::RemoveFromList

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 1275 · function

```
void Chaos::FPBDRigidsSOAs::RemoveFromList(const TArrayView<TParticleHandleType * > & Particles,TListType & List)
```

AST · строки 1275–1284

```
1277 Вызывает check(List.GetContainerListMask() != EGeometryParticleListMask::None)
1279 Перебор — for (TParticleHandleType* Particle : Particles)
1281   Вызывает Particle->RemoveFromLists(List.GetContainerListMask())
1283 Вызывает List.Remove(Particles)
```

<a id="sym-1409316"></a>

## Chaos::FPBDRigidsSOAs::RemoveFromList

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 1288 · function

```
void Chaos::FPBDRigidsSOAs::RemoveFromList(TParticleHandleType * Particle,TListType & List)
```

AST · строки 1288–1293

```
1290 Вызывает check(List.GetContainerListMask() != EGeometryParticleListMask::None)
1291 Вызывает Particle->RemoveFromLists(List.GetContainerListMask())
1292 Вызывает List.Remove(Particle)
```

<a id="sym-1409317"></a>

## Chaos::FPBDRigidsSOAs::CheckSOAMasks

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 1297 · function

```
void Chaos::FPBDRigidsSOAs::CheckSOAMasks(TSOAType * SOA)
```

AST · строки 1297–1305

```
1299 Объявляет — TArray<TSOAView<FGeometryParticles>> SOAViewArray = { SOA };
1300 Объявляет — auto View = MakeConstParticleView(MoveTemp(SOAViewArray));
1301 Перебор — for (const auto& Particle : View)
1303   Вызывает ensureAlwaysMsgf(Particle.IsInAnyList(SOA->GetContainerListMask()), TEXT("Particle %s ListMask missing expected SOA bit 0x%x"), *GetParticleDebugName(Particle), EnumToUnderlyingType(SOA->GetContainerListMask()))
```

<a id="sym-1409318"></a>

## Chaos::FPBDRigidsSOAs::CheckListMasks

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 1309 · function

```
void Chaos::FPBDRigidsSOAs::CheckListMasks(TListType & List)
```

AST · строки 1309–1318

```
1311 Объявляет — TSOAView<FGeometryParticles> SOAView(&List.GetArray());
1312 Объявляет — TArray<TSOAView<FGeometryParticles>> SOAViewArray = { SOAView };
1313 Объявляет — auto View = MakeConstParticleView(MoveTemp(SOAViewArray));
1314 Перебор — for (const auto& Particle : View)
1316   Вызывает ensureAlwaysMsgf(Particle.IsInAnyList(List.GetContainerListMask()), TEXT("Particle %s ListMask missing expected List bit 0x%x"), *GetParticleDebugName(Particle), EnumToUnderlyingType(List.GetContainerListMask()))
```

<a id="sym-1409319"></a>

## Chaos::FPBDRigidsSOAs::CheckParticleViewMask

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 1321 · function

```
void Chaos::FPBDRigidsSOAs::CheckParticleViewMask(const FGeometryParticleHandle * Particle) const
```

AST · строки 1321–1331

```
1325 Ветка препроцессора — #if !UE_BUILD_SHIPPING
1326   Если (CVars::bChaosSolverCheckParticleViews)
1328     Вызывает CheckParticleViewMaskImpl(Particle)
```

<a id="sym-1409320"></a>

## Chaos::FPBDRigidsSOAs::CheckParticleViewMaskImpl

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 1334 · prototype

```
void Chaos::FPBDRigidsSOAs::CheckParticleViewMaskImpl(const FGeometryParticleHandle * Particle) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398052)

Комментарий исходника

```
Make sure the particle is not in a set of lists that would cause it to appear in any single view multiple times
```

<a id="sym-1409321"></a>

## Chaos::FPBDRigidsSOAs::CreateParticlesHelper

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 1338 · function

```
TArray<TParticleHandleType * > Chaos::FPBDRigidsSOAs::CreateParticlesHelper(int32 NumParticles,const FUniqueIdx * ExistingIndices,TUniquePtr<TParticles> & Particles,const FGeometryParticleParameters & Params)
```

AST · строки 1338–1371

```
1340 Объявляет — const int32 ParticlesStartIdx = Particles->Size();
1341 Вызывает Particles->AddParticles(NumParticles)
1342 Объявляет — TArray<TParticleHandleType*> ReturnHandles;
1343 Вызывает ReturnHandles.AddUninitialized(NumParticles)
1345 Объявляет — const int32 HandlesStartIdx = ParticleHandles.Size();
1346 Вызывает ParticleHandles.AddHandles(NumParticles)
1348 Цикл — for (int32 Count = 0; Count < NumParticles; ++Count)
1350   Объявляет — const int32 ParticleIdx = Count + ParticlesStartIdx;
1351   Объявляет — const int32 HandleIdx = Count + HandlesStartIdx;
1353   Объявляет — TUniquePtr<TParticleHandleType> NewParticleHandle = TParticleHandleType::CreateParticleHandle(MakeSerializable(Particles), ParticleIdx, HandleIdx);
1354   Вызывает NewParticleHandle->SetParticleID(FParticleID{ INDEX_NONE, BiggestParticleID++ })
1355   Вызывает NewParticleHandle->AddToLists(Particles->GetContainerListMask())
1356   Записывает в ReturnHandles[Count] значение NewParticleHandle.Get()
1358   Если (ExistingIndices)
1360     Вызывает ReturnHandles[Count]->SetUniqueIdx(ExistingIndices[Count])
1362   Иначе
1364     Вызывает ReturnHandles[Count]->SetUniqueIdx(UniqueIndices.GenerateUniqueIdx())
1366   Записывает в ParticleHandles.Handle(HandleIdx) значение MoveTemp(NewParticleHandle)
1367   Записывает в Particles->HasCollision(ParticleIdx) значение true
1370 Возвращает ReturnHandles
```

<a id="sym-1409322"></a>

## Chaos::FPBDRigidsSOAs::AddToActiveArray

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 1373 · function

```
void Chaos::FPBDRigidsSOAs::AddToActiveArray(const TArrayView<FPBDRigidParticleHandle * > & Particles)
```

AST · строки 1373–1387

```
1375 Вызывает AddToList(Particles, ActiveParticlesMapArray)
1377 Если (bResimulating)
1379   Вызывает AddToList(Particles, ResimActiveParticlesMapArray)
1383 Перебор — for(FPBDRigidParticleHandle* Particle : Particles)
1385   Вызывает RemoveFromList(Particle, TransientDirtyMapArray)
```

<a id="sym-1409323"></a>

## Chaos::FPBDRigidsSOAs::AddToActiveArray

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 1389 · function

```
void Chaos::FPBDRigidsSOAs::AddToActiveArray(FPBDRigidParticleHandle * Particle)
```

AST · строки 1389–1393

```
1391 Объявляет — TArrayView<FPBDRigidParticleHandle*> RigidParticles(&Particle, 1);
1392 Вызывает AddToActiveArray(RigidParticles)
```

<a id="sym-1409324"></a>

## Chaos::FPBDRigidsSOAs::RemoveFromActiveArray

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 1395 · function

```
void Chaos::FPBDRigidsSOAs::RemoveFromActiveArray(TArrayView<FPBDRigidParticleHandle * > & RigidParticles,bool bStillDirty)
```

AST · строки 1395–1426

```
1397 Вызывает RemoveFromList(RigidParticles, ActiveParticlesMapArray)
1399 Если (bResimulating)
1401   Вызывает RemoveFromList(RigidParticles, ResimActiveParticlesMapArray)
1404 Если (bStillDirty)
1406   Объявляет — int32 ParticleOffset = 0;
1409   Вызывает Private::ReorderParticleView(RigidParticles, [this](FPBDRigidParticleHandle* RigidParticle) -> bool { return !MovingKinematicsMapArray.Contains(RigidParticle);},ParticleOffset)
1412   Объявляет — const int32 NumTransients = ParticleOffset;
1413   Если (NumTransients > 0)
1416     Объявляет — TArrayView<FPBDRigidParticleHandle*> TransientParticles(&RigidParticles[0], NumTransients);
1417     Вызывает AddToList(TransientParticles, TransientDirtyMapArray)
1420 Иначе
1424   Вызывает RemoveFromList(RigidParticles, TransientDirtyMapArray)
```

<a id="sym-1409325"></a>

## Chaos::FPBDRigidsSOAs::RemoveFromActiveArray::__anon6e480f010702

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 1410 · function

```
bool Chaos::FPBDRigidsSOAs::RemoveFromActiveArray::__anon6e480f010702(FPBDRigidParticleHandle* RigidParticle)
```

Лямбда AST · строки 1410–1410

```
1409 Захват лямбды — [this]
1410 Возвращает !MovingKinematicsMapArray.Contains(RigidParticle)
```

<a id="sym-1409326"></a>

## Chaos::FPBDRigidsSOAs::RemoveFromActiveArray

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 1428 · function

```
void Chaos::FPBDRigidsSOAs::RemoveFromActiveArray(FPBDRigidParticleHandle * Particle,bool bStillDirty)
```

AST · строки 1428–1432

```
1430 Объявляет — TArrayView<FPBDRigidParticleHandle*> RigidParticles(&Particle, 1);
1431 Вызывает RemoveFromActiveArray(RigidParticles, bStillDirty)
```

<a id="sym-1409327"></a>

## Chaos::FPBDRigidsSOAs::UpdateViews

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 1435 · prototype

```
void Chaos::FPBDRigidsSOAs::UpdateViews()
```

[Разбор связанной реализации](symbols-1399.md#sym-1398047)

Комментарий исходника

```
should be called whenever particles are added / removed / reordered
```

<a id="sym-1409328"></a>

## Chaos::FPBDRigidsSOAs::InsertClusteredParticle

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 1437 · function

```
void Chaos::FPBDRigidsSOAs::InsertClusteredParticle(FPBDRigidClusteredParticleHandle * ClusteredParticle)
```

AST · строки 1437–1443

```
1439 Объявляет — FPBDRigidParticleHandle* RigidParticle = static_cast<FPBDRigidParticleHandle*>(ClusteredParticle);
1440 Объявляет — TArrayView<FPBDRigidParticleHandle*> ClusteredParticlesView(&RigidParticle, 1);
1442 Вызывает InsertClusteredParticles(ClusteredParticlesView, ClusteredParticle->Disabled(), ClusteredParticle->ObjectState())
```

<a id="sym-1409329"></a>

## Chaos::FPBDRigidsSOAs::InsertClusteredParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 1445 · function

```
void Chaos::FPBDRigidsSOAs::InsertClusteredParticles(const TArray<FPBDRigidClusteredParticleHandle * > & Particles)
```

AST · строки 1445–1453

```
1449 Перебор — for (FPBDRigidClusteredParticleHandle* ClusteredParticle : Particles)
1451   Вызывает InsertClusteredParticle(ClusteredParticle)
```

<a id="sym-1409330"></a>

## Chaos::FPBDRigidsSOAs::InsertClusteredParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 1455 · function

```
void Chaos::FPBDRigidsSOAs::InsertClusteredParticles(const TArrayView<FPBDRigidParticleHandle * > & RigidParticles,const bool bIsDisabled,const EObjectStateType ObjectState)
```

AST · строки 1455–1478

```
1457 Если (!bIsDisabled)
1459   Выбор ветви — switch (ObjectState)
1461     Ветка EObjectStateType::Uninitialized
1462       Вызывает ensure(false)
1463       Выходит из ближайшего цикла или switch — break;
1464     Ветка EObjectStateType::Static
1465       Вызывает AddToList(RigidParticles, StaticClusteredMapArray)
1466       Выходит из ближайшего цикла или switch — break;
1467     Ветка EObjectStateType::Kinematic
1468       Вызывает AddToList(RigidParticles, KinematicClusteredMapArray)
1469       Выходит из ближайшего цикла или switch — break;
1470     Ветка EObjectStateType::Dynamic
1471     Ветка EObjectStateType::Sleeping
1472       Вызывает AddToList(RigidParticles, DynamicClusteredMapArray)
1473       Выходит из ближайшего цикла или switch — break;
1474     Ветка default
1475       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1409331"></a>

## Chaos::FPBDRigidsSOAs::RemoveClusteredParticle

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 1480 · function

```
void Chaos::FPBDRigidsSOAs::RemoveClusteredParticle(FPBDRigidClusteredParticleHandle * ClusteredParticle)
```

AST · строки 1480–1486

```
1482 Объявляет — FPBDRigidParticleHandle* RigidParticle = static_cast<FPBDRigidParticleHandle*>(ClusteredParticle);
1483 Объявляет — TArrayView<FPBDRigidParticleHandle*> ClusteredParticlesView(&RigidParticle, 1);
1485 Вызывает RemoveClusteredParticles(ClusteredParticlesView)
```

<a id="sym-1409332"></a>

## Chaos::FPBDRigidsSOAs::RemoveClusteredParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDRigidsSOAs.h, строка 1488 · function

```
void Chaos::FPBDRigidsSOAs::RemoveClusteredParticles(const TArrayView<FPBDRigidParticleHandle * > & RigidParticles)
```

AST · строки 1488–1493

```
1490 Вызывает RemoveFromList(RigidParticles, StaticClusteredMapArray)
1491 Вызывает RemoveFromList(RigidParticles, KinematicClusteredMapArray)
1492 Вызывает RemoveFromList(RigidParticles, DynamicClusteredMapArray)
```

<a id="sym-1409333"></a>

## Chaos::Softs::FPBDSelfCollisionSphereConstraintsBase::FPBDSelfCollisionSphereConstraintsBase

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSelfCollisionSphereConstraints.h, строка 17 · prototype

```
Chaos::Softs::FPBDSelfCollisionSphereConstraintsBase::FPBDSelfCollisionSphereConstraintsBase(const int32 InOffset,const int32 InNumParticles,const TSet<int32> * InVertexSetNoOffset,const TArray<FSolverVec3> * InReferencePositions,const FSolverReal InRadius,const FSolverReal InStiffness)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398055)

<a id="sym-1409334"></a>

## Chaos::Softs::FPBDSelfCollisionSphereConstraintsBase::~FPBDSelfCollisionSphereConstraintsBase

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSelfCollisionSphereConstraints.h, строка 25 · prototype

```
Chaos::Softs::FPBDSelfCollisionSphereConstraintsBase::~FPBDSelfCollisionSphereConstraintsBase()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1409335"></a>

## Chaos::Softs::FPBDSelfCollisionSphereConstraintsBase::Init

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSelfCollisionSphereConstraints.h, строка 28 · prototype

```
void Chaos::Softs::FPBDSelfCollisionSphereConstraintsBase::Init(const SolverParticlesOrRange & Particles)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398056)

<a id="sym-1409336"></a>

## Chaos::Softs::FPBDSelfCollisionSphereConstraintsBase::Apply

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSelfCollisionSphereConstraints.h, строка 31 · prototype

```
void Chaos::Softs::FPBDSelfCollisionSphereConstraintsBase::Apply(SolverParticlesOrRange & InParticles,const FSolverReal Dt) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398058)

<a id="sym-1409337"></a>

## Chaos::Softs::FPBDSelfCollisionSphereConstraintsBase::GetConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSelfCollisionSphereConstraints.h, строка 33 · function

```
const TArray<TVec2<int32>> & Chaos::Softs::FPBDSelfCollisionSphereConstraintsBase::GetConstraints() const
```

Границы Ctags · строки 33–33

```
33 Возвращает Constraints
```

<a id="sym-1409338"></a>

## Chaos::Softs::FPBDSelfCollisionSphereConstraintsBase::GetVertexSet

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSelfCollisionSphereConstraints.h, строка 34 · function

```
const TSet<int32> * Chaos::Softs::FPBDSelfCollisionSphereConstraintsBase::GetVertexSet() const
```

AST · строки 34–34

```
34 Возвращает VertexSetNoOffset
```

<a id="sym-1409339"></a>

## Chaos::Softs::FPBDSelfCollisionSphereConstraintsBase::GetRadius

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSelfCollisionSphereConstraints.h, строка 35 · function

```
FSolverReal Chaos::Softs::FPBDSelfCollisionSphereConstraintsBase::GetRadius() const
```

AST · строки 35–35

```
35 Возвращает Radius
```

<a id="sym-1409340"></a>

## Chaos::Softs::FPBDSelfCollisionSphereConstraints::IsEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSelfCollisionSphereConstraints.h, строка 54 · function

```
bool Chaos::Softs::FPBDSelfCollisionSphereConstraints::IsEnabled(const FCollectionPropertyConstFacade & PropertyCollection)
```

Возвращает результат IsSelfCollisionSphereStiffnessEnabled с аргументами PropertyCollection, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–57

```
56 Возвращает IsSelfCollisionSphereStiffnessEnabled(PropertyCollection, false)
```

<a id="sym-1409341"></a>

## Chaos::Softs::FPBDSelfCollisionSphereConstraints::FPBDSelfCollisionSphereConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSelfCollisionSphereConstraints.h, строка 59 · function

```
Chaos::Softs::FPBDSelfCollisionSphereConstraints::FPBDSelfCollisionSphereConstraints(const int32 InOffset,const int32 InNumParticles,const TMap<FString,const TSet<int32> * > & VertexSets,const FCollectionPropertyConstFacade & PropertyCollection)
```

AST · строки 59–72

```
64 Инициализирует — : Base(InOffset, InNumParticles, VertexSets.FindRef(GetSelfCollisionSphereSetNameString(PropertyCollection, SelfCollisionSphereSetNameName.ToString()), nullptr), nullptr, // No reference positions--using vertex sets instead (FSolverReal)FMath::Max(GetSelfCollisionSphereRadius(PropertyCollection, 0.5f), 0.f), (FSolverReal)FMath::Clamp(GetSelfCollisionSphereStiffness(PropertyCollection, 0.5f), 0.f, 1.f)), SelfCollisionSphereRadiusIndex(PropertyCollection), SelfCollisionSphereStiffnessIndex(PropertyCollection)
72 Пустое тело функции.
```

<a id="sym-1409342"></a>

## Chaos::Softs::FPBDSelfCollisionSphereConstraints::SetProperties

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSelfCollisionSphereConstraints.h, строка 74 · prototype

```
void Chaos::Softs::FPBDSelfCollisionSphereConstraints::SetProperties(const FCollectionPropertyConstFacade & PropertyCollection,const TMap<FString,const TSet<int32> * > & VertexSets)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398059)

<a id="sym-1409343"></a>

## Chaos::Softs::FPBDSelfCollisionSphereConstraints::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSelfCollisionSphereConstraints.h, строка 78 · prototype

```
Chaos::Softs::FPBDSelfCollisionSphereConstraints::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME(SelfCollisionSphereSetName,bool)
```

[Одноимённые определения макроса](macros.md#macro-1908)

<a id="sym-1409344"></a>

## Chaos::Softs::FPBDSelfCollisionSphereConstraints::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSelfCollisionSphereConstraints.h, строка 79 · prototype

```
Chaos::Softs::FPBDSelfCollisionSphereConstraints::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME(SelfCollisionSphereRadius,float)
```

[Одноимённые определения макроса](macros.md#macro-1908)

<a id="sym-1409345"></a>

## Chaos::Softs::FPBDSelfCollisionSphereConstraints::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSelfCollisionSphereConstraints.h, строка 80 · prototype

```
Chaos::Softs::FPBDSelfCollisionSphereConstraints::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME(SelfCollisionSphereStiffness,float)
```

[Одноимённые определения макроса](macros.md#macro-1908)

<a id="sym-1409346"></a>

## Chaos::Softs::FPBDSelfCollisionSphereConstraints::UE_CHAOS_DECLARE_INDEXED_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSelfCollisionSphereConstraints.h, строка 87 · prototype

```
Chaos::Softs::FPBDSelfCollisionSphereConstraints::UE_CHAOS_DECLARE_INDEXED_PROPERTYCOLLECTION_NAME(SelfCollisionSphereRadius,float)
```

[Одноимённые определения макроса](macros.md#macro-1907)

<a id="sym-1409347"></a>

## Chaos::Softs::FPBDSelfCollisionSphereConstraints::UE_CHAOS_DECLARE_INDEXED_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSelfCollisionSphereConstraints.h, строка 88 · prototype

```
Chaos::Softs::FPBDSelfCollisionSphereConstraints::UE_CHAOS_DECLARE_INDEXED_PROPERTYCOLLECTION_NAME(SelfCollisionSphereStiffness,float)
```

[Одноимённые определения макроса](macros.md#macro-1907)

<a id="sym-1409348"></a>

## Chaos::Softs::FPBDShapeConstraints::FPBDShapeConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDShapeConstraints.h, строка 19 · function

```
Chaos::Softs::FPBDShapeConstraints::FPBDShapeConstraints(int32 InParticleOffset,int32 InParticleCount,const TArray<FSolverVec3> & StartPositions,const TArray<FSolverVec3> & TargetPositions,const FSolverReal Stiffness=(FSolverReal)1.)
```

AST · строки 19–28

```
26 Инициализирует — : Base(InParticleOffset, InParticleCount, StartPositions, TargetPositions, Stiffness)
27 Пустое тело функции.
```

<a id="sym-1409349"></a>

## Chaos::Softs::FPBDShapeConstraints::~FPBDShapeConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDShapeConstraints.h, строка 29 · prototype

```
Chaos::Softs::FPBDShapeConstraints::~FPBDShapeConstraints()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1409350"></a>

## Chaos::Softs::FPBDShapeConstraints::Apply

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDShapeConstraints.h, строка 31 · function

```
void Chaos::Softs::FPBDShapeConstraints::Apply(FSolverParticles & InParticles,const FSolverReal Dt,const int32 Index) const
```

AST · строки 31–37

```
33 Если (InParticles.InvM(Index) > (FSolverReal)0.)
35   Обновляет InParticles.P(Index) операцией -= с InParticles.InvM(Index) * Base::GetDelta(InParticles, Index)
```

<a id="sym-1409351"></a>

## Chaos::Softs::FPBDShapeConstraints::Apply

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDShapeConstraints.h, строка 39 · function

```
void Chaos::Softs::FPBDShapeConstraints::Apply(FSolverParticles & InParticles,const FSolverReal Dt) const
```

AST · строки 39–45

```
41 Цикл — for (int32 Index = ParticleOffset; Index < ParticleOffset + TargetPositions.Num(); ++Index)
43   Вызывает Apply(InParticles, Dt, Index)
```

<a id="sym-1409352"></a>

## Chaos::Softs::FPBDShapeConstraintsBase::FPBDShapeConstraintsBase

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDShapeConstraintsBase.h, строка 18 · function

```
Chaos::Softs::FPBDShapeConstraintsBase::FPBDShapeConstraintsBase(int32 InParticleOffset,int32 InParticleCount,const TArray<FSolverVec3> & StartPositions,const TArray<FSolverVec3> & InTargetPositions,const FSolverReal InStiffness)
```

AST · строки 18–38

```
25 Инициализирует — : TargetPositions(InTargetPositions) , ParticleOffset(InParticleOffset) , Stiffness(InStiffness)
29 Объявляет — const int32 NumConstraints = InParticleCount;
30 Вызывает Dists.SetNumUninitialized(InParticleCount)
31 Цикл — for (int32 Index = 0; Index < InParticleCount; ++Index)
33   Объявляет — const int32 ParticleIndex = ParticleOffset + Index;
34   Объявляет — const FSolverVec3& P1 = StartPositions[ParticleIndex];
35   Объявляет — const FSolverVec3& P2 = TargetPositions[ParticleIndex];
36   Записывает в Dists[Index] значение (P1 - P2).Size()
```

<a id="sym-1409353"></a>

## Chaos::Softs::FPBDShapeConstraintsBase::~FPBDShapeConstraintsBase

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDShapeConstraintsBase.h, строка 39 · prototype

```
Chaos::Softs::FPBDShapeConstraintsBase::~FPBDShapeConstraintsBase()
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1409354"></a>

## Chaos::Softs::FPBDShapeConstraintsBase::GetDelta

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDShapeConstraintsBase.h, строка 41 · function

```
FSolverVec3 Chaos::Softs::FPBDShapeConstraintsBase::GetDelta(const FSolverParticles & InParticles,const int32 Index) const
```

AST с фрагментами · строки 41–55

```
43 Вызывает checkSlow(Index >= ParticleOffset && Index < ParticleOffset + Dists.Num())
44 Если (InParticles.InvM(Index) == (FSolverReal)0.)
46   Возвращает FSolverVec3(0.)
48 Объявляет — const FSolverVec3& P1 = InParticles.P(Index);
49 Объявляет — const FSolverVec3& P2 = TargetPositions[Index];
50 Объявляет — const FSolverVec3 Difference = P1 - P2;
51 Объявляет — const FSolverReal Distance = Difference.Size();
52 Объявляет — const FSolverVec3 Direction = Difference / Distance;
53 Объявляет — const FSolverVec3 Delta = (Distance - Dists[Index - ParticleOffset]) * Direction;
54 Возвращает Stiffness * Delta / InParticles.InvM(Index)
```

<a id="sym-1409355"></a>

## Chaos::Softs::FPBDSoftBodyCollisionConstraintBase::SetWriteDebugContacts

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSoftBodyCollisionConstraint.h, строка 109 · function

```
void Chaos::Softs::FPBDSoftBodyCollisionConstraintBase::SetWriteDebugContacts(bool bWrite)
```

Выполняет присваивание bWriteDebugContacts из bWrite. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 109–109

```
109 Записывает в bWriteDebugContacts значение bWrite
```

<a id="sym-1409356"></a>

## Chaos::Softs::FPBDSoftBodyCollisionConstraintBase::ApplyWithPlanarConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSoftBodyCollisionConstraint.h, строка 112 · prototype

```
void Chaos::Softs::FPBDSoftBodyCollisionConstraintBase::ApplyWithPlanarConstraints(FSolverParticlesRange & Particles,const FSolverReal Dt,const TArray<FSolverCollisionParticlesRange> & CollisionParticles,bool bGeneratePlanarConstraints)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398069)

Комментарий исходника

```
Follow planar constraint settings and either generate or apply planar constraints if requested.
```

<a id="sym-1409357"></a>

## Chaos::Softs::FPBDSoftBodyCollisionConstraintBase::Apply

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSoftBodyCollisionConstraint.h, строка 115 · prototype

```
void Chaos::Softs::FPBDSoftBodyCollisionConstraintBase::Apply(FSolverParticlesRange & Particles,const FSolverReal Dt,const TArray<FSolverCollisionParticlesRange> & CollisionParticles)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398070)

Комментарий исходника

```
Ignore planar constraint settings and do a full collision detection and apply impulses
```

<a id="sym-1409358"></a>

## Chaos::Softs::FPBDSoftBodyCollisionConstraintBase::UpdateLinearSystem

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSoftBodyCollisionConstraint.h, строка 117 · prototype

```
void Chaos::Softs::FPBDSoftBodyCollisionConstraintBase::UpdateLinearSystem(const FSolverParticlesRange & Particles,const FSolverReal Dt,const TArray<FSolverCollisionParticlesRange> & CollisionParticles,FEvolutionLinearSystem & LinearSystem) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398085)

<a id="sym-1409359"></a>

## Chaos::Softs::FPBDSoftBodyCollisionConstraintBase::OnCollisionRangeRemoved

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSoftBodyCollisionConstraint.h, строка 119 · function

```
void Chaos::Softs::FPBDSoftBodyCollisionConstraintBase::OnCollisionRangeRemoved(int32 CollisionRangeId)
```

AST · строки 119–128

```
121 Цикл — for (TMap<FParticleRangeIndex, FPBDComplexColliderBoneData>::TIterator Iter = ComplexBoneData.CreateIterator(); Iter; ++Iter)
123   Если (Iter.Key().RangeId == CollisionRangeId)
125     Вызывает Iter.RemoveCurrent()
```

<a id="sym-1409360"></a>

## Chaos::Softs::FPBDSoftBodyCollisionConstraintBase::GetParticleClothThickness

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSoftBodyCollisionConstraint.h, строка 130 · function

```
FSolverReal Chaos::Softs::FPBDSoftBodyCollisionConstraintBase::GetParticleClothThickness(int32 ParticleIndex) const
```

Возвращает результат SoftBodyCollisionThicknessWeighted.GetValue с аргументами ParticleIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 130–133

```
132 Возвращает SoftBodyCollisionThicknessWeighted.GetValue(ParticleIndex)
```

<a id="sym-1409361"></a>

## Chaos::Softs::FPBDSoftBodyCollisionConstraintBase::GetParticleInnerThickness

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSoftBodyCollisionConstraint.h, строка 135 · function

```
FSolverReal Chaos::Softs::FPBDSoftBodyCollisionConstraintBase::GetParticleInnerThickness(int32 ParticleIndex) const
```

Возвращает результат InnerCollisionThickness.GetValue с аргументами ParticleIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–138

```
137 Возвращает InnerCollisionThickness.GetValue(ParticleIndex)
```

<a id="sym-1409362"></a>

## Chaos::Softs::FPBDSoftBodyCollisionConstraintBase::ApplySimpleInternal

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSoftBodyCollisionConstraint.h, строка 143 · prototype

```
void Chaos::Softs::FPBDSoftBodyCollisionConstraintBase::ApplySimpleInternal(FSolverParticlesRange & Particles,const FSolverReal Dt,const TArray<FSolverCollisionParticlesRange> & CollisionParticles)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398072)

<a id="sym-1409363"></a>

## Chaos::Softs::FPBDSoftBodyCollisionConstraintBase::ApplyComplexInternal

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSoftBodyCollisionConstraint.h, строка 145 · prototype

```
void Chaos::Softs::FPBDSoftBodyCollisionConstraintBase::ApplyComplexInternal(FSolverParticlesRange & Particles,const FSolverReal Dt,const TArray<FSolverCollisionParticlesRange> & CollisionParticles)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398074)

<a id="sym-1409364"></a>

## Chaos::Softs::FPBDSoftBodyCollisionConstraintBase::ApplyInternalCCD

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSoftBodyCollisionConstraint.h, строка 147 · prototype

```
void Chaos::Softs::FPBDSoftBodyCollisionConstraintBase::ApplyInternalCCD(FSolverParticlesRange & Particles,const FSolverReal Dt,const TArray<FSolverCollisionParticlesRange> & CollisionParticles) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398080)

<a id="sym-1409365"></a>

## Chaos::Softs::FPBDSoftBodyCollisionConstraintBase::ApplySimpleInternalISPC

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSoftBodyCollisionConstraint.h, строка 149 · prototype

```
void Chaos::Softs::FPBDSoftBodyCollisionConstraintBase::ApplySimpleInternalISPC(FSolverParticlesRange & Particles,const FSolverReal Dt,const TArray<FSolverCollisionParticlesRange> & CollisionParticles,bool bGeneratePlanarConstraints)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398082)

<a id="sym-1409366"></a>

## Chaos::Softs::FPBDSoftBodyCollisionConstraintBase::ApplyComplexInternalISPC

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSoftBodyCollisionConstraint.h, строка 150 · prototype

```
void Chaos::Softs::FPBDSoftBodyCollisionConstraintBase::ApplyComplexInternalISPC(FSolverParticlesRange & Particles,const FSolverReal Dt,const TArray<FSolverCollisionParticlesRange> & CollisionParticles,bool bGeneratePlanarConstraints)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398084)

<a id="sym-1409367"></a>

## Chaos::Softs::FPBDSoftBodyCollisionConstraintBase::InitPlanarConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSoftBodyCollisionConstraint.h, строка 152 · prototype

```
void Chaos::Softs::FPBDSoftBodyCollisionConstraintBase::InitPlanarConstraints(const FSolverParticlesRange & Particles,bool bWithFriction)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398071)

<a id="sym-1409368"></a>

## Chaos::Softs::FPBDSoftBodyCollisionConstraintBase::FinalizePlanarConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSoftBodyCollisionConstraint.h, строка 153 · prototype

```
void Chaos::Softs::FPBDSoftBodyCollisionConstraintBase::FinalizePlanarConstraints(const FSolverParticlesRange & Particles)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398078)

<a id="sym-1409369"></a>

## Chaos::Softs::FPBDSoftBodyCollisionConstraintBase::ApplyPlanarConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSoftBodyCollisionConstraint.h, строка 154 · prototype

```
void Chaos::Softs::FPBDSoftBodyCollisionConstraintBase::ApplyPlanarConstraints(FSolverParticlesRange & Particles,const FSolverReal Dt)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398079)

<a id="sym-1409370"></a>

## Chaos::Softs::FPBDSoftBodyCollisionConstraintBase::FPBDSoftBodyCollisionPlanarConstraint::FPBDSoftBodyCollisionPlanarConstraint

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSoftBodyCollisionConstraint.h, строка 184 · prototype

```
Chaos::Softs::FPBDSoftBodyCollisionConstraintBase::FPBDSoftBodyCollisionPlanarConstraint::FPBDSoftBodyCollisionPlanarConstraint()
```

Явное объявление · строки 184–184

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1409371"></a>

## Chaos::Softs::FPBDSoftBodyCollisionConstraintBase::FPBDSoftBodyCollisionPlanarConstraint::~FPBDSoftBodyCollisionPlanarConstraint

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSoftBodyCollisionConstraint.h, строка 185 · prototype

```
Chaos::Softs::FPBDSoftBodyCollisionConstraintBase::FPBDSoftBodyCollisionPlanarConstraint::~FPBDSoftBodyCollisionPlanarConstraint()
```

Явное объявление · строки 185–185

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1409372"></a>

## Chaos::Softs::FPBDSoftBodyCollisionConstraintBase::FPBDSoftBodyCollisionPlanarConstraint::FPBDSoftBodyCollisionPlanarConstraint

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSoftBodyCollisionConstraint.h, строка 186 · function

```
Chaos::Softs::FPBDSoftBodyCollisionConstraintBase::FPBDSoftBodyCollisionPlanarConstraint::FPBDSoftBodyCollisionPlanarConstraint(const FSolverReal InFriction)
```

AST · строки 186–188

```
187 Инициализирует — :FPBDPlanarConstraints(InFriction)
188 Пустое тело функции.
```

<a id="sym-1409373"></a>

## Chaos::Softs::FPBDSoftBodyCollisionConstraintBase::FPBDSoftBodyCollisionPlanarConstraint::GetUniqueConstraintIndices

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSoftBodyCollisionConstraint.h, строка 190 · function

```
TArray<int32> & Chaos::Softs::FPBDSoftBodyCollisionConstraintBase::FPBDSoftBodyCollisionPlanarConstraint::GetUniqueConstraintIndices()
```

Границы Ctags · строки 190–190

```
190 Возвращает UniqueConstraintIndices
```

<a id="sym-1409374"></a>

## Chaos::Softs::FPBDSoftBodyCollisionConstraintBase::FPBDSoftBodyCollisionPlanarConstraint::GetTargetPositions

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSoftBodyCollisionConstraint.h, строка 191 · function

```
TArray<FSolverVec3> & Chaos::Softs::FPBDSoftBodyCollisionConstraintBase::FPBDSoftBodyCollisionPlanarConstraint::GetTargetPositions()
```

Границы Ctags · строки 191–191

```
191 Возвращает TargetPositions
```

<a id="sym-1409375"></a>

## Chaos::Softs::FPBDSoftBodyCollisionConstraintBase::FPBDSoftBodyCollisionPlanarConstraint::GetTargetNormals

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSoftBodyCollisionConstraint.h, строка 192 · function

```
TArray<FSolverVec3> & Chaos::Softs::FPBDSoftBodyCollisionConstraintBase::FPBDSoftBodyCollisionPlanarConstraint::GetTargetNormals()
```

Границы Ctags · строки 192–192

```
192 Возвращает TargetNormals
```

<a id="sym-1409376"></a>

## Chaos::Softs::FPBDSoftBodyCollisionConstraintBase::FPBDSoftBodyCollisionPlanarConstraint::GetTargetVelocities

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSoftBodyCollisionConstraint.h, строка 193 · function

```
TArray<FSolverVec3> & Chaos::Softs::FPBDSoftBodyCollisionConstraintBase::FPBDSoftBodyCollisionPlanarConstraint::GetTargetVelocities()
```

Границы Ctags · строки 193–193

```
193 Возвращает TargetVelocities
```

<a id="sym-1409377"></a>

## Chaos::Softs::FPBDSoftBodyCollisionConstraint::SetProperties

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSoftBodyCollisionConstraint.h, строка 231 · prototype

```
void Chaos::Softs::FPBDSoftBodyCollisionConstraint::SetProperties(const FCollectionPropertyConstFacade & PropertyCollection,const TMap<FString,TConstArrayView<float>> & WeightMaps)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398088)

<a id="sym-1409378"></a>

## Chaos::Softs::FPBDSoftBodyCollisionConstraint::SetProperties

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSoftBodyCollisionConstraint.h, строка 235 · function

```
void Chaos::Softs::FPBDSoftBodyCollisionConstraint::SetProperties(const FCollectionPropertyConstFacade & PropertyCollection)
```

AST · строки 235–238

```
237 Вызывает SetProperties(PropertyCollection, TMap<FString, TConstArrayView<float>>())
```

<a id="sym-1409379"></a>

## Chaos::Softs::FPBDSoftBodyCollisionConstraint::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSoftBodyCollisionConstraint.h, строка 243 · prototype

```
Chaos::Softs::FPBDSoftBodyCollisionConstraint::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME(CollisionThickness,float)
```

[Одноимённые определения макроса](macros.md#macro-1909)

<a id="sym-1409380"></a>

## Chaos::Softs::FPBDSoftBodyCollisionConstraint::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSoftBodyCollisionConstraint.h, строка 244 · prototype

```
Chaos::Softs::FPBDSoftBodyCollisionConstraint::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME(ClothCollisionThickness,float)
```

[Одноимённые определения макроса](macros.md#macro-1909)

<a id="sym-1409381"></a>

## Chaos::Softs::FPBDSoftBodyCollisionConstraint::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSoftBodyCollisionConstraint.h, строка 245 · prototype

```
Chaos::Softs::FPBDSoftBodyCollisionConstraint::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME(FrictionCoefficient,float)
```

[Одноимённые определения макроса](macros.md#macro-1909)

<a id="sym-1409382"></a>

## Chaos::Softs::FPBDSoftBodyCollisionConstraint::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSoftBodyCollisionConstraint.h, строка 246 · prototype

```
Chaos::Softs::FPBDSoftBodyCollisionConstraint::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME(UseCCD,bool)
```

[Одноимённые определения макроса](macros.md#macro-1909)

<a id="sym-1409383"></a>

## Chaos::Softs::FPBDSoftBodyCollisionConstraint::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSoftBodyCollisionConstraint.h, строка 247 · prototype

```
Chaos::Softs::FPBDSoftBodyCollisionConstraint::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME(ProximityStiffness,float)
```

[Одноимённые определения макроса](macros.md#macro-1909)

<a id="sym-1409384"></a>

## Chaos::Softs::FPBDSoftBodyCollisionConstraint::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSoftBodyCollisionConstraint.h, строка 248 · prototype

```
Chaos::Softs::FPBDSoftBodyCollisionConstraint::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME(EnableSimpleColliders,bool)
```

[Одноимённые определения макроса](macros.md#macro-1909)

<a id="sym-1409385"></a>

## Chaos::Softs::FPBDSoftBodyCollisionConstraint::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSoftBodyCollisionConstraint.h, строка 249 · prototype

```
Chaos::Softs::FPBDSoftBodyCollisionConstraint::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME(UsePlanarConstraintForSimpleColliders,bool)
```

[Одноимённые определения макроса](macros.md#macro-1909)

<a id="sym-1409386"></a>

## Chaos::Softs::FPBDSoftBodyCollisionConstraint::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSoftBodyCollisionConstraint.h, строка 250 · prototype

```
Chaos::Softs::FPBDSoftBodyCollisionConstraint::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME(EnableComplexColliders,bool)
```

[Одноимённые определения макроса](macros.md#macro-1909)

<a id="sym-1409387"></a>

## Chaos::Softs::FPBDSoftBodyCollisionConstraint::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSoftBodyCollisionConstraint.h, строка 251 · prototype

```
Chaos::Softs::FPBDSoftBodyCollisionConstraint::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME(UsePlanarConstraintForComplexColliders,bool)
```

[Одноимённые определения макроса](macros.md#macro-1909)

<a id="sym-1409388"></a>

## Chaos::Softs::FPBDSoftBodyCollisionConstraint::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSoftBodyCollisionConstraint.h, строка 253 · prototype

```
Chaos::Softs::FPBDSoftBodyCollisionConstraint::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME(InnerCollisionThickness,float)
```

[Одноимённые определения макроса](macros.md#macro-1908)

<a id="sym-1409389"></a>

## Chaos::Softs::FSolverParticles::FSolverParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSoftsSolverParticles.h, строка 24 · function

```
Chaos::Softs::FSolverParticles::FSolverParticles()
```

AST · строки 24–28

```
25 Инициализирует — : Base()
27 Вызывает TArrayCollection::AddArray(&MPAndInvM)
```

<a id="sym-1409390"></a>

## Chaos::Softs::FSolverParticles::FSolverParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSoftsSolverParticles.h, строка 29 · prototype

```
Chaos::Softs::FSolverParticles::FSolverParticles(const FSolverParticles & Other)
```

Явное объявление · строки 29–29

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1409391"></a>

## Chaos::Softs::FSolverParticles::FSolverParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSoftsSolverParticles.h, строка 30 · function

```
Chaos::Softs::FSolverParticles::FSolverParticles(FSolverParticles && Other)
```

AST · строки 30–34

```
31 Инициализирует — : Base(MoveTemp(Other)), MPAndInvM(MoveTemp(Other.MPAndInvM))
33 Вызывает TArrayCollection::AddArray(&MPAndInvM)
```

<a id="sym-1409392"></a>

## Chaos::Softs::FSolverParticles::P

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSoftsSolverParticles.h, строка 36 · function

```
const FSolverVec3 & Chaos::Softs::FSolverParticles::P(const int32 index) const
```

Границы Ctags · строки 36–36

```
36 Возвращает MPAndInvM[index].P
```

<a id="sym-1409393"></a>

## Chaos::Softs::FSolverParticles::P

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSoftsSolverParticles.h, строка 37 · function

```
FSolverVec3 & Chaos::Softs::FSolverParticles::P(const int32 index)
```

Границы Ctags · строки 37–37

```
37 Возвращает MPAndInvM[index].P
```

<a id="sym-1409394"></a>

## Chaos::Softs::FSolverParticles::X

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSoftsSolverParticles.h, строка 38 · function

```
const FSolverVec3 & Chaos::Softs::FSolverParticles::X(const int32 index) const
```

Границы Ctags с фрагментами · строки 38–42

```
39 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return Base::X(index);
41 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1409395"></a>

## Chaos::Softs::FSolverParticles::X

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSoftsSolverParticles.h, строка 43 · function

```
FSolverVec3 & Chaos::Softs::FSolverParticles::X(const int32 index)
```

Границы Ctags с фрагментами · строки 43–47

```
44 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return Base::X(index);
46 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1409396"></a>

## Chaos::Softs::FSolverParticles::GetP

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSoftsSolverParticles.h, строка 48 · function

```
const FSolverVec3 & Chaos::Softs::FSolverParticles::GetP(const int32 index) const
```

Границы Ctags · строки 48–48

```
48 Возвращает MPAndInvM[index].P
```

<a id="sym-1409397"></a>

## Chaos::Softs::FSolverParticles::SetP

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSoftsSolverParticles.h, строка 49 · function

```
void Chaos::Softs::FSolverParticles::SetP(const int32 index,const FSolverVec3 & InP)
```

AST · строки 49–49

```
49 Записывает в MPAndInvM[index].P значение InP
```

<a id="sym-1409398"></a>

## Chaos::Softs::FSolverParticles::VPrev

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSoftsSolverParticles.h, строка 53 · function

```
const FSolverVec3 & Chaos::Softs::FSolverParticles::VPrev(const int32 Index) const
```

Возвращает результат Acceleration с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 53–53

```
53 Возвращает Acceleration(Index)
```

<a id="sym-1409399"></a>

## Chaos::Softs::FSolverParticles::VPrev

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSoftsSolverParticles.h, строка 54 · function

```
FSolverVec3 & Chaos::Softs::FSolverParticles::VPrev(const int32 Index)
```

Возвращает результат Acceleration с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 54–54

```
54 Возвращает Acceleration(Index)
```

<a id="sym-1409400"></a>

## Chaos::Softs::FSolverParticles::PAndInvM

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSoftsSolverParticles.h, строка 56 · function

```
const FPAndInvM & Chaos::Softs::FSolverParticles::PAndInvM(const int32 index) const
```

Возвращает результат индексирования MPAndInvM значением index. Проверка допустимости индекса внутри оператора [] зависит от типа MPAndInvM.

Границы Ctags · строки 56–56

```
56 Возвращает MPAndInvM[index]
```

<a id="sym-1409401"></a>

## Chaos::Softs::FSolverParticles::PAndInvM

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSoftsSolverParticles.h, строка 57 · function

```
FPAndInvM & Chaos::Softs::FSolverParticles::PAndInvM(const int32 index)
```

Возвращает результат индексирования MPAndInvM значением index. Проверка допустимости индекса внутри оператора [] зависит от типа MPAndInvM.

Границы Ctags · строки 57–57

```
57 Возвращает MPAndInvM[index]
```

<a id="sym-1409402"></a>

## Chaos::Softs::FSolverParticles::GetPAndInvM

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSoftsSolverParticles.h, строка 59 · function

```
TArrayCollectionArray<FPAndInvM> & Chaos::Softs::FSolverParticles::GetPAndInvM()
```

Границы Ctags · строки 59–59

```
59 Возвращает MPAndInvM
```

<a id="sym-1409403"></a>

## Chaos::Softs::FSolverParticles::GetPAndInvM

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSoftsSolverParticles.h, строка 60 · function

```
const TArrayCollectionArray<FPAndInvM> & Chaos::Softs::FSolverParticles::GetPAndInvM() const
```

Границы Ctags · строки 60–60

```
60 Возвращает MPAndInvM
```

<a id="sym-1409404"></a>

## Chaos::Softs::FSolverParticles::GetVPrev

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSoftsSolverParticles.h, строка 62 · function

```
TArrayCollectionArray<FSolverVec3> & Chaos::Softs::FSolverParticles::GetVPrev()
```

Возвращает результат GetAcceleration без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 62–62

```
62 Возвращает GetAcceleration()
```

<a id="sym-1409405"></a>

## Chaos::Softs::FSolverParticles::GetVPrev

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSoftsSolverParticles.h, строка 63 · function

```
const TArrayCollectionArray<FSolverVec3> & Chaos::Softs::FSolverParticles::GetVPrev() const
```

Возвращает результат GetAcceleration без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 63–63

```
63 Возвращает GetAcceleration()
```

<a id="sym-1409406"></a>

## Chaos::Softs::FSolverParticles::GetConstArrayView

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSoftsSolverParticles.h, строка 67 · function

```
TConstArrayView<T> Chaos::Softs::FSolverParticles::GetConstArrayView(const TArray<T> & Data) const
```

AST · строки 67–67

```
67 Возвращает TConstArrayView<T>(Data)
```

<a id="sym-1409407"></a>

## Chaos::Softs::FSolverParticles::GetArrayView

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSoftsSolverParticles.h, строка 69 · function

```
TArrayView<T> Chaos::Softs::FSolverParticles::GetArrayView(const TArray<T> & Data)
```

AST · строки 69–69

```
69 Возвращает TArrayView<T>(Data)
```

<a id="sym-1409408"></a>

## Chaos::Softs::FPBDSphericalConstraint::IsEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSphericalConstraint.h, строка 37 · function

```
bool Chaos::Softs::FPBDSphericalConstraint::IsEnabled(const FCollectionPropertyConstFacade & PropertyCollection)
```

Возвращает результат IsMaxDistanceEnabled с аргументами PropertyCollection, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает IsMaxDistanceEnabled(PropertyCollection, false)
```

<a id="sym-1409409"></a>

## Chaos::Softs::FPBDSphericalConstraint::FPBDSphericalConstraint

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSphericalConstraint.h, строка 42 · function

```
Chaos::Softs::FPBDSphericalConstraint::FPBDSphericalConstraint(const uint32 InParticleOffset,const uint32 InParticleCount,const TArray<FSolverVec3> & InAnimationPositions,const TMap<FString,TConstArrayView<FRealSingle>> & WeightMaps,const FCollectionPropertyConstFacade & PropertyCollection,FSolverReal MeshScale)
```

AST · строки 42–59

```
50 Инициализирует — : AnimationPositions(InAnimationPositions) , SphereRadii(WeightMaps.FindRef(GetMaxDistanceString(PropertyCollection, MaxDistanceName.ToString()))) , ParticleOffset(InParticleOffset) , ParticleCount(InParticleCount) , Scale(MeshScale) , MaxDistanceBase((FSolverReal)GetLowMaxDistance(PropertyCollection, 0.f)) , MaxDistanceRange((FSolverReal)GetHighMaxDistance(PropertyCollection, 1.f) - MaxDistanceBase) , MaxDistanceIndex(PropertyCollection)
58 Пустое тело функции.
```

<a id="sym-1409410"></a>

## Chaos::Softs::FPBDSphericalConstraint::FPBDSphericalConstraint

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSphericalConstraint.h, строка 61 · function

```
Chaos::Softs::FPBDSphericalConstraint::FPBDSphericalConstraint(const uint32 InParticleOffset,const uint32 InParticleCount,const TArray<FSolverVec3> & InAnimationPositions,const TConstArrayView<FRealSingle> & InSphereRadii)
```

AST · строки 61–74

```
67 Инициализирует — : AnimationPositions(InAnimationPositions) , SphereRadii(InSphereRadii) , ParticleOffset(InParticleOffset) , ParticleCount(InParticleCount) , Scale((FSolverReal)1.) , MaxDistanceIndex(ForceInit)
73 Пустое тело функции.
```

<a id="sym-1409411"></a>

## Chaos::Softs::FPBDSphericalConstraint::~FPBDSphericalConstraint

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSphericalConstraint.h, строка 76 · prototype

```
Chaos::Softs::FPBDSphericalConstraint::~FPBDSphericalConstraint()
```

Явное объявление · строки 76–76

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1409412"></a>

## Chaos::Softs::FPBDSphericalConstraint::SetProperties

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSphericalConstraint.h, строка 78 · prototype

```
void Chaos::Softs::FPBDSphericalConstraint::SetProperties(const FCollectionPropertyConstFacade & PropertyCollection,const TMap<FString,TConstArrayView<FRealSingle>> & WeightMaps,FSolverReal MeshScale)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398089)

<a id="sym-1409413"></a>

## Chaos::Softs::FPBDSphericalConstraint::Apply

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSphericalConstraint.h, строка 84 · function

```
void Chaos::Softs::FPBDSphericalConstraint::Apply(SolverParticlesOrRange & Particles,const FSolverReal Dt) const
```

AST · строки 84–105

```
86 Вызывает SCOPE_CYCLE_COUNTER(STAT_PBD_Spherical)
88 Если (bRealTypeCompatibleWithISPC && bChaos_Spherical_ISPC_Enabled)
90   Вызывает ApplyHelperISPC(Particles, Dt)
92 Иначе
94   Если (SphereRadii.Num() == ParticleCount)
96     Объявляет — constexpr bool bHasMaxDistance = true;
97     Вызывает ApplyHelper<bHasMaxDistance>(Particles, Dt)
99   Иначе
101     Объявляет — constexpr bool bHasMaxDistance = false;
102     Вызывает ApplyHelper<bHasMaxDistance>(Particles, Dt)
```

<a id="sym-1409414"></a>

## Chaos::Softs::FPBDSphericalConstraint::SetScale

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSphericalConstraint.h, строка 108 · function

```
void Chaos::Softs::FPBDSphericalConstraint::SetScale(FSolverReal InScale)
```

Выполняет присваивание Scale из InScale. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 108–108

```
108 Записывает в Scale значение InScale
```

<a id="sym-1409415"></a>

## Chaos::Softs::FPBDSphericalConstraint::GetScale

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSphericalConstraint.h, строка 109 · function

```
FSolverReal Chaos::Softs::FPBDSphericalConstraint::GetScale() const
```

AST · строки 109–109

```
109 Возвращает Scale
```

<a id="sym-1409416"></a>

## Chaos::Softs::FPBDSphericalConstraint::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSphericalConstraint.h, строка 111 · prototype

```
Chaos::Softs::FPBDSphericalConstraint::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME(MaxDistance,float)
```

[Одноимённые определения макроса](macros.md#macro-1908)

<a id="sym-1409417"></a>

## Chaos::Softs::FPBDSphericalConstraint::ApplyHelper

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSphericalConstraint.h, строка 116 · function

```
void Chaos::Softs::FPBDSphericalConstraint::ApplyHelper(SolverParticlesOrRange & Particles,const FSolverReal Dt) const
```

AST · строки 116–142

```
118 Объявляет — const TConstArrayView<FSolverVec3> AnimationPositionsView = Particles.GetConstArrayView(AnimationPositions);
119 Вызывает PhysicsParallelFor(ParticleCount, [this, &Particles, Dt, &AnimationPositionsView](int32 Index) // TODO: profile need for parallel loop based on particle count { const int32 ParticleIndex = ParticleOffset + Index; if (Particles.InvM(ParticleIndex) == 0) { return; } const FSolverReal Radius = (bHasMaxDistance ? MaxDistanceBase + MaxDistanceRange * SphereRadii[Index] : MaxDistanceBase) * Scale; const FSolverVec3& Center = AnimationPositionsView[ParticleIndex]; const FSolverVec3 CenterToParticle = Particles.P(ParticleIndex) - Center; const FSolverReal DistanceSquared = CenterToParticle.SizeSquared(); static const FSolverReal DeadZoneSquareRadius = UE_SMALL_NUMBER; // We will not push the particle away in the dead zone if (DistanceSquared > FMath::Square(Radius) + DeadZoneSquareRadius) { const FSolverReal Distance = FMath::Sqrt(DistanceSquared); const FSolverVec3 PositionOnSphere = (Radius / Distance) * CenterToParticle; Particles.P(ParticleIndex) = Center + PositionOnSphere; } })
```

<a id="sym-1409418"></a>

## Chaos::Softs::FPBDSphericalConstraint::ApplyHelper::__anon1c7de9290102

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSphericalConstraint.h, строка 120 · function

```
Chaos::Softs::FPBDSphericalConstraint::ApplyHelper::__anon1c7de9290102(int32 Index)
```

Лямбда AST · строки 120–141

```
119 Захват лямбды — [this, &Particles, Dt, &AnimationPositionsView]
121 Объявляет — const int32 ParticleIndex = ParticleOffset + Index;
123 Если (Particles.InvM(ParticleIndex) == 0)
125   Завершает вызов без значения
128 Объявляет — const FSolverReal Radius = (bHasMaxDistance ? MaxDistanceBase + MaxDistanceRange * SphereRadii[Index] : MaxDistanceBase) * Scale;
129 Объявляет — const FSolverVec3& Center = AnimationPositionsView[ParticleIndex];
131 Объявляет — const FSolverVec3 CenterToParticle = Particles.P(ParticleIndex) - Center;
132 Объявляет — const FSolverReal DistanceSquared = CenterToParticle.SizeSquared();
134 Объявляет — static const FSolverReal DeadZoneSquareRadius = UE_SMALL_NUMBER;
135 Если (DistanceSquared > FMath::Square(Radius) + DeadZoneSquareRadius)
137   Объявляет — const FSolverReal Distance = FMath::Sqrt(DistanceSquared);
138   Объявляет — const FSolverVec3 PositionOnSphere = (Radius / Distance) * CenterToParticle;
139   Записывает в Particles.P(ParticleIndex) значение Center + PositionOnSphere
```

<a id="sym-1409419"></a>

## Chaos::Softs::FPBDSphericalConstraint::ApplyHelperISPC

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSphericalConstraint.h, строка 145 · prototype

```
void Chaos::Softs::FPBDSphericalConstraint::ApplyHelperISPC(SolverParticlesOrRange & Particles,const FSolverReal Dt) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398090)

<a id="sym-1409420"></a>

## Chaos::Softs::FPBDSphericalConstraint::UE_CHAOS_DECLARE_INDEXED_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSphericalConstraint.h, строка 158 · prototype

```
Chaos::Softs::FPBDSphericalConstraint::UE_CHAOS_DECLARE_INDEXED_PROPERTYCOLLECTION_NAME(MaxDistance,float)
```

[Одноимённые определения макроса](macros.md#macro-1907)

<a id="sym-1409421"></a>

## Chaos::Softs::FPBDSphericalBackstopConstraint::IsEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSphericalConstraint.h, строка 164 · function

```
bool Chaos::Softs::FPBDSphericalBackstopConstraint::IsEnabled(const FCollectionPropertyConstFacade & PropertyCollection)
```

AST · строки 164–168

```
166 Возвращает IsBackstopRadiusEnabled(PropertyCollection, false) || // Radius makes more sense than distance to enable the constraint here, since without any radius there isn't a backstop IsBackstopRadiusAnimatable(PropertyCollection, false)
```

<a id="sym-1409422"></a>

## Chaos::Softs::FPBDSphericalBackstopConstraint::FPBDSphericalBackstopConstraint

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSphericalConstraint.h, строка 170 · function

```
Chaos::Softs::FPBDSphericalBackstopConstraint::FPBDSphericalBackstopConstraint(const int32 InParticleOffset,const int32 InParticleCount,const TArray<FSolverVec3> & InAnimationPositions,const TArray<FSolverVec3> & InAnimationNormals,const TMap<FString,TConstArrayView<FRealSingle>> & WeightMaps,const FCollectionPropertyConstFacade & PropertyCollection,FSolverReal MeshScale,bool bInUseGlobalIndexation=true)
```

AST · строки 170–197

```
180 Инициализирует — : AnimationPositions(InAnimationPositions) , AnimationNormals(InAnimationNormals) , SphereRadii(WeightMaps.FindRef(GetBackstopRadiusString(PropertyCollection, BackstopRadiusName.ToString()))) , SphereOffsetDistances(WeightMaps.FindRef(GetBackstopDistanceString(PropertyCollection, BackstopDistanceName.ToString()))) , ParticleOffset(InParticleOffset) , ParticleCount(InParticleCount) , Scale(MeshScale) , BackstopRadiusBase((FSolverReal)FMath::Max(GetLowBackstopRadius(PropertyCollection, 0.f), 0.f)) , BackstopRadiusRange((FSolverReal)FMath::Max(GetHighBackstopRadius(PropertyCollection, 1.f), 0.f) - BackstopRadiusBase) , BackstopDistanceBase((FSolverReal)GetLowBackstopDistance(PropertyCollection, 0.f)) , BackstopDistanceRange((FSolverReal)GetHighBackstopDistance(PropertyCollection, 1.f) - BackstopDistanceBase) , bUseLegacyBackstop(GetUseLegacyBackstop(PropertyCollection, false)) // Only set the legacy backstop in constructor , bMeshUseGlobalIndexation(bInUseGlobalIndexation) , BackstopDistanceIndex(PropertyCollection) , BackstopRadiusIndex(PropertyCollection) , UseLegacyBackstopIndex(PropertyCollection)
196 Пустое тело функции.
```

<a id="sym-1409423"></a>

## Chaos::Softs::FPBDSphericalBackstopConstraint::FPBDSphericalBackstopConstraint

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSphericalConstraint.h, строка 199 · function

```
Chaos::Softs::FPBDSphericalBackstopConstraint::FPBDSphericalBackstopConstraint(const int32 InParticleOffset,const int32 InParticleCount,const TArray<FSolverVec3> & InAnimationPositions,const TArray<FSolverVec3> & InAnimationNormals,const TConstArrayView<FRealSingle> & InSphereRadii,const TConstArrayView<FRealSingle> & InSphereOffsetDistances,const bool bInUseLegacyBackstop,bool bInUseGlobalIndexation=true)
```

AST · строки 199–223

```
209 Инициализирует — : AnimationPositions(InAnimationPositions) , AnimationNormals(InAnimationNormals) , SphereRadii(InSphereRadii) , SphereOffsetDistances(InSphereOffsetDistances) , ParticleOffset(InParticleOffset) , ParticleCount(InParticleCount) , Scale((FSolverReal)1.) , bEnabled(true) , bUseLegacyBackstop(bInUseLegacyBackstop) , bMeshUseGlobalIndexation(bInUseGlobalIndexation) , BackstopDistanceIndex(ForceInit) , BackstopRadiusIndex(ForceInit) , UseLegacyBackstopIndex(ForceInit)
222 Пустое тело функции.
```

<a id="sym-1409424"></a>

## Chaos::Softs::FPBDSphericalBackstopConstraint::~FPBDSphericalBackstopConstraint

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSphericalConstraint.h, строка 224 · prototype

```
Chaos::Softs::FPBDSphericalBackstopConstraint::~FPBDSphericalBackstopConstraint()
```

Явное объявление · строки 224–224

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1409425"></a>

## Chaos::Softs::FPBDSphericalBackstopConstraint::SetProperties

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSphericalConstraint.h, строка 226 · prototype

```
void Chaos::Softs::FPBDSphericalBackstopConstraint::SetProperties(const FCollectionPropertyConstFacade & PropertyCollection,const TMap<FString,TConstArrayView<FRealSingle>> & WeightMaps,FSolverReal MeshScale)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398091)

<a id="sym-1409426"></a>

## Chaos::Softs::FPBDSphericalBackstopConstraint::SetEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSphericalConstraint.h, строка 231 · function

```
void Chaos::Softs::FPBDSphericalBackstopConstraint::SetEnabled(bool bInEnabled)
```

Выполняет присваивание bEnabled из bInEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 231–231

```
231 Записывает в bEnabled значение bInEnabled
```

<a id="sym-1409427"></a>

## Chaos::Softs::FPBDSphericalBackstopConstraint::IsEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSphericalConstraint.h, строка 232 · function

```
bool Chaos::Softs::FPBDSphericalBackstopConstraint::IsEnabled() const
```

AST · строки 232–232

```
232 Возвращает bEnabled
```

<a id="sym-1409428"></a>

## Chaos::Softs::FPBDSphericalBackstopConstraint::Apply

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSphericalConstraint.h, строка 234 · function

```
void Chaos::Softs::FPBDSphericalBackstopConstraint::Apply(FSolverParticles & Particles,const FSolverReal Dt) const
```

AST · строки 234–238

```
236 Объявляет — FSolverParticlesRange ParticlesAsRange(&Particles, ParticleOffset, ParticleCount);
237 Возвращает Apply(ParticlesAsRange, Dt)
```

<a id="sym-1409429"></a>

## Chaos::Softs::FPBDSphericalBackstopConstraint::Apply

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSphericalConstraint.h, строка 240 · function

```
void Chaos::Softs::FPBDSphericalBackstopConstraint::Apply(FSolverParticlesRange & Particles,const FSolverReal Dt) const
```

AST · строки 240–319

```
242 Вызывает SCOPE_CYCLE_COUNTER(STAT_PBD_SphericalBackstop)
244 Если (bEnabled)
246   Если (bUseLegacyBackstop)
251     Если (bRealTypeCompatibleWithISPC && bChaos_Spherical_ISPC_Enabled)
253       Вызывает ApplyLegacyHelperISPC(Particles, Dt)
255     Иначе
255       Если (SphereRadii.Num() == ParticleCount)
257         Если (SphereOffsetDistances.Num() == ParticleCount)
259           Объявляет — constexpr bool bHasBackstopDistance = true;
260           Объявляет — constexpr bool bHasBackstopRadius = true;
261           Вызывает ApplyLegacyHelper<bHasBackstopDistance, bHasBackstopRadius>(Particles, Dt)
263         Иначе
265           Объявляет — constexpr bool bHasBackstopDistance = false;
266           Объявляет — constexpr bool bHasBackstopRadius = true;
267           Вызывает ApplyLegacyHelper<bHasBackstopDistance, bHasBackstopRadius>(Particles, Dt)
270       Иначе
270         Если (SphereOffsetDistances.Num() == ParticleCount)
272           Объявляет — constexpr bool bHasBackstopDistance = true;
273           Объявляет — constexpr bool bHasBackstopRadius = false;
274           Вызывает ApplyLegacyHelper<bHasBackstopDistance, bHasBackstopRadius>(Particles, Dt)
276         Иначе
278           Объявляет — constexpr bool bHasBackstopDistance = false;
279           Объявляет — constexpr bool bHasBackstopRadius = false;
280           Вызывает ApplyLegacyHelper<bHasBackstopDistance, bHasBackstopRadius>(Particles, Dt)
283   Иначе
286     Если (bRealTypeCompatibleWithISPC && bChaos_Spherical_ISPC_Enabled)
288       Вызывает ApplyHelperISPC(Particles, Dt)
290     Иначе
290       Если (SphereRadii.Num() == ParticleCount)
292         Если (SphereOffsetDistances.Num() == ParticleCount)
294           Объявляет — constexpr bool bHasBackstopDistance = true;
295           Объявляет — constexpr bool bHasBackstopRadius = true;
296           Вызывает ApplyHelper<bHasBackstopDistance, bHasBackstopRadius>(Particles, Dt)
298         Иначе
300           Объявляет — constexpr bool bHasBackstopDistance = false;
301           Объявляет — constexpr bool bHasBackstopRadius = true;
302           Вызывает ApplyHelper<bHasBackstopDistance, bHasBackstopRadius>(Particles, Dt)
305       Иначе
305         Если (SphereOffsetDistances.Num() == ParticleCount)
307           Объявляет — constexpr bool bHasBackstopDistance = true;
308           Объявляет — constexpr bool bHasBackstopRadius = false;
309           Вызывает ApplyHelper<bHasBackstopDistance, bHasBackstopRadius>(Particles, Dt)
311         Иначе
313           Объявляет — constexpr bool bHasBackstopDistance = false;
314           Объявляет — constexpr bool bHasBackstopRadius = false;
315           Вызывает ApplyHelper<bHasBackstopDistance, bHasBackstopRadius>(Particles, Dt)
```

<a id="sym-1409430"></a>

## Chaos::Softs::FPBDSphericalBackstopConstraint::SetScale

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSphericalConstraint.h, строка 322 · function

```
void Chaos::Softs::FPBDSphericalBackstopConstraint::SetScale(FSolverReal InScale)
```

Выполняет присваивание Scale из InScale. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 322–322

```
322 Записывает в Scale значение InScale
```

<a id="sym-1409431"></a>

## Chaos::Softs::FPBDSphericalBackstopConstraint::GetScale

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSphericalConstraint.h, строка 323 · function

```
FSolverReal Chaos::Softs::FPBDSphericalBackstopConstraint::GetScale() const
```

AST · строки 323–323

```
323 Возвращает Scale
```

<a id="sym-1409432"></a>

## Chaos::Softs::FPBDSphericalBackstopConstraint::UseLegacyBackstop

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSphericalConstraint.h, строка 325 · function

```
bool Chaos::Softs::FPBDSphericalBackstopConstraint::UseLegacyBackstop() const
```

AST · строки 325–328

```
327 Возвращает bUseLegacyBackstop
```

<a id="sym-1409433"></a>

## Chaos::Softs::FPBDSphericalBackstopConstraint::GetBackstopRadius

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSphericalConstraint.h, строка 330 · function

```
FSolverReal Chaos::Softs::FPBDSphericalBackstopConstraint::GetBackstopRadius(int32 ConstraintIndex) const
```

AST · строки 330–333

```
332 Возвращает SphereRadii.Num() == ParticleCount ? BackstopRadiusBase + BackstopRadiusRange * SphereRadii[ConstraintIndex] : BackstopRadiusBase
```

<a id="sym-1409434"></a>

## Chaos::Softs::FPBDSphericalBackstopConstraint::GetBackstopDistance

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSphericalConstraint.h, строка 335 · function

```
FSolverReal Chaos::Softs::FPBDSphericalBackstopConstraint::GetBackstopDistance(int32 ConstraintIndex) const
```

AST · строки 335–338

```
337 Возвращает SphereOffsetDistances.Num() == ParticleCount ? BackstopDistanceBase + BackstopDistanceRange * SphereOffsetDistances[ConstraintIndex] : BackstopDistanceBase
```

<a id="sym-1409435"></a>

## Chaos::Softs::FPBDSphericalBackstopConstraint::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSphericalConstraint.h, строка 340 · prototype

```
Chaos::Softs::FPBDSphericalBackstopConstraint::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME(BackstopDistance,float)
```

[Одноимённые определения макроса](macros.md#macro-1908)

<a id="sym-1409436"></a>

## Chaos::Softs::FPBDSphericalBackstopConstraint::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSphericalConstraint.h, строка 341 · prototype

```
Chaos::Softs::FPBDSphericalBackstopConstraint::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME(BackstopRadius,float)
```

[Одноимённые определения макроса](macros.md#macro-1908)

<a id="sym-1409437"></a>

## Chaos::Softs::FPBDSphericalBackstopConstraint::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSphericalConstraint.h, строка 342 · prototype

```
Chaos::Softs::FPBDSphericalBackstopConstraint::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME(UseLegacyBackstop,bool)
```

[Одноимённые определения макроса](macros.md#macro-1908)

<a id="sym-1409438"></a>

## Chaos::Softs::FPBDSphericalBackstopConstraint::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSphericalConstraint.h, строка 343 · prototype

```
Chaos::Softs::FPBDSphericalBackstopConstraint::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME(BackstopMeshName,bool)
```

[Одноимённые определения макроса](macros.md#macro-1908)

<a id="sym-1409439"></a>

## Chaos::Softs::FPBDSphericalBackstopConstraint::ApplyHelper

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSphericalConstraint.h, строка 348 · function

```
void Chaos::Softs::FPBDSphericalBackstopConstraint::ApplyHelper(FSolverParticlesRange & Particles,const FSolverReal Dt) const
```

AST · строки 348–381

```
350 Объявляет — const TConstArrayView<FSolverVec3> AnimationPositionsView = bMeshUseGlobalIndexation ? Particles.GetConstArrayView(AnimationPositions) : TConstArrayView<FSolverVec3>(AnimationPositions);
351 Объявляет — const TConstArrayView<FSolverVec3> AnimationNormalsView = bMeshUseGlobalIndexation ? Particles.GetConstArrayView(AnimationNormals) : TConstArrayView<FSolverVec3>(AnimationNormals);
352 Вызывает PhysicsParallelFor(ParticleCount, [this, &Particles, Dt, &AnimationPositionsView, &AnimationNormalsView](int32 ParticleIndex) // TODO: profile need for parallel loop based on particle count { if (Particles.InvM(ParticleIndex) == 0) { return; } const FSolverVec3& AnimationPosition = AnimationPositionsView[ParticleIndex]; const FSolverVec3& AnimationNormal = AnimationNormalsView[ParticleIndex]; const FSolverReal SphereOffsetDistance = (bHasBackstopDistance ? BackstopDistanceBase + BackstopDistanceRange * SphereOffsetDistances[ParticleIndex] : BackstopDistanceBase) * Scale; const FSolverReal Radius = (bHasBackstopRadius ? BackstopRadiusBase + BackstopRadiusRange * SphereRadii[ParticleIndex] : BackstopRadiusBase) * Scale; const FSolverVec3 Center = AnimationPosition - (Radius + SphereOffsetDistance) * AnimationNormal; // Non legacy version adds radius to the distance const FSolverVec3 CenterToParticle = Particles.P(ParticleIndex) - Center; const FSolverReal DistanceSquared = CenterToParticle.SizeSquared(); static const FSolverReal DeadZoneSquareRadius = UE_SMALL_NUMBER; if (DistanceSquared < DeadZoneSquareRadius) { Particles.P(ParticleIndex) = AnimationPosition - SphereOffsetDistance * AnimationNormal; // Non legacy version adds radius to the distance } else if (DistanceSquared < FMath::Square(Radius)) { const FSolverVec3 PositionOnSphere = (Radius / sqrt(DistanceSquared)) * CenterToParticle; Particles.P(ParticleIndex) = Center + PositionOnSphere; } // Else the particle is outside the sphere, and there is nothing to do })
```

<a id="sym-1409440"></a>

## Chaos::Softs::FPBDSphericalBackstopConstraint::ApplyHelper::__anon1c7de9290202

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSphericalConstraint.h, строка 353 · function

```
Chaos::Softs::FPBDSphericalBackstopConstraint::ApplyHelper::__anon1c7de9290202(int32 ParticleIndex)
```

Лямбда AST · строки 353–380

```
352 Захват лямбды — [this, &Particles, Dt, &AnimationPositionsView, &AnimationNormalsView]
354 Если (Particles.InvM(ParticleIndex) == 0)
356   Завершает вызов без значения
359 Объявляет — const FSolverVec3& AnimationPosition = AnimationPositionsView[ParticleIndex];
360 Объявляет — const FSolverVec3& AnimationNormal = AnimationNormalsView[ParticleIndex];
362 Объявляет — const FSolverReal SphereOffsetDistance = (bHasBackstopDistance ? BackstopDistanceBase + BackstopDistanceRange * SphereOffsetDistances[ParticleIndex] : BackstopDistanceBase) * Scale;
363 Объявляет — const FSolverReal Radius = (bHasBackstopRadius ? BackstopRadiusBase + BackstopRadiusRange * SphereRadii[ParticleIndex] : BackstopRadiusBase) * Scale;
365 Объявляет — const FSolverVec3 Center = AnimationPosition - (Radius + SphereOffsetDistance) * AnimationNormal;
366 Объявляет — const FSolverVec3 CenterToParticle = Particles.P(ParticleIndex) - Center;
367 Объявляет — const FSolverReal DistanceSquared = CenterToParticle.SizeSquared();
369 Объявляет — static const FSolverReal DeadZoneSquareRadius = UE_SMALL_NUMBER;
370 Если (DistanceSquared < DeadZoneSquareRadius)
372   Записывает в Particles.P(ParticleIndex) значение AnimationPosition - SphereOffsetDistance * AnimationNormal
374 Иначе
374   Если (DistanceSquared < FMath::Square(Radius))
376     Объявляет — const FSolverVec3 PositionOnSphere = (Radius / sqrt(DistanceSquared)) * CenterToParticle;
377     Записывает в Particles.P(ParticleIndex) значение Center + PositionOnSphere
```

<a id="sym-1409441"></a>

## Chaos::Softs::FPBDSphericalBackstopConstraint::ApplyLegacyHelper

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSphericalConstraint.h, строка 384 · function

```
void Chaos::Softs::FPBDSphericalBackstopConstraint::ApplyLegacyHelper(FSolverParticlesRange & Particles,const FSolverReal Dt) const
```

AST · строки 384–417

```
386 Объявляет — const TConstArrayView<FSolverVec3> AnimationPositionsView = bMeshUseGlobalIndexation ? Particles.GetConstArrayView(AnimationPositions) : TConstArrayView<FSolverVec3>(AnimationPositions);
387 Объявляет — const TConstArrayView<FSolverVec3> AnimationNormalsView = bMeshUseGlobalIndexation ? Particles.GetConstArrayView(AnimationNormals) : TConstArrayView<FSolverVec3>(AnimationNormals);
388 Вызывает PhysicsParallelFor(ParticleCount, [this, &Particles, Dt, &AnimationPositionsView, &AnimationNormalsView](int32 ParticleIndex) // TODO: profile need for parallel loop based on particle count { if (Particles.InvM(ParticleIndex) == 0) { return; } const FSolverVec3& AnimationPosition = AnimationPositionsView[ParticleIndex]; const FSolverVec3& AnimationNormal = AnimationNormalsView[ParticleIndex]; const FSolverReal SphereOffsetDistance = (bHasBackstopDistance ? BackstopDistanceBase + BackstopDistanceRange * SphereOffsetDistances[ParticleIndex] : BackstopDistanceBase) * Scale; const FSolverReal Radius = (bHasBackstopRadius ? BackstopRadiusBase + BackstopRadiusRange * SphereRadii[ParticleIndex] : BackstopRadiusBase) * Scale; const FSolverVec3 Center = AnimationPosition - SphereOffsetDistance * AnimationNormal; // Legacy version already includes the radius within the distance const FSolverVec3 CenterToParticle = Particles.P(ParticleIndex) - Center; const FSolverReal DistanceSquared = CenterToParticle.SizeSquared(); static const FSolverReal DeadZoneSquareRadius = UE_SMALL_NUMBER; if (DistanceSquared < DeadZoneSquareRadius) { Particles.P(ParticleIndex) = AnimationPosition - (SphereOffsetDistance - Radius) * AnimationNormal; // Legacy version already includes the radius to the distance } else if (DistanceSquared < FMath::Square(Radius)) { const FSolverVec3 PositionOnSphere = (Radius / sqrt(DistanceSquared)) * CenterToParticle; Particles.P(ParticleIndex) = Center + PositionOnSphere; } // Else the particle is outside the sphere, and there is nothing to do })
```

<a id="sym-1409442"></a>

## Chaos::Softs::FPBDSphericalBackstopConstraint::ApplyLegacyHelper::__anon1c7de9290302

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSphericalConstraint.h, строка 389 · function

```
Chaos::Softs::FPBDSphericalBackstopConstraint::ApplyLegacyHelper::__anon1c7de9290302(int32 ParticleIndex)
```

Лямбда AST · строки 389–416

```
388 Захват лямбды — [this, &Particles, Dt, &AnimationPositionsView, &AnimationNormalsView]
390 Если (Particles.InvM(ParticleIndex) == 0)
392   Завершает вызов без значения
395 Объявляет — const FSolverVec3& AnimationPosition = AnimationPositionsView[ParticleIndex];
396 Объявляет — const FSolverVec3& AnimationNormal = AnimationNormalsView[ParticleIndex];
398 Объявляет — const FSolverReal SphereOffsetDistance = (bHasBackstopDistance ? BackstopDistanceBase + BackstopDistanceRange * SphereOffsetDistances[ParticleIndex] : BackstopDistanceBase) * Scale;
399 Объявляет — const FSolverReal Radius = (bHasBackstopRadius ? BackstopRadiusBase + BackstopRadiusRange * SphereRadii[ParticleIndex] : BackstopRadiusBase) * Scale;
401 Объявляет — const FSolverVec3 Center = AnimationPosition - SphereOffsetDistance * AnimationNormal;
402 Объявляет — const FSolverVec3 CenterToParticle = Particles.P(ParticleIndex) - Center;
403 Объявляет — const FSolverReal DistanceSquared = CenterToParticle.SizeSquared();
405 Объявляет — static const FSolverReal DeadZoneSquareRadius = UE_SMALL_NUMBER;
406 Если (DistanceSquared < DeadZoneSquareRadius)
408   Записывает в Particles.P(ParticleIndex) значение AnimationPosition - (SphereOffsetDistance - Radius) * AnimationNormal
410 Иначе
410   Если (DistanceSquared < FMath::Square(Radius))
412     Объявляет — const FSolverVec3 PositionOnSphere = (Radius / sqrt(DistanceSquared)) * CenterToParticle;
413     Записывает в Particles.P(ParticleIndex) значение Center + PositionOnSphere
```

<a id="sym-1409443"></a>

## Chaos::Softs::FPBDSphericalBackstopConstraint::ApplyLegacyHelperISPC

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSphericalConstraint.h, строка 419 · prototype

```
void Chaos::Softs::FPBDSphericalBackstopConstraint::ApplyLegacyHelperISPC(FSolverParticlesRange & Particles,const FSolverReal Dt) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398092)

<a id="sym-1409444"></a>

## Chaos::Softs::FPBDSphericalBackstopConstraint::ApplyHelperISPC

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSphericalConstraint.h, строка 420 · prototype

```
void Chaos::Softs::FPBDSphericalBackstopConstraint::ApplyHelperISPC(FSolverParticlesRange & Particles,const FSolverReal Dt) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398093)

<a id="sym-1409445"></a>

## Chaos::Softs::FPBDSphericalBackstopConstraint::UE_CHAOS_DECLARE_INDEXED_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSphericalConstraint.h, строка 438 · prototype

```
Chaos::Softs::FPBDSphericalBackstopConstraint::UE_CHAOS_DECLARE_INDEXED_PROPERTYCOLLECTION_NAME(BackstopDistance,float)
```

[Одноимённые определения макроса](macros.md#macro-1907)

<a id="sym-1409446"></a>

## Chaos::Softs::FPBDSphericalBackstopConstraint::UE_CHAOS_DECLARE_INDEXED_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSphericalConstraint.h, строка 439 · prototype

```
Chaos::Softs::FPBDSphericalBackstopConstraint::UE_CHAOS_DECLARE_INDEXED_PROPERTYCOLLECTION_NAME(BackstopRadius,float)
```

[Одноимённые определения макроса](macros.md#macro-1907)

<a id="sym-1409447"></a>

## Chaos::Softs::FPBDSphericalBackstopConstraint::UE_CHAOS_DECLARE_INDEXED_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSphericalConstraint.h, строка 440 · prototype

```
Chaos::Softs::FPBDSphericalBackstopConstraint::UE_CHAOS_DECLARE_INDEXED_PROPERTYCOLLECTION_NAME(UseLegacyBackstop,bool)
```

[Одноимённые определения макроса](macros.md#macro-1907)

<a id="sym-1409448"></a>

## Chaos::Softs::FPBDSpringConstraints::FPBDSpringConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSpringConstraints.h, строка 19 · function

```
Chaos::Softs::FPBDSpringConstraints::FPBDSpringConstraints(const FSolverParticlesRange & Particles,const TArray<TVector<int32,Valence>> & InConstraints,const TConstArrayView<FRealSingle> & StiffnessMultipliers,const FSolverVec2 & InStiffness,bool bTrimKinematicConstraints=false,bool bInitColor=true,typename TEnableIf<Valence>=2&& Valence<=4>::Type * =nullptr)
```

AST · строки 19–38

```
27 Инициализирует — : Base( Particles, InConstraints, StiffnessMultipliers, InStiffness, bTrimKinematicConstraints)
34 Если (bInitColor)
36   Вызывает InitColor(Particles)
```

<a id="sym-1409449"></a>

## Chaos::Softs::FPBDSpringConstraints::FPBDSpringConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSpringConstraints.h, строка 41 · function

```
Chaos::Softs::FPBDSpringConstraints::FPBDSpringConstraints(const FSolverParticles & Particles,int32 InParticleOffset,int32 InParticleCount,const TArray<TVector<int32,Valence>> & InConstraints,const TConstArrayView<FRealSingle> & StiffnessMultipliers,const FSolverVec2 & InStiffness,bool bTrimKinematicConstraints=false,bool bInitColor=true,typename TEnableIf<Valence>=2&& Valence<=4>::Type * =nullptr)
```

AST · строки 41–64

```
51 Инициализирует — : Base( Particles, InParticleOffset, InParticleCount, InConstraints, StiffnessMultipliers, InStiffness, bTrimKinematicConstraints)
60 Если (bInitColor)
62   Вызывает InitColor(Particles)
```

<a id="sym-1409450"></a>

## Chaos::Softs::FPBDSpringConstraints::~FPBDSpringConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSpringConstraints.h, строка 66 · prototype

```
Chaos::Softs::FPBDSpringConstraints::~FPBDSpringConstraints()
```

Явное объявление · строки 66–66

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1409451"></a>

## Chaos::Softs::FPBDSpringConstraints::Apply

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSpringConstraints.h, строка 69 · prototype

```
void Chaos::Softs::FPBDSpringConstraints::Apply(SolverParticlesOrRange & Particles,const FSolverReal Dt) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398098)

<a id="sym-1409452"></a>

## Chaos::Softs::FPBDSpringConstraints::GetConstraintsPerColorStartIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSpringConstraints.h, строка 71 · function

```
const TArray<int32> & Chaos::Softs::FPBDSpringConstraints::GetConstraintsPerColorStartIndex() const
```

Границы Ctags · строки 71–71

```
71 Возвращает ConstraintsPerColorStartIndex
```

<a id="sym-1409453"></a>

## Chaos::Softs::FPBDSpringConstraints::InitColor

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSpringConstraints.h, строка 77 · prototype

```
TArray<int32> Chaos::Softs::FPBDSpringConstraints::InitColor(const SolverParticlesOrRange & InParticles)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398094)

Комментарий исходника

```
Returns OrigToReorderedVertices
```

<a id="sym-1409454"></a>

## Chaos::Softs::FPBDSpringConstraints::ApplyHelper

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSpringConstraints.h, строка 88 · prototype

```
void Chaos::Softs::FPBDSpringConstraints::ApplyHelper(SolverParticlesOrRange & Particles,const FSolverReal Dt,const int32 ConstraintIndex,const FSolverReal ExpStiffnessValue) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398097)

<a id="sym-1409455"></a>

## Chaos::Softs::FPBDEdgeSpringConstraints::IsEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSpringConstraints.h, строка 97 · function

```
bool Chaos::Softs::FPBDEdgeSpringConstraints::IsEnabled(const FCollectionPropertyConstFacade & PropertyCollection)
```

Возвращает результат IsEdgeSpringStiffnessEnabled с аргументами PropertyCollection, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–100

```
99 Возвращает IsEdgeSpringStiffnessEnabled(PropertyCollection, false)
```

<a id="sym-1409456"></a>

## Chaos::Softs::FPBDEdgeSpringConstraints::FPBDEdgeSpringConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSpringConstraints.h, строка 102 · function

```
Chaos::Softs::FPBDEdgeSpringConstraints::FPBDEdgeSpringConstraints(const FSolverParticlesRange & Particles,const TArray<TVec3<int32>> & InConstraints,const TMap<FString,TConstArrayView<FRealSingle>> & WeightMaps,const FCollectionPropertyConstFacade & PropertyCollection,bool bTrimKinematicConstraints=false)
```

AST · строки 102–121

```
108 Инициализирует — : FPBDSpringConstraints( Particles, InConstraints, WeightMaps.FindRef(GetEdgeSpringStiffnessString(PropertyCollection, EdgeSpringStiffnessName.ToString())), FSolverVec2(GetWeightedFloatEdgeSpringStiffness(PropertyCollection, 1.f)), bTrimKinematicConstraints ) , WarpScale(FSolverVec2(1.f)) , WeftScale(FSolverVec2(1.f)) , EdgeSpringStiffnessIndex(PropertyCollection) , EdgeSpringWarpScaleIndex(ForceInit) , EdgeSpringWeftScaleIndex(ForceInit)
120 Пустое тело функции.
```

<a id="sym-1409457"></a>

## Chaos::Softs::FPBDEdgeSpringConstraints::FPBDEdgeSpringConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSpringConstraints.h, строка 123 · function

```
Chaos::Softs::FPBDEdgeSpringConstraints::FPBDEdgeSpringConstraints(const FSolverParticles & Particles,int32 ParticleOffset,int32 ParticleCount,const TArray<TVec3<int32>> & InConstraints,const TMap<FString,TConstArrayView<FRealSingle>> & WeightMaps,const FCollectionPropertyConstFacade & PropertyCollection,bool bTrimKinematicConstraints=false)
```

AST · строки 123–145

```
131 Инициализирует — : FPBDSpringConstraints( Particles, ParticleOffset, ParticleCount, InConstraints, WeightMaps.FindRef(GetEdgeSpringStiffnessString(PropertyCollection, EdgeSpringStiffnessName.ToString())), FSolverVec2(GetWeightedFloatEdgeSpringStiffness(PropertyCollection, 1.f)), bTrimKinematicConstraints) , WarpScale(FSolverVec2(1.f)) , WeftScale(FSolverVec2(1.f)) , EdgeSpringStiffnessIndex(PropertyCollection) , EdgeSpringWarpScaleIndex(ForceInit) , EdgeSpringWeftScaleIndex(ForceInit)
144 Пустое тело функции.
```

<a id="sym-1409458"></a>

## Chaos::Softs::FPBDEdgeSpringConstraints::FPBDEdgeSpringConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSpringConstraints.h, строка 148 · prototype

```
Chaos::Softs::FPBDEdgeSpringConstraints::FPBDEdgeSpringConstraints(const FSolverParticlesRange & Particles,const FTriangleMesh & TriangleMesh,const TArray<TVec3<FVec2f>> & FaceVertexPatternPositions,const TMap<FString,TConstArrayView<FRealSingle>> & WeightMaps,const FCollectionPropertyConstFacade & PropertyCollection,bool bTrimKinematicConstraints=false)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398101)

Комментарий исходника

```
This version of the constructor supports Warp and Weft Scale
```

<a id="sym-1409459"></a>

## Chaos::Softs::FPBDEdgeSpringConstraints::~FPBDEdgeSpringConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSpringConstraints.h, строка 156 · prototype

```
Chaos::Softs::FPBDEdgeSpringConstraints::~FPBDEdgeSpringConstraints()
```

Явное объявление · строки 156–156

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1409460"></a>

## Chaos::Softs::FPBDEdgeSpringConstraints::SetProperties

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSpringConstraints.h, строка 158 · prototype

```
void Chaos::Softs::FPBDEdgeSpringConstraints::SetProperties(const FCollectionPropertyConstFacade & PropertyCollection,const TMap<FString,TConstArrayView<FRealSingle>> & WeightMaps)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398105)

<a id="sym-1409461"></a>

## Chaos::Softs::FPBDEdgeSpringConstraints::ApplyProperties

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSpringConstraints.h, строка 162 · prototype

```
void Chaos::Softs::FPBDEdgeSpringConstraints::ApplyProperties(const FSolverReal Dt,const int32 NumIterations)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398106)

<a id="sym-1409462"></a>

## Chaos::Softs::FPBDEdgeSpringConstraints::ResetRestLengths

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSpringConstraints.h, строка 164 · prototype

```
void Chaos::Softs::FPBDEdgeSpringConstraints::ResetRestLengths(const TConstArrayView<FSolverVec3> & Positions)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398107)

<a id="sym-1409463"></a>

## Chaos::Softs::FPBDEdgeSpringConstraints::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSpringConstraints.h, строка 166 · prototype

```
Chaos::Softs::FPBDEdgeSpringConstraints::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME(EdgeSpringStiffness,float)
```

[Одноимённые определения макроса](macros.md#macro-1908)

<a id="sym-1409464"></a>

## Chaos::Softs::FPBDEdgeSpringConstraints::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSpringConstraints.h, строка 167 · prototype

```
Chaos::Softs::FPBDEdgeSpringConstraints::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME(EdgeSpringWarpScale,float)
```

[Одноимённые определения макроса](macros.md#macro-1908)

<a id="sym-1409465"></a>

## Chaos::Softs::FPBDEdgeSpringConstraints::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSpringConstraints.h, строка 168 · prototype

```
Chaos::Softs::FPBDEdgeSpringConstraints::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME(EdgeSpringWeftScale,float)
```

[Одноимённые определения макроса](macros.md#macro-1908)

<a id="sym-1409466"></a>

## Chaos::Softs::FPBDEdgeSpringConstraints::InitFromPatternData

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSpringConstraints.h, строка 172 · prototype

```
void Chaos::Softs::FPBDEdgeSpringConstraints::InitFromPatternData(const TArray<TVec3<FVec2f>> & FaceVertexPatternPositions,const FTriangleMesh & TriangleMesh)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398102)

<a id="sym-1409467"></a>

## Chaos::Softs::FPBDEdgeSpringConstraints::UpdateDists

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSpringConstraints.h, строка 173 · prototype

```
void Chaos::Softs::FPBDEdgeSpringConstraints::UpdateDists()
```

[Разбор связанной реализации](symbols-1399.md#sym-1398108)

<a id="sym-1409468"></a>

## Chaos::Softs::FPBDEdgeSpringConstraints::UE_CHAOS_DECLARE_INDEXED_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSpringConstraints.h, строка 183 · prototype

```
Chaos::Softs::FPBDEdgeSpringConstraints::UE_CHAOS_DECLARE_INDEXED_PROPERTYCOLLECTION_NAME(EdgeSpringStiffness,float)
```

[Одноимённые определения макроса](macros.md#macro-1907)

<a id="sym-1409469"></a>

## Chaos::Softs::FPBDEdgeSpringConstraints::UE_CHAOS_DECLARE_INDEXED_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSpringConstraints.h, строка 184 · prototype

```
Chaos::Softs::FPBDEdgeSpringConstraints::UE_CHAOS_DECLARE_INDEXED_PROPERTYCOLLECTION_NAME(EdgeSpringWarpScale,float)
```

[Одноимённые определения макроса](macros.md#macro-1907)

<a id="sym-1409470"></a>

## Chaos::Softs::FPBDEdgeSpringConstraints::UE_CHAOS_DECLARE_INDEXED_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSpringConstraints.h, строка 185 · prototype

```
Chaos::Softs::FPBDEdgeSpringConstraints::UE_CHAOS_DECLARE_INDEXED_PROPERTYCOLLECTION_NAME(EdgeSpringWeftScale,float)
```

[Одноимённые определения макроса](macros.md#macro-1907)

<a id="sym-1409471"></a>

## Chaos::Softs::FPBDBendingSpringConstraints::IsEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSpringConstraints.h, строка 191 · function

```
bool Chaos::Softs::FPBDBendingSpringConstraints::IsEnabled(const FCollectionPropertyConstFacade & PropertyCollection)
```

Возвращает результат IsBendingSpringStiffnessEnabled с аргументами PropertyCollection, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 191–194

```
193 Возвращает IsBendingSpringStiffnessEnabled(PropertyCollection, false)
```

<a id="sym-1409472"></a>

## Chaos::Softs::FPBDBendingSpringConstraints::FPBDBendingSpringConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSpringConstraints.h, строка 196 · function

```
Chaos::Softs::FPBDBendingSpringConstraints::FPBDBendingSpringConstraints(const FSolverParticlesRange & Particles,const TArray<TVec2<int32>> & InConstraints,const TMap<FString,TConstArrayView<FRealSingle>> & WeightMaps,const FCollectionPropertyConstFacade & PropertyCollection,bool bTrimKinematicConstraints=false)
```

AST · строки 196–211

```
202 Инициализирует — : FPBDSpringConstraints( Particles, InConstraints, WeightMaps.FindRef(GetBendingSpringStiffnessString(PropertyCollection, BendingSpringStiffnessName.ToString())), FSolverVec2(GetWeightedFloatBendingSpringStiffness(PropertyCollection, 1.f)), bTrimKinematicConstraints) , BendingSpringStiffnessIndex(PropertyCollection)
210 Вызывает InitColor(Particles)
```

<a id="sym-1409473"></a>

## Chaos::Softs::FPBDBendingSpringConstraints::FPBDBendingSpringConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSpringConstraints.h, строка 213 · function

```
Chaos::Softs::FPBDBendingSpringConstraints::FPBDBendingSpringConstraints(const FSolverParticles & Particles,int32 ParticleOffset,int32 ParticleCount,const TArray<TVec2<int32>> & InConstraints,const TMap<FString,TConstArrayView<FRealSingle>> & WeightMaps,const FCollectionPropertyConstFacade & PropertyCollection,bool bTrimKinematicConstraints=false)
```

AST · строки 213–232

```
221 Инициализирует — : FPBDSpringConstraints( Particles, ParticleOffset, ParticleCount, InConstraints, WeightMaps.FindRef(GetBendingSpringStiffnessString(PropertyCollection, BendingSpringStiffnessName.ToString())), FSolverVec2(GetWeightedFloatBendingSpringStiffness(PropertyCollection, 1.f)), bTrimKinematicConstraints) , BendingSpringStiffnessIndex(PropertyCollection)
231 Вызывает InitColor(Particles)
```

<a id="sym-1409474"></a>

## Chaos::Softs::FPBDBendingSpringConstraints::~FPBDBendingSpringConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSpringConstraints.h, строка 234 · prototype

```
Chaos::Softs::FPBDBendingSpringConstraints::~FPBDBendingSpringConstraints()
```

Явное объявление · строки 234–234

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1409475"></a>

## Chaos::Softs::FPBDBendingSpringConstraints::SetProperties

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSpringConstraints.h, строка 236 · prototype

```
void Chaos::Softs::FPBDBendingSpringConstraints::SetProperties(const FCollectionPropertyConstFacade & PropertyCollection,const TMap<FString,TConstArrayView<FRealSingle>> & WeightMaps)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398109)

<a id="sym-1409476"></a>

## Chaos::Softs::FPBDBendingSpringConstraints::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSpringConstraints.h, строка 240 · prototype

```
Chaos::Softs::FPBDBendingSpringConstraints::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME(BendingSpringStiffness,float)
```

[Одноимённые определения макроса](macros.md#macro-1908)

<a id="sym-1409477"></a>

## Chaos::Softs::FPBDBendingSpringConstraints::UE_CHAOS_DECLARE_INDEXED_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSpringConstraints.h, строка 245 · prototype

```
Chaos::Softs::FPBDBendingSpringConstraints::UE_CHAOS_DECLARE_INDEXED_PROPERTYCOLLECTION_NAME(BendingSpringStiffness,float)
```

[Одноимённые определения макроса](macros.md#macro-1907)

<a id="sym-1409478"></a>

## Chaos::Softs::FPBDSpringConstraintsBase::__anonb5fd0d4f0102

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSpringConstraintsBase.h, строка 29 · function

```
Chaos::Softs::FPBDSpringConstraintsBase::__anonb5fd0d4f0102(int32 Index0, int32 Index1)
```

Лямбда AST · строки 29–31

```
28 Захват лямбды — [&Particles, bTrimKinematicConstraints]
30 Возвращает bTrimKinematicConstraints && Particles.InvM(Index0) == (FSolverReal)0. && Particles.InvM(Index1) == (FSolverReal)0.
```

<a id="sym-1409479"></a>

## Chaos::Softs::FPBDSpringConstraintsBase::FPBDSpringConstraintsBase

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSpringConstraintsBase.h, строка 20 · function

```
Chaos::Softs::FPBDSpringConstraintsBase::FPBDSpringConstraintsBase(const FSolverParticlesRange & Particles,const TArray<TVector<int32,Valence>> & InConstraints,const TConstArrayView<FRealSingle> & StiffnessMultipliers,const FSolverVec2 & InStiffness,bool bTrimKinematicConstraints=false,FSolverReal MaxStiffness=FPBDStiffness::DefaultPBDMaxStiffness)
```

AST · строки 20–47

```
27 Инициализирует — : Constraints(TrimConstraints(InConstraints, [&Particles, bTrimKinematicConstraints](int32 Index0, int32 Index1) { return bTrimKinematicConstraints && Particles.InvM(Index0) == (FSolverReal)0. && Particles.InvM(Index1) == (FSolverReal)0.; })) , ParticleOffset(0) , ParticleCount(Particles.GetRangeSize()) , Stiffness( InStiffness, StiffnessMultipliers, TConstArrayView<TVec2<int32>>(Constraints), ParticleOffset, ParticleCount, FPBDStiffness::DefaultTableSize, FPBDStiffness::DefaultParameterFitBase, MaxStiffness)
45 Вызывает Dists.SetNumUninitialized(Constraints.Num())
46 Вызывает CalculateRestLengths(Particles.XArray(), Dists)
```

<a id="sym-1409480"></a>

## Chaos::Softs::FPBDSpringConstraintsBase::__anonb5fd0d4f0202

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSpringConstraintsBase.h, строка 61 · function

```
Chaos::Softs::FPBDSpringConstraintsBase::__anonb5fd0d4f0202(int32 Index0, int32 Index1)
```

Лямбда AST · строки 61–63

```
60 Захват лямбды — [&Particles, bTrimKinematicConstraints]
62 Возвращает bTrimKinematicConstraints && Particles.InvM(Index0) == (FSolverReal)0. && Particles.InvM(Index1) == (FSolverReal)0.
```

<a id="sym-1409481"></a>

## Chaos::Softs::FPBDSpringConstraintsBase::FPBDSpringConstraintsBase

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSpringConstraintsBase.h, строка 50 · function

```
Chaos::Softs::FPBDSpringConstraintsBase::FPBDSpringConstraintsBase(const FSolverParticles & Particles,int32 InParticleOffset,int32 InParticleCount,const TArray<TVector<int32,Valence>> & InConstraints,const TConstArrayView<FRealSingle> & StiffnessMultipliers,const FSolverVec2 & InStiffness,bool bTrimKinematicConstraints=false,FSolverReal MaxStiffness=FPBDStiffness::DefaultPBDMaxStiffness)
```

AST · строки 50–79

```
59 Инициализирует — : Constraints(TrimConstraints(InConstraints, [&Particles, bTrimKinematicConstraints](int32 Index0, int32 Index1) { return bTrimKinematicConstraints && Particles.InvM(Index0) == (FSolverReal)0. && Particles.InvM(Index1) == (FSolverReal)0.; })) , ParticleOffset(InParticleOffset) , ParticleCount(InParticleCount) , Stiffness( InStiffness, StiffnessMultipliers, TConstArrayView<TVec2<int32>>(Constraints), ParticleOffset, ParticleCount, FPBDStiffness::DefaultTableSize, FPBDStiffness::DefaultParameterFitBase, MaxStiffness)
77 Вызывает Dists.SetNumUninitialized(Constraints.Num())
78 Вызывает CalculateRestLengths(Particles.XArray(), Dists)
```

<a id="sym-1409482"></a>

## Chaos::Softs::FPBDSpringConstraintsBase::~FPBDSpringConstraintsBase

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSpringConstraintsBase.h, строка 81 · prototype

```
Chaos::Softs::FPBDSpringConstraintsBase::~FPBDSpringConstraintsBase()
```

Явное объявление · строки 81–81

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1409483"></a>

## Chaos::Softs::FPBDSpringConstraintsBase::SetProperties

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSpringConstraintsBase.h, строка 84 · function

```
void Chaos::Softs::FPBDSpringConstraintsBase::SetProperties(const FSolverVec2 & InStiffness)
```

Передаёт управление Stiffness.SetWeightedValue с аргументами InStiffness. Сам вызов записан как отдельная инструкция.

AST · строки 84–84

```
84 Вызывает Stiffness.SetWeightedValue(InStiffness)
```

<a id="sym-1409484"></a>

## Chaos::Softs::FPBDSpringConstraintsBase::ApplyProperties

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSpringConstraintsBase.h, строка 87 · function

```
void Chaos::Softs::FPBDSpringConstraintsBase::ApplyProperties(const FSolverReal Dt,const int32 NumIterations)
```

Передаёт управление Stiffness.ApplyPBDValues с аргументами Dt, NumIterations. Сам вызов записан как отдельная инструкция.

AST · строки 87–87

```
87 Вызывает Stiffness.ApplyPBDValues(Dt, NumIterations)
```

<a id="sym-1409485"></a>

## Chaos::Softs::FPBDSpringConstraintsBase::GetConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSpringConstraintsBase.h, строка 89 · function

```
const TArray<TVec2<int32>> & Chaos::Softs::FPBDSpringConstraintsBase::GetConstraints() const
```

Границы Ctags · строки 89–89

```
89 Возвращает Constraints
```

<a id="sym-1409486"></a>

## Chaos::Softs::FPBDSpringConstraintsBase::ResetRestLengths

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSpringConstraintsBase.h, строка 91 · function

```
void Chaos::Softs::FPBDSpringConstraintsBase::ResetRestLengths(const TConstArrayView<FSolverVec3> & Positions)
```

AST · строки 91–94

```
93 Вызывает CalculateRestLengths(Positions, TArrayView<FSolverReal>(Dists))
```

<a id="sym-1409487"></a>

## Chaos::Softs::FPBDSpringConstraintsBase::GetDelta

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSpringConstraintsBase.h, строка 98 · function

```
FSolverVec3 Chaos::Softs::FPBDSpringConstraintsBase::GetDelta(const SolverParticlesOrRange & Particles,const int32 ConstraintIndex,const FSolverReal ExpStiffnessValue) const
```

AST · строки 98–117

```
100 Объявляет — const auto& Constraint = Constraints[ConstraintIndex];
101 Объявляет — const int32 i1 = Constraint[0];
102 Объявляет — const int32 i2 = Constraint[1];
104 Если (Particles.InvM(i2) == (FSolverReal)0. && Particles.InvM(i1) == (FSolverReal)0.)
106   Возвращает FSolverVec3((FSolverReal)0.)
108 Объявляет — const FSolverReal CombinedMass = Particles.InvM(i2) + Particles.InvM(i1);
110 Объявляет — const FSolverVec3& P1 = Particles.P(i1);
111 Объявляет — const FSolverVec3& P2 = Particles.P(i2);
112 Объявляет — FSolverVec3 Direction = P1 - P2;
113 Объявляет — const FSolverReal Distance = Direction.SafeNormalize();
115 Объявляет — const FSolverVec3 Delta = (Distance - Dists[ConstraintIndex]) * Direction;
116 Возвращает ExpStiffnessValue * Delta / CombinedMass
```

<a id="sym-1409488"></a>

## Chaos::Softs::FPBDSpringConstraintsBase::CalculateRestLengths

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSpringConstraintsBase.h, строка 119 · function

```
void Chaos::Softs::FPBDSpringConstraintsBase::CalculateRestLengths(const TConstArrayView<FSolverVec3> & Positions,const TArrayView<FSolverReal> & DistsToCompute) const
```

AST · строки 119–126

```
121 Вызывает check(DistsToCompute.Num() == Constraints.Num())
122 Цикл — for (int32 Index = 0; Index < Constraints.Num(); ++Index)
124   Записывает в DistsToCompute[Index] значение (Positions[Constraints[Index][0]] - Positions[Constraints[Index][1]]).Size()
```

<a id="sym-1409489"></a>

## Chaos::Softs::FPBDSpringConstraintsBase::TrimConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSpringConstraintsBase.h, строка 130 · function

```
TArray<TVector<int32,2>> Chaos::Softs::FPBDSpringConstraintsBase::TrimConstraints(const TArray<TVector<int32,Valence>> & InConstraints,Predicate TrimPredicate)
```

AST · строки 130–152

```
132 Объявляет — TSet<TVec2<int32>> TrimmedConstraints;
133 Вызывает TrimmedConstraints.Reserve(Valence == 2 ? InConstraints.Num() : InConstraints.Num() * Chaos::Utilities::NChooseR(Valence, 2))
135 Перебор — for (const TVector<int32, Valence>& ConstraintV : InConstraints)
137   Цикл — for (int32 i = 0; i < Valence - 1; ++i)
139     Цикл — for (int32 j = i + 1; j < Valence; ++j)
141       Объявляет — const int32 IndexI = ConstraintV[i];
142       Объявляет — const int32 IndexJ = ConstraintV[j];
144       Если (!TrimPredicate(IndexI, IndexJ))
146         Вызывает TrimmedConstraints.Add(IndexI <= IndexJ ? TVec2<int32>(IndexI, IndexJ) : TVec2<int32>(IndexJ, IndexI))
151 Возвращает TrimmedConstraints.Array()
```

<a id="sym-1409490"></a>

## Chaos::Softs::FPBDStiffness::FPBDStiffness

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDStiffness.h, строка 31 · prototype

```
Chaos::Softs::FPBDStiffness::FPBDStiffness(const FSolverVec2 & InWeightedValue,const TConstArrayView<FRealSingle> & Multipliers=TConstArrayView<FRealSingle> (),int32 ParticleCount=0,int32 TableSize=DefaultTableSize,FSolverReal InParameterFitBase=DefaultParameterFitBase,FSolverReal InMaxStiffness=DefaultPBDMaxStiffness)
```

[Разбор связанной реализации](symbols-1410.md#sym-1409499)

Комментарий исходника

```
Weightmap particle constructor.
```

<a id="sym-1409491"></a>

## Chaos::Softs::FPBDStiffness::~FPBDStiffness

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDStiffness.h, строка 53 · prototype

```
Chaos::Softs::FPBDStiffness::~FPBDStiffness()
```

Явное объявление · строки 53–53

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1409492"></a>

## Chaos::Softs::FPBDStiffness::FPBDStiffness

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDStiffness.h, строка 55 · prototype

```
Chaos::Softs::FPBDStiffness::FPBDStiffness(const FPBDStiffness &)
```

Явное объявление · строки 55–55

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1409493"></a>

## Chaos::Softs::FPBDStiffness::FPBDStiffness

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDStiffness.h, строка 56 · prototype

```
Chaos::Softs::FPBDStiffness::FPBDStiffness(FPBDStiffness &&)
```

Явное объявление · строки 56–56

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1409494"></a>

## Chaos::Softs::FPBDStiffness::operator =

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDStiffness.h, строка 57 · prototype

```
FPBDStiffness & Chaos::Softs::FPBDStiffness::operator =(const FPBDStiffness &)
```

Явное объявление · строки 57–57

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1409495"></a>

## Chaos::Softs::FPBDStiffness::operator =

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDStiffness.h, строка 58 · prototype

```
FPBDStiffness & Chaos::Softs::FPBDStiffness::operator =(FPBDStiffness &&)
```

Явное объявление · строки 58–58

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1409496"></a>

## Chaos::Softs::FPBDStiffness::SetWeightedValue

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDStiffness.h, строка 65 · function

```
void Chaos::Softs::FPBDStiffness::SetWeightedValue(const FSolverVec2 & InWeightedValue,FSolverReal MaxStiffness=DefaultPBDMaxStiffness)
```

AST · строки 65–68

```
67 Вызывает FPBDWeightMap::SetWeightedValue(InWeightedValue.ClampAxes((FSolverReal)0., MaxStiffness))
```

<a id="sym-1409497"></a>

## Chaos::Softs::FPBDStiffness::ApplyPBDValues

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDStiffness.h, строка 71 · prototype

```
void Chaos::Softs::FPBDStiffness::ApplyPBDValues(const FSolverReal Dt,const int32 NumIterations)
```

[Разбор связанной реализации](symbols-1410.md#sym-1409502)

Комментарий исходника

```
Update the weight map table with the current simulation parameters.
```

<a id="sym-1409498"></a>

## Chaos::Softs::FPBDStiffness::ApplyXPBDValues

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDStiffness.h, строка 74 · prototype

```
void Chaos::Softs::FPBDStiffness::ApplyXPBDValues(const FSolverReal MaxStiffnesss)
```

[Разбор связанной реализации](symbols-1410.md#sym-1409504)

Комментарий исходника

```
Update the weight map table with the current simulation parameters.
```

<a id="sym-1409499"></a>

## Chaos::Softs::FPBDStiffness::FPBDStiffness

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDStiffness.h, строка 84 · function

```
Chaos::Softs::FPBDStiffness::FPBDStiffness(const FSolverVec2 & InWeightedValue,const TConstArrayView<FRealSingle> & Multipliers,int32 ParticleCount,int32 TableSize,FSolverReal InParameterFitBase,FSolverReal MaxStiffness)
```

AST · строки 84–96

```
91 Инициализирует — : FPBDWeightMap(FSolverVec2::ZeroVector, Multipliers, ParticleCount, TableSize) , ParameterFitBase(InParameterFitBase) , ParameterFitLogBase(FMath::Loge(InParameterFitBase))
95 Вызывает SetWeightedValue(InWeightedValue, MaxStiffness)
```

<a id="sym-1409500"></a>

## Chaos::Softs::FPBDStiffness::FPBDStiffness

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDStiffness.h, строка 99 · function

```
Chaos::Softs::FPBDStiffness::FPBDStiffness(const FSolverVec2 & InWeightedValue,const TConstArrayView<FRealSingle> & Multipliers,const TConstArrayView<TVector<int32,Valence>> & Constraints,int32 ParticleOffset,int32 ParticleCount,int32 TableSize,FSolverReal InParameterFitBase,FSolverReal MaxStiffness)
```

AST · строки 99–113

```
108 Инициализирует — : FPBDWeightMap(FSolverVec2::ZeroVector, Multipliers, Constraints, ParticleOffset, ParticleCount, TableSize) , ParameterFitBase(InParameterFitBase) , ParameterFitLogBase(FMath::Loge(InParameterFitBase))
112 Вызывает SetWeightedValue(InWeightedValue, MaxStiffness)
```

<a id="sym-1409501"></a>

## Chaos::Softs::CalcExponentialParameterFit

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDStiffness.h, строка 115 · function

```
FSolverReal Chaos::Softs::CalcExponentialParameterFit(const FSolverReal ParameterFitBase,const FSolverReal ParameterFitLogBase,const FSolverReal InValue)
```

AST · строки 115–122

```
121 Возвращает (FMath::Exp(ParameterFitLogBase * InValue) - (FSolverReal)1.) / (ParameterFitBase - (FSolverReal)1.)
```

<a id="sym-1409502"></a>

## Chaos::Softs::FPBDStiffness::ApplyPBDValues

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDStiffness.h, строка 124 · function

```
void Chaos::Softs::FPBDStiffness::ApplyPBDValues(const FSolverReal Dt,const int32 NumIterations)
```

AST · строки 124–162

```
126 Вызывает SCOPE_CYCLE_COUNTER(STAT_PBD_StiffnessApplyValues)
129 Объявляет — const FSolverReal Exponent = Dt * ParameterFrequency / (FSolverReal)NumIterations;
132 Объявляет — auto SimulationValue = [this, Exponent](const FSolverReal InValue)->FSolverReal { // If InValue is 1 then LogValue = -inf and the output becomes -inf as well, // in order for this function to be continuous, we want the output to be 1 when InValue = 1 // and need the stiffness to be exactly 0 when the input is 0 if (InValue <= (FSolverReal)UE_DOUBLE_SMALL_NUMBER) { return (FSolverReal)0.; } if (InValue >= (FSolverReal)(1. - UE_DOUBLE_SMALL_NUMBER)) { return (FSolverReal)1.; } const FSolverReal ParameterFit = CalcExponentialParameterFit(ParameterFitBase, ParameterFitLogBase, InValue); // Use simulation dependent stiffness exponent to alleviate the variations in effect when Dt and NumIterations change // This is based on the Position-Based Simulation Methods paper (page 8), // but uses the delta time in addition of the number of iterations in the calculation of the error term. const FSolverReal LogValue = FMath::Loge((FSolverReal)1. - ParameterFit); return (FSolverReal)1. - FMath::Exp(LogValue * Exponent); };
154 Если (Dt != PrevDtOrMaxStiffness || NumIterations != PrevNumIterations)
156   Записывает в PrevDtOrMaxStiffness значение Dt
157   Записывает в PrevNumIterations значение NumIterations
158   Записывает в bIsDirty значение true
161 Вызывает FPBDWeightMap::ApplyValues(SimulationValue)
```

<a id="sym-1409503"></a>

## Chaos::Softs::FPBDStiffness::ApplyPBDValues::__anon1b6d659e0102

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDStiffness.h, строка 133 · function

```
FSolverReal Chaos::Softs::FPBDStiffness::ApplyPBDValues::__anon1b6d659e0102(const FSolverReal InValue)
```

Лямбда AST · строки 133–152

```
132 Захват лямбды — [this, Exponent]
137 Если (InValue <= (FSolverReal)UE_DOUBLE_SMALL_NUMBER)
139   Возвращает (FSolverReal)0.
141 Если (InValue >= (FSolverReal)(1. - UE_DOUBLE_SMALL_NUMBER))
143   Возвращает (FSolverReal)1.
145 Объявляет — const FSolverReal ParameterFit = CalcExponentialParameterFit(ParameterFitBase, ParameterFitLogBase, InValue);
150 Объявляет — const FSolverReal LogValue = FMath::Loge((FSolverReal)1. - ParameterFit);
151 Возвращает (FSolverReal)1. - FMath::Exp(LogValue * Exponent)
```

<a id="sym-1409504"></a>

## Chaos::Softs::FPBDStiffness::ApplyXPBDValues

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDStiffness.h, строка 164 · function

```
void Chaos::Softs::FPBDStiffness::ApplyXPBDValues(const FSolverReal MaxStiffness)
```

AST · строки 164–181

```
166 Вызывает SCOPE_CYCLE_COUNTER(STAT_PBD_StiffnessApplyValues)
168 Объявляет — auto SimulationValue = [this, MaxStiffness](const FSolverReal InValue)->FSolverReal { // Do not apply exponential to XPBDStiffnesses. They are authored in terms of true stiffness values (e.g., kg/s^2), not exponential compliance return FMath::Clamp(InValue, (FSolverReal)0., MaxStiffness); };
174 Если (MaxStiffness != PrevDtOrMaxStiffness)
176   Записывает в PrevDtOrMaxStiffness значение MaxStiffness
177   Записывает в bIsDirty значение true
180 Вызывает FPBDWeightMap::ApplyValues(SimulationValue)
```

<a id="sym-1409505"></a>

## Chaos::Softs::FPBDStiffness::ApplyXPBDValues::__anon1b6d659e0202

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDStiffness.h, строка 169 · function

```
FSolverReal Chaos::Softs::FPBDStiffness::ApplyXPBDValues::__anon1b6d659e0202(const FSolverReal InValue)
```

Лямбда AST · строки 169–172

```
168 Захват лямбды — [this, MaxStiffness]
171 Возвращает FMath::Clamp(InValue, (FSolverReal)0., MaxStiffness)
```

<a id="sym-1409506"></a>

## Chaos::FSuspensionConstraint::FSuspensionConstraint

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSuspensionConstraintData.h, строка 36 · prototype

```
Chaos::FSuspensionConstraint::FSuspensionConstraint()
```

[Разбор связанной реализации](symbols-1399.md#sym-1398110)

<a id="sym-1409507"></a>

## Chaos::FSuspensionConstraint::~FSuspensionConstraint

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSuspensionConstraintData.h, строка 37 · prototype

```
Chaos::FSuspensionConstraint::~FSuspensionConstraint()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1409508"></a>

## Chaos::FSuspensionConstraint::SetParticleProxy

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSuspensionConstraintData.h, строка 40 · prototype

```
void Chaos::FSuspensionConstraint::SetParticleProxy(IPhysicsProxyBase * InParticleProxy)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398111)

<a id="sym-1409509"></a>

## Chaos::FSuspensionConstraint::SetPhysicsBody

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSuspensionConstraintData.h, строка 41 · prototype

```
void Chaos::FSuspensionConstraint::SetPhysicsBody(FPhysicsObjectHandle & InBody)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398114)

<a id="sym-1409510"></a>

## Chaos::FSuspensionConstraint::SetGroundBody

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSuspensionConstraintData.h, строка 42 · prototype

```
void Chaos::FSuspensionConstraint::SetGroundBody(FPhysicsObjectHandle & InBody)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398117)

<a id="sym-1409511"></a>

## Chaos::FSuspensionConstraint::GetSuspensionSettings

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSuspensionConstraintData.h, строка 44 · function

```
const FPBDSuspensionSettings & Chaos::FSuspensionConstraint::GetSuspensionSettings() const
```

Возвращает результат SuspensionSettings.Read без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 44–44

```
44 Возвращает SuspensionSettings.Read()
```

<a id="sym-1409512"></a>

## Chaos::FSuspensionConstraint::SyncRemoteDataImp

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSuspensionConstraintData.h, строка 59 · function

```
void Chaos::FSuspensionConstraint::SyncRemoteDataImp(FDirtyPropertiesManager & Manager,int32 DataIdx,FDirtyChaosProperties & RemoteData)
```

AST · строки 59–66

```
61 Вызывает SuspensionSettings.SyncRemote(Manager, DataIdx, RemoteData)
62 Вызывает SuspensionLocation.SyncRemote(Manager, DataIdx, RemoteData)
63 Вызывает SuspensionProxy.SyncRemote(Manager, DataIdx, RemoteData)
64 Вызывает SuspensionBody.SyncRemote(Manager, DataIdx, RemoteData)
65 Вызывает GroundBody.SyncRemote(Manager, DataIdx, RemoteData)
```

<a id="sym-1409513"></a>

## Chaos::FPBDSuspensionSettings::FPBDSuspensionSettings

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSuspensionConstraintTypes.h, строка 31 · function

```
Chaos::FPBDSuspensionSettings::FPBDSuspensionSettings()
```

AST · строки 31–44

```
32 Инициализирует — : Enabled(false) , HardstopStiffness(1) , HardstopVelocityCompensation(1) , SpringPreload(0) , SpringStiffness(0) , SpringDamping(0) , MinLength(0) , MaxLength(0) , Axis(0,0,1) , Target(0, 0, 0) , Normal(0, 0, 0)
43 Пустое тело функции.
```

<a id="sym-1409514"></a>

## Chaos::FPBDSuspensionSettings::FPBDSuspensionSettings

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSuspensionConstraintTypes.h, строка 46 · function

```
Chaos::FPBDSuspensionSettings::FPBDSuspensionSettings(bool InEnabled,FReal InHardstopStiffness,FReal InHardstopVelocityCompensation,FReal InSpringPreload,FReal InSpringStiffness,FReal InDamping,FReal InMinLength,FReal InMaxLength,const FVec3 & InAxis,const FVec3 & InTarget,const FVec3 & InNormal)
```

AST · строки 46–59

```
47 Инициализирует — : Enabled(InEnabled) , HardstopStiffness(InHardstopStiffness) , HardstopVelocityCompensation(InHardstopVelocityCompensation) , SpringPreload(InSpringPreload) , SpringStiffness(InSpringStiffness) , SpringDamping(InDamping) , MinLength(InMinLength) , MaxLength(InMaxLength) , Axis(InAxis) , Target(InTarget) , Normal(InNormal)
58 Пустое тело функции.
```

<a id="sym-1409515"></a>

## Chaos::FPBDSuspensionResults::FPBDSuspensionResults

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSuspensionConstraintTypes.h, строка 77 · function

```
Chaos::FPBDSuspensionResults::FPBDSuspensionResults()
```

AST · строки 77–81

```
78 Инициализирует — : NetPushOut(FVec3(0)) , Length(0)
80 Пустое тело функции.
```

<a id="sym-1409516"></a>

## Chaos::FPBDSuspensionResults::Reset

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSuspensionConstraintTypes.h, строка 83 · function

```
void Chaos::FPBDSuspensionResults::Reset()
```

AST · строки 83–86

```
85 Записывает в *this значение FPBDSuspensionResults()
```

<a id="sym-1409517"></a>

## Chaos::FPBDSuspensionSolverSettings::FPBDSuspensionSolverSettings

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSuspensionConstraintTypes.h, строка 98 · function

```
Chaos::FPBDSuspensionSolverSettings::FPBDSuspensionSolverSettings()
```

AST · строки 98–101

```
99 Пустое тело функции.
```

<a id="sym-1409518"></a>

## Chaos::FPBDSuspensionConstraintHandle::FPBDSuspensionConstraintHandle

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSuspensionConstraints.h, строка 31 · function

```
Chaos::FPBDSuspensionConstraintHandle::FPBDSuspensionConstraintHandle()
```

AST · строки 31–31

```
31 Пустое тело функции.
```

<a id="sym-1409519"></a>

## Chaos::FPBDSuspensionConstraintHandle::FPBDSuspensionConstraintHandle

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSuspensionConstraints.h, строка 32 · prototype

```
Chaos::FPBDSuspensionConstraintHandle::FPBDSuspensionConstraintHandle(FConstraintContainer * InConstraintContainer,int32 InConstraintIndex)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398119)

<a id="sym-1409520"></a>

## Chaos::FPBDSuspensionConstraintHandle::GetSettings

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSuspensionConstraints.h, строка 34 · prototype

```
FPBDSuspensionSettings & Chaos::FPBDSuspensionConstraintHandle::GetSettings()
```

[Разбор связанной реализации](symbols-1399.md#sym-1398121)

<a id="sym-1409521"></a>

## Chaos::FPBDSuspensionConstraintHandle::GetSettings

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSuspensionConstraints.h, строка 35 · prototype

```
const FPBDSuspensionSettings & Chaos::FPBDSuspensionConstraintHandle::GetSettings() const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398120)

<a id="sym-1409522"></a>

## Chaos::FPBDSuspensionConstraintHandle::SetSettings

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSuspensionConstraints.h, строка 37 · prototype

```
void Chaos::FPBDSuspensionConstraintHandle::SetSettings(const FPBDSuspensionSettings & Settings)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398122)

<a id="sym-1409523"></a>

## Chaos::FPBDSuspensionConstraintHandle::GetConstrainedParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSuspensionConstraints.h, строка 39 · prototype

```
FParticlePair Chaos::FPBDSuspensionConstraintHandle::GetConstrainedParticles() const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398123)

<a id="sym-1409524"></a>

## Chaos::FPBDSuspensionConstraintHandle::GetVehicleParticle

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSuspensionConstraints.h, строка 41 · function

```
FGeometryParticleHandle * Chaos::FPBDSuspensionConstraintHandle::GetVehicleParticle() const
```

AST · строки 41–41

```
41 Возвращает GetConstrainedParticles()[0]
```

<a id="sym-1409525"></a>

## Chaos::FPBDSuspensionConstraintHandle::GetGroundParticle

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSuspensionConstraints.h, строка 42 · function

```
FGeometryParticleHandle * Chaos::FPBDSuspensionConstraintHandle::GetGroundParticle() const
```

AST · строки 42–42

```
42 Возвращает GetConstrainedParticles()[1]
```

<a id="sym-1409526"></a>

## Chaos::FPBDSuspensionConstraintHandle::SetGroundParticleChanged

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSuspensionConstraints.h, строка 44 · function

```
void Chaos::FPBDSuspensionConstraintHandle::SetGroundParticleChanged()
```

Выполняет присваивание bGroundParticleChanged из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 44–44

```
44 Записывает в bGroundParticleChanged значение true
```

<a id="sym-1409527"></a>

## Chaos::FPBDSuspensionConstraintHandle::ClearGroundParticleChanged

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSuspensionConstraints.h, строка 45 · function

```
void Chaos::FPBDSuspensionConstraintHandle::ClearGroundParticleChanged()
```

Выполняет присваивание bGroundParticleChanged из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 45–45

```
45 Записывает в bGroundParticleChanged значение false
```

<a id="sym-1409528"></a>

## Chaos::FPBDSuspensionConstraintHandle::HasGroundParticleChanged

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSuspensionConstraints.h, строка 46 · function

```
bool Chaos::FPBDSuspensionConstraintHandle::HasGroundParticleChanged() const
```

AST · строки 46–49

```
48 Возвращает bGroundParticleChanged
```

<a id="sym-1409529"></a>

## Chaos::FPBDSuspensionConstraintHandle::StaticType

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSuspensionConstraints.h, строка 51 · function

```
const FConstraintHandleTypeID & Chaos::FPBDSuspensionConstraintHandle::StaticType()
```

Границы Ctags · строки 51–55

```
53 Объявляет — static FConstraintHandleTypeID STypeID(TEXT("FSuspensionConstraintHandle"), &FIndexedConstraintHandle::StaticType());
54 Возвращает STypeID
```

<a id="sym-1409530"></a>

## Chaos::FPBDSuspensionConstraints::FPBDSuspensionConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSuspensionConstraints.h, строка 72 · function

```
Chaos::FPBDSuspensionConstraints::FPBDSuspensionConstraints(const FPBDSuspensionSolverSettings & InSolverSettings=FPBDSuspensionSolverSettings ())
```

AST · строки 72–75

```
73 Инициализирует — : TPBDIndexedConstraintContainer<FPBDSuspensionConstraints>(FConstraintContainerHandle::StaticType()) , SolverSettings(InSolverSettings)
75 Пустое тело функции.
```

<a id="sym-1409531"></a>

## Chaos::FPBDSuspensionConstraints::FPBDSuspensionConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSuspensionConstraints.h, строка 77 · function

```
Chaos::FPBDSuspensionConstraints::FPBDSuspensionConstraints(TArray<FVec3> && Locations,TArray<TGeometryParticleHandle<FReal,3> * > && InConstrainedParticles,TArray<FVec3> && InLocalOffset,TArray<FPBDSuspensionSettings> && InConstraintSettings)
```

AST · строки 77–89

```
78 Инициализирует — : TPBDIndexedConstraintContainer<FPBDSuspensionConstraints>(FConstraintContainerHandle::StaticType()) , ConstrainedParticles(MoveTemp(InConstrainedParticles)), SuspensionLocalOffset(MoveTemp(InLocalOffset)), ConstraintSettings(MoveTemp(InConstraintSettings))
81 Если (ConstrainedParticles.Num() > 0)
83   Вызывает Handles.Reserve(ConstrainedParticles.Num())
84   Цикл — for (int32 ConstraintIndex = 0; ConstraintIndex < ConstrainedParticles.Num(); ++ConstraintIndex)
86     Вызывает Handles.Add(HandleAllocator.AllocHandle(this, ConstraintIndex))
```

<a id="sym-1409532"></a>

## Chaos::FPBDSuspensionConstraints::~FPBDSuspensionConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSuspensionConstraints.h, строка 91 · prototype

```
Chaos::FPBDSuspensionConstraints::~FPBDSuspensionConstraints()
```

Явное объявление · строки 91–91

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1409533"></a>

## Chaos::FPBDSuspensionConstraints::NumConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSuspensionConstraints.h, строка 100 · function

```
int32 Chaos::FPBDSuspensionConstraints::NumConstraints() const
```

Возвращает результат ConstrainedParticles.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–103

```
102 Возвращает ConstrainedParticles.Num()
```

<a id="sym-1409534"></a>

## Chaos::FPBDSuspensionConstraints::AddConstraint

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSuspensionConstraints.h, строка 108 · prototype

```
FConstraintContainerHandle * Chaos::FPBDSuspensionConstraints::AddConstraint(TGeometryParticleHandle<FReal,3> * Particle,const FVec3 & InConstraintFrame,const FPBDSuspensionSettings & InConstraintSettings)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398124)

Комментарий исходника

```
Add a constraint.
```

<a id="sym-1409535"></a>

## Chaos::FPBDSuspensionConstraints::RemoveConstraint

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSuspensionConstraints.h, строка 113 · prototype

```
void Chaos::FPBDSuspensionConstraints::RemoveConstraint(int ConstraintIndex)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398125)

Комментарий исходника

```
Remove a constraint.
```

<a id="sym-1409536"></a>

## Chaos::FPBDSuspensionConstraints::GetConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSuspensionConstraints.h, строка 115 · function

```
FConstraints Chaos::FPBDSuspensionConstraints::GetConstraints()
```

Возвращает результат MakeArrayView с аргументами Handles. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–115

```
115 Возвращает MakeArrayView(Handles)
```

<a id="sym-1409537"></a>

## Chaos::FPBDSuspensionConstraints::DisconnectConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSuspensionConstraints.h, строка 125 · prototype

```
void Chaos::FPBDSuspensionConstraints::DisconnectConstraints(const TSet<TGeometryParticleHandle<FReal,3> * > & RemovedParticles)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398126)

<a id="sym-1409538"></a>

## Chaos::FPBDSuspensionConstraints::IsConstraintEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSuspensionConstraints.h, строка 127 · function

```
bool Chaos::FPBDSuspensionConstraints::IsConstraintEnabled(int32 ConstraintIndex) const
```

Возвращает результат индексирования ConstraintEnabledStates значением ConstraintIndex. Проверка допустимости индекса внутри оператора [] зависит от типа ConstraintEnabledStates.

AST · строки 127–130

```
129 Возвращает ConstraintEnabledStates[ConstraintIndex]
```

<a id="sym-1409539"></a>

## Chaos::FPBDSuspensionConstraints::SetConstraintEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSuspensionConstraints.h, строка 132 · prototype

```
void Chaos::FPBDSuspensionConstraints::SetConstraintEnabled(int32 ConstraintIndex,bool bEnabled)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398127)

<a id="sym-1409540"></a>

## Chaos::FPBDSuspensionConstraints::GetSettings

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSuspensionConstraints.h, строка 137 · function

```
const FPBDSuspensionSettings & Chaos::FPBDSuspensionConstraints::GetSettings(int32 ConstraintIndex) const
```

Возвращает результат индексирования ConstraintSettings значением ConstraintIndex. Проверка допустимости индекса внутри оператора [] зависит от типа ConstraintSettings.

Границы Ctags · строки 137–140

```
139 Возвращает ConstraintSettings[ConstraintIndex]
```

<a id="sym-1409541"></a>

## Chaos::FPBDSuspensionConstraints::GetSettings

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSuspensionConstraints.h, строка 142 · function

```
FPBDSuspensionSettings & Chaos::FPBDSuspensionConstraints::GetSettings(int32 ConstraintIndex)
```

Возвращает результат индексирования ConstraintSettings значением ConstraintIndex. Проверка допустимости индекса внутри оператора [] зависит от типа ConstraintSettings.

Границы Ctags · строки 142–145

```
144 Возвращает ConstraintSettings[ConstraintIndex]
```

<a id="sym-1409542"></a>

## Chaos::FPBDSuspensionConstraints::SetSettings

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSuspensionConstraints.h, строка 147 · function

```
void Chaos::FPBDSuspensionConstraints::SetSettings(int32 ConstraintIndex,const FPBDSuspensionSettings & Settings)
```

AST · строки 147–150

```
149 Записывает в ConstraintSettings[ConstraintIndex] значение Settings
```

<a id="sym-1409543"></a>

## Chaos::FPBDSuspensionConstraints::SetTarget

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSuspensionConstraints.h, строка 152 · function

```
void Chaos::FPBDSuspensionConstraints::SetTarget(int32 ConstraintIndex,const FVector & TargetPos)
```

AST · строки 152–155

```
154 Записывает в ConstraintSettings[ConstraintIndex].Target значение TargetPos
```

<a id="sym-1409544"></a>

## Chaos::FPBDSuspensionConstraints::SetGroundParticle

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSuspensionConstraints.h, строка 157 · prototype

```
void Chaos::FPBDSuspensionConstraints::SetGroundParticle(int32 ConstraintIndex,Chaos::FGeometryParticleHandle * InGroundParticle)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398128)

<a id="sym-1409545"></a>

## Chaos::FPBDSuspensionConstraints::GetResults

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSuspensionConstraints.h, строка 159 · function

```
const FPBDSuspensionResults & Chaos::FPBDSuspensionConstraints::GetResults(int32 ConstraintIndex) const
```

Возвращает результат индексирования ConstraintResults значением ConstraintIndex. Проверка допустимости индекса внутри оператора [] зависит от типа ConstraintResults.

Границы Ctags · строки 159–162

```
161 Возвращает ConstraintResults[ConstraintIndex]
```

<a id="sym-1409546"></a>

## Chaos::FPBDSuspensionConstraints::GetConstraintHandles

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSuspensionConstraints.h, строка 164 · function

```
FHandles & Chaos::FPBDSuspensionConstraints::GetConstraintHandles()
```

Границы Ctags · строки 164–167

```
166 Возвращает Handles
```

<a id="sym-1409547"></a>

## Chaos::FPBDSuspensionConstraints::GetConstConstraintHandles

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSuspensionConstraints.h, строка 168 · function

```
const FHandles & Chaos::FPBDSuspensionConstraints::GetConstConstraintHandles() const
```

Границы Ctags · строки 168–171

```
170 Возвращает Handles
```

<a id="sym-1409548"></a>

## Chaos::FPBDSuspensionConstraints::GetConstraintHandle

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSuspensionConstraints.h, строка 173 · function

```
const FConstraintContainerHandle * Chaos::FPBDSuspensionConstraints::GetConstraintHandle(int32 ConstraintIndex) const
```

Возвращает результат индексирования Handles значением ConstraintIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Handles.

AST · строки 173–176

```
175 Возвращает Handles[ConstraintIndex]
```

<a id="sym-1409549"></a>

## Chaos::FPBDSuspensionConstraints::GetConstraintHandle

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSuspensionConstraints.h, строка 178 · function

```
FConstraintContainerHandle * Chaos::FPBDSuspensionConstraints::GetConstraintHandle(int32 ConstraintIndex)
```

Возвращает результат индексирования Handles значением ConstraintIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Handles.

AST · строки 178–181

```
180 Возвращает Handles[ConstraintIndex]
```

<a id="sym-1409550"></a>

## Chaos::FPBDSuspensionConstraints::GetConstrainedParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSuspensionConstraints.h, строка 186 · function

```
TVec2<TGeometryParticleHandle<FReal,3> * > Chaos::FPBDSuspensionConstraints::GetConstrainedParticles(int32 ConstraintIndex) const
```

AST · строки 186–193

```
188 Вызывает check(ConstraintIndex < ConstrainedParticles.Num())
189 Вызывает check(ConstraintIndex < GroundParticles.Num())
190 Вызывает check(ConstrainedParticles.Num() == GroundParticles.Num())
192 Возвращает { ConstrainedParticles[ConstraintIndex], GroundParticles[ConstraintIndex] }
```

<a id="sym-1409551"></a>

## Chaos::FPBDSuspensionConstraints::GetConstraintPosition

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSuspensionConstraints.h, строка 198 · function

```
const FVec3 & Chaos::FPBDSuspensionConstraints::GetConstraintPosition(int ConstraintIndex) const
```

Возвращает результат индексирования SuspensionLocalOffset значением ConstraintIndex. Проверка допустимости индекса внутри оператора [] зависит от типа SuspensionLocalOffset.

Границы Ctags · строки 198–201

```
200 Возвращает SuspensionLocalOffset[ConstraintIndex]
```

<a id="sym-1409552"></a>

## Chaos::FPBDSuspensionConstraints::SetConstraintPosition

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSuspensionConstraints.h, строка 203 · function

```
void Chaos::FPBDSuspensionConstraints::SetConstraintPosition(const int32 ConstraintIndex,const FVec3 & Position)
```

AST · строки 203–206

```
205 Записывает в SuspensionLocalOffset[ConstraintIndex] значение Position
```

<a id="sym-1409553"></a>

## Chaos::FPBDSuspensionConstraints::GetNumConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSuspensionConstraints.h, строка 211 · function

```
int32 Chaos::FPBDSuspensionConstraints::GetNumConstraints() const
```

Возвращает результат NumConstraints без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 211–211

```
211 Возвращает NumConstraints()
```

<a id="sym-1409554"></a>

## Chaos::FPBDSuspensionConstraints::ResetConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSuspensionConstraints.h, строка 212 · function

```
void Chaos::FPBDSuspensionConstraints::ResetConstraints()
```

AST · строки 212–212

```
212 Пустое тело функции.
```

<a id="sym-1409555"></a>

## Chaos::FPBDSuspensionConstraints::AddConstraintsToGraph

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSuspensionConstraints.h, строка 213 · prototype

```
void Chaos::FPBDSuspensionConstraints::AddConstraintsToGraph(Private::FPBDIslandManager & IslandManager)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398129)

<a id="sym-1409556"></a>

## Chaos::FPBDSuspensionConstraints::PrepareTick

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSuspensionConstraints.h, строка 214 · function

```
void Chaos::FPBDSuspensionConstraints::PrepareTick()
```

AST · строки 214–214

```
214 Пустое тело функции.
```

<a id="sym-1409557"></a>

## Chaos::FPBDSuspensionConstraints::UnprepareTick

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSuspensionConstraints.h, строка 215 · function

```
void Chaos::FPBDSuspensionConstraints::UnprepareTick()
```

AST · строки 215–215

```
215 Пустое тело функции.
```

<a id="sym-1409558"></a>

## Chaos::FPBDSuspensionConstraints::AddBodies

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSuspensionConstraints.h, строка 220 · prototype

```
void Chaos::FPBDSuspensionConstraints::AddBodies(FSolverBodyContainer & SolverBodyContainer)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398130)

Комментарий исходника

```

TSimpleConstraintContainerSolver API - used by RBAN
```

<a id="sym-1409559"></a>

## Chaos::FPBDSuspensionConstraints::GatherInput

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSuspensionConstraints.h, строка 221 · prototype

```
void Chaos::FPBDSuspensionConstraints::GatherInput(const FReal Dt)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398131)

<a id="sym-1409560"></a>

## Chaos::FPBDSuspensionConstraints::ScatterOutput

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSuspensionConstraints.h, строка 222 · prototype

```
void Chaos::FPBDSuspensionConstraints::ScatterOutput(const FReal Dt)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398132)

<a id="sym-1409561"></a>

## Chaos::FPBDSuspensionConstraints::ApplyPositionConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSuspensionConstraints.h, строка 223 · prototype

```
void Chaos::FPBDSuspensionConstraints::ApplyPositionConstraints(const FReal Dt,const int32 It,const int32 NumIts)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398133)

<a id="sym-1409562"></a>

## Chaos::FPBDSuspensionConstraints::ApplyVelocityConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSuspensionConstraints.h, строка 224 · prototype

```
void Chaos::FPBDSuspensionConstraints::ApplyVelocityConstraints(const FReal Dt,const int32 It,const int32 NumIts)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398134)

<a id="sym-1409563"></a>

## Chaos::FPBDSuspensionConstraints::ApplyProjectionConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSuspensionConstraints.h, строка 225 · function

```
void Chaos::FPBDSuspensionConstraints::ApplyProjectionConstraints(const FReal Dt,const int32 It,const int32 NumIts)
```

AST · строки 225–225

```
225 Пустое тело функции.
```

<a id="sym-1409564"></a>

## Chaos::FPBDSuspensionConstraints::AddBodies

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSuspensionConstraints.h, строка 230 · prototype

```
void Chaos::FPBDSuspensionConstraints::AddBodies(const TArrayView<int32> & ConstraintIndices,FSolverBodyContainer & SolverBodyContainer)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398135)

Комментарий исходника

```

TIndexedConstraintContainerSolver API - used by World solvers
```

<a id="sym-1409565"></a>

## Chaos::FPBDSuspensionConstraints::GatherInput

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSuspensionConstraints.h, строка 231 · prototype

```
void Chaos::FPBDSuspensionConstraints::GatherInput(const TArrayView<int32> & ConstraintIndices,const FReal Dt)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398136)

<a id="sym-1409566"></a>

## Chaos::FPBDSuspensionConstraints::ScatterOutput

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSuspensionConstraints.h, строка 232 · prototype

```
void Chaos::FPBDSuspensionConstraints::ScatterOutput(const TArrayView<int32> & ConstraintIndices,const FReal Dt)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398137)

<a id="sym-1409567"></a>

## Chaos::FPBDSuspensionConstraints::ApplyPositionConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSuspensionConstraints.h, строка 233 · prototype

```
void Chaos::FPBDSuspensionConstraints::ApplyPositionConstraints(const TArrayView<int32> & ConstraintIndices,const FReal Dt,const int32 It,const int32 NumIts)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398138)

<a id="sym-1409568"></a>

## Chaos::FPBDSuspensionConstraints::ApplyVelocityConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSuspensionConstraints.h, строка 234 · prototype

```
void Chaos::FPBDSuspensionConstraints::ApplyVelocityConstraints(const TArrayView<int32> & ConstraintIndices,const FReal Dt,const int32 It,const int32 NumIts)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398139)

<a id="sym-1409569"></a>

## Chaos::FPBDSuspensionConstraints::ApplyProjectionConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSuspensionConstraints.h, строка 235 · function

```
void Chaos::FPBDSuspensionConstraints::ApplyProjectionConstraints(const TArrayView<int32> & ConstraintIndices,const FReal Dt,const int32 It,const int32 NumIts)
```

AST · строки 235–235

```
235 Пустое тело функции.
```

<a id="sym-1409570"></a>

## Chaos::FPBDSuspensionConstraints::AddBodies

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSuspensionConstraints.h, строка 243 · prototype

```
void Chaos::FPBDSuspensionConstraints::AddBodies(const int32 ConstraintIndex,FSolverBodyContainer & SolverBodyContainer)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398140)

<a id="sym-1409571"></a>

## Chaos::FPBDSuspensionConstraints::GatherInput

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSuspensionConstraints.h, строка 244 · prototype

```
void Chaos::FPBDSuspensionConstraints::GatherInput(const int32 ConstraintIndex,FReal Dt)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398141)

<a id="sym-1409572"></a>

## Chaos::FPBDSuspensionConstraints::ScatterOutput

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSuspensionConstraints.h, строка 245 · prototype

```
void Chaos::FPBDSuspensionConstraints::ScatterOutput(const int32 ConstraintIndex,FReal Dt)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398142)

<a id="sym-1409573"></a>

## Chaos::FPBDSuspensionConstraints::ApplyPositionConstraint

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSuspensionConstraints.h, строка 246 · prototype

```
void Chaos::FPBDSuspensionConstraints::ApplyPositionConstraint(const int32 ConstraintIndex,const FReal Dt,const int32 It,const int32 NumIts)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398143)

<a id="sym-1409574"></a>

## Chaos::FPBDSuspensionConstraints::ApplyVelocityConstraint

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSuspensionConstraints.h, строка 247 · prototype

```
void Chaos::FPBDSuspensionConstraints::ApplyVelocityConstraint(const int32 ConstraintIndex,const FReal Dt,const int32 It,const int32 NumIts)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398144)

<a id="sym-1409575"></a>

## Chaos::FPBDSuspensionConstraints::ApplySingle

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDSuspensionConstraints.h, строка 248 · prototype

```
void Chaos::FPBDSuspensionConstraints::ApplySingle(int32 ConstraintIndex,const FReal Dt)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398145)

<a id="sym-1409576"></a>

## Chaos::Softs::FPBDTetConstraints::FPBDTetConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDTetConstraints.h, строка 17 · function

```
Chaos::Softs::FPBDTetConstraints::FPBDTetConstraints(const FSolverParticles & InParticles,TArray<TVec4<int32>> && InConstraints,const FSolverReal InStiffness=(FSolverReal)1)
```

AST · строки 17–18

```
18 Инициализирует — : Base(InParticles, MoveTemp(InConstraints), InStiffness)
18 Пустое тело функции.
```

<a id="sym-1409577"></a>

## Chaos::Softs::FPBDTetConstraints::~FPBDTetConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDTetConstraints.h, строка 19 · prototype

```
Chaos::Softs::FPBDTetConstraints::~FPBDTetConstraints()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1409578"></a>

## Chaos::Softs::FPBDTetConstraints::Apply

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDTetConstraints.h, строка 21 · function

```
void Chaos::Softs::FPBDTetConstraints::Apply(FSolverParticles & InParticles,const FReal dt) const
```

AST · строки 21–37

```
23 Цикл — for (int i = 0; i < Constraints.Num(); ++i)
25   Объявляет — const TVec4<int32>& Constraint = Constraints[i];
26   Объявляет — const int32 i1 = Constraint[0];
27   Объявляет — const int32 i2 = Constraint[1];
28   Объявляет — const int32 i3 = Constraint[2];
29   Объявляет — const int32 i4 = Constraint[3];
30   Объявляет — const TVec4<FSolverVec3> Grads = Base::GetGradients(InParticles, i);
31   Объявляет — const FSolverReal S = Base::GetScalingFactor(InParticles, i, Grads);
32   Обновляет InParticles.P(i1) операцией -= с S * InParticles.InvM(i1) * Grads[0]
33   Обновляет InParticles.P(i2) операцией -= с S * InParticles.InvM(i2) * Grads[1]
34   Обновляет InParticles.P(i3) операцией -= с S * InParticles.InvM(i3) * Grads[2]
35   Обновляет InParticles.P(i4) операцией -= с S * InParticles.InvM(i4) * Grads[3]
```

<a id="sym-1409579"></a>

## Chaos::Softs::FPBDTetConstraintsBase::FPBDTetConstraintsBase

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDTetConstraintsBase.h, строка 17 · function

```
Chaos::Softs::FPBDTetConstraintsBase::FPBDTetConstraintsBase(const FSolverParticles & InParticles,TArray<TVec4<int32>> && InConstraints,const FSolverReal InStiffness=(FSolverReal)1.)
```

AST · строки 17–28

```
18 Инициализирует — : Constraints(InConstraints), Stiffness(InStiffness)
20 Перебор — for (const TVec4<int32>& Constraint : Constraints)
22   Объявляет — const FSolverVec3& P1 = InParticles.GetX(Constraint[0]);
23   Объявляет — const FSolverVec3& P2 = InParticles.GetX(Constraint[1]);
24   Объявляет — const FSolverVec3& P3 = InParticles.GetX(Constraint[2]);
25   Объявляет — const FSolverVec3& P4 = InParticles.GetX(Constraint[3]);
26   Вызывает Volumes.Add(FSolverVec3::DotProduct(FSolverVec3::CrossProduct(P2 - P1, P3 - P1), P4 - P1) / (FSolverReal)6.)
```

<a id="sym-1409580"></a>

## Chaos::Softs::FPBDTetConstraintsBase::~FPBDTetConstraintsBase

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDTetConstraintsBase.h, строка 29 · prototype

```
Chaos::Softs::FPBDTetConstraintsBase::~FPBDTetConstraintsBase()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1409581"></a>

## Chaos::Softs::FPBDTetConstraintsBase::GetGradients

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDTetConstraintsBase.h, строка 31 · function

```
TVec4<FSolverVec3> Chaos::Softs::FPBDTetConstraintsBase::GetGradients(const FSolverParticles & InParticles,const int32 i) const
```

AST · строки 31–47

```
33 Объявляет — TVec4<FSolverVec3> Grads;
34 Объявляет — const TVec4<int32>& Constraint = Constraints[i];
35 Объявляет — const FSolverVec3& P1 = InParticles.P(Constraint[0]);
36 Объявляет — const FSolverVec3& P2 = InParticles.P(Constraint[1]);
37 Объявляет — const FSolverVec3& P3 = InParticles.P(Constraint[2]);
38 Объявляет — const FSolverVec3& P4 = InParticles.P(Constraint[3]);
39 Объявляет — const FSolverVec3 P2P1 = P2 - P1;
40 Объявляет — const FSolverVec3 P4P1 = P4 - P1;
41 Объявляет — const FSolverVec3 P3P1 = P3 - P1;
42 Записывает в Grads[1] значение FSolverVec3::CrossProduct(P3P1, P4P1) / (FSolverReal)6.
43 Записывает в Grads[2] значение FSolverVec3::CrossProduct(P4P1, P2P1) / (FSolverReal)6.
44 Записывает в Grads[3] значение FSolverVec3::CrossProduct(P2P1, P3P1) / (FSolverReal)6.
45 Записывает в Grads[0] значение -(Grads[1] + Grads[2] + Grads[3])
46 Возвращает Grads
```

<a id="sym-1409582"></a>

## Chaos::Softs::FPBDTetConstraintsBase::GetScalingFactor

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDTetConstraintsBase.h, строка 49 · function

```
FSolverReal Chaos::Softs::FPBDTetConstraintsBase::GetScalingFactor(const FSolverParticles & InParticles,const int32 i,const TVec4<FSolverVec3> & Grads) const
```

AST · строки 49–67

```
51 Объявляет — const TVec4<int32>& Constraint = Constraints[i];
52 Объявляет — const int32 i1 = Constraint[0];
53 Объявляет — const int32 i2 = Constraint[1];
54 Объявляет — const int32 i3 = Constraint[2];
55 Объявляет — const int32 i4 = Constraint[3];
56 Объявляет — const FSolverVec3& P1 = InParticles.P(i1);
57 Объявляет — const FSolverVec3& P2 = InParticles.P(i2);
58 Объявляет — const FSolverVec3& P3 = InParticles.P(i3);
59 Объявляет — const FSolverVec3& P4 = InParticles.P(i4);
60 Объявляет — const FSolverReal Volume = FSolverVec3::DotProduct(FSolverVec3::CrossProduct(P2 - P1, P3 - P1), P4 - P1) / (FSolverReal)6.;
61 Объявляет — const FSolverReal S = (Volume - Volumes[i]) / ( InParticles.InvM(i1) * Grads[0].SizeSquared() + InParticles.InvM(i2) * Grads[1].SizeSquared() + InParticles.InvM(i3) * Grads[2].SizeSquared() + InParticles.InvM(i4) * Grads[3].SizeSquared());
66 Возвращает Stiffness * S
```

<a id="sym-1409583"></a>

## Chaos::Softs::FPBDTriangleMeshCollisions::FGIAColor::SetContourColor

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDTriangleMeshCollisions.h, строка 44 · function

```
void Chaos::Softs::FPBDTriangleMeshCollisions::FGIAColor::SetContourColor(int32 ContourIndex,bool bIsColorB)
```

AST · строки 44–56

```
46 Вызывает check(ContourIndex < 32)
47 Обновляет ContourIndexBits операцией |= с 1 << ContourIndex
48 Если (bIsColorB)
50   Обновляет ColorBits операцией |= с 1 << ContourIndex
52 Иначе
54   Обновляет ColorBits операцией &= с ~(1 << ContourIndex)
```

<a id="sym-1409584"></a>

## Chaos::Softs::FPBDTriangleMeshCollisions::FGIAColor::HasContourColorSet

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDTriangleMeshCollisions.h, строка 58 · function

```
bool Chaos::Softs::FPBDTriangleMeshCollisions::FGIAColor::HasContourColorSet(int32 ContourIndex) const
```

AST · строки 58–62

```
60 Вызывает check(ContourIndex < 32)
61 Возвращает ContourIndexBits & (1 << ContourIndex)
```

<a id="sym-1409585"></a>

## Chaos::Softs::FPBDTriangleMeshCollisions::FGIAColor::IsLoop

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDTriangleMeshCollisions.h, строка 64 · function

```
bool Chaos::Softs::FPBDTriangleMeshCollisions::FGIAColor::IsLoop() const
```

AST · строки 64–67

```
66 Возвращает (ContourIndexBits & LoopBits) && (ColorBits & LoopBits)
```

<a id="sym-1409586"></a>

## Chaos::Softs::FPBDTriangleMeshCollisions::FGIAColor::SetLoop

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDTriangleMeshCollisions.h, строка 69 · function

```
void Chaos::Softs::FPBDTriangleMeshCollisions::FGIAColor::SetLoop()
```

Передаёт управление SetContourColor с аргументами LoopContourIndex, true. Сам вызов записан как отдельная инструкция.

AST · строки 69–72

```
71 Вызывает SetContourColor(LoopContourIndex, true)
```

<a id="sym-1409587"></a>

## Chaos::Softs::FPBDTriangleMeshCollisions::FGIAColor::SetBoundary

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDTriangleMeshCollisions.h, строка 74 · function

```
void Chaos::Softs::FPBDTriangleMeshCollisions::FGIAColor::SetBoundary()
```

Передаёт управление SetContourColor с аргументами BoundaryContourIndex, false. Сам вызов записан как отдельная инструкция.

AST · строки 74–77

```
76 Вызывает SetContourColor(BoundaryContourIndex, false)
```

<a id="sym-1409588"></a>

## Chaos::Softs::FPBDTriangleMeshCollisions::FGIAColor::IsBoundary

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDTriangleMeshCollisions.h, строка 79 · function

```
bool Chaos::Softs::FPBDTriangleMeshCollisions::FGIAColor::IsBoundary() const
```

AST · строки 79–82

```
81 Возвращает (ContourIndexBits & LoopBits) && !(ColorBits & LoopBits)
```

<a id="sym-1409589"></a>

## Chaos::Softs::FPBDTriangleMeshCollisions::FGIAColor::ShouldFlipNormal

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDTriangleMeshCollisions.h, строка 87 · function

```
bool Chaos::Softs::FPBDTriangleMeshCollisions::FGIAColor::ShouldFlipNormal(const FGIAColor & Color0,const FGIAColor & Color1)
```

AST · строки 87–92

```
89 Объявляет — const int32 SharedContourBits = Color0.ContourIndexBits & Color1.ContourIndexBits & NonLoopMask;
90 Объявляет — const int32 FlippedColorBits = Color0.ColorBits ^ Color1.ColorBits;
91 Возвращает FlippedColorBits & SharedContourBits
```

<a id="sym-1409590"></a>

## Chaos::Softs::FPBDTriangleMeshCollisions::FTriangleSubMesh::FTriangleSubMesh

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDTriangleMeshCollisions.h, строка 116 · function

```
Chaos::Softs::FPBDTriangleMeshCollisions::FTriangleSubMesh::FTriangleSubMesh(const FTriangleMesh & InFullMesh)
```

AST · строки 116–118

```
117 Инициализирует — : FullMesh(InFullMesh)
118 Пустое тело функции.
```

<a id="sym-1409591"></a>

## Chaos::Softs::FPBDTriangleMeshCollisions::FTriangleSubMesh::Init

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDTriangleMeshCollisions.h, строка 121 · prototype

```
void Chaos::Softs::FPBDTriangleMeshCollisions::FTriangleSubMesh::Init(const SolverParticlesOrRange & Particles,const TSet<int32> & DisabledFaces,bool bCollideAgainstAllKinematicVertices,const TSet<int32> & EnabledKinematicFaces,const bool bOnlyCollideKinematics=false)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398170)

<a id="sym-1409592"></a>

## Chaos::Softs::FPBDTriangleMeshCollisions::FTriangleSubMesh::InitAllDynamic

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDTriangleMeshCollisions.h, строка 123 · prototype

```
void Chaos::Softs::FPBDTriangleMeshCollisions::FTriangleSubMesh::InitAllDynamic()
```

[Разбор связанной реализации](symbols-1399.md#sym-1398171)

<a id="sym-1409593"></a>

## Chaos::Softs::FPBDTriangleMeshCollisions::FTriangleSubMesh::GetFullMesh

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDTriangleMeshCollisions.h, строка 125 · function

```
const FTriangleMesh & Chaos::Softs::FPBDTriangleMeshCollisions::FTriangleSubMesh::GetFullMesh() const
```

Границы Ctags · строки 125–128

```
127 Возвращает FullMesh
```

<a id="sym-1409594"></a>

## Chaos::Softs::FPBDTriangleMeshCollisions::FTriangleSubMesh::GetDynamicSubMesh

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDTriangleMeshCollisions.h, строка 130 · function

```
const FTriangleMesh & Chaos::Softs::FPBDTriangleMeshCollisions::FTriangleSubMesh::GetDynamicSubMesh() const
```

Границы Ctags · строки 130–133

```
132 Возвращает DynamicSubMesh
```

<a id="sym-1409595"></a>

## Chaos::Softs::FPBDTriangleMeshCollisions::FTriangleSubMesh::GetKinematicColliderSubMesh

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDTriangleMeshCollisions.h, строка 135 · function

```
const FTriangleMesh & Chaos::Softs::FPBDTriangleMeshCollisions::FTriangleSubMesh::GetKinematicColliderSubMesh() const
```

Границы Ctags · строки 135–138

```
137 Возвращает KinematicColliderSubMesh
```

<a id="sym-1409596"></a>

## Chaos::Softs::FPBDTriangleMeshCollisions::FTriangleSubMesh::IsElementDynamic

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDTriangleMeshCollisions.h, строка 140 · function

```
bool Chaos::Softs::FPBDTriangleMeshCollisions::FTriangleSubMesh::IsElementDynamic(int32 FullMeshIndex) const
```

AST · строки 140–143

```
142 Возвращает FullMeshToSubMeshIndices[FullMeshIndex].SubMeshType == ESubMeshType::Dynamic
```

<a id="sym-1409597"></a>

## Chaos::Softs::FPBDTriangleMeshCollisions::FTriangleSubMesh::IsElementKinematicCollider

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDTriangleMeshCollisions.h, строка 145 · function

```
bool Chaos::Softs::FPBDTriangleMeshCollisions::FTriangleSubMesh::IsElementKinematicCollider(int32 FullMeshIndex) const
```

AST · строки 145–148

```
147 Возвращает FullMeshToSubMeshIndices[FullMeshIndex].SubMeshType == ESubMeshType::Kinematic
```

<a id="sym-1409598"></a>

## Chaos::Softs::FPBDTriangleMeshCollisions::FTriangleSubMesh::GetSubMeshElementIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDTriangleMeshCollisions.h, строка 150 · function

```
int32 Chaos::Softs::FPBDTriangleMeshCollisions::FTriangleSubMesh::GetSubMeshElementIndex(int32 FullMeshIndex) const
```

AST · строки 150–154

```
152 Вызывает check(FullMeshToSubMeshIndices[FullMeshIndex].SubMeshType != ESubMeshType::Invalid)
153 Возвращает FullMeshToSubMeshIndices[FullMeshIndex].SubMeshIndex
```

<a id="sym-1409599"></a>

## Chaos::Softs::FPBDTriangleMeshCollisions::FTriangleSubMesh::GetFullMeshElementIndexFromDynamicElement

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDTriangleMeshCollisions.h, строка 156 · function

```
int32 Chaos::Softs::FPBDTriangleMeshCollisions::FTriangleSubMesh::GetFullMeshElementIndexFromDynamicElement(int32 DynamicMeshIndex) const
```

Возвращает результат индексирования DynamicSubMeshToFullMeshIndices значением DynamicMeshIndex. Проверка допустимости индекса внутри оператора [] зависит от типа DynamicSubMeshToFullMeshIndices.

AST · строки 156–159

```
158 Возвращает DynamicSubMeshToFullMeshIndices[DynamicMeshIndex]
```

<a id="sym-1409600"></a>

## Chaos::Softs::FPBDTriangleMeshCollisions::FTriangleSubMesh::GetFullMeshElementIndexFromKinematicElement

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDTriangleMeshCollisions.h, строка 161 · function

```
int32 Chaos::Softs::FPBDTriangleMeshCollisions::FTriangleSubMesh::GetFullMeshElementIndexFromKinematicElement(int32 KinematicMeshIndex) const
```

Возвращает результат индексирования KinematicColliderSubMeshToFullMeshIndices значением KinematicMeshIndex. Проверка допустимости индекса внутри оператора [] зависит от типа KinematicColliderSubMeshToFullMeshIndices.

AST · строки 161–164

```
163 Возвращает KinematicColliderSubMeshToFullMeshIndices[KinematicMeshIndex]
```

<a id="sym-1409601"></a>

## Chaos::Softs::FPBDTriangleMeshCollisions::FTriangleSubMesh::GetDynamicVertices

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDTriangleMeshCollisions.h, строка 166 · function

```
const TArray<int32> & Chaos::Softs::FPBDTriangleMeshCollisions::FTriangleSubMesh::GetDynamicVertices() const
```

Границы Ctags · строки 166–166

```
166 Возвращает DynamicVertices
```

<a id="sym-1409602"></a>

## Chaos::Softs::FPBDTriangleMeshCollisions::IsEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDTriangleMeshCollisions.h, строка 191 · function

```
bool Chaos::Softs::FPBDTriangleMeshCollisions::IsEnabled(const FCollectionPropertyConstFacade & PropertyCollection)
```

Возвращает результат GetUseSelfCollisions с аргументами PropertyCollection, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 191–194

```
193 Возвращает GetUseSelfCollisions(PropertyCollection, false)
```

<a id="sym-1409603"></a>

## Chaos::Softs::FPBDTriangleMeshCollisions::FPBDTriangleMeshCollisions

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDTriangleMeshCollisions.h, строка 196 · function

```
Chaos::Softs::FPBDTriangleMeshCollisions::FPBDTriangleMeshCollisions(const int32 InOffset,const int32 InNumParticles,const TMap<FString,const TSet<int32> * > & FaceSets,const FTriangleMesh & InTriangleMesh,const FCollectionPropertyConstFacade & PropertyCollection)
```

AST · строки 196–228

```
203 Инициализирует — : CollidableSubMesh(InTriangleMesh) , Offset(InOffset) , NumParticles(InNumParticles) , bUseSelfIntersections(GetUseSelfIntersections(PropertyCollection, false)) , bGlobalIntersectionAnalysis(GetUseSelfIntersections(PropertyCollection, false) && GetUseGlobalIntersectionAnalysis(PropertyCollection, true)) , bContourMinimization(GetUseSelfIntersections(PropertyCollection, false) && GetUseContourMinimization(PropertyCollection, true)) , NumContourMinimizationPostSteps(GetUseSelfIntersections(PropertyCollection, false) ? GetNumContourMinimizationPostSteps(PropertyCollection, 0) : 0) , bUseGlobalPostStepContours(GetUseGlobalPostStepContours(PropertyCollection, true)) , bOnlyCollideWithKinematics(GetSelfCollideAgainstKinematicCollidersOnly(PropertyCollection, false)) , bSelfCollideAgainstAllKinematicVertices(GetSelfCollideAgainstAllKinematicVertices(PropertyCollection, false)) , bCollidableSubMeshDirty(true) , UseSelfIntersectionsIndex(PropertyCollection) , UseGlobalIntersectionAnalysisIndex(PropertyCollection) , UseContourMinimizationIndex(PropertyCollection) , NumContourMinimizationPostStepsIndex(PropertyCollection) , UseGlobalPostStepContoursIndex(PropertyCollection) , SelfCollideAgainstKinematicCollidersOnlyIndex(PropertyCollection) , SelfCollideAgainstAllKinematicVerticesIndex(PropertyCollection) , SelfCollisionDisabledFacesIndex(PropertyCollection) , SelfCollisionEnabledKinematicFacesIndex(PropertyCollection)
224 Если (const TSet<int32>* const InDisabledFaces = FaceSets.FindRef(GetSelfCollisionDisabledFacesString(PropertyCollection, SelfCollisionDisabledFacesName.ToString()), nullptr))
226   Записывает в DisabledFaces значение *InDisabledFaces
```

<a id="sym-1409604"></a>

## Chaos::Softs::FPBDTriangleMeshCollisions::FPBDTriangleMeshCollisions

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDTriangleMeshCollisions.h, строка 231 · function

```
Chaos::Softs::FPBDTriangleMeshCollisions::FPBDTriangleMeshCollisions(const int32 InOffset,const int32 InNumParticles,const FTriangleMesh & InTriangleMesh,const FCollectionPropertyConstFacade & PropertyCollection)
```

AST · строки 231–237

```
236 Инициализирует — : FPBDTriangleMeshCollisions(InOffset, InNumParticles, TMap<FString, const TSet<int32>*>(), InTriangleMesh, PropertyCollection)
237 Пустое тело функции.
```

<a id="sym-1409605"></a>

## Chaos::Softs::FPBDTriangleMeshCollisions::FPBDTriangleMeshCollisions

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDTriangleMeshCollisions.h, строка 239 · function

```
Chaos::Softs::FPBDTriangleMeshCollisions::FPBDTriangleMeshCollisions(const int32 InOffset,const int32 InNumParticles,const FTriangleMesh & InTriangleMesh,bool bInGlobalIntersectionAnalysis,bool bInContourMinimization)
```

AST · строки 239–264

```
246 Инициализирует — :CollidableSubMesh(InTriangleMesh) , Offset(InOffset) , NumParticles(InNumParticles) , bUseSelfIntersections(bInGlobalIntersectionAnalysis || bInContourMinimization) , bGlobalIntersectionAnalysis(bInGlobalIntersectionAnalysis) , bContourMinimization(bInContourMinimization) , bOnlyCollideWithKinematics(false) , bSelfCollideAgainstAllKinematicVertices(false) , bCollidableSubMeshDirty(true) , UseSelfIntersectionsIndex(ForceInit) , UseGlobalIntersectionAnalysisIndex(ForceInit) , UseContourMinimizationIndex(ForceInit) , NumContourMinimizationPostStepsIndex(ForceInit) , UseGlobalPostStepContoursIndex(ForceInit) , SelfCollideAgainstKinematicCollidersOnlyIndex(ForceInit) , SelfCollideAgainstAllKinematicVerticesIndex(ForceInit) , SelfCollisionDisabledFacesIndex(ForceInit) , SelfCollisionEnabledKinematicFacesIndex(ForceInit)
264 Пустое тело функции.
```

<a id="sym-1409606"></a>

## Chaos::Softs::FPBDTriangleMeshCollisions::~FPBDTriangleMeshCollisions

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDTriangleMeshCollisions.h, строка 266 · prototype

```
Chaos::Softs::FPBDTriangleMeshCollisions::~FPBDTriangleMeshCollisions()
```

Явное объявление · строки 266–266

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1409607"></a>

## Chaos::Softs::FPBDTriangleMeshCollisions::SetProperties

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDTriangleMeshCollisions.h, строка 268 · function

```
void Chaos::Softs::FPBDTriangleMeshCollisions::SetProperties(const FCollectionPropertyConstFacade & PropertyCollection,const TMap<FString,const TSet<int32> * > & FaceSets)
```

AST · строки 268–352

```
271 Объявляет — const bool bSelfIntersectionsMutable = IsUseSelfIntersectionsMutable(PropertyCollection);
272 Если (bSelfIntersectionsMutable)
274   Записывает в bUseSelfIntersections значение GetUseSelfIntersections(PropertyCollection)
276 Если (bUseSelfIntersections)
278   Если (bSelfIntersectionsMutable || IsUseGlobalIntersectionAnalysisMutable(PropertyCollection))
280     Записывает в bGlobalIntersectionAnalysis значение GetUseGlobalIntersectionAnalysis(PropertyCollection)
282   Если (bSelfIntersectionsMutable || IsUseContourMinimizationMutable(PropertyCollection))
284     Записывает в bContourMinimization значение GetUseContourMinimization(PropertyCollection)
286   Если (bSelfIntersectionsMutable || IsNumContourMinimizationPostStepsMutable(PropertyCollection))
288     Записывает в NumContourMinimizationPostSteps значение GetNumContourMinimizationPostSteps(PropertyCollection)
290   Если (bSelfIntersectionsMutable || IsUseGlobalPostStepContoursMutable(PropertyCollection))
292     Записывает в bUseGlobalPostStepContours значение GetUseGlobalPostStepContours(PropertyCollection)
295 Иначе
297   Записывает в bGlobalIntersectionAnalysis значение bContourMinimization = false
298   Записывает в NumContourMinimizationPostSteps значение 0
301 Если (IsSelfCollideAgainstKinematicCollidersOnlyMutable(PropertyCollection))
303   Объявляет — const bool bNewValue = GetSelfCollideAgainstKinematicCollidersOnly(PropertyCollection);
304   Если (bNewValue != bOnlyCollideWithKinematics)
306     Записывает в bOnlyCollideWithKinematics значение bNewValue
307     Записывает в bCollidableSubMeshDirty значение true
311 Если (IsSelfCollideAgainstAllKinematicVerticesMutable(PropertyCollection))
313   Объявляет — const bool bNewValue = GetSelfCollideAgainstAllKinematicVertices(PropertyCollection);
314   Если (bNewValue != bSelfCollideAgainstAllKinematicVertices)
316     Записывает в bSelfCollideAgainstAllKinematicVertices значение bNewValue
317     Записывает в bCollidableSubMeshDirty значение true
320 Если (IsSelfCollisionDisabledFacesMutable(PropertyCollection) && IsSelfCollisionDisabledFacesStringDirty(PropertyCollection))
322   Если (const TSet<int32>* const InDisabledFaces = FaceSets.FindRef(GetSelfCollisionDisabledFacesString(PropertyCollection, SelfCollisionDisabledFacesName.ToString()), nullptr))
324     Записывает в DisabledFaces значение *InDisabledFaces
325     Записывает в bCollidableSubMeshDirty значение true
327   Иначе
329     Если (!DisabledFaces.IsEmpty())
331       Вызывает DisabledFaces.Reset()
332       Записывает в bCollidableSubMeshDirty значение true
336 Если (IsSelfCollisionEnabledKinematicFacesMutable(PropertyCollection) && IsSelfCollisionEnabledKinematicFacesStringDirty(PropertyCollection))
338   Если (const TSet<int32>* const InEnabledFaces = FaceSets.FindRef(GetSelfCollisionEnabledKinematicFacesString(PropertyCollection, SelfCollisionEnabledKinematicFacesName.ToString()), nullptr))
340     Записывает в EnabledKinematicFaces значение *InEnabledFaces
341     Записывает в bCollidableSubMeshDirty значение true
343   Иначе
345     Если (!EnabledKinematicFaces.IsEmpty())
347       Вызывает EnabledKinematicFaces.Reset()
348       Записывает в bCollidableSubMeshDirty значение true
```

<a id="sym-1409608"></a>

## Chaos::Softs::FPBDTriangleMeshCollisions::SetProperties

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDTriangleMeshCollisions.h, строка 355 · function

```
void Chaos::Softs::FPBDTriangleMeshCollisions::SetProperties(const FCollectionPropertyConstFacade & PropertyCollection)
```

AST · строки 355–358

```
357 Вызывает SetProperties(PropertyCollection, TMap<FString, const TSet<int32>*>())
```

<a id="sym-1409609"></a>

## Chaos::Softs::FPBDTriangleMeshCollisions::Init

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDTriangleMeshCollisions.h, строка 361 · function

```
void Chaos::Softs::FPBDTriangleMeshCollisions::Init(const SolverParticlesOrRange & Particles,const FSolverReal MinProximityQueryRadius=(FSolverReal)0.)
```

AST · строки 361–364

```
363 Вызывает Init(Particles, FPBDFlatWeightMap(FSolverVec2(MinProximityQueryRadius * (FSolverReal).5f)))
```

<a id="sym-1409610"></a>

## Chaos::Softs::FPBDTriangleMeshCollisions::Init

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDTriangleMeshCollisions.h, строка 367 · prototype

```
void Chaos::Softs::FPBDTriangleMeshCollisions::Init(const SolverParticlesOrRange & Particles,const FPBDFlatWeightMap & ThicknessMap)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398172)

<a id="sym-1409611"></a>

## Chaos::Softs::FPBDTriangleMeshCollisions::InitFlesh

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDTriangleMeshCollisions.h, строка 370 · function

```
void Chaos::Softs::FPBDTriangleMeshCollisions::InitFlesh(const SolverParticlesOrRange & Particles,const FSolverReal MinProximityQueryRadius=(FSolverReal)0.,const bool bUseFullMesh=false)
```

AST · строки 370–373

```
372 Вызывает InitFlesh(Particles, FPBDFlatWeightMap(FSolverVec2(MinProximityQueryRadius * (FSolverReal).5f)), bUseFullMesh)
```

<a id="sym-1409612"></a>

## Chaos::Softs::FPBDTriangleMeshCollisions::InitFlesh

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDTriangleMeshCollisions.h, строка 376 · prototype

```
void Chaos::Softs::FPBDTriangleMeshCollisions::InitFlesh(const SolverParticlesOrRange & Particles,const FPBDFlatWeightMap & ThicknessMap,const bool bUseFullMesh=false)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398173)

<a id="sym-1409613"></a>

## Chaos::Softs::FPBDTriangleMeshCollisions::PostStepInit

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDTriangleMeshCollisions.h, строка 379 · prototype

```
void Chaos::Softs::FPBDTriangleMeshCollisions::PostStepInit(const SolverParticlesOrRange & Particles)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398174)

<a id="sym-1409614"></a>

## Chaos::Softs::FPBDTriangleMeshCollisions::SetGlobalIntersectionAnalysis

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDTriangleMeshCollisions.h, строка 381 · function

```
void Chaos::Softs::FPBDTriangleMeshCollisions::SetGlobalIntersectionAnalysis(bool bInGlobalIntersectionAnalysis)
```

Выполняет присваивание bGlobalIntersectionAnalysis из bInGlobalIntersectionAnalysis. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 381–381

```
381 Записывает в bGlobalIntersectionAnalysis значение bInGlobalIntersectionAnalysis
```

<a id="sym-1409615"></a>

## Chaos::Softs::FPBDTriangleMeshCollisions::SetContourMinimization

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDTriangleMeshCollisions.h, строка 382 · function

```
void Chaos::Softs::FPBDTriangleMeshCollisions::SetContourMinimization(bool bInContourMinimization)
```

Выполняет присваивание bContourMinimization из bInContourMinimization. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 382–382

```
382 Записывает в bContourMinimization значение bInContourMinimization
```

<a id="sym-1409616"></a>

## Chaos::Softs::FPBDTriangleMeshCollisions::GetNumContourMinimizationPostSteps

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDTriangleMeshCollisions.h, строка 384 · function

```
int32 Chaos::Softs::FPBDTriangleMeshCollisions::GetNumContourMinimizationPostSteps() const
```

AST · строки 384–387

```
386 Возвращает NumContourMinimizationPostSteps
```

<a id="sym-1409617"></a>

## Chaos::Softs::FPBDTriangleMeshCollisions::GetCollidableSubMeshDirty

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDTriangleMeshCollisions.h, строка 389 · function

```
bool Chaos::Softs::FPBDTriangleMeshCollisions::GetCollidableSubMeshDirty() const
```

AST · строки 389–389

```
389 Возвращает bCollidableSubMeshDirty
```

<a id="sym-1409618"></a>

## Chaos::Softs::FPBDTriangleMeshCollisions::GetCollidableSubMesh

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDTriangleMeshCollisions.h, строка 391 · function

```
const FTriangleSubMesh & Chaos::Softs::FPBDTriangleMeshCollisions::GetCollidableSubMesh() const
```

Границы Ctags · строки 391–391

```
391 Возвращает CollidableSubMesh
```

<a id="sym-1409619"></a>

## Chaos::Softs::FPBDTriangleMeshCollisions::GetSpatialHash

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDTriangleMeshCollisions.h, строка 393 · function

```
const FTriangleMesh::TSpatialHashType<FSolverReal> & Chaos::Softs::FPBDTriangleMeshCollisions::GetSpatialHash() const
```

Границы Ctags · строки 393–393

```
393 Возвращает DynamicSubMeshSpatialHash
```

<a id="sym-1409620"></a>

## Chaos::Softs::FPBDTriangleMeshCollisions::GetDynamicSpatialHash

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDTriangleMeshCollisions.h, строка 394 · function

```
const FTriangleMesh::TSpatialHashType<FSolverReal> & Chaos::Softs::FPBDTriangleMeshCollisions::GetDynamicSpatialHash() const
```

Границы Ctags · строки 394–394

```
394 Возвращает DynamicSubMeshSpatialHash
```

<a id="sym-1409621"></a>

## Chaos::Softs::FPBDTriangleMeshCollisions::GetKinematicColliderSpatialHash

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDTriangleMeshCollisions.h, строка 395 · function

```
const FTriangleMesh::TSpatialHashType<FSolverReal> & Chaos::Softs::FPBDTriangleMeshCollisions::GetKinematicColliderSpatialHash() const
```

Границы Ctags · строки 395–395

```
395 Возвращает KinematicSubMeshSpatialHash
```

<a id="sym-1409622"></a>

## Chaos::Softs::FPBDTriangleMeshCollisions::GetContourMinimizationIntersections

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDTriangleMeshCollisions.h, строка 396 · function

```
const TArray<FContourMinimizationIntersection> & Chaos::Softs::FPBDTriangleMeshCollisions::GetContourMinimizationIntersections() const
```

Границы Ctags · строки 396–396

```
396 Возвращает ContourMinimizationIntersections
```

<a id="sym-1409623"></a>

## Chaos::Softs::FPBDTriangleMeshCollisions::GetVertexGIAColors

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDTriangleMeshCollisions.h, строка 397 · function

```
const TConstArrayView<FGIAColor> Chaos::Softs::FPBDTriangleMeshCollisions::GetVertexGIAColors() const
```

AST · строки 397–397

```
397 Возвращает bGlobalIntersectionAnalysis && VertexGIAColors.Num() == NumParticles ? TConstArrayView<FGIAColor>(VertexGIAColors.GetData() - Offset, NumParticles + Offset) : TConstArrayView<FGIAColor>()
```

<a id="sym-1409624"></a>

## Chaos::Softs::FPBDTriangleMeshCollisions::GetTriangleGIAColors

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDTriangleMeshCollisions.h, строка 398 · function

```
const TArray<FGIAColor> & Chaos::Softs::FPBDTriangleMeshCollisions::GetTriangleGIAColors() const
```

Границы Ctags · строки 398–398

```
398 Возвращает TriangleGIAColors
```

<a id="sym-1409625"></a>

## Chaos::Softs::FPBDTriangleMeshCollisions::GetIntersectionContourPoints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDTriangleMeshCollisions.h, строка 399 · function

```
const TArray<TArray<FBarycentricPoint>> & Chaos::Softs::FPBDTriangleMeshCollisions::GetIntersectionContourPoints() const
```

Границы Ctags · строки 399–399

```
399 Возвращает IntersectionContourPoints
```

<a id="sym-1409626"></a>

## Chaos::Softs::FPBDTriangleMeshCollisions::GetIntersectionContourTypes

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDTriangleMeshCollisions.h, строка 400 · function

```
const TArray<FContourType> & Chaos::Softs::FPBDTriangleMeshCollisions::GetIntersectionContourTypes() const
```

Границы Ctags · строки 400–400

```
400 Возвращает IntersectionContourTypes
```

<a id="sym-1409627"></a>

## Chaos::Softs::FPBDTriangleMeshCollisions::GetPostStepContourMinimizationIntersections

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDTriangleMeshCollisions.h, строка 404 · function

```
const TArray<FContourMinimizationIntersection> & Chaos::Softs::FPBDTriangleMeshCollisions::GetPostStepContourMinimizationIntersections() const
```

Границы Ctags · строки 404–404

```
404 Возвращает PostStepContourMinimizationIntersections
```

<a id="sym-1409628"></a>

## Chaos::Softs::FPBDTriangleMeshCollisions::GetPostStepIntersectionContourPoints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDTriangleMeshCollisions.h, строка 405 · function

```
const TArray<TArray<FBarycentricPoint>> & Chaos::Softs::FPBDTriangleMeshCollisions::GetPostStepIntersectionContourPoints() const
```

Границы Ctags · строки 405–405

```
405 Возвращает PostStepIntersectionContourPoints
```

<a id="sym-1409629"></a>

## Chaos::Softs::FPBDTriangleMeshCollisions::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDTriangleMeshCollisions.h, строка 408 · prototype

```
Chaos::Softs::FPBDTriangleMeshCollisions::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME(UseSelfIntersections,bool)
```

[Одноимённые определения макроса](macros.md#macro-1908)

<a id="sym-1409630"></a>

## Chaos::Softs::FPBDTriangleMeshCollisions::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDTriangleMeshCollisions.h, строка 445 · prototype

```
Chaos::Softs::FPBDTriangleMeshCollisions::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME(UseSelfCollisions,bool)
```

[Одноимённые определения макроса](macros.md#macro-1908)

<a id="sym-1409631"></a>

## Chaos::Softs::FPBDTriangleMeshCollisions::UE_CHAOS_DECLARE_INDEXED_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDTriangleMeshCollisions.h, строка 446 · prototype

```
Chaos::Softs::FPBDTriangleMeshCollisions::UE_CHAOS_DECLARE_INDEXED_PROPERTYCOLLECTION_NAME(UseSelfIntersections,bool)
```

[Одноимённые определения макроса](macros.md#macro-1907)

<a id="sym-1409632"></a>

## Chaos::Softs::FPBDTriangleMeshCollisions::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDTriangleMeshCollisions.h, строка 447 · prototype

```
Chaos::Softs::FPBDTriangleMeshCollisions::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME(UseGlobalIntersectionAnalysis,bool)
```

[Одноимённые определения макроса](macros.md#macro-1909)

<a id="sym-1409633"></a>

## Chaos::Softs::FPBDTriangleMeshCollisions::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDTriangleMeshCollisions.h, строка 448 · prototype

```
Chaos::Softs::FPBDTriangleMeshCollisions::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME(UseContourMinimization,bool)
```

[Одноимённые определения макроса](macros.md#macro-1909)

<a id="sym-1409634"></a>

## Chaos::Softs::FPBDTriangleMeshCollisions::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDTriangleMeshCollisions.h, строка 449 · prototype

```
Chaos::Softs::FPBDTriangleMeshCollisions::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME(NumContourMinimizationPostSteps,int32)
```

[Одноимённые определения макроса](macros.md#macro-1909)

<a id="sym-1409635"></a>

## Chaos::Softs::FPBDTriangleMeshCollisions::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDTriangleMeshCollisions.h, строка 450 · prototype

```
Chaos::Softs::FPBDTriangleMeshCollisions::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME(UseGlobalPostStepContours,bool)
```

[Одноимённые определения макроса](macros.md#macro-1909)

<a id="sym-1409636"></a>

## Chaos::Softs::FPBDTriangleMeshCollisions::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDTriangleMeshCollisions.h, строка 451 · prototype

```
Chaos::Softs::FPBDTriangleMeshCollisions::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME(SelfCollideAgainstKinematicCollidersOnly,bool)
```

[Одноимённые определения макроса](macros.md#macro-1909)

<a id="sym-1409637"></a>

## Chaos::Softs::FPBDTriangleMeshCollisions::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDTriangleMeshCollisions.h, строка 452 · prototype

```
Chaos::Softs::FPBDTriangleMeshCollisions::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME(SelfCollideAgainstAllKinematicVertices,bool)
```

[Одноимённые определения макроса](macros.md#macro-1909)

<a id="sym-1409638"></a>

## Chaos::Softs::FPBDTriangleMeshCollisions::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDTriangleMeshCollisions.h, строка 453 · prototype

```
Chaos::Softs::FPBDTriangleMeshCollisions::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME(SelfCollisionDisabledFaces,bool)
```

[Одноимённые определения макроса](macros.md#macro-1909)

<a id="sym-1409639"></a>

## Chaos::Softs::FPBDTriangleMeshCollisions::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDTriangleMeshCollisions.h, строка 454 · prototype

```
Chaos::Softs::FPBDTriangleMeshCollisions::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME(SelfCollisionEnabledKinematicFaces,bool)
```

[Одноимённые определения макроса](macros.md#macro-1909)

<a id="sym-1409640"></a>

## Chaos::Softs::FPBDTriangleMeshIntersections::IsEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDTriangleMeshIntersections.h, строка 15 · function

```
bool Chaos::Softs::FPBDTriangleMeshIntersections::IsEnabled(const FCollectionPropertyConstFacade & PropertyCollection)
```

Возвращает результат FPBDTriangleMeshCollisions::IsEnabled с аргументами PropertyCollection. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает FPBDTriangleMeshCollisions::IsEnabled(PropertyCollection)
```

<a id="sym-1409641"></a>

## Chaos::Softs::FPBDTriangleMeshIntersections::FPBDTriangleMeshIntersections

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDTriangleMeshIntersections.h, строка 20 · function

```
Chaos::Softs::FPBDTriangleMeshIntersections::FPBDTriangleMeshIntersections(const int32 InOffset,const int32 InNumParticles,const FTriangleMesh & InTriangleMesh)
```

AST · строки 20–28

```
25 Инициализирует — :TriangleMesh(InTriangleMesh) , Offset(InOffset) , NumParticles(InNumParticles)
28 Пустое тело функции.
```

<a id="sym-1409642"></a>

## Chaos::Softs::FPBDTriangleMeshIntersections::~FPBDTriangleMeshIntersections

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDTriangleMeshIntersections.h, строка 30 · prototype

```
Chaos::Softs::FPBDTriangleMeshIntersections::~FPBDTriangleMeshIntersections()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1409643"></a>

## Chaos::Softs::FPBDTriangleMeshIntersections::Apply

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDTriangleMeshIntersections.h, строка 33 · prototype

```
void Chaos::Softs::FPBDTriangleMeshIntersections::Apply(SolverParticlesOrRange & Particles,const TArray<FPBDTriangleMeshCollisions::FContourMinimizationIntersection> & Intersections,const FSolverReal Dt) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398176)

<a id="sym-1409644"></a>

## Chaos::Softs::FPBDUnilateralTetConstraints::FPBDUnilateralTetConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDUnilateralTetConstraints.h, строка 23 · prototype

```
Chaos::Softs::FPBDUnilateralTetConstraints::FPBDUnilateralTetConstraints(const FSolverParticlesRange & Particles,TArray<TVector<int32,4>> && InConstraints,TArray<FSolverReal> && InVolumes,FSolverReal InStiffness,int32 InMaxNumIters)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398177)

<a id="sym-1409645"></a>

## Chaos::Softs::FPBDUnilateralTetConstraints::~FPBDUnilateralTetConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDUnilateralTetConstraints.h, строка 30 · prototype

```
Chaos::Softs::FPBDUnilateralTetConstraints::~FPBDUnilateralTetConstraints()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1409646"></a>

## Chaos::Softs::FPBDUnilateralTetConstraints::ApplyProperties

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDUnilateralTetConstraints.h, строка 32 · function

```
void Chaos::Softs::FPBDUnilateralTetConstraints::ApplyProperties(const FSolverReal,const int32)
```

AST · строки 32–34

```
33 Пустое тело функции.
```

<a id="sym-1409647"></a>

## Chaos::Softs::FPBDUnilateralTetConstraints::Apply

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDUnilateralTetConstraints.h, строка 36 · prototype

```
void Chaos::Softs::FPBDUnilateralTetConstraints::Apply(FSolverParticlesRange & Particles,const FSolverReal Dt) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398180)

<a id="sym-1409648"></a>

## Chaos::Softs::FPBDUnilateralTetConstraints::GetConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDUnilateralTetConstraints.h, строка 38 · function

```
const TArray<TVector<int32,4>> & Chaos::Softs::FPBDUnilateralTetConstraints::GetConstraints() const
```

Границы Ctags · строки 38–38

```
38 Возвращает Constraints
```

<a id="sym-1409649"></a>

## Chaos::Softs::FPBDUnilateralTetConstraints::GetConstraintIsActive

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDUnilateralTetConstraints.h, строка 41 · function

```
const TArray<bool> & Chaos::Softs::FPBDUnilateralTetConstraints::GetConstraintIsActive() const
```

Границы Ctags · строки 41–41

```
41 Возвращает ConstraintIsActive
```

<a id="sym-1409650"></a>

## Chaos::Softs::FPBDUnilateralTetConstraints::TrimKinematicConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDUnilateralTetConstraints.h, строка 46 · prototype

```
void Chaos::Softs::FPBDUnilateralTetConstraints::TrimKinematicConstraints(const FSolverParticlesRange & Particles)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398178)

<a id="sym-1409651"></a>

## Chaos::Softs::FPBDUnilateralTetConstraints::InitColor

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDUnilateralTetConstraints.h, строка 47 · prototype

```
void Chaos::Softs::FPBDUnilateralTetConstraints::InitColor(const FSolverParticlesRange & Particles)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398179)

<a id="sym-1409652"></a>

## Chaos::Softs::FPBDUnilateralTetConstraints::ApplyVolumeConstraint

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDUnilateralTetConstraints.h, строка 49 · prototype

```
void Chaos::Softs::FPBDUnilateralTetConstraints::ApplyVolumeConstraint(FSolverParticlesRange & Particles,const FSolverReal Dt) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398181)

<a id="sym-1409653"></a>

## Chaos::Softs::FPBDUnilateralTetConstraints::ApplyVolumeConstraint_ISPC

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDUnilateralTetConstraints.h, строка 51 · function

```
void Chaos::Softs::FPBDUnilateralTetConstraints::ApplyVolumeConstraint_ISPC(FSolverParticlesRange & Particles,const FSolverReal Dt) const
```

AST · строки 51–51

```
51 Пустое тело функции.
```

<a id="sym-1409654"></a>

## Chaos::Softs::FPBDVertexFaceRepulsionConstraints::IsEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDUnilateralTetConstraints.h, строка 73 · function

```
bool Chaos::Softs::FPBDVertexFaceRepulsionConstraints::IsEnabled(const FCollectionPropertyConstFacade & PropertyCollection)
```

Возвращает результат IsVertexFaceRepulsionStiffnessEnabled с аргументами PropertyCollection, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–76

```
75 Возвращает IsVertexFaceRepulsionStiffnessEnabled(PropertyCollection, false)
```

<a id="sym-1409655"></a>

## Chaos::Softs::FPBDVertexFaceRepulsionConstraints::FPBDVertexFaceRepulsionConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDUnilateralTetConstraints.h, строка 78 · prototype

```
Chaos::Softs::FPBDVertexFaceRepulsionConstraints::FPBDVertexFaceRepulsionConstraints(const FSolverParticlesRange & Particles,const FCollectionPropertyConstFacade & PropertyCollection,const FEmbeddedSpringConstraintFacade & SpringConstraintFacade)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398182)

<a id="sym-1409656"></a>

## Chaos::Softs::FPBDVertexFaceRepulsionConstraints::SetProperties

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDUnilateralTetConstraints.h, строка 83 · prototype

```
void Chaos::Softs::FPBDVertexFaceRepulsionConstraints::SetProperties(const FCollectionPropertyConstFacade & PropertyCollection)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398183)

<a id="sym-1409657"></a>

## Chaos::Softs::FPBDVertexFaceRepulsionConstraints::ExtractConstraintIndices

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDUnilateralTetConstraints.h, строка 86 · prototype

```
TArray<TVector<int32,4>> Chaos::Softs::FPBDVertexFaceRepulsionConstraints::ExtractConstraintIndices(const FEmbeddedSpringConstraintFacade & SpringConstraintFacade)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398184)

<a id="sym-1409658"></a>

## Chaos::Softs::FPBDVertexFaceRepulsionConstraints::ExtractVolumes

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDUnilateralTetConstraints.h, строка 87 · prototype

```
TArray<FSolverReal> Chaos::Softs::FPBDVertexFaceRepulsionConstraints::ExtractVolumes(const FSolverParticlesRange & Particles,const FEmbeddedSpringConstraintFacade & SpringConstraintFacade)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398185)

<a id="sym-1409659"></a>

## Chaos::Softs::FPBDVertexFaceRepulsionConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDUnilateralTetConstraints.h, строка 89 · prototype

```
Chaos::Softs::FPBDVertexFaceRepulsionConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME(VertexFaceRepulsionStiffness,float)
```

[Одноимённые определения макроса](macros.md#macro-1909)

<a id="sym-1409660"></a>

## Chaos::Softs::FPBDVertexFaceRepulsionConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDUnilateralTetConstraints.h, строка 90 · prototype

```
Chaos::Softs::FPBDVertexFaceRepulsionConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME(VertexFaceMaxRepulsionIters,int32)
```

[Одноимённые определения макроса](macros.md#macro-1909)

<a id="sym-1409661"></a>

## Chaos::Softs::FPBDVolumeConstraint::FPBDVolumeConstraint

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDVolumeConstraint.h, строка 16 · function

```
Chaos::Softs::FPBDVolumeConstraint::FPBDVolumeConstraint(const FSolverParticles & InParticles,TArray<TVec3<int32>> && InConstraints,const FSolverReal InStiffness=(FSolverReal)1.)
```

AST · строки 16–17

```
17 Инициализирует — : Base(InParticles, MoveTemp(InConstraints), InStiffness)
17 Пустое тело функции.
```

<a id="sym-1409662"></a>

## Chaos::Softs::FPBDVolumeConstraint::~FPBDVolumeConstraint

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDVolumeConstraint.h, строка 18 · prototype

```
Chaos::Softs::FPBDVolumeConstraint::~FPBDVolumeConstraint()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1409663"></a>

## Chaos::Softs::FPBDVolumeConstraint::Apply

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDVolumeConstraint.h, строка 20 · function

```
void Chaos::Softs::FPBDVolumeConstraint::Apply(FSolverParticles & InParticles,const FSolverReal dt) const
```

AST · строки 20–29

```
22 Объявляет — const TArray<FSolverReal> W = Base::GetWeights(InParticles, (FSolverReal)1.);
23 Объявляет — const TArray<FSolverVec3> Grads = Base::GetGradients(InParticles);
24 Объявляет — const FSolverReal S = Base::GetScalingFactor(InParticles, Grads, W);
25 Цикл — for (uint32 i = 0; i < InParticles.Size(); ++i)
27   Обновляет InParticles.P(i) операцией -= с S * W[i] * Grads[i]
```

<a id="sym-1409664"></a>

## Chaos::Softs::FPBDVolumeConstraintBase::FPBDVolumeConstraintBase

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDVolumeConstraintBase.h, строка 17 · function

```
Chaos::Softs::FPBDVolumeConstraintBase::FPBDVolumeConstraintBase(const FSolverParticles & InParticles,TArray<TVec3<int32>> && InConstraints,const FSolverReal InStiffness=(FSolverReal)1.)
```

AST · строки 17–35

```
18 Инициализирует — : Constraints(InConstraints), Stiffness(InStiffness)
20 Объявляет — FSolverVec3 Com = FSolverVec3(0.);
21 Цикл — for (uint32 i = 0; i < InParticles.Size(); ++i)
23   Обновляет Com операцией += с InParticles.GetX(i)
25 Обновляет Com операцией /= с (FSolverReal)InParticles.Size()
26 Записывает в RefVolume значение (FSolverReal)0.
27 Перебор — for (const TVec3<int32>& Constraint : Constraints)
29   Объявляет — const FSolverVec3& P1 = InParticles.GetX(Constraint[0]);
30   Объявляет — const FSolverVec3& P2 = InParticles.GetX(Constraint[1]);
31   Объявляет — const FSolverVec3& P3 = InParticles.GetX(Constraint[2]);
32   Обновляет RefVolume операцией += с GetVolume(P1, P2, P3, Com)
34 Обновляет RefVolume операцией /= с (FSolverReal)9.
```

<a id="sym-1409665"></a>

## Chaos::Softs::FPBDVolumeConstraintBase::~FPBDVolumeConstraintBase

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDVolumeConstraintBase.h, строка 36 · prototype

```
Chaos::Softs::FPBDVolumeConstraintBase::~FPBDVolumeConstraintBase()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1409666"></a>

## Chaos::Softs::FPBDVolumeConstraintBase::GetWeights

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDVolumeConstraintBase.h, строка 38 · function

```
TArray<FSolverReal> Chaos::Softs::FPBDVolumeConstraintBase::GetWeights(const FSolverParticles & InParticles,const FSolverReal Alpha) const
```

AST · строки 38–55

```
40 Объявляет — TArray<FSolverReal> W;
41 Вызывает W.SetNum(InParticles.Size())
42 Объявляет — const FSolverReal OneMinusAlpha = (FSolverReal)1. - Alpha;
43 Объявляет — const FSolverReal Wg = (FSolverReal)1. / (FSolverReal)InParticles.Size();
44 Объявляет — FSolverReal WlDenom = (FSolverReal)0.;
45 Цикл — for (uint32 i = 0; i < InParticles.Size(); ++i)
47   Обновляет WlDenom операцией += с (InParticles.P(i) - InParticles.GetX(i)).Size()
49 Цикл — for (uint32 i = 0; i < InParticles.Size(); ++i)
51   Объявляет — const FSolverReal Wl = (InParticles.P(i) - InParticles.GetX(i)).Size() / WlDenom;
52   Записывает в W[i] значение OneMinusAlpha * Wl + Alpha * Wg
54 Возвращает W
```

<a id="sym-1409667"></a>

## Chaos::Softs::FPBDVolumeConstraintBase::GetGradients

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDVolumeConstraintBase.h, строка 57 · function

```
TArray<FSolverVec3> Chaos::Softs::FPBDVolumeConstraintBase::GetGradients(const FSolverParticles & InParticles) const
```

AST · строки 57–91

```
59 Объявляет — FSolverVec3 Com = FSolverVec3(0.);
60 Цикл — for (uint32 i = 0; i < InParticles.Size(); ++i)
62   Обновляет Com операцией += с InParticles.P(i)
64 Обновляет Com операцией /= с (FSolverReal)InParticles.Size()
65 Объявляет — TArray<FSolverVec3> Grads;
66 Вызывает Grads.SetNum(InParticles.Size())
67 Перебор — for (FSolverVec3& Elem : Grads)
69   Записывает в Elem значение FSolverVec3(0.)
71 Цикл — for (int32 i = 0; i < Constraints.Num(); ++i)
73   Объявляет — const TVec3<int32>& Constraint = Constraints[i];
74   Объявляет — const int32 i1 = Constraint[0];
75   Объявляет — const int32 i2 = Constraint[1];
76   Объявляет — const int32 i3 = Constraint[2];
77   Объявляет — const FSolverVec3& P1 = InParticles.P(i1);
78   Объявляет — const FSolverVec3& P2 = InParticles.P(i2);
79   Объявляет — const FSolverVec3& P3 = InParticles.P(i3);
80   Объявляет — const FSolverReal Area = GetArea(P1, P2, P3);
81   Объявляет — const FSolverVec3 Normal = GetNormal(P1, P2, P3, Com);
82   Обновляет Grads[i1] операцией += с Area * Normal
83   Обновляет Grads[i2] операцией += с Area * Normal
84   Обновляет Grads[i3] операцией += с Area * Normal
86 Перебор — for (FSolverVec3& Elem : Grads)
88   Обновляет Elem операцией *= с (FSolverReal)1. / (FSolverReal)3.
90 Возвращает Grads
```

<a id="sym-1409668"></a>

## Chaos::Softs::FPBDVolumeConstraintBase::GetScalingFactor

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDVolumeConstraintBase.h, строка 93 · function

```
FSolverReal Chaos::Softs::FPBDVolumeConstraintBase::GetScalingFactor(const FSolverParticles & InParticles,const TArray<FSolverVec3> & Grads,const TArray<FSolverReal> & W) const
```

AST · строки 93–117

```
95 Объявляет — FSolverVec3 Com = FSolverVec3(0.);
96 Цикл — for (uint32 i = 0; i < InParticles.Size(); ++i)
98   Обновляет Com операцией += с InParticles.P(i)
100 Обновляет Com операцией /= с (FSolverReal)InParticles.Size()
101 Объявляет — FSolverReal Volume = (FSolverReal)0.;
102 Перебор — for (const TVec3<int32>& Constraint : Constraints)
104   Объявляет — const FSolverVec3& P1 = InParticles.P(Constraint[0]);
105   Объявляет — const FSolverVec3& P2 = InParticles.P(Constraint[1]);
106   Объявляет — const FSolverVec3& P3 = InParticles.P(Constraint[2]);
107   Обновляет Volume операцией += с GetVolume(P1, P2, P3, Com)
109 Обновляет Volume операцией /= с (FSolverReal)9.
110 Объявляет — FSolverReal Denom = (FSolverReal)0;
111 Цикл — for (uint32 i = 0; i < InParticles.Size(); ++i)
113   Обновляет Denom операцией += с W[i] * Grads[i].SizeSquared()
115 Объявляет — const FSolverReal S = (Volume - RefVolume) / Denom;
116 Возвращает Stiffness * S
```

<a id="sym-1409669"></a>

## Chaos::Softs::FPBDVolumeConstraintBase::SetStiffness

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDVolumeConstraintBase.h, строка 119 · function

```
void Chaos::Softs::FPBDVolumeConstraintBase::SetStiffness(FSolverReal InStiffness)
```

AST · строки 119–119

```
119 Записывает в Stiffness значение FMath::Clamp(InStiffness, (FSolverReal)0., (FSolverReal)1.)
```

<a id="sym-1409670"></a>

## Chaos::Softs::FPBDVolumeConstraintBase::GetNormal

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDVolumeConstraintBase.h, строка 126 · function

```
FSolverVec3 Chaos::Softs::FPBDVolumeConstraintBase::GetNormal(const FSolverVec3 P1,const FSolverVec3 & P2,const FSolverVec3 & P3,const FSolverVec3 & Com) const
```

AST · строки 126–134

```
128 Объявляет — const FSolverVec3 Normal = FSolverVec3::CrossProduct(P2 - P1, P3 - P1).GetSafeNormal();
129 Если (FSolverVec3::DotProduct((P1 + P2 + P3) / (FSolverReal)3. - Com, Normal) < (FSolverReal)0.)
131   Возвращает -Normal
133 Возвращает Normal
```

<a id="sym-1409671"></a>

## Chaos::Softs::FPBDVolumeConstraintBase::GetArea

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDVolumeConstraintBase.h, строка 136 · function

```
FSolverReal Chaos::Softs::FPBDVolumeConstraintBase::GetArea(const FSolverVec3 & P1,const FSolverVec3 & P2,const FSolverVec3 & P3) const
```

AST · строки 136–141

```
138 Объявляет — const FSolverVec3 B = (P2 - P1).GetSafeNormal();
139 Объявляет — const FSolverVec3 H = FSolverVec3::DotProduct(B, P3 - P1) * B + P1;
140 Возвращает (FSolverReal)0.5 * (P2 - P1).Size() * (P3 - H).Size()
```

<a id="sym-1409672"></a>

## Chaos::Softs::FPBDVolumeConstraintBase::GetVolume

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDVolumeConstraintBase.h, строка 143 · function

```
FSolverReal Chaos::Softs::FPBDVolumeConstraintBase::GetVolume(const FSolverVec3 & P1,const FSolverVec3 & P2,const FSolverVec3 & P3,const FSolverVec3 & Com) const
```

AST · строки 143–146

```
145 Возвращает GetArea(P1, P2, P3) * FSolverVec3::DotProduct(P1 + P2 + P3, GetNormal(P1, P2, P3, Com))
```

<a id="sym-1409673"></a>

## Chaos::Softs::FPBDWeightMap::FPBDWeightMap

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDWeightMap.h, строка 25 · prototype

```
Chaos::Softs::FPBDWeightMap::FPBDWeightMap(const FSolverVec2 & InWeightedValue,const TConstArrayView<FRealSingle> & Multipliers=TConstArrayView<FRealSingle> (),int32 ParticleCount=0,int32 TableSize=16)
```

[Разбор связанной реализации](symbols-1410.md#sym-1409694)

Комментарий исходника

```
Weightmap particle constructor.
```

<a id="sym-1409674"></a>

## Chaos::Softs::FPBDWeightMap::~FPBDWeightMap

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDWeightMap.h, строка 44 · prototype

```
Chaos::Softs::FPBDWeightMap::~FPBDWeightMap()
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1409675"></a>

## Chaos::Softs::FPBDWeightMap::FPBDWeightMap

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDWeightMap.h, строка 46 · prototype

```
Chaos::Softs::FPBDWeightMap::FPBDWeightMap(const FPBDWeightMap &)
```

Явное объявление · строки 46–46

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1409676"></a>

## Chaos::Softs::FPBDWeightMap::FPBDWeightMap

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDWeightMap.h, строка 47 · prototype

```
Chaos::Softs::FPBDWeightMap::FPBDWeightMap(FPBDWeightMap &&)
```

Явное объявление · строки 47–47

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1409677"></a>

## Chaos::Softs::FPBDWeightMap::operator =

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDWeightMap.h, строка 48 · prototype

```
FPBDWeightMap & Chaos::Softs::FPBDWeightMap::operator =(const FPBDWeightMap &)
```

Явное объявление · строки 48–48

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1409678"></a>

## Chaos::Softs::FPBDWeightMap::operator =

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDWeightMap.h, строка 49 · prototype

```
FPBDWeightMap & Chaos::Softs::FPBDWeightMap::operator =(FPBDWeightMap &&)
```

Явное объявление · строки 49–49

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1409679"></a>

## Chaos::Softs::FPBDWeightMap::Num

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDWeightMap.h, строка 52 · function

```
int32 Chaos::Softs::FPBDWeightMap::Num() const
```

Возвращает результат Indices.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–52

```
52 Возвращает Indices.Num()
```

<a id="sym-1409680"></a>

## Chaos::Softs::FPBDWeightMap::HasWeightMap

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDWeightMap.h, строка 55 · function

```
bool Chaos::Softs::FPBDWeightMap::HasWeightMap() const
```

AST · строки 55–55

```
55 Возвращает Table.Num() > 1 && FMath::Abs(WeightedValue[0] - WeightedValue[1]) > UE_KINDA_SMALL_NUMBER
```

<a id="sym-1409681"></a>

## Chaos::Softs::FPBDWeightMap::SetWeightedValue

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDWeightMap.h, строка 62 · function

```
void Chaos::Softs::FPBDWeightMap::SetWeightedValue(const FSolverVec2 & InWeightedValue)
```

AST · строки 62–62

```
62 Обновляет bIsDirty операцией |= с WeightedValue != InWeightedValue
62 Записывает в WeightedValue значение InWeightedValue
```

<a id="sym-1409682"></a>

## Chaos::Softs::FPBDWeightMap::GetWeightedValue

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDWeightMap.h, строка 68 · function

```
const FSolverVec2 & Chaos::Softs::FPBDWeightMap::GetWeightedValue() const
```

Границы Ctags · строки 68–68

```
68 Возвращает WeightedValue
```

<a id="sym-1409683"></a>

## Chaos::Softs::FPBDWeightMap::ApplyValues

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDWeightMap.h, строка 71 · function

```
void Chaos::Softs::FPBDWeightMap::ApplyValues(bool * bOutUpdated=nullptr)
```

AST · строки 71–71

```
71 Вызывает ApplyValues([](FSolverReal Value)->FSolverReal { return Value; }, bOutUpdated)
```

<a id="sym-1409684"></a>

## Chaos::Softs::FPBDWeightMap::ApplyValues::__anon86bac42f0102

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDWeightMap.h, строка 71 · function

```
FSolverReal Chaos::Softs::FPBDWeightMap::ApplyValues::__anon86bac42f0102(FSolverReal Value)
```

Лямбда AST · строки 71–71

```
71 Захват лямбды — []
71 Возвращает Value
```

<a id="sym-1409685"></a>

## Chaos::Softs::FPBDWeightMap::operator []

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDWeightMap.h, строка 77 · function

```
FSolverReal Chaos::Softs::FPBDWeightMap::operator [](int32 Index) const
```

AST · строки 77–77

```
77 Возвращает Table[Indices[Index]]
```

<a id="sym-1409686"></a>

## Chaos::Softs::FPBDWeightMap::GetLow

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDWeightMap.h, строка 80 · function

```
FSolverReal Chaos::Softs::FPBDWeightMap::GetLow() const
```

Возвращает результат индексирования Table значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа Table.

AST · строки 80–80

```
80 Возвращает Table[0]
```

<a id="sym-1409687"></a>

## Chaos::Softs::FPBDWeightMap::GetHigh

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDWeightMap.h, строка 83 · function

```
FSolverReal Chaos::Softs::FPBDWeightMap::GetHigh() const
```

Возвращает результат Table.Last без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–83

```
83 Возвращает Table.Last()
```

<a id="sym-1409688"></a>

## Chaos::Softs::FPBDWeightMap::operator FSolverReal

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDWeightMap.h, строка 86 · function

```
Chaos::Softs::FPBDWeightMap::operator FSolverReal() const
```

Возвращает результат GetLow без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 86–86

```
86 Возвращает GetLow()
```

<a id="sym-1409689"></a>

## Chaos::Softs::FPBDWeightMap::GetValue

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDWeightMap.h, строка 88 · function

```
FSolverReal Chaos::Softs::FPBDWeightMap::GetValue(int32 Index) const
```

AST · строки 88–95

```
90 Если (HasWeightMap())
92   Возвращает (*this)[Index]
94 Возвращает GetLow()
```

<a id="sym-1409690"></a>

## Chaos::Softs::FPBDWeightMap::GetIndices

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDWeightMap.h, строка 98 · function

```
TConstArrayView<uint8> Chaos::Softs::FPBDWeightMap::GetIndices() const
```

AST · строки 98–98

```
98 Возвращает TConstArrayView<uint8>(Indices)
```

<a id="sym-1409691"></a>

## Chaos::Softs::FPBDWeightMap::GetTable

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDWeightMap.h, строка 101 · function

```
TConstArrayView<FSolverReal> Chaos::Softs::FPBDWeightMap::GetTable() const
```

AST · строки 101–101

```
101 Возвращает TConstArrayView<FSolverReal>(Table)
```

<a id="sym-1409692"></a>

## Chaos::Softs::FPBDWeightMap::ReorderIndices

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDWeightMap.h, строка 104 · prototype

```
void Chaos::Softs::FPBDWeightMap::ReorderIndices(const TArray<int32> & OrigToReorderedIndices)
```

[Разбор связанной реализации](symbols-1410.md#sym-1409697)

Комментарий исходника

```
Reorder Indices based on Constraint reordering.
```

<a id="sym-1409693"></a>

## Chaos::Softs::FPBDWeightMap::ApplyValues

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDWeightMap.h, строка 108 · prototype

```
void Chaos::Softs::FPBDWeightMap::ApplyValues(FunctorType && MappingFunction,bool * bOutUpdated=nullptr)
```

[Разбор связанной реализации](symbols-1410.md#sym-1409696)

<a id="sym-1409694"></a>

## Chaos::Softs::FPBDWeightMap::FPBDWeightMap

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDWeightMap.h, строка 116 · function

```
Chaos::Softs::FPBDWeightMap::FPBDWeightMap(const FSolverVec2 & InWeightedValue,const TConstArrayView<FRealSingle> & Multipliers,int32 ParticleCount,int32 TableSize)
```

AST · строки 116–146

```
121 Инициализирует — : WeightedValue(InWeightedValue)
123 Вызывает check(TableSize > 0 && TableSize < 256)
125 Если (Multipliers.Num() == ParticleCount && ParticleCount > 0)
128   Вызывает Indices.AddUninitialized(ParticleCount)
130   Объявляет — const FRealSingle TableScale = (FRealSingle)(TableSize - 1);
132   Цикл — for (int32 Index = 0; Index < ParticleCount; ++Index)
134     Записывает в Indices[Index] значение (uint8)(FMath::Clamp(Multipliers[Index], (FRealSingle)0., (FRealSingle)1.) * TableScale)
138   Вызывает Table.AddZeroed(TableSize)
140 Иначе
143   Вызывает Indices.AddZeroed(1)
144   Вызывает Table.AddZeroed(1)
```

<a id="sym-1409695"></a>

## Chaos::Softs::FPBDWeightMap::FPBDWeightMap

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDWeightMap.h, строка 149 · function

```
Chaos::Softs::FPBDWeightMap::FPBDWeightMap(const FSolverVec2 & InWeightedValue,const TConstArrayView<FRealSingle> & Multipliers,const TConstArrayView<TVector<int32,Valence>> & Constraints,int32 ParticleOffset,int32 ParticleCount,int32 TableSize,typename TEnableIf<Valence>=2&& Valence<=4>::Type *)
```

AST · строки 149–193

```
157 Инициализирует — : WeightedValue(InWeightedValue)
159 Вызывает check(TableSize > 0 && TableSize < 256)
161 Объявляет — const int32 ConstraintCount = Constraints.Num();
163 Если (Multipliers.Num() == ParticleCount && ParticleCount > 0 && ConstraintCount > 0)
166   Вызывает Indices.AddUninitialized(ConstraintCount)
168   Объявляет — const FRealSingle TableScale = (FRealSingle)(TableSize - 1);
170   Цикл — for (int32 ConstraintIndex = 0; ConstraintIndex < ConstraintCount; ++ConstraintIndex)
172     Объявляет — const TVector<int32, Valence>& Constraint = Constraints[ConstraintIndex];
174     Объявляет — FRealSingle Weight = 0.f;
175     Цикл — for (int32 Index = 0; Index < Valence; ++Index)
177       Обновляет Weight операцией += с FMath::Clamp(Multipliers[Constraint[Index] - ParticleOffset], (FRealSingle)0., (FRealSingle)1.)
179     Обновляет Weight операцией /= с (FRealSingle)Valence
181     Записывает в Indices[ConstraintIndex] значение (uint8)(Weight * TableScale)
185   Вызывает Table.AddZeroed(TableSize)
187 Иначе
190   Вызывает Indices.AddZeroed(1)
191   Вызывает Table.AddZeroed(1)
```

<a id="sym-1409696"></a>

## Chaos::Softs::FPBDWeightMap::ApplyValues

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDWeightMap.h, строка 196 · function

```
void Chaos::Softs::FPBDWeightMap::ApplyValues(FunctorType && MappingFunction,bool * bOutUpdated)
```

AST · строки 196–217

```
198 Вызывает SCOPE_CYCLE_COUNTER(STAT_PBD_WeightMapApplyValues)
199 Если (bOutUpdated)
201   Записывает в *bOutUpdated значение true
203 Если (bIsDirty)
205   Объявляет — const FSolverReal Offset = WeightedValue[0];
206   Объявляет — const FSolverReal Range = WeightedValue[1] - WeightedValue[0];
207   Объявляет — const int32 TableSize = Table.Num();
208   Объявляет — const FSolverReal WeightIncrement = (TableSize > 1) ? (FSolverReal)1. / (FSolverReal)(TableSize - 1) : (FSolverReal)1.;
209   Цикл — for (int32 Index = 0; Index < TableSize; ++Index)
211     Объявляет — const FSolverReal Weight = (FSolverReal)Index * WeightIncrement;
212     Записывает в Table[Index] значение MappingFunction(Offset + Weight * Range)
215   Записывает в bIsDirty значение false
```

<a id="sym-1409697"></a>

## Chaos::Softs::FPBDWeightMap::ReorderIndices

Source/Runtime/Experimental/Chaos/Public/Chaos/PBDWeightMap.h, строка 219 · function

```
void Chaos::Softs::FPBDWeightMap::ReorderIndices(const TArray<int32> & OrigToReorderedConstraintIndices)
```

AST · строки 219–236

```
221 Если (Indices.Num() == OrigToReorderedConstraintIndices.Num())
223   Объявляет — TArray<uint8> ReorderedIndices;
224   Вызывает ReorderedIndices.SetNumUninitialized(Indices.Num())
225   Цикл — for (int32 OrigConstraintIndex = 0; OrigConstraintIndex < OrigToReorderedConstraintIndices.Num(); ++OrigConstraintIndex)
227     Объявляет — const int32 ReorderedConstraintIndex = OrigToReorderedConstraintIndices[OrigConstraintIndex];
228     Записывает в ReorderedIndices[ReorderedConstraintIndex] значение Indices[OrigConstraintIndex]
230   Записывает в Indices значение MoveTemp(ReorderedIndices)
232 Иначе
234   Вызывает check(Indices.Num() == 1)
```

<a id="sym-1409698"></a>

## ParallelFor

Source/Runtime/Experimental/Chaos/Public/Chaos/ParallelFor.h, строка 12 · function

```
void ParallelFor(const int32 Size,std::function<void (int32)> PerParticleFunction)
```

AST · строки 12–18

```
14 Цикл — for (int32 i = 0; i < Size; ++i)
16   Вызывает PerParticleFunction(i)
```

<a id="sym-1409699"></a>

## Chaos::FParticleSpatialAccessorXR::Position

Source/Runtime/Experimental/Chaos/Public/Chaos/Particle/ParticleUtilities.h, строка 23 · function

```
FVec3 & Chaos::FParticleSpatialAccessorXR::Position(T_PARTICLEHANDLE Particle)
```

Возвращает результат Particle->GetX без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 23–23

```
23 Возвращает Particle->GetX()
```

<a id="sym-1409700"></a>

## Chaos::FParticleSpatialAccessorXR::GetPosition

Source/Runtime/Experimental/Chaos/Public/Chaos/Particle/ParticleUtilities.h, строка 25 · function

```
const FVec3 & Chaos::FParticleSpatialAccessorXR::GetPosition(T_PARTICLEHANDLE Particle)
```

Возвращает результат Particle->GetX без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 25–25

```
25 Возвращает Particle->GetX()
```

<a id="sym-1409701"></a>

## Chaos::FParticleSpatialAccessorXR::Rotation

Source/Runtime/Experimental/Chaos/Public/Chaos/Particle/ParticleUtilities.h, строка 28 · function

```
FRotation3 Chaos::FParticleSpatialAccessorXR::Rotation(T_PARTICLEHANDLE Particle)
```

Возвращает результат Particle->GetR без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–28

```
28 Возвращает Particle->GetR()
```

<a id="sym-1409702"></a>

## Chaos::FParticleSpatialAccessorXR::GetRotation

Source/Runtime/Experimental/Chaos/Public/Chaos/Particle/ParticleUtilities.h, строка 30 · function

```
const FRotation3 Chaos::FParticleSpatialAccessorXR::GetRotation(T_PARTICLEHANDLE Particle)
```

Возвращает результат Particle->GetR без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–30

```
30 Возвращает Particle->GetR()
```

<a id="sym-1409703"></a>

## Chaos::FParticleSpatialAccessorXR::Position

Source/Runtime/Experimental/Chaos/Public/Chaos/Particle/ParticleUtilities.h, строка 32 · function

```
const FVec3 & Chaos::FParticleSpatialAccessorXR::Position(TPBDRigidParticles<FReal,3> & Particles,const int32 Index)
```

Возвращает результат Particles.GetX с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 32–32

```
32 Возвращает Particles.GetX(Index)
```

<a id="sym-1409704"></a>

## Chaos::FParticleSpatialAccessorXR::Rotation

Source/Runtime/Experimental/Chaos/Public/Chaos/Particle/ParticleUtilities.h, строка 33 · function

```
const FRotation3 Chaos::FParticleSpatialAccessorXR::Rotation(TPBDRigidParticles<FReal,3> & Particles,const int32 Index)
```

Возвращает результат Particles.GetR с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–33

```
33 Возвращает Particles.GetR(Index)
```

<a id="sym-1409705"></a>

## Chaos::FParticleSpatialAccessorPQ::Position

Source/Runtime/Experimental/Chaos/Public/Chaos/Particle/ParticleUtilities.h, строка 40 · function

```
FVec3 & Chaos::FParticleSpatialAccessorPQ::Position(T_PARTICLEHANDLE Particle)
```

Возвращает результат Particle->P без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 40–40

```
40 Возвращает Particle->P()
```

<a id="sym-1409706"></a>

## Chaos::FParticleSpatialAccessorPQ::GetPosition

Source/Runtime/Experimental/Chaos/Public/Chaos/Particle/ParticleUtilities.h, строка 42 · function

```
const FVec3 & Chaos::FParticleSpatialAccessorPQ::GetPosition(T_PARTICLEHANDLE Particle)
```

Возвращает результат Particle->GetP без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 42–42

```
42 Возвращает Particle->GetP()
```

<a id="sym-1409707"></a>

## Chaos::FParticleSpatialAccessorPQ::Rotation

Source/Runtime/Experimental/Chaos/Public/Chaos/Particle/ParticleUtilities.h, строка 44 · function

```
FRotation3 & Chaos::FParticleSpatialAccessorPQ::Rotation(T_PARTICLEHANDLE Particle)
```

Возвращает результат Particle->GetQ без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 44–44

```
44 Возвращает Particle->GetQ()
```

<a id="sym-1409708"></a>

## Chaos::FParticleSpatialAccessorPQ::GetRotation

Source/Runtime/Experimental/Chaos/Public/Chaos/Particle/ParticleUtilities.h, строка 46 · function

```
const FRotation3 Chaos::FParticleSpatialAccessorPQ::GetRotation(T_PARTICLEHANDLE Particle)
```

Возвращает результат Particle->GetQ без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–46

```
46 Возвращает Particle->GetQ()
```

<a id="sym-1409709"></a>

## Chaos::FParticleSpatialAccessorPQ::Position

Source/Runtime/Experimental/Chaos/Public/Chaos/Particle/ParticleUtilities.h, строка 48 · function

```
const FVec3 & Chaos::FParticleSpatialAccessorPQ::Position(TPBDRigidParticles<FReal,3> & Particles,const int32 Index)
```

Возвращает результат Particles.GetP с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 48–48

```
48 Возвращает Particles.GetP(Index)
```

<a id="sym-1409710"></a>

## Chaos::FParticleSpatialAccessorPQ::Rotation

Source/Runtime/Experimental/Chaos/Public/Chaos/Particle/ParticleUtilities.h, строка 49 · function

```
FRotation3 Chaos::FParticleSpatialAccessorPQ::Rotation(TPBDRigidParticles<FReal,3> & Particles,const int32 Index)
```

Возвращает результат Particles.GetQ с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–49

```
49 Возвращает Particles.GetQ(Index)
```

<a id="sym-1409711"></a>

## Chaos::FParticleUtilities_ActorSpace::GetActorWorldTransform

Source/Runtime/Experimental/Chaos/Public/Chaos/Particle/ParticleUtilities.h, строка 61 · function

```
FRigidTransform3 Chaos::FParticleUtilities_ActorSpace::GetActorWorldTransform(T_PARTICLEHANDLE Particle)
```

AST · строки 61–64

```
63 Возвращает FRigidTransform3(TSpatialAccessor::GetPosition(Particle), TSpatialAccessor::GetRotation(Particle))
```

<a id="sym-1409712"></a>

## Chaos::FParticleUtilities_ActorSpace::SetActorWorldTransform

Source/Runtime/Experimental/Chaos/Public/Chaos/Particle/ParticleUtilities.h, строка 67 · function

```
void Chaos::FParticleUtilities_ActorSpace::SetActorWorldTransform(T_PARTICLEHANDLE Particle,const FRigidTransform3 & ActorWorldT)
```

AST · строки 67–71

```
69 Записывает в TSpatialAccessor::Position(Particle) значение ActorWorldT.GetTranslation()
70 Записывает в TSpatialAccessor::Rotation(Particle) значение ActorWorldT.GetRotation()
```

<a id="sym-1409713"></a>

## Chaos::FParticleUtilities_ActorSpace::ActorLocalToParticleLocal

Source/Runtime/Experimental/Chaos/Public/Chaos/Particle/ParticleUtilities.h, строка 74 · function

```
const FRigidTransform3 & Chaos::FParticleUtilities_ActorSpace::ActorLocalToParticleLocal(T_PARTICLEHANDLE Particle,const FRigidTransform3 & ActorLocalT)
```

Границы Ctags · строки 74–77

```
76 Возвращает ActorLocalT
```

<a id="sym-1409714"></a>

## Chaos::FParticleUtilities_ActorSpace::ActorWorldToParticleWorld

Source/Runtime/Experimental/Chaos/Public/Chaos/Particle/ParticleUtilities.h, строка 80 · function

```
const FRigidTransform3 & Chaos::FParticleUtilities_ActorSpace::ActorWorldToParticleWorld(T_PARTICLEHANDLE Particle,const FRigidTransform3 & ActorWorldT)
```

Границы Ctags · строки 80–83

```
82 Возвращает ActorWorldT
```

<a id="sym-1409715"></a>

## Chaos::FParticleUtilities_ActorSpace::GetWorldInertia

Source/Runtime/Experimental/Chaos/Public/Chaos/Particle/ParticleUtilities.h, строка 86 · function

```
FMatrix33 Chaos::FParticleUtilities_ActorSpace::GetWorldInertia(T_PARTICLEHANDLE Particle)
```

AST · строки 86–89

```
88 Возвращает Utilities::ComputeWorldSpaceInertia(TSpatialAccessor::GetRotation(Particle) * Particle->RotationOfMass(), Particle->I())
```

<a id="sym-1409716"></a>

## Chaos::FParticleUtilities_ActorSpace::GetWorldInvInertia

Source/Runtime/Experimental/Chaos/Public/Chaos/Particle/ParticleUtilities.h, строка 92 · function

```
FMatrix33 Chaos::FParticleUtilities_ActorSpace::GetWorldInvInertia(T_PARTICLEHANDLE Particle)
```

AST · строки 92–95

```
94 Возвращает Utilities::ComputeWorldSpaceInertia(TSpatialAccessor::GetRotation(Particle) * Particle->RotationOfMass(), Particle->InvI())
```

<a id="sym-1409717"></a>

## Chaos::FParticleUtilities_ActorSpace::ParticleLocalToCoMLocal

Source/Runtime/Experimental/Chaos/Public/Chaos/Particle/ParticleUtilities.h, строка 101 · function

```
FVec3 Chaos::FParticleUtilities_ActorSpace::ParticleLocalToCoMLocal(T_PARTICLEHANDLE Particle,const FVec3 & P)
```

AST · строки 101–104

```
103 Возвращает Particle->RotationOfMass().UnrotateVector(P - Particle->CenterOfMass())
```

<a id="sym-1409718"></a>

## Chaos::FParticleUtilities_ActorSpace::ParticleLocalToCoMLocal

Source/Runtime/Experimental/Chaos/Public/Chaos/Particle/ParticleUtilities.h, строка 110 · function

```
FRotation3 Chaos::FParticleUtilities_ActorSpace::ParticleLocalToCoMLocal(T_PARTICLEHANDLE Particle,const FRotation3 & Q)
```

AST · строки 110–113

```
112 Возвращает Particle->RotationOfMass().Inverse()* Q
```

<a id="sym-1409719"></a>

## Chaos::FParticleUtilities_ActorSpace::ParticleLocalToCoMLocal

Source/Runtime/Experimental/Chaos/Public/Chaos/Particle/ParticleUtilities.h, строка 119 · function

```
FRigidTransform3 Chaos::FParticleUtilities_ActorSpace::ParticleLocalToCoMLocal(T_PARTICLEHANDLE Particle,const FRigidTransform3 & T)
```

AST · строки 119–122

```
121 Возвращает FRigidTransform3(ParticleLocalToCoMLocal(Particle, T.GetTranslation()), ParticleLocalToCoMLocal(Particle, T.GetRotation()))
```

<a id="sym-1409720"></a>

## Chaos::FParticleUtilities_ActorSpace::GetVelocityAtCoMRelativePosition

Source/Runtime/Experimental/Chaos/Public/Chaos/Particle/ParticleUtilities.h, строка 128 · function

```
FVec3 Chaos::FParticleUtilities_ActorSpace::GetVelocityAtCoMRelativePosition(T_PARTICLEHANDLE Particle,const FVec3 & RelPos)
```

AST · строки 128–131

```
130 Возвращает Particle->V() + FVec3::CrossProduct(Particle->W(), RelPos)
```

<a id="sym-1409721"></a>

## Chaos::FParticleUtilities_ActorSpace::GetPreviousVelocityAtCoMRelativePosition

Source/Runtime/Experimental/Chaos/Public/Chaos/Particle/ParticleUtilities.h, строка 134 · function

```
FVec3 Chaos::FParticleUtilities_ActorSpace::GetPreviousVelocityAtCoMRelativePosition(T_PARTICLEHANDLE Particle,const FVec3 & RelPos)
```

AST · строки 134–137

```
136 Возвращает Particle->PreV() + FVec3::CrossProduct(Particle->PreW(), RelPos)
```

<a id="sym-1409722"></a>

## Chaos::FParticleUtilities_ActorSpace::GetCoMWorldPosition

Source/Runtime/Experimental/Chaos/Public/Chaos/Particle/ParticleUtilities.h, строка 140 · function

```
FVec3 Chaos::FParticleUtilities_ActorSpace::GetCoMWorldPosition(T_PARTICLEHANDLE Particle)
```

AST · строки 140–143

```
142 Возвращает TSpatialAccessor::GetPosition(Particle) + TSpatialAccessor::GetRotation(Particle).RotateVector(Particle->CenterOfMass())
```

<a id="sym-1409723"></a>

## Chaos::FParticleUtilities_ActorSpace::GetCoMWorldPosition

Source/Runtime/Experimental/Chaos/Public/Chaos/Particle/ParticleUtilities.h, строка 145 · function

```
FVec3 Chaos::FParticleUtilities_ActorSpace::GetCoMWorldPosition(TPBDRigidParticles<FReal,3> & Particles,const int32 Index)
```

AST · строки 145–148

```
147 Возвращает TSpatialAccessor::Position(Particles, Index) + TSpatialAccessor::Rotation(Particles, Index).RotateVector(Particles.CenterOfMass(Index))
```

<a id="sym-1409724"></a>

## Chaos::FParticleUtilities_ActorSpace::GetCoMWorldRotation

Source/Runtime/Experimental/Chaos/Public/Chaos/Particle/ParticleUtilities.h, строка 151 · function

```
FRotation3 Chaos::FParticleUtilities_ActorSpace::GetCoMWorldRotation(T_PARTICLEHANDLE Particle)
```

AST · строки 151–154

```
153 Возвращает TSpatialAccessor::GetRotation(Particle) * Particle->RotationOfMass()
```

<a id="sym-1409725"></a>

## Chaos::FParticleUtilities_ActorSpace::GetCoMWorldRotation

Source/Runtime/Experimental/Chaos/Public/Chaos/Particle/ParticleUtilities.h, строка 156 · function

```
FRotation3 Chaos::FParticleUtilities_ActorSpace::GetCoMWorldRotation(TPBDRigidParticles<FReal,3> & Particles,const int32 Index)
```

AST · строки 156–159

```
158 Возвращает TSpatialAccessor::Rotation(Particles, Index) * Particles.RotationOfMass(Index)
```

<a id="sym-1409726"></a>

## Chaos::FParticleUtilities_ActorSpace::GetCoMWorldTransform

Source/Runtime/Experimental/Chaos/Public/Chaos/Particle/ParticleUtilities.h, строка 162 · function

```
FRigidTransform3 Chaos::FParticleUtilities_ActorSpace::GetCoMWorldTransform(T_PARTICLEHANDLE Particle)
```

AST · строки 162–165

```
164 Возвращает FRigidTransform3(GetCoMWorldPosition(Particle), GetCoMWorldRotation(Particle))
```

<a id="sym-1409727"></a>

## Chaos::FParticleUtilities_ActorSpace::SetCoMWorldTransform

Source/Runtime/Experimental/Chaos/Public/Chaos/Particle/ParticleUtilities.h, строка 171 · function

```
void Chaos::FParticleUtilities_ActorSpace::SetCoMWorldTransform(T_PARTICLEHANDLE Particle,const FVec3 & PCoM,const FRotation3 & QCoM)
```

AST · строки 171–178

```
173 Объявляет — const FRotation3 Q = QCoM * Particle->RotationOfMass().Inverse();
174 Объявляет — const FVec3 P = PCoM - Q.RotateVector(Particle->CenterOfMass());
176 Записывает в TSpatialAccessor::Position(Particle) значение P
177 Записывает в TSpatialAccessor::Rotation(Particle) значение Q
```

<a id="sym-1409728"></a>

## Chaos::FParticleUtilities_ActorSpace::SetCoMWorldTransform

Source/Runtime/Experimental/Chaos/Public/Chaos/Particle/ParticleUtilities.h, строка 180 · function

```
void Chaos::FParticleUtilities_ActorSpace::SetCoMWorldTransform(TPBDRigidParticles<FReal,3> & Particles,const int32 Index,const FVec3 & PCoM,const FRotation3 & QCoM)
```

AST · строки 180–187

```
182 Объявляет — const FRotation3 Q = QCoM * Particles.RotationOfMass(Index).Inverse();
183 Объявляет — const FVec3 P = PCoM - Q.RotateVector(Particles.CenterOfMass(Index));
185 Записывает в TSpatialAccessor::Position(Particles, Index) значение P
186 Записывает в TSpatialAccessor::Rotation(Particles, Index) значение Q
```

<a id="sym-1409729"></a>

## Chaos::FParticleUtilities_ActorSpace::AddForceAtPositionLocal

Source/Runtime/Experimental/Chaos/Public/Chaos/Particle/ParticleUtilities.h, строка 190 · function

```
void Chaos::FParticleUtilities_ActorSpace::AddForceAtPositionLocal(T_PARTICLEHANDLE Particle,const FVec3 & LocalForce,const FVec3 & LocalPosition)
```

AST · строки 190–197

```
192 Объявляет — const FRigidTransform3 ParticleTransform = GetActorWorldTransform(Particle);
193 Объявляет — const FVec3 WorldPosition = ParticleTransform.TransformPosition(LocalPosition);
194 Объявляет — const FVec3 WorldForce = ParticleTransform.TransformVector(LocalForce);
196 Вызывает AddForceAtPositionWorld(Particle, WorldForce, WorldPosition)
```

<a id="sym-1409730"></a>

## Chaos::FParticleUtilities_ActorSpace::AddForceAtPositionWorld

Source/Runtime/Experimental/Chaos/Public/Chaos/Particle/ParticleUtilities.h, строка 200 · function

```
void Chaos::FParticleUtilities_ActorSpace::AddForceAtPositionWorld(T_PARTICLEHANDLE Particle,const FVec3 & Force,const FVec3 & Position)
```

AST · строки 200–207

```
202 Объявляет — const FVec3 WorldCOM = GetCoMWorldPosition(Particle);
203 Объявляет — const FVec3 Torque = FVec3::CrossProduct(Position - WorldCOM, Force);
205 Вызывает Particle->AddForce(Force)
206 Вызывает Particle->AddTorque(Torque)
```

<a id="sym-1409731"></a>

## Chaos::FParticleID::operator <

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 42 · function

```
bool Chaos::FParticleID::operator <(const FParticleID & Other) const
```

AST · строки 42–49

```
44 Если (GlobalID == Other.GlobalID)
46   Возвращает LocalID < Other.LocalID
48 Возвращает GlobalID < Other.GlobalID
```

<a id="sym-1409732"></a>

## Chaos::FParticleID::operator ==

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 51 · function

```
bool Chaos::FParticleID::operator ==(const FParticleID & Other) const
```

AST · строки 51–54

```
53 Возвращает GlobalID == Other.GlobalID && LocalID == Other.LocalID
```

<a id="sym-1409733"></a>

## Chaos::FParticlePositionRotation::Serialize

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 63 · function

```
void Chaos::FParticlePositionRotation::Serialize(FChaosArchive & Ar)
```

AST · строки 63–78

```
65 Вызывает Ar.UsingCustomVersion(FFortniteReleaseBranchCustomObjectVersion::GUID)
67 Если (Ar.CustomVer(FFortniteReleaseBranchCustomObjectVersion::GUID) >= FFortniteReleaseBranchCustomObjectVersion::SinglePrecisonParticleData)
69   Операция — Ar << MX << MR
71 Иначе
73   Объявляет — FRotation3 DoublePrecisionRotation = FRotation3(MR);
74   Операция — Ar << MX << DoublePrecisionRotation
75   Записывает в MR значение FRotation3f(MR)
```

<a id="sym-1409734"></a>

## Chaos::FParticlePositionRotation::CopyFrom

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 81 · function

```
void Chaos::FParticlePositionRotation::CopyFrom(const TOther & Other)
```

AST · строки 81–85

```
83 Записывает в MX значение Other.GetX()
84 Записывает в MR значение FRotation3f(Other.GetR())
```

<a id="sym-1409735"></a>

## Chaos::FParticlePositionRotation::IsEqual

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 88 · function

```
bool Chaos::FParticlePositionRotation::IsEqual(const TOther & Other) const
```

AST · строки 88–91

```
90 Возвращает MX == Other.X() && MR == FRotation3f(Other.R())
```

<a id="sym-1409736"></a>

## Chaos::FParticlePositionRotation::IsNearlyEqual

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 94 · function

```
bool Chaos::FParticlePositionRotation::IsNearlyEqual(const TOther & Other,FReal Leniency=UE_KINDA_SMALL_NUMBER) const
```

AST · строки 94–97

```
96 Возвращает FVec3::IsNearlyEqual(MX, Other.X(), Leniency) && FRotation3f::IsNearlyEqual(MR, FRotation3f(Other.R()), static_cast<FRealSingle>(Leniency))
```

<a id="sym-1409737"></a>

## Chaos::FParticlePositionRotation::operator ==

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 99 · function

```
bool Chaos::FParticlePositionRotation::operator ==(const FParticlePositionRotation & Other) const
```

Возвращает результат IsEqual с аргументами Other. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–102

```
101 Возвращает IsEqual(Other)
```

<a id="sym-1409738"></a>

## Chaos::FParticlePositionRotation::X

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 104 · function

```
const FVec3 & Chaos::FParticlePositionRotation::X() const
```

Границы Ctags · строки 104–104

```
104 Возвращает MX
```

<a id="sym-1409739"></a>

## Chaos::FParticlePositionRotation::GetX

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 105 · function

```
const FVec3 & Chaos::FParticlePositionRotation::GetX() const
```

Границы Ctags · строки 105–105

```
105 Возвращает MX
```

<a id="sym-1409740"></a>

## Chaos::FParticlePositionRotation::SetX

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 106 · function

```
void Chaos::FParticlePositionRotation::SetX(const FVec3 & InX)
```

Выполняет присваивание MX из InX. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 106–106

```
106 Записывает в MX значение InX
```

<a id="sym-1409741"></a>

## Chaos::FParticlePositionRotation::R

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 108 · function

```
const FRotation3 Chaos::FParticlePositionRotation::R() const
```

Возвращает результат FRotation3 с аргументами MR. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–108

```
108 Возвращает FRotation3(MR)
```

<a id="sym-1409742"></a>

## Chaos::FParticlePositionRotation::GetR

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 109 · function

```
const FRotation3 Chaos::FParticlePositionRotation::GetR() const
```

Возвращает результат FRotation3 с аргументами MR. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 109–109

```
109 Возвращает FRotation3(MR)
```

<a id="sym-1409743"></a>

## Chaos::FParticlePositionRotation::SetR

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 110 · function

```
void Chaos::FParticlePositionRotation::SetR(const FRotation3 & InR)
```

AST · строки 110–110

```
110 Записывает в MR значение FRotation3f(InR)
```

<a id="sym-1409744"></a>

## Chaos::operator <<

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 118 · function

```
FChaosArchive & Chaos::operator <<(FChaosArchive & Ar,FParticlePositionRotation & Data)
```

Границы Ctags · строки 118–122

```
120 Вызывает Data.Serialize(Ar)
121 Возвращает Ar
```

<a id="sym-1409745"></a>

## Chaos::FParticleVelocities::Serialize

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 127 · function

```
void Chaos::FParticleVelocities::Serialize(FChaosArchive & Ar)
```

AST · строки 127–144

```
129 Вызывает Ar.UsingCustomVersion(FFortniteReleaseBranchCustomObjectVersion::GUID)
131 Если (Ar.CustomVer(FFortniteReleaseBranchCustomObjectVersion::GUID) >= FFortniteReleaseBranchCustomObjectVersion::SinglePrecisonParticleData)
133   Операция — Ar << MV << MW
135 Иначе
137   Объявляет — FVec3 MVDouble(MV);
138   Объявляет — FVec3 MWDouble(MW);
139   Операция — Ar << MVDouble << MWDouble
140   Записывает в MV значение FVec3f(MVDouble)
141   Записывает в MW значение FVec3f(MWDouble)
```

<a id="sym-1409746"></a>

## Chaos::FParticleVelocities::CopyFrom

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 147 · function

```
void Chaos::FParticleVelocities::CopyFrom(const TOther & Other)
```

AST · строки 147–151

```
149 Записывает в MV значение Other.GetV()
150 Записывает в MW значение Other.GetW()
```

<a id="sym-1409747"></a>

## Chaos::FParticleVelocities::IsEqual

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 154 · function

```
bool Chaos::FParticleVelocities::IsEqual(const TOther & Other) const
```

AST · строки 154–157

```
156 Возвращает MV == FVec3f(Other.GetV()) && MW == FVec3f(Other.GetW())
```

<a id="sym-1409748"></a>

## Chaos::FParticleVelocities::IsNearlyEqual

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 160 · function

```
bool Chaos::FParticleVelocities::IsNearlyEqual(const TOther & Other,FReal Leniency=UE_KINDA_SMALL_NUMBER) const
```

AST · строки 160–163

```
162 Возвращает FVec3::IsNearlyEqual(MV, Other.GetV(), Leniency) && FVec3::IsNearlyEqual(MW, Other.GetW(), Leniency)
```

<a id="sym-1409749"></a>

## Chaos::FParticleVelocities::operator ==

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 165 · function

```
bool Chaos::FParticleVelocities::operator ==(const FParticleVelocities & Other) const
```

Возвращает результат IsEqual с аргументами Other. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 165–168

```
167 Возвращает IsEqual(Other)
```

<a id="sym-1409750"></a>

## Chaos::FParticleVelocities::V

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 170 · function

```
const FVec3 Chaos::FParticleVelocities::V() const
```

Возвращает результат FVec3 с аргументами MV. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 170–170

```
170 Возвращает FVec3(MV)
```

<a id="sym-1409751"></a>

## Chaos::FParticleVelocities::GetV

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 171 · function

```
const FVec3 Chaos::FParticleVelocities::GetV() const
```

Возвращает результат FVec3 с аргументами MV. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 171–171

```
171 Возвращает FVec3(MV)
```

<a id="sym-1409752"></a>

## Chaos::FParticleVelocities::SetV

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 172 · function

```
void Chaos::FParticleVelocities::SetV(const FVec3 & V)
```

AST · строки 172–172

```
172 Записывает в MV значение FVec3f(V)
```

<a id="sym-1409753"></a>

## Chaos::FParticleVelocities::W

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 174 · function

```
const FVec3 Chaos::FParticleVelocities::W() const
```

Возвращает результат FVec3 с аргументами MW. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 174–174

```
174 Возвращает FVec3(MW)
```

<a id="sym-1409754"></a>

## Chaos::FParticleVelocities::GetW

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 175 · function

```
const FVec3 Chaos::FParticleVelocities::GetW() const
```

Возвращает результат FVec3 с аргументами MW. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 175–175

```
175 Возвращает FVec3(MW)
```

<a id="sym-1409755"></a>

## Chaos::FParticleVelocities::SetW

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 176 · function

```
void Chaos::FParticleVelocities::SetW(const FVec3 & W)
```

AST · строки 176–176

```
176 Записывает в MW значение FVec3f(W)
```

<a id="sym-1409756"></a>

## Chaos::operator <<

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 183 · function

```
FChaosArchive & Chaos::operator <<(FChaosArchive & Ar,FParticleVelocities & Data)
```

Границы Ctags · строки 183–187

```
185 Вызывает Data.Serialize(Ar)
186 Возвращает Ar
```

<a id="sym-1409757"></a>

## Chaos::FParticleDynamics::Serialize

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 192 · function

```
void Chaos::FParticleDynamics::Serialize(FChaosArchive & Ar)
```

AST · строки 192–218

```
194 Вызывает Ar.UsingCustomVersion(FFortniteReleaseBranchCustomObjectVersion::GUID)
196 Если (Ar.CustomVer(FFortniteReleaseBranchCustomObjectVersion::GUID) >= FFortniteReleaseBranchCustomObjectVersion::SinglePrecisonParticleData)
198   Операция — Ar << MAcceleration
199   Операция — Ar << MAngularAcceleration
200   Операция — Ar << MLinearImpulseVelocity
201   Операция — Ar << MAngularImpulseVelocity
203 Иначе
205   Объявляет — FVec3 AccelerationDouble(MAcceleration);
206   Объявляет — FVec3 AngularAccelerationDouble(MAngularAcceleration);
207   Объявляет — FVec3 LinearImpulseVelocityDouble(MLinearImpulseVelocity);
208   Объявляет — FVec3 AngularImpulseVelocityDouble(MAngularImpulseVelocity);
209   Операция — Ar << AccelerationDouble
210   Операция — Ar << AngularAccelerationDouble
211   Операция — Ar << LinearImpulseVelocityDouble
212   Операция — Ar << AngularImpulseVelocityDouble
213   Записывает в MAcceleration значение FVec3f(AccelerationDouble)
214   Записывает в MAngularAcceleration значение FVec3f(AngularAccelerationDouble)
215   Записывает в MLinearImpulseVelocity значение FVec3f(LinearImpulseVelocityDouble)
216   Записывает в MAngularImpulseVelocity значение FVec3f(AngularImpulseVelocityDouble)
```

<a id="sym-1409758"></a>

## Chaos::FParticleDynamics::CopyFrom

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 221 · function

```
void Chaos::FParticleDynamics::CopyFrom(const TOther & Other)
```

AST · строки 221–227

```
223 Записывает в MAcceleration значение Other.Acceleration()
224 Записывает в MAngularAcceleration значение Other.AngularAcceleration()
225 Записывает в MLinearImpulseVelocity значение Other.LinearImpulseVelocity()
226 Записывает в MAngularImpulseVelocity значение Other.AngularImpulseVelocity()
```

<a id="sym-1409759"></a>

## Chaos::FParticleDynamics::IsEqual

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 230 · function

```
bool Chaos::FParticleDynamics::IsEqual(const TOther & Other) const
```

AST · строки 230–236

```
232 Возвращает Acceleration() == Other.Acceleration() && AngularAcceleration() == Other.AngularAcceleration() && LinearImpulseVelocity() == Other.LinearImpulseVelocity() && AngularImpulseVelocity() == Other.AngularImpulseVelocity()
```

<a id="sym-1409760"></a>

## Chaos::FParticleDynamics::IsNearlyEqual

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 239 · function

```
bool Chaos::FParticleDynamics::IsNearlyEqual(const TOther & Other,FReal Leniency=UE_KINDA_SMALL_NUMBER) const
```

AST · строки 239–245

```
241 Возвращает FVec3::IsNearlyEqual(Acceleration(), Other.Acceleration(), Leniency) && FVec3::IsNearlyEqual(AngularAcceleration(), Other.AngularAcceleration(), Leniency) && FVec3::IsNearlyEqual(LinearImpulseVelocity(), Other.LinearImpulseVelocity(), Leniency) && FVec3::IsNearlyEqual(AngularImpulseVelocity(), Other.AngularImpulseVelocity(), Leniency)
```

<a id="sym-1409761"></a>

## Chaos::FParticleDynamics::operator ==

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 247 · function

```
bool Chaos::FParticleDynamics::operator ==(const FParticleDynamics & Other) const
```

Возвращает результат IsEqual с аргументами Other. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 247–250

```
249 Возвращает IsEqual(Other)
```

<a id="sym-1409762"></a>

## Chaos::FParticleDynamics::Acceleration

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 252 · function

```
FVec3 Chaos::FParticleDynamics::Acceleration() const
```

Возвращает результат FVec3 с аргументами MAcceleration. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 252–252

```
252 Возвращает FVec3(MAcceleration)
```

<a id="sym-1409763"></a>

## Chaos::FParticleDynamics::SetAcceleration

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 253 · function

```
void Chaos::FParticleDynamics::SetAcceleration(const FVec3 & Acceleration)
```

AST · строки 253–253

```
253 Записывает в MAcceleration значение FVec3f(Acceleration)
```

<a id="sym-1409764"></a>

## Chaos::FParticleDynamics::AngularAcceleration

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 255 · function

```
FVec3 Chaos::FParticleDynamics::AngularAcceleration() const
```

Возвращает результат FVec3 с аргументами MAngularAcceleration. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 255–255

```
255 Возвращает FVec3(MAngularAcceleration)
```

<a id="sym-1409765"></a>

## Chaos::FParticleDynamics::SetAngularAcceleration

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 256 · function

```
void Chaos::FParticleDynamics::SetAngularAcceleration(const FVec3 & AngularAcceleration)
```

AST · строки 256–256

```
256 Записывает в MAngularAcceleration значение FVec3f(AngularAcceleration)
```

<a id="sym-1409766"></a>

## Chaos::FParticleDynamics::LinearImpulseVelocity

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 258 · function

```
FVec3 Chaos::FParticleDynamics::LinearImpulseVelocity() const
```

Возвращает результат FVec3 с аргументами MLinearImpulseVelocity. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 258–258

```
258 Возвращает FVec3(MLinearImpulseVelocity)
```

<a id="sym-1409767"></a>

## Chaos::FParticleDynamics::SetLinearImpulseVelocity

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 259 · function

```
void Chaos::FParticleDynamics::SetLinearImpulseVelocity(const FVec3 & LinearImpulseVelocity)
```

AST · строки 259–259

```
259 Записывает в MLinearImpulseVelocity значение FVec3f(LinearImpulseVelocity)
```

<a id="sym-1409768"></a>

## Chaos::FParticleDynamics::AngularImpulseVelocity

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 261 · function

```
FVec3 Chaos::FParticleDynamics::AngularImpulseVelocity() const
```

Возвращает результат FVec3 с аргументами MAngularImpulseVelocity. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 261–261

```
261 Возвращает FVec3(MAngularImpulseVelocity)
```

<a id="sym-1409769"></a>

## Chaos::FParticleDynamics::SetAngularImpulseVelocity

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 262 · function

```
void Chaos::FParticleDynamics::SetAngularImpulseVelocity(const FVec3 & AngularImpulseVelocity)
```

AST · строки 262–262

```
262 Записывает в MAngularImpulseVelocity значение FVec3f(AngularImpulseVelocity)
```

<a id="sym-1409770"></a>

## Chaos::FParticleDynamics::ZeroValue

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 264 · function

```
FParticleDynamics Chaos::FParticleDynamics::ZeroValue()
```

AST · строки 264–273

```
266 Объявляет — FParticleDynamics Result;
267 Записывает в Result.MAcceleration значение FVec3(0)
268 Записывает в Result.MAngularAcceleration значение FVec3(0)
269 Записывает в Result.MLinearImpulseVelocity значение FVec3(0)
270 Записывает в Result.MAngularImpulseVelocity значение FVec3(0)
272 Возвращает Result
```

<a id="sym-1409771"></a>

## Chaos::operator <<

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 308 · function

```
FChaosArchive & Chaos::operator <<(FChaosArchive & Ar,FParticleDynamics & Data)
```

Границы Ctags · строки 308–312

```
310 Вызывает Data.Serialize(Ar)
311 Возвращает Ar
```

<a id="sym-1409772"></a>

## Chaos::FParticleMassProps::Serialize

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 317 · function

```
void Chaos::FParticleMassProps::Serialize(FChaosArchive & Ar)
```

AST · строки 317–325

```
319 Операция — Ar << MCenterOfMass
320 Операция — Ar << MRotationOfMass
321 Операция — Ar << MI
322 Операция — Ar << MInvI
323 Операция — Ar << MM
324 Операция — Ar << MInvM
```

<a id="sym-1409773"></a>

## Chaos::FParticleMassProps::CopyFrom

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 328 · function

```
void Chaos::FParticleMassProps::CopyFrom(const TOther & Other)
```

AST · строки 328–336

```
330 Записывает в MCenterOfMass значение Other.CenterOfMass()
331 Записывает в MRotationOfMass значение Other.RotationOfMass()
332 Записывает в MI значение Other.I()
333 Записывает в MInvI значение Other.InvI()
334 Записывает в MM значение Other.M()
335 Записывает в MInvM значение Other.InvM()
```

<a id="sym-1409774"></a>

## Chaos::FParticleMassProps::IsEqual

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 339 · function

```
bool Chaos::FParticleMassProps::IsEqual(const TOther & Other) const
```

AST · строки 339–347

```
341 Возвращает CenterOfMass() == Other.CenterOfMass() && RotationOfMass() == Other.RotationOfMass() && I() == Other.I() && InvI() == Other.InvI() && M() == Other.M() && InvM() == Other.InvM()
```

<a id="sym-1409775"></a>

## Chaos::FParticleMassProps::IsNearlyEqual

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 350 · function

```
bool Chaos::FParticleMassProps::IsNearlyEqual(const TOther & Other,FReal Leniency=UE_KINDA_SMALL_NUMBER) const
```

AST · строки 350–358

```
352 Возвращает FVec3::IsNearlyEqual(CenterOfMass(), Other.CenterOfMass(), Leniency) && FRotation3::IsNearlyEqual(RotationOfMass(), Other.RotationOfMass(), static_cast<FRealSingle>(Leniency)) && FVec3::IsNearlyEqual(I(), Other.I(), Leniency) && FVec3::IsNearlyEqual(InvI(), Other.InvI(), Leniency) && FMath::Abs(M() - Other.M()) <= Leniency && FMath::Abs(InvM() - Other.InvM()) <= Leniency
```

<a id="sym-1409776"></a>

## Chaos::FParticleMassProps::operator ==

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 360 · function

```
bool Chaos::FParticleMassProps::operator ==(const FParticleMassProps & Other) const
```

Возвращает результат IsEqual с аргументами Other. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 360–363

```
362 Возвращает IsEqual(Other)
```

<a id="sym-1409777"></a>

## Chaos::FParticleMassProps::CenterOfMass

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 365 · function

```
const FVec3 & Chaos::FParticleMassProps::CenterOfMass() const
```

Границы Ctags · строки 365–365

```
365 Возвращает MCenterOfMass
```

<a id="sym-1409778"></a>

## Chaos::FParticleMassProps::SetCenterOfMass

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 366 · function

```
void Chaos::FParticleMassProps::SetCenterOfMass(const FVec3 & InCenterOfMass)
```

Выполняет присваивание MCenterOfMass из InCenterOfMass. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 366–366

```
366 Записывает в MCenterOfMass значение InCenterOfMass
```

<a id="sym-1409779"></a>

## Chaos::FParticleMassProps::RotationOfMass

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 368 · function

```
const FRotation3 & Chaos::FParticleMassProps::RotationOfMass() const
```

Границы Ctags · строки 368–368

```
368 Возвращает MRotationOfMass
```

<a id="sym-1409780"></a>

## Chaos::FParticleMassProps::SetRotationOfMass

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 369 · function

```
void Chaos::FParticleMassProps::SetRotationOfMass(const FRotation3 & InRotationOfMass)
```

Выполняет присваивание MRotationOfMass из InRotationOfMass. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 369–369

```
369 Записывает в MRotationOfMass значение InRotationOfMass
```

<a id="sym-1409781"></a>

## Chaos::FParticleMassProps::I

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 371 · function

```
const TVec3<FRealSingle> & Chaos::FParticleMassProps::I() const
```

Границы Ctags · строки 371–371

```
371 Возвращает MI
```

<a id="sym-1409782"></a>

## Chaos::FParticleMassProps::SetI

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 372 · function

```
void Chaos::FParticleMassProps::SetI(const TVec3<FRealSingle> & InI)
```

Выполняет присваивание MI из InI. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 372–372

```
372 Записывает в MI значение InI
```

<a id="sym-1409783"></a>

## Chaos::FParticleMassProps::InvI

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 374 · function

```
const TVec3<FRealSingle> & Chaos::FParticleMassProps::InvI() const
```

Границы Ctags · строки 374–374

```
374 Возвращает MInvI
```

<a id="sym-1409784"></a>

## Chaos::FParticleMassProps::SetInvI

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 375 · function

```
void Chaos::FParticleMassProps::SetInvI(const TVec3<FRealSingle> & InInvI)
```

Выполняет присваивание MInvI из InInvI. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 375–375

```
375 Записывает в MInvI значение InInvI
```

<a id="sym-1409785"></a>

## Chaos::FParticleMassProps::M

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 377 · function

```
FReal Chaos::FParticleMassProps::M() const
```

AST · строки 377–377

```
377 Возвращает MM
```

<a id="sym-1409786"></a>

## Chaos::FParticleMassProps::SetM

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 378 · function

```
void Chaos::FParticleMassProps::SetM(FReal InM)
```

Выполняет присваивание MM из InM. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 378–378

```
378 Записывает в MM значение InM
```

<a id="sym-1409787"></a>

## Chaos::FParticleMassProps::InvM

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 380 · function

```
FReal Chaos::FParticleMassProps::InvM() const
```

AST · строки 380–380

```
380 Возвращает MInvM
```

<a id="sym-1409788"></a>

## Chaos::FParticleMassProps::SetInvM

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 381 · function

```
void Chaos::FParticleMassProps::SetInvM(FReal InInvM)
```

Выполняет присваивание MInvM из InInvM. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 381–381

```
381 Записывает в MInvM значение InInvM
```

<a id="sym-1409789"></a>

## Chaos::operator <<

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 394 · function

```
FChaosArchive & Chaos::operator <<(FChaosArchive & Ar,FParticleMassProps & Data)
```

Границы Ctags · строки 394–398

```
396 Вызывает Data.Serialize(Ar)
397 Возвращает Ar
```

<a id="sym-1409790"></a>

## Chaos::FParticleDynamicMisc::Serialize

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 403 · function

```
void Chaos::FParticleDynamicMisc::Serialize(FChaosArchive & Ar)
```

AST · строки 403–508

```
405 Вызывает Ar.UsingCustomVersion(FUE5ReleaseStreamObjectVersion::GUID)
406 Вызывает Ar.UsingCustomVersion(FUE5MainStreamObjectVersion::GUID)
407 Вызывает Ar.UsingCustomVersion(FExternalPhysicsCustomObjectVersion::GUID)
408 Вызывает Ar.UsingCustomVersion(FPhysicsObjectVersion::GUID)
409 Вызывает Ar.UsingCustomVersion(FFortniteReleaseBranchCustomObjectVersion::GUID)
411 Объявляет — const bool bSinglePrecision = Ar.CustomVer(FFortniteReleaseBranchCustomObjectVersion::GUID) >= FFortniteReleaseBranchCustomObjectVersion::SinglePrecisonParticleData;
413 Если (bSinglePrecision)
415   Операция — Ar << MLinearEtherDrag
416   Операция — Ar << MAngularEtherDrag
418 Иначе
420   Объявляет — FReal LinearEtherDragDouble = FReal(MLinearEtherDrag);
421   Объявляет — FReal AngularEtherDragDouble = FReal(MAngularEtherDrag);
422   Операция — Ar << LinearEtherDragDouble
423   Операция — Ar << AngularEtherDragDouble
424   Записывает в MLinearEtherDrag значение FRealSingle(LinearEtherDragDouble)
425   Записывает в MAngularEtherDrag значение FRealSingle(AngularEtherDragDouble)
428 Операция — Ar << MObjectState
431 Объявляет — const bool bAddControlFlags = (Ar.CustomVer(FUE5MainStreamObjectVersion::GUID) >= FUE5MainStreamObjectVersion::AddRigidParticleControlFlags);
432 Если (!bAddControlFlags && Ar.IsLoading())
434   Объявляет — bool bGravityEnabled;
435   Операция — Ar << bGravityEnabled
436   Вызывает MControlFlags.SetGravityEnabled(bGravityEnabled)
438 Операция — Ar << MSleepType
439 Если (!bAddControlFlags && Ar.IsLoading())
441   Объявляет — bool bOneWayInteraction = false;
442   Если (Ar.CustomVer(FExternalPhysicsCustomObjectVersion::GUID) >= FExternalPhysicsCustomObjectVersion::AddOneWayInteraction)
444     Операция — Ar << bOneWayInteraction
446   Вызывает MControlFlags.SetOneWayInteractionEnabled(bOneWayInteraction)
449 Если (!bAddControlFlags && Ar.IsLoading())
451   Если (Ar.CustomVer(FPhysicsObjectVersion::GUID) >= FPhysicsObjectVersion::AddCCDEnableFlag)
453     Объявляет — bool bCCDEnabled;
454     Операция — Ar << bCCDEnabled
455     Вызывает MControlFlags.SetCCDEnabled(bCCDEnabled)
459 Объявляет — const bool bAddCollisionConstraintFlagUE4 = (Ar.CustomVer(FPhysicsObjectVersion::GUID) >= FPhysicsObjectVersion::AddCollisionConstraintFlag);
460 Объявляет — const bool bAddCollisionConstraintFlagUE5 = (Ar.CustomVer(FUE5MainStreamObjectVersion::GUID) >= FUE5MainStreamObjectVersion::AddCollisionConstraintFlag);
461 Если (bAddCollisionConstraintFlagUE4 || bAddCollisionConstraintFlagUE5)
463   Операция — Ar << MCollisionConstraintFlag
466 Объявляет — const bool bAddDisableFlagUE4 = (Ar.CustomVer(FPhysicsObjectVersion::GUID) >= FPhysicsObjectVersion::AddDisabledFlag);
467 Объявляет — const bool bAddDisableFlagUE5 = (Ar.CustomVer(FUE5MainStreamObjectVersion::GUID) >= FUE5MainStreamObjectVersion::AddDisabledFlag);
468 Если (bAddDisableFlagUE4 || bAddDisableFlagUE5)
470   Операция — Ar << bDisabled
473 Объявляет — const bool bAddChaosMaxLinearAngularSpeedUE4 = (Ar.CustomVer(FPhysicsObjectVersion::GUID) >= FPhysicsObjectVersion::AddChaosMaxLinearAngularSpeed);
474 Объявляет — const bool bAddChaosMaxLinearAngularSpeedUE5 = (Ar.CustomVer(FUE5ReleaseStreamObjectVersion::GUID) >= FUE5ReleaseStreamObjectVersion::AddChaosMaxLinearAngularSpeed);
475 Если (bAddChaosMaxLinearAngularSpeedUE4 || bAddChaosMaxLinearAngularSpeedUE5)
477   Если (bSinglePrecision)
479     Операция — Ar << MMaxLinearSpeedSq
480     Операция — Ar << MMaxAngularSpeedSq
482   Иначе
484     Объявляет — FReal MaxLinearSpeedSqDouble = FReal(MMaxLinearSpeedSq);
485     Объявляет — FReal MaxAngularSpeedSqDouble = FReal(MMaxAngularSpeedSq);
486     Операция — Ar << MaxLinearSpeedSqDouble
487     Операция — Ar << MaxAngularSpeedSqDouble
488     Записывает в MMaxLinearSpeedSq значение FRealSingle(MaxLinearSpeedSqDouble)
489     Записывает в MMaxAngularSpeedSq значение FRealSingle(MaxAngularSpeedSqDouble)
497 Если (Ar.IsLoading())
499   Записывает в MInitialOverlapDepenetrationVelocity значение 0
500   Записывает в MSleepThresholdMultiplier значение 1.0f
501   Записывает в MIterationSettings значение MIterationSettings.MakeEmpty()
504 Если (bAddControlFlags)
506   Операция — Ar << MControlFlags
```

<a id="sym-1409791"></a>

## Chaos::FParticleDynamicMisc::CopyFrom

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 511 · function

```
void Chaos::FParticleDynamicMisc::CopyFrom(const TOther & Other)
```

AST · строки 511–526

```
513 Вызывает SetLinearEtherDrag(Other.LinearEtherDrag())
514 Вызывает SetAngularEtherDrag(Other.AngularEtherDrag())
515 Вызывает SetMaxLinearSpeedSq(Other.MaxLinearSpeedSq())
516 Вызывает SetMaxAngularSpeedSq(Other.MaxAngularSpeedSq())
517 Вызывает SetInitialOverlapDepenetrationVelocity(Other.InitialOverlapDepenetrationVelocity())
518 Вызывает SetSleepThresholdMultiplier(Other.SleepThresholdMultiplier())
519 Вызывает SetObjectState(Other.ObjectState())
520 Вызывает SetCollisionGroup(Other.CollisionGroup())
521 Вызывает SetSleepType(Other.SleepType())
522 Вызывает SetCollisionConstraintFlags(Other.CollisionConstraintFlags())
523 Вызывает SetControlFlags(Other.ControlFlags())
524 Вызывает SetIterationSettings(Other.IterationSettings())
525 Вызывает SetDisabled(Other.Disabled())
```

<a id="sym-1409792"></a>

## Chaos::FParticleDynamicMisc::IsEqual

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 529 · function

```
bool Chaos::FParticleDynamicMisc::IsEqual(const TOther & Other) const
```

AST · строки 529–544

```
531 Возвращает ObjectState() == Other.ObjectState() && MLinearEtherDrag == FRealSingle(Other.LinearEtherDrag()) && MAngularEtherDrag == FRealSingle(Other.AngularEtherDrag()) && MMaxLinearSpeedSq == FRealSingle(Other.MaxLinearSpeedSq()) && MMaxAngularSpeedSq == FRealSingle(Other.MaxAngularSpeedSq()) && InitialOverlapDepenetrationVelocity() == Other.InitialOverlapDepenetrationVelocity() && SleepThresholdMultiplier() == Other.SleepThresholdMultiplier() && CollisionGroup() == Other.CollisionGroup() && SleepType() == Other.SleepType() && CollisionConstraintFlags() == Other.CollisionConstraintFlags() && ControlFlags() == Other.ControlFlags() && IterationSettings() == Other.IterationSettings() && Disabled() == Other.Disabled()
```

<a id="sym-1409793"></a>

## Chaos::FParticleDynamicMisc::IsNearlyEqual

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 547 · function

```
bool Chaos::FParticleDynamicMisc::IsNearlyEqual(const TOther & Other,FReal Leniency=UE_KINDA_SMALL_NUMBER) const
```

AST · строки 547–562

```
549 Возвращает ObjectState() == Other.ObjectState() && FMath::Abs(MLinearEtherDrag - Other.MLinearEtherDrag) <= Leniency && FMath::Abs(MAngularEtherDrag - Other.MAngularEtherDrag) <= Leniency && FMath::Abs(MMaxLinearSpeedSq - Other.MMaxLinearSpeedSq) <= Leniency && FMath::Abs(MMaxAngularSpeedSq - Other.MMaxAngularSpeedSq) <= Leniency && FMath::Abs(InitialOverlapDepenetrationVelocity() - Other.InitialOverlapDepenetrationVelocity()) <= Leniency && FMath::Abs(SleepThresholdMultiplier() - Other.SleepThresholdMultiplier()) <= Leniency && CollisionGroup() == Other.CollisionGroup() && SleepType() == Other.SleepType() && CollisionConstraintFlags() == Other.CollisionConstraintFlags() && ControlFlags() == Other.ControlFlags() && IterationSettings() == Other.IterationSettings() && Disabled() == Other.Disabled()
```

<a id="sym-1409794"></a>

## Chaos::FParticleDynamicMisc::operator ==

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 564 · function

```
bool Chaos::FParticleDynamicMisc::operator ==(const FParticleDynamicMisc & Other) const
```

Возвращает результат IsEqual с аргументами Other. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 564–567

```
566 Возвращает IsEqual(Other)
```

<a id="sym-1409795"></a>

## Chaos::FParticleDynamicMisc::LinearEtherDrag

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 569 · function

```
FReal Chaos::FParticleDynamicMisc::LinearEtherDrag() const
```

Возвращает результат FReal с аргументами MLinearEtherDrag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 569–569

```
569 Возвращает FReal(MLinearEtherDrag)
```

<a id="sym-1409796"></a>

## Chaos::FParticleDynamicMisc::SetLinearEtherDrag

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 570 · function

```
void Chaos::FParticleDynamicMisc::SetLinearEtherDrag(FReal InLinearEtherDrag)
```

AST · строки 570–570

```
570 Записывает в MLinearEtherDrag значение FRealSingle(InLinearEtherDrag)
```

<a id="sym-1409797"></a>

## Chaos::FParticleDynamicMisc::AngularEtherDrag

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 572 · function

```
FReal Chaos::FParticleDynamicMisc::AngularEtherDrag() const
```

Возвращает результат FReal с аргументами MAngularEtherDrag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 572–572

```
572 Возвращает FReal(MAngularEtherDrag)
```

<a id="sym-1409798"></a>

## Chaos::FParticleDynamicMisc::SetAngularEtherDrag

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 573 · function

```
void Chaos::FParticleDynamicMisc::SetAngularEtherDrag(FReal InAngularEtherDrag)
```

AST · строки 573–573

```
573 Записывает в MAngularEtherDrag значение FRealSingle(InAngularEtherDrag)
```

<a id="sym-1409799"></a>

## Chaos::FParticleDynamicMisc::MaxLinearSpeedSq

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 575 · function

```
FReal Chaos::FParticleDynamicMisc::MaxLinearSpeedSq() const
```

Возвращает результат FReal с аргументами MMaxLinearSpeedSq. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 575–575

```
575 Возвращает FReal(MMaxLinearSpeedSq)
```

<a id="sym-1409800"></a>

## Chaos::FParticleDynamicMisc::SetMaxLinearSpeedSq

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 576 · function

```
void Chaos::FParticleDynamicMisc::SetMaxLinearSpeedSq(FReal InMaxLinearSpeed)
```

AST · строки 576–576

```
576 Записывает в MMaxLinearSpeedSq значение FRealSingle(InMaxLinearSpeed)
```

<a id="sym-1409801"></a>

## Chaos::FParticleDynamicMisc::MaxAngularSpeedSq

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 578 · function

```
FReal Chaos::FParticleDynamicMisc::MaxAngularSpeedSq() const
```

Возвращает результат FReal с аргументами MMaxAngularSpeedSq. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 578–578

```
578 Возвращает FReal(MMaxAngularSpeedSq)
```

<a id="sym-1409802"></a>

## Chaos::FParticleDynamicMisc::SetMaxAngularSpeedSq

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 579 · function

```
void Chaos::FParticleDynamicMisc::SetMaxAngularSpeedSq(FReal InMaxAngularSpeed)
```

AST · строки 579–579

```
579 Записывает в MMaxAngularSpeedSq значение FRealSingle(InMaxAngularSpeed)
```

<a id="sym-1409803"></a>

## Chaos::FParticleDynamicMisc::InitialOverlapDepenetrationVelocity

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 581 · function

```
FRealSingle Chaos::FParticleDynamicMisc::InitialOverlapDepenetrationVelocity() const
```

AST · строки 581–581

```
581 Возвращает MInitialOverlapDepenetrationVelocity
```

<a id="sym-1409804"></a>

## Chaos::FParticleDynamicMisc::SetInitialOverlapDepenetrationVelocity

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 582 · function

```
void Chaos::FParticleDynamicMisc::SetInitialOverlapDepenetrationVelocity(FRealSingle InVel)
```

Выполняет присваивание MInitialOverlapDepenetrationVelocity из InVel. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 582–582

```
582 Записывает в MInitialOverlapDepenetrationVelocity значение InVel
```

<a id="sym-1409805"></a>

## Chaos::FParticleDynamicMisc::SleepThresholdMultiplier

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 584 · function

```
FRealSingle Chaos::FParticleDynamicMisc::SleepThresholdMultiplier() const
```

AST · строки 584–584

```
584 Возвращает MSleepThresholdMultiplier
```

<a id="sym-1409806"></a>

## Chaos::FParticleDynamicMisc::SetSleepThresholdMultiplier

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 585 · function

```
void Chaos::FParticleDynamicMisc::SetSleepThresholdMultiplier(FRealSingle InSleepThresholdMultiplier)
```

Выполняет присваивание MSleepThresholdMultiplier из InSleepThresholdMultiplier. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 585–585

```
585 Записывает в MSleepThresholdMultiplier значение InSleepThresholdMultiplier
```

<a id="sym-1409807"></a>

## Chaos::FParticleDynamicMisc::ObjectState

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 587 · function

```
EObjectStateType Chaos::FParticleDynamicMisc::ObjectState() const
```

AST · строки 587–587

```
587 Возвращает MObjectState
```

<a id="sym-1409808"></a>

## Chaos::FParticleDynamicMisc::SetObjectState

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 588 · function

```
void Chaos::FParticleDynamicMisc::SetObjectState(EObjectStateType InState)
```

Выполняет присваивание MObjectState из InState. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 588–588

```
588 Записывает в MObjectState значение InState
```

<a id="sym-1409809"></a>

## Chaos::FParticleDynamicMisc::GravityEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 590 · function

```
bool Chaos::FParticleDynamicMisc::GravityEnabled() const
```

Возвращает результат MControlFlags.GetGravityEnabled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 590–590

```
590 Возвращает MControlFlags.GetGravityEnabled()
```

<a id="sym-1409810"></a>

## Chaos::FParticleDynamicMisc::SetGravityEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 591 · function

```
void Chaos::FParticleDynamicMisc::SetGravityEnabled(bool bInGravity)
```

Передаёт управление MControlFlags.SetGravityEnabled с аргументами bInGravity. Сам вызов записан как отдельная инструкция.

AST · строки 591–591

```
591 Вызывает MControlFlags.SetGravityEnabled(bInGravity)
```

<a id="sym-1409811"></a>

## Chaos::FParticleDynamicMisc::GravityGroupIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 592 · function

```
int32 Chaos::FParticleDynamicMisc::GravityGroupIndex() const
```

Возвращает результат MControlFlags.GetGravityGroupIndex без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 592–592

```
592 Возвращает MControlFlags.GetGravityGroupIndex()
```

<a id="sym-1409812"></a>

## Chaos::FParticleDynamicMisc::SetGravityGroupIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 593 · function

```
void Chaos::FParticleDynamicMisc::SetGravityGroupIndex(int32 InIndex)
```

Передаёт управление MControlFlags.SetGravityGroupIndex с аргументами InIndex. Сам вызов записан как отдельная инструкция.

AST · строки 593–593

```
593 Вызывает MControlFlags.SetGravityGroupIndex(InIndex)
```

<a id="sym-1409813"></a>

## Chaos::FParticleDynamicMisc::UpdateKinematicFromSimulation

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 595 · function

```
bool Chaos::FParticleDynamicMisc::UpdateKinematicFromSimulation() const
```

Возвращает результат MControlFlags.GetUpdateKinematicFromSimulation без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 595–595

```
595 Возвращает MControlFlags.GetUpdateKinematicFromSimulation()
```

<a id="sym-1409814"></a>

## Chaos::FParticleDynamicMisc::SetUpdateKinematicFromSimulation

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 596 · function

```
void Chaos::FParticleDynamicMisc::SetUpdateKinematicFromSimulation(bool bUpdateKinematicFromSimulation)
```

Передаёт управление MControlFlags.SetUpdateKinematicFromSimulation с аргументами bUpdateKinematicFromSimulation. Сам вызов записан как отдельная инструкция.

AST · строки 596–596

```
596 Вызывает MControlFlags.SetUpdateKinematicFromSimulation(bUpdateKinematicFromSimulation)
```

<a id="sym-1409815"></a>

## Chaos::FParticleDynamicMisc::GyroscopicTorqueEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 598 · function

```
bool Chaos::FParticleDynamicMisc::GyroscopicTorqueEnabled() const
```

Возвращает результат MControlFlags.GetGyroscopicTorqueEnabled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 598–598

```
598 Возвращает MControlFlags.GetGyroscopicTorqueEnabled()
```

<a id="sym-1409816"></a>

## Chaos::FParticleDynamicMisc::SetGyroscopicTorqueEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 599 · function

```
void Chaos::FParticleDynamicMisc::SetGyroscopicTorqueEnabled(bool bInGyroscopicTorqueEnabled)
```

Передаёт управление MControlFlags.SetGyroscopicTorqueEnabled с аргументами bInGyroscopicTorqueEnabled. Сам вызов записан как отдельная инструкция.

AST · строки 599–599

```
599 Вызывает MControlFlags.SetGyroscopicTorqueEnabled(bInGyroscopicTorqueEnabled)
```

<a id="sym-1409817"></a>

## Chaos::FParticleDynamicMisc::CCDEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 601 · function

```
bool Chaos::FParticleDynamicMisc::CCDEnabled() const
```

Возвращает результат MControlFlags.GetCCDEnabled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 601–601

```
601 Возвращает MControlFlags.GetCCDEnabled()
```

<a id="sym-1409818"></a>

## Chaos::FParticleDynamicMisc::SetCCDEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 602 · function

```
void Chaos::FParticleDynamicMisc::SetCCDEnabled(bool bInCCDEnabled)
```

Передаёт управление MControlFlags.SetCCDEnabled с аргументами bInCCDEnabled. Сам вызов записан как отдельная инструкция.

AST · строки 602–602

```
602 Вызывает MControlFlags.SetCCDEnabled(bInCCDEnabled)
```

<a id="sym-1409819"></a>

## Chaos::FParticleDynamicMisc::MACDEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 604 · function

```
bool Chaos::FParticleDynamicMisc::MACDEnabled() const
```

Возвращает результат MControlFlags.GetMACDEnabled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 604–604

```
604 Возвращает MControlFlags.GetMACDEnabled()
```

<a id="sym-1409820"></a>

## Chaos::FParticleDynamicMisc::SetMACDEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 605 · function

```
void Chaos::FParticleDynamicMisc::SetMACDEnabled(bool bInMACDEnabled)
```

Передаёт управление MControlFlags.SetMACDEnabled с аргументами bInMACDEnabled. Сам вызов записан как отдельная инструкция.

AST · строки 605–605

```
605 Вызывает MControlFlags.SetMACDEnabled(bInMACDEnabled)
```

<a id="sym-1409821"></a>

## Chaos::FParticleDynamicMisc::PartialIslandSleepAllowed

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 607 · function

```
bool Chaos::FParticleDynamicMisc::PartialIslandSleepAllowed() const
```

Возвращает результат MControlFlags.GetPartialIslandSleepAllowed без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 607–607

```
607 Возвращает MControlFlags.GetPartialIslandSleepAllowed()
```

<a id="sym-1409822"></a>

## Chaos::FParticleDynamicMisc::SetPartialIslandSleepAllowed

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 608 · function

```
void Chaos::FParticleDynamicMisc::SetPartialIslandSleepAllowed(bool bInPartialIslandSleepAllowed)
```

Передаёт управление MControlFlags.SetPartialIslandSleepAllowed с аргументами bInPartialIslandSleepAllowed. Сам вызов записан как отдельная инструкция.

AST · строки 608–608

```
608 Вызывает MControlFlags.SetPartialIslandSleepAllowed(bInPartialIslandSleepAllowed)
```

<a id="sym-1409823"></a>

## Chaos::FParticleDynamicMisc::SetPositionSolverIterationCount

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 610 · function

```
void Chaos::FParticleDynamicMisc::SetPositionSolverIterationCount(const int32 PositionSolverIterationCountIn)
```

Передаёт управление MIterationSettings.SetNumPositionIterations с аргументами PositionSolverIterationCountIn. Сам вызов записан как отдельная инструкция.

AST · строки 610–610

```
610 Вызывает MIterationSettings.SetNumPositionIterations(PositionSolverIterationCountIn)
```

<a id="sym-1409824"></a>

## Chaos::FParticleDynamicMisc::SetVelocitySolverIterationCount

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 611 · function

```
void Chaos::FParticleDynamicMisc::SetVelocitySolverIterationCount(const int32 VelocitySolverIterationCountIn)
```

Передаёт управление MIterationSettings.SetNumVelocityIterations с аргументами VelocitySolverIterationCountIn. Сам вызов записан как отдельная инструкция.

AST · строки 611–611

```
611 Вызывает MIterationSettings.SetNumVelocityIterations(VelocitySolverIterationCountIn)
```

<a id="sym-1409825"></a>

## Chaos::FParticleDynamicMisc::SetProjectionSolverIterationCount

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 612 · function

```
void Chaos::FParticleDynamicMisc::SetProjectionSolverIterationCount(const int32 ProjectionSolverIterationCountIn)
```

Передаёт управление MIterationSettings.SetNumProjectionIterations с аргументами ProjectionSolverIterationCountIn. Сам вызов записан как отдельная инструкция.

AST · строки 612–612

```
612 Вызывает MIterationSettings.SetNumProjectionIterations(ProjectionSolverIterationCountIn)
```

<a id="sym-1409826"></a>

## Chaos::FParticleDynamicMisc::IterationSettings

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 613 · function

```
Private::FIterationSettings Chaos::FParticleDynamicMisc::IterationSettings() const
```

AST · строки 613–613

```
613 Возвращает MIterationSettings
```

<a id="sym-1409827"></a>

## Chaos::FParticleDynamicMisc::SetIterationSettings

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 614 · function

```
void Chaos::FParticleDynamicMisc::SetIterationSettings(const Private::FIterationSettings & SolverIterationSettings)
```

Выполняет присваивание MIterationSettings из SolverIterationSettings. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 614–614

```
614 Записывает в MIterationSettings значение SolverIterationSettings
```

<a id="sym-1409828"></a>

## Chaos::FParticleDynamicMisc::Disabled

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 616 · function

```
bool Chaos::FParticleDynamicMisc::Disabled() const
```

AST · строки 616–616

```
616 Возвращает bDisabled
```

<a id="sym-1409829"></a>

## Chaos::FParticleDynamicMisc::SetDisabled

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 617 · function

```
void Chaos::FParticleDynamicMisc::SetDisabled(bool bInDisabled)
```

Выполняет присваивание bDisabled из bInDisabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 617–617

```
617 Записывает в bDisabled значение bInDisabled
```

<a id="sym-1409830"></a>

## Chaos::FParticleDynamicMisc::CollisionGroup

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 619 · function

```
int32 Chaos::FParticleDynamicMisc::CollisionGroup() const
```

AST · строки 619–619

```
619 Возвращает MCollisionGroup
```

<a id="sym-1409831"></a>

## Chaos::FParticleDynamicMisc::SetCollisionGroup

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 620 · function

```
void Chaos::FParticleDynamicMisc::SetCollisionGroup(int32 InGroup)
```

Выполняет присваивание MCollisionGroup из InGroup. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 620–620

```
620 Записывает в MCollisionGroup значение InGroup
```

<a id="sym-1409832"></a>

## Chaos::FParticleDynamicMisc::SleepType

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 622 · function

```
ESleepType Chaos::FParticleDynamicMisc::SleepType() const
```

AST · строки 622–622

```
622 Возвращает MSleepType
```

<a id="sym-1409833"></a>

## Chaos::FParticleDynamicMisc::SetSleepType

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 623 · function

```
void Chaos::FParticleDynamicMisc::SetSleepType(ESleepType Type)
```

Выполняет присваивание MSleepType из Type. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 623–623

```
623 Записывает в MSleepType значение Type
```

<a id="sym-1409834"></a>

## Chaos::FParticleDynamicMisc::CollisionConstraintFlags

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 625 · function

```
uint32 Chaos::FParticleDynamicMisc::CollisionConstraintFlags() const
```

AST · строки 625–625

```
625 Возвращает MCollisionConstraintFlag
```

<a id="sym-1409835"></a>

## Chaos::FParticleDynamicMisc::SetCollisionConstraintFlags

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 626 · function

```
void Chaos::FParticleDynamicMisc::SetCollisionConstraintFlags(uint32 InCollisionConstraintFlag)
```

Выполняет присваивание MCollisionConstraintFlag из InCollisionConstraintFlag. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 626–626

```
626 Записывает в MCollisionConstraintFlag значение InCollisionConstraintFlag
```

<a id="sym-1409836"></a>

## Chaos::FParticleDynamicMisc::AddCollisionConstraintFlag

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 627 · function

```
void Chaos::FParticleDynamicMisc::AddCollisionConstraintFlag(const ECollisionConstraintFlags Flag)
```

AST · строки 627–627

```
627 Обновляет MCollisionConstraintFlag операцией |= с uint32(Flag)
```

<a id="sym-1409837"></a>

## Chaos::FParticleDynamicMisc::RemoveCollisionConstraintFlag

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 628 · function

```
void Chaos::FParticleDynamicMisc::RemoveCollisionConstraintFlag(const ECollisionConstraintFlags Flag)
```

AST · строки 628–628

```
628 Обновляет MCollisionConstraintFlag операцией &= с ~uint32(Flag)
```

<a id="sym-1409838"></a>

## Chaos::FParticleDynamicMisc::OneWayInteraction

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 630 · function

```
bool Chaos::FParticleDynamicMisc::OneWayInteraction() const
```

Возвращает результат MControlFlags.GetOneWayInteractionEnabled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 630–630

```
630 Возвращает MControlFlags.GetOneWayInteractionEnabled()
```

<a id="sym-1409839"></a>

## Chaos::FParticleDynamicMisc::SetOneWayInteraction

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 631 · function

```
void Chaos::FParticleDynamicMisc::SetOneWayInteraction(bool bInOneWayInteraction)
```

Передаёт управление MControlFlags.SetOneWayInteractionEnabled с аргументами bInOneWayInteraction. Сам вызов записан как отдельная инструкция.

AST · строки 631–631

```
631 Вызывает MControlFlags.SetOneWayInteractionEnabled(bInOneWayInteraction)
```

<a id="sym-1409840"></a>

## Chaos::FParticleDynamicMisc::InertiaConditioningEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 633 · function

```
bool Chaos::FParticleDynamicMisc::InertiaConditioningEnabled() const
```

Возвращает результат MControlFlags.GetInertiaConditioningEnabled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 633–633

```
633 Возвращает MControlFlags.GetInertiaConditioningEnabled()
```

<a id="sym-1409841"></a>

## Chaos::FParticleDynamicMisc::SetInertiaConditioningEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 634 · function

```
void Chaos::FParticleDynamicMisc::SetInertiaConditioningEnabled(bool bInEnabled)
```

Передаёт управление MControlFlags.SetInertiaConditioningEnabled с аргументами bInEnabled. Сам вызов записан как отдельная инструкция.

AST · строки 634–634

```
634 Вызывает MControlFlags.SetInertiaConditioningEnabled(bInEnabled)
```

<a id="sym-1409842"></a>

## Chaos::FParticleDynamicMisc::ControlFlags

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 636 · function

```
FRigidParticleControlFlags Chaos::FParticleDynamicMisc::ControlFlags() const
```

AST · строки 636–636

```
636 Возвращает MControlFlags
```

<a id="sym-1409843"></a>

## Chaos::FParticleDynamicMisc::SetControlFlags

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 637 · function

```
void Chaos::FParticleDynamicMisc::SetControlFlags(const FRigidParticleControlFlags & InFlags)
```

Выполняет присваивание MControlFlags из InFlags. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 637–637

```
637 Записывает в MControlFlags значение InFlags
```

<a id="sym-1409844"></a>

## Chaos::operator <<

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 663 · function

```
FChaosArchive & Chaos::operator <<(FChaosArchive & Ar,FParticleDynamicMisc & Data)
```

Границы Ctags · строки 663–667

```
665 Вызывает Data.Serialize(Ar)
666 Возвращает Ar
```

<a id="sym-1409845"></a>

## Chaos::FParticleNonFrequentData::FParticleNonFrequentData

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 672 · function

```
Chaos::FParticleNonFrequentData::FParticleNonFrequentData()
```

AST · строки 672–675

```
673 Пустое тело функции.
```

<a id="sym-1409846"></a>

## Chaos::FParticleNonFrequentData::Serialize

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 677 · function

```
void Chaos::FParticleNonFrequentData::Serialize(FChaosArchive & Ar)
```

Передаёт управление Ar.SerializePtr с аргументами MGeometry. Сам вызов записан как отдельная инструкция.

AST · строки 677–680

```
679 Вызывает Ar.SerializePtr(MGeometry)
```

<a id="sym-1409847"></a>

## Chaos::FParticleNonFrequentData::CopyFrom

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 683 · function

```
void Chaos::FParticleNonFrequentData::CopyFrom(const TOther & Other)
```

AST · строки 683–696

```
685 Вызывает SetGeometry(Other.GetGeometry())
686 Вызывает SetUniqueIdx(Other.UniqueIdx())
687 Вызывает SetSpatialIdx(Other.SpatialIdx())
690 Вызывает SetResimType(Other.ResimType())
691 Вызывает SetEnabledDuringResim(Other.EnabledDuringResim())
693 Ветка препроцессора — #if CHAOS_DEBUG_NAME
694   Вызывает SetDebugName(Other.DebugName())
```

<a id="sym-1409848"></a>

## Chaos::FParticleNonFrequentData::IsEqual

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 699 · function

```
bool Chaos::FParticleNonFrequentData::IsEqual(const TOther & Other) const
```

AST · строки 699–704

```
701 Возвращает GetGeometry() == Other.GetGeometry() && UniqueIdx() == Other.UniqueIdx() && SpatialIdx() == Other.SpatialIdx()
```

<a id="sym-1409849"></a>

## Chaos::FParticleNonFrequentData::IsNearlyEqual

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 707 · function

```
bool Chaos::FParticleNonFrequentData::IsNearlyEqual(const TOther & Other,FReal Leniency=UE_KINDA_SMALL_NUMBER) const
```

Возвращает результат IsEqual с аргументами Other. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 707–711

```
710 Возвращает IsEqual(Other)
```

<a id="sym-1409850"></a>

## Chaos::FParticleNonFrequentData::operator ==

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 713 · function

```
bool Chaos::FParticleNonFrequentData::operator ==(const FParticleNonFrequentData & Other) const
```

Возвращает результат IsEqual с аргументами Other. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 713–716

```
715 Возвращает IsEqual(Other)
```

<a id="sym-1409851"></a>

## Chaos::FParticleNonFrequentData::AccessGeometryDangerous

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 720 · function

```
FImplicitObject * Chaos::FParticleNonFrequentData::AccessGeometryDangerous()
```

AST · строки 720–720

```
720 Возвращает const_cast<FImplicitObject*>(MGeometry.GetReference())
```

<a id="sym-1409852"></a>

## Chaos::FParticleNonFrequentData::GetGeometry

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 722 · function

```
const FImplicitObjectRef Chaos::FParticleNonFrequentData::GetGeometry() const
```

Возвращает результат MGeometry.GetReference без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 722–722

```
722 Возвращает MGeometry.GetReference()
```

<a id="sym-1409853"></a>

## Chaos::FParticleNonFrequentData::SetGeometry

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 723 · function

```
void Chaos::FParticleNonFrequentData::SetGeometry(const FImplicitObjectPtr & InGeometry)
```

Выполняет присваивание MGeometry из InGeometry. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 723–723

```
723 Записывает в MGeometry значение InGeometry
```

<a id="sym-1409854"></a>

## Chaos::FParticleNonFrequentData::Geometry

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 726 · function

```
TSerializablePtr<FImplicitObject> Chaos::FParticleNonFrequentData::Geometry() const
```

AST · строки 726–726

```
726 Вызывает check(false)
726 Возвращает TSerializablePtr<FImplicitObject>()
```

<a id="sym-1409855"></a>

## Chaos::FParticleNonFrequentData::SharedGeometryLowLevel

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 729 · function

```
const TSharedPtr<const FImplicitObject,ESPMode::ThreadSafe> & Chaos::FParticleNonFrequentData::SharedGeometryLowLevel() const
```

Границы Ctags · строки 729–729

```
729 Вызывает check(false)
729 Объявляет — static TSharedPtr<const FImplicitObject, ESPMode::ThreadSafe> DummyPtr(nullptr);
729 Возвращает DummyPtr
```

<a id="sym-1409856"></a>

## Chaos::FParticleNonFrequentData::SetGeometry

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 732 · function

```
void Chaos::FParticleNonFrequentData::SetGeometry(const TSharedPtr<const FImplicitObject,ESPMode::ThreadSafe> & InGeometry)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 732–732

```
732 Вызывает check(false)
```

<a id="sym-1409857"></a>

## Chaos::FParticleNonFrequentData::UniqueIdx

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 734 · function

```
const FUniqueIdx & Chaos::FParticleNonFrequentData::UniqueIdx() const
```

Границы Ctags · строки 734–734

```
734 Возвращает MUniqueIdx
```

<a id="sym-1409858"></a>

## Chaos::FParticleNonFrequentData::SetUniqueIdx

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 735 · function

```
void Chaos::FParticleNonFrequentData::SetUniqueIdx(FUniqueIdx InIdx)
```

Выполняет присваивание MUniqueIdx из InIdx. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 735–735

```
735 Записывает в MUniqueIdx значение InIdx
```

<a id="sym-1409859"></a>

## Chaos::FParticleNonFrequentData::SpatialIdx

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 737 · function

```
FSpatialAccelerationIdx Chaos::FParticleNonFrequentData::SpatialIdx() const
```

AST · строки 737–737

```
737 Возвращает MSpatialIdx
```

<a id="sym-1409860"></a>

## Chaos::FParticleNonFrequentData::SetSpatialIdx

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 738 · function

```
void Chaos::FParticleNonFrequentData::SetSpatialIdx(FSpatialAccelerationIdx InIdx)
```

Выполняет присваивание MSpatialIdx из InIdx. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 738–738

```
738 Записывает в MSpatialIdx значение InIdx
```

<a id="sym-1409861"></a>

## Chaos::FParticleNonFrequentData::ResimType

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 740 · function

```
EResimType Chaos::FParticleNonFrequentData::ResimType() const
```

AST · строки 740–740

```
740 Возвращает MResimType
```

<a id="sym-1409862"></a>

## Chaos::FParticleNonFrequentData::SetResimType

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 742 · function

```
void Chaos::FParticleNonFrequentData::SetResimType(EResimType InType)
```

Выполняет присваивание MResimType из InType. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 742–745

```
744 Записывает в MResimType значение InType
```

<a id="sym-1409863"></a>

## Chaos::FParticleNonFrequentData::SetParticleID

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 747 · function

```
void Chaos::FParticleNonFrequentData::SetParticleID(const FParticleID & ParticleID)
```

Выполняет присваивание MParticleID из ParticleID. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 747–750

```
749 Записывает в MParticleID значение ParticleID
```

<a id="sym-1409864"></a>

## Chaos::FParticleNonFrequentData::ParticleID

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 752 · function

```
const FParticleID & Chaos::FParticleNonFrequentData::ParticleID() const
```

Границы Ctags · строки 752–752

```
752 Возвращает MParticleID
```

<a id="sym-1409865"></a>

## Chaos::FParticleNonFrequentData::EnabledDuringResim

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 754 · function

```
bool Chaos::FParticleNonFrequentData::EnabledDuringResim() const
```

AST · строки 754–754

```
754 Возвращает MEnabledDuringResim
```

<a id="sym-1409866"></a>

## Chaos::FParticleNonFrequentData::SetEnabledDuringResim

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 755 · function

```
void Chaos::FParticleNonFrequentData::SetEnabledDuringResim(bool bEnabledDuringResim)
```

Выполняет присваивание MEnabledDuringResim из bEnabledDuringResim. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 755–755

```
755 Записывает в MEnabledDuringResim значение bEnabledDuringResim
```

<a id="sym-1409867"></a>

## Chaos::FParticleNonFrequentData::DebugName

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 758 · function

```
const TSharedPtr<FString,ESPMode::ThreadSafe> & Chaos::FParticleNonFrequentData::DebugName() const
```

Границы Ctags · строки 758–758

```
758 Возвращает MDebugName
```

<a id="sym-1409868"></a>

## Chaos::FParticleNonFrequentData::SetDebugName

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 759 · function

```
void Chaos::FParticleNonFrequentData::SetDebugName(const TSharedPtr<FString,ESPMode::ThreadSafe> & InName)
```

Выполняет присваивание MDebugName из InName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 759–759

```
759 Записывает в MDebugName значение InName
```

<a id="sym-1409869"></a>

## Chaos::operator <<

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 773 · function

```
FChaosArchive & Chaos::operator <<(FChaosArchive & Ar,FParticleNonFrequentData & Data)
```

Границы Ctags · строки 773–777

```
775 Вызывает Data.Serialize(Ar)
776 Возвращает Ar
```

<a id="sym-1409870"></a>

## Chaos::FCollisionData::FCollisionData

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 792 · function

```
Chaos::FCollisionData::FCollisionData()
```

AST · строки 792–799

```
793 Инициализирует — : UserData(nullptr) , CollisionTraceType(EChaosCollisionTraceFlag::Chaos_CTF_UseDefault) , bSimCollision(true) , bQueryCollision(true) , bIsProbe(false)
798 Пустое тело функции.
```

<a id="sym-1409871"></a>

## Chaos::FCollisionData::FCollisionData

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 802 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS Chaos::FCollisionData::FCollisionData(const FCollisionData & Rhs)
```

Явное объявление · строки 802–802

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1409872"></a>

## Chaos::FCollisionData::FCollisionData

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 803 · prototype

```
Chaos::FCollisionData::FCollisionData(FCollisionData & Rhs)
```

Явное объявление · строки 803–803

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1409873"></a>

## Chaos::FCollisionData::operator =

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 805 · prototype

```
FCollisionData & Chaos::FCollisionData::operator =(const FCollisionData & Rhs)
```

Явное объявление · строки 805–805

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1409874"></a>

## Chaos::FCollisionData::operator =

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 806 · prototype

```
FCollisionData & Chaos::FCollisionData::operator =(FCollisionData && Rhs)
```

Явное объявление · строки 806–806

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1409875"></a>

## Chaos::FCollisionData::GetQueryData

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 809 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS UE_INTERNAL FCollisionFilterData Chaos::FCollisionData::GetQueryData() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1409876"></a>

## Chaos::FCollisionData::SetQueryData

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 810 · prototype

```
UE_INTERNAL void Chaos::FCollisionData::SetQueryData(const FCollisionFilterData & InQueryData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1409877"></a>

## Chaos::FCollisionData::GetSimData

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 811 · prototype

```
UE_INTERNAL FCollisionFilterData Chaos::FCollisionData::GetSimData() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1409878"></a>

## Chaos::FCollisionData::SetSimData

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 812 · prototype

```
UE_INTERNAL void Chaos::FCollisionData::SetSimData(const FCollisionFilterData & InSimData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1409879"></a>

## Chaos::FCollisionData::GetShapeFilterData

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 814 · prototype

```
Chaos::Filter::FShapeFilterData Chaos::FCollisionData::GetShapeFilterData() const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398190)

<a id="sym-1409880"></a>

## Chaos::FCollisionData::SetShapeFilterData

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 815 · prototype

```
void Chaos::FCollisionData::SetShapeFilterData(const Chaos::Filter::FShapeFilterData & ShapeFilter)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398191)

<a id="sym-1409881"></a>

## Chaos::FCollisionData::GetFilterInstanceData

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 817 · prototype

```
Chaos::Filter::FInstanceData Chaos::FCollisionData::GetFilterInstanceData() const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398192)

<a id="sym-1409882"></a>

## Chaos::FCollisionData::SetFilterInstanceData

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 818 · prototype

```
void Chaos::FCollisionData::SetFilterInstanceData(const Chaos::Filter::FInstanceData & InstanceData)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398193)

<a id="sym-1409883"></a>

## Chaos::FCollisionData::GetCombinedShapeFilterData

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 820 · prototype

```
Chaos::Filter::FCombinedShapeFilterData Chaos::FCollisionData::GetCombinedShapeFilterData() const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398194)

<a id="sym-1409884"></a>

## Chaos::FCollisionData::SetCombinedShapeFilterData

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 821 · prototype

```
void Chaos::FCollisionData::SetCombinedShapeFilterData(const Chaos::Filter::FCombinedShapeFilterData & CombinedShapeFilter)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398195)

<a id="sym-1409885"></a>

## Chaos::FCollisionData::HasCollisionData

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 823 · function

```
bool Chaos::FCollisionData::HasCollisionData() const
```

AST · строки 823–823

```
823 Возвращает bSimCollision || bQueryCollision
```

<a id="sym-1409886"></a>

## Chaos::FCollisionData::HasQueryOnlyData

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 824 · function

```
bool Chaos::FCollisionData::HasQueryOnlyData() const
```

AST · строки 824–824

```
824 Возвращает !bSimCollision && bQueryCollision
```

<a id="sym-1409887"></a>

## Chaos::FCollisionData::Serialize

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 826 · function

```
void Chaos::FCollisionData::Serialize(FChaosArchive & Ar)
```

AST с фрагментами · строки 826–910

```
828 Вызывает Ar.UsingCustomVersion(FExternalPhysicsCustomObjectVersion::GUID)
829 Вызывает Ar.UsingCustomVersion(FExternalPhysicsMaterialCustomObjectVersion::GUID)
830 Вызывает Ar.UsingCustomVersion(FFortniteSeasonBranchObjectVersion::GUID)
831 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
833 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::CollisionFilter64Bit)
836 Объявляет — FCollisionFilterData OldQueryData, OldSimData;
837 Если (Ar.IsLoading())
839   Операция — Ar << OldQueryData
840   Операция — Ar << OldSimData
841   Объявляет — const Chaos::Filter::FCombinedShapeFilterData CombinedFilter = Chaos::Filter::FShapeFilterBuilder::LoadFromLegacySerialization(OldQueryData, OldSimData);
842   Вызывает SetCombinedShapeFilterData(CombinedFilter)
844 Иначе
846   Объявляет — Chaos::Filter::FCombinedShapeFilterData CombinedFilter = GetCombinedShapeFilterData();
847   Вызывает Chaos::Filter::FShapeFilterBuilder::GetLegacyShapeFilter(CombinedFilter, OldQueryData, OldSimData)
848   Операция — Ar << OldQueryData
849   Операция — Ar << OldSimData
852 Операция — else { Chaos::Filter::FInstanceData InstanceData; Chaos::Filter::FShapeFilterData FilterData; if (Ar.IsLoading()) { Ar << InstanceData; Ar << FilterData; SetFilterInstanceData(InstanceData); SetShapeFilterData(FilterData); } else { InstanceData = GetFilterInstanceData(); FilterData = GetShapeFilterData(); Ar << InstanceData; Ar << FilterData; } }
871 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS if (Ar.CustomVer(FExternalPhysicsCustomObjectVersion::GUID) >= FExternalPhysicsCustomObjectVersion::AddShapeSimAndQueryCollisionEnabled)
875 Объявляет — int8 EnableSim = bSimCollision;
876 Объявляет — int8 EnableQuery = bQueryCollision;
877 Операция — Ar << EnableSim
878 Операция — Ar << EnableQuery
879 Записывает в bSimCollision значение EnableSim
880 Записывает в bQueryCollision значение EnableQuery
882 Объявляет — else if (Ar.CustomVer(FExternalPhysicsCustomObjectVersion::GUID) >= FExternalPhysicsCustomObjectVersion::AddShapeCollisionDisable)
884 Объявляет — bool Disable = !bSimCollision;
885 Операция — Ar << Disable
886 Записывает в bSimCollision значение !Disable
889 Если (Ar.CustomVer(FExternalPhysicsCustomObjectVersion::GUID) >= FExternalPhysicsCustomObjectVersion::SerializePerShapeDataSimulateFlag && Ar.CustomVer(FExternalPhysicsCustomObjectVersion::GUID) < FExternalPhysicsCustomObjectVersion::RemoveShapeSimAndQueryDuplicateRepresentations)
892   Объявляет — bool Simulate = bSimCollision;
893   Операция — Ar << Simulate
894   Записывает в bSimCollision значение Simulate
897 Если (Ar.CustomVer(FExternalPhysicsCustomObjectVersion::GUID) >= FExternalPhysicsCustomObjectVersion::SerializeCollisionTraceType)
899   Объявляет — int32 Data = (int32)CollisionTraceType;
900   Операция — Ar << Data
901   Записывает в CollisionTraceType значение (EChaosCollisionTraceFlag)Data
904 Если (Ar.CustomVer(FFortniteSeasonBranchObjectVersion::GUID) >= FFortniteSeasonBranchObjectVersion::AddShapeIsProbe)
906   Объявляет — int8 IsProbe = bIsProbe;
907   Операция — Ar << IsProbe
908   Записывает в bIsProbe значение IsProbe
```

<a id="sym-1409888"></a>

## Chaos::operator <<

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 913 · function

```
FChaosArchive & Chaos::operator <<(FChaosArchive & Ar,FCollisionData & Data)
```

Границы Ctags · строки 913–918

```
916 Вызывает Data.Serialize(Ar)
917 Возвращает Ar
```

<a id="sym-1409889"></a>

## Chaos::FMaterialData::Serialize

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 927 · function

```
void Chaos::FMaterialData::Serialize(FChaosArchive & Ar)
```

AST · строки 927–941

```
929 Вызывает Ar.UsingCustomVersion(FExternalPhysicsCustomObjectVersion::GUID)
930 Вызывает Ar.UsingCustomVersion(FExternalPhysicsMaterialCustomObjectVersion::GUID)
932 Если (Ar.CustomVer(FExternalPhysicsCustomObjectVersion::GUID) >= FExternalPhysicsCustomObjectVersion::AddedMaterialManager)
934   Операция — Ar << Materials
937 Если (Ar.CustomVer(FExternalPhysicsMaterialCustomObjectVersion::GUID) >= FExternalPhysicsMaterialCustomObjectVersion::AddedMaterialMasks)
939   Операция — Ar << MaterialMasks << MaterialMaskMaps << MaterialMaskMapMaterials
```

<a id="sym-1409890"></a>

## Chaos::operator <<

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 944 · function

```
FChaosArchive & Chaos::operator <<(FChaosArchive & Ar,FMaterialData & Data)
```

Границы Ctags · строки 944–949

```
947 Вызывает Data.Serialize(Ar)
948 Возвращает Ar
```

<a id="sym-1409891"></a>

## Chaos::ChaosPropertyToFlag

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 969 · function

```
EChaosPropertyFlags Chaos::ChaosPropertyToFlag(EChaosProperty Prop)
```

AST · строки 969–978

```
971 Выбор ветви — switch(Prop)
973   Операция — #define CHAOS_PROPERTY(PropName, Type, ProxyType) case EChaosProperty::PropName: return EChaosPropertyFlags::PropName;
974   Операция — #include "ParticleProperties.inl"
975   Операция — #undef CHAOS_PROPERTY
976   Ветка default
976     Возвращает (EChaosPropertyFlags)0
```

<a id="sym-1409892"></a>

## Chaos::ShapePropToFlag

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 999 · function

```
EShapeFlags Chaos::ShapePropToFlag(EShapeProperty Prop)
```

AST · строки 999–1008

```
1001 Выбор ветви — switch(Prop)
1003   Операция — #define SHAPE_PROPERTY(PropName, Type) case EShapeProperty::PropName: return EShapeFlags::PropName;
1004   Операция — #include "ShapeProperties.inl"
1005   Операция — #undef SHAPE_PROPERTY
1006   Ветка default
1006     Возвращает (EShapeFlags)0
```

<a id="sym-1409893"></a>

## Chaos::TDirtyFlags::TDirtyFlags

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 1014 · function

```
Chaos::TDirtyFlags::TDirtyFlags()
```

AST · строки 1014–1014

```
1014 Инициализирует — : Bits(0)
1014 Пустое тело функции.
```

<a id="sym-1409894"></a>

## Chaos::TDirtyFlags::IsDirty

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 1016 · function

```
bool Chaos::TDirtyFlags::IsDirty() const
```

Результат определяет оператор != для левого операнда Bits и правого операнда 0.

AST · строки 1016–1019

```
1018 Возвращает Bits != 0
```

<a id="sym-1409895"></a>

## Chaos::TDirtyFlags::IsDirty

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 1021 · function

```
bool Chaos::TDirtyFlags::IsDirty(const FlagsType CheckBits) const
```

AST · строки 1021–1024

```
1023 Возвращает (Bits & (int32)CheckBits) != 0
```

<a id="sym-1409896"></a>

## Chaos::TDirtyFlags::IsDirty

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 1026 · function

```
bool Chaos::TDirtyFlags::IsDirty(const int32 CheckBits) const
```

AST · строки 1026–1029

```
1028 Возвращает (Bits & CheckBits) != 0
```

<a id="sym-1409897"></a>

## Chaos::TDirtyFlags::MarkDirty

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 1031 · function

```
void Chaos::TDirtyFlags::MarkDirty(const FlagsType DirtyBits)
```

AST · строки 1031–1034

```
1033 Обновляет Bits операцией |= с (int32)DirtyBits
```

<a id="sym-1409898"></a>

## Chaos::TDirtyFlags::MarkClean

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 1036 · function

```
void Chaos::TDirtyFlags::MarkClean(const FlagsType CleanBits)
```

AST · строки 1036–1039

```
1038 Обновляет Bits операцией &= с ~(int32)CleanBits
```

<a id="sym-1409899"></a>

## Chaos::TDirtyFlags::Clear

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 1041 · function

```
void Chaos::TDirtyFlags::Clear()
```

Выполняет присваивание Bits из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1041–1044

```
1043 Записывает в Bits значение 0
```

<a id="sym-1409900"></a>

## Chaos::TDirtyFlags::IsClean

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 1046 · function

```
bool Chaos::TDirtyFlags::IsClean() const
```

Результат определяет оператор == для левого операнда Bits и правого операнда 0.

AST · строки 1046–1049

```
1048 Возвращает Bits == 0
```

<a id="sym-1409901"></a>

## Chaos::TDirtyFlags::GetBits

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 1051 · function

```
int32 Chaos::TDirtyFlags::GetBits() const
```

AST · строки 1051–1054

```
1053 Возвращает Bits
```

<a id="sym-1409902"></a>

## Chaos::TDirtyFlags::SetBits

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 1056 · function

```
void Chaos::TDirtyFlags::SetBits(const int32 BitsIn)
```

Выполняет присваивание Bits из BitsIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1056–1059

```
1058 Записывает в Bits значение BitsIn
```

<a id="sym-1409903"></a>

## Chaos::TDirtyElementPool::GetElement

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 1078 · function

```
const T & Chaos::TDirtyElementPool::GetElement(int32 Idx) const
```

Возвращает результат индексирования Elements значением Idx. Проверка допустимости индекса внутри оператора [] зависит от типа Elements.

Границы Ctags · строки 1078–1078

```
1078 Возвращает Elements[Idx]
```

<a id="sym-1409904"></a>

## Chaos::TDirtyElementPool::GetElement

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 1079 · function

```
T & Chaos::TDirtyElementPool::GetElement(int32 Idx)
```

Возвращает результат индексирования Elements значением Idx. Проверка допустимости индекса внутри оператора [] зависит от типа Elements.

Границы Ctags · строки 1079–1079

```
1079 Возвращает Elements[Idx]
```

<a id="sym-1409905"></a>

## Chaos::TDirtyElementPool::Reset

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 1081 · function

```
void Chaos::TDirtyElementPool::Reset(int32 Idx)
```

AST · строки 1081–1084

```
1083 Записывает в Elements[Idx] значение T()
```

<a id="sym-1409906"></a>

## Chaos::TDirtyElementPool::SetNum

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 1086 · function

```
void Chaos::TDirtyElementPool::SetNum(int32 Num)
```

Передаёт управление Elements.SetNum с аргументами Num. Сам вызов записан как отдельная инструкция.

AST · строки 1086–1089

```
1088 Вызывает Elements.SetNum(Num)
```

<a id="sym-1409907"></a>

## Chaos::TDirtyElementPool::Num

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 1091 · function

```
int32 Chaos::TDirtyElementPool::Num() const
```

Возвращает результат Elements.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1091–1094

```
1093 Возвращает Elements.Num()
```

<a id="sym-1409908"></a>

## Chaos::FDirtyProxiesBucketInfo::Reset

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 1109 · function

```
void Chaos::FDirtyProxiesBucketInfo::Reset()
```

AST · строки 1109–1113

```
1111 Цикл — for (int32 Idx = 0; Idx < (uint32)EPhysicsProxyType::Count; ++Idx)
1111   Записывает в Num[Idx] значение 0
1112 Записывает в TotalNum значение 0
```

<a id="sym-1409909"></a>

## Chaos::FDirtyProxiesBucketInfo::GetBucketIdx

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 1115 · function

```
void Chaos::FDirtyProxiesBucketInfo::GetBucketIdx(int32 Idx,int32 & OutBucketIdx,int32 & InnerIdx) const
```

AST · строки 1115–1133

```
1117 Объявляет — int32 Remaining = Idx;
1118 Цикл — for (int32 BucketIdx = 0; BucketIdx < (uint32)EPhysicsProxyType::Count; ++BucketIdx)
1120   Если (Remaining < Num[BucketIdx])
1122     Записывает в InnerIdx значение Remaining
1123     Записывает в OutBucketIdx значение BucketIdx
1124     Завершает вызов без значения
1126   Иначе
1128     Обновляет Remaining операцией -= с Num[BucketIdx]
1132 Вызывает check(false)
```

<a id="sym-1409910"></a>

## Chaos::FDirtyPropertiesManager::PrepareBuckets

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 1141 · function

```
void Chaos::FDirtyPropertiesManager::PrepareBuckets(const FDirtyProxiesBucketInfo & DirtyProxiesBucketInfo)
```

AST · строки 1141–1146

```
1143 Операция — #define CHAOS_PROPERTY(PropName, Type, ProxyType) PropName##Pool.SetNum(DirtyProxiesBucketInfo.Num[(uint32)ProxyType]);
1144 Операция — #include "ParticleProperties.inl"
1145 Операция — #undef CHAOS_PROPERTY
```

<a id="sym-1409911"></a>

## Chaos::FDirtyPropertiesManager::SetNumShapes

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 1148 · function

```
void Chaos::FDirtyPropertiesManager::SetNumShapes(int32 NumShapes)
```

AST · строки 1148–1153

```
1150 Операция — #define SHAPE_PROPERTY(PropName, Type) PropName##ShapePool.SetNum(NumShapes);
1151 Операция — #include "ShapeProperties.inl"
1152 Операция — #undef SHAPE_PROPERTY
```

<a id="sym-1409912"></a>

## Chaos::FDirtyPropertiesManager::GetChaosPropertyPool

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 1156 · function

```
TDirtyElementPool<T> & Chaos::FDirtyPropertiesManager::GetChaosPropertyPool()
```

Границы Ctags · строки 1156–1168

```
1158 Выбор ветви — switch(PropName)
1160   Операция — #define CHAOS_PROPERTY(PropName, Type, ProxyType) case EChaosProperty::PropName: return (TDirtyElementPool<T>&)PropName##Pool;
1161   Операция — #include "ParticleProperties.inl"
1162   Операция — #undef CHAOS_PROPERTY
1163   Ветка default
1163     Вызывает check(false)
1166 Объявляет — static TDirtyElementPool<T> ErrorPool;
1167 Возвращает ErrorPool
```

<a id="sym-1409913"></a>

## Chaos::FDirtyPropertiesManager::GetChaosPropertyPool

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 1171 · function

```
const TDirtyElementPool<T> & Chaos::FDirtyPropertiesManager::GetChaosPropertyPool() const
```

Границы Ctags · строки 1171–1183

```
1173 Выбор ветви — switch(PropName)
1175   Операция — #define CHAOS_PROPERTY(PropName, Type, ProxyType) case EChaosProperty::PropName: return (TDirtyElementPool<T>&)PropName##Pool;
1176   Операция — #include "ParticleProperties.inl"
1177   Операция — #undef CHAOS_PROPERTY
1178   Ветка default
1178     Вызывает check(false)
1181 Объявляет — static TDirtyElementPool<T> ErrorPool;
1182 Возвращает ErrorPool
```

<a id="sym-1409914"></a>

## Chaos::FDirtyPropertiesManager::GetShapePool

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 1186 · function

```
TDirtyElementPool<T> & Chaos::FDirtyPropertiesManager::GetShapePool()
```

Границы Ctags · строки 1186–1198

```
1188 Выбор ветви — switch(PropName)
1190   Операция — #define SHAPE_PROPERTY(PropName, Type) case EShapeProperty::PropName: return (TDirtyElementPool<T>&)PropName##ShapePool;
1191   Операция — #include "ShapeProperties.inl"
1192   Операция — #undef SHAPE_PROPERTY
1193   Ветка default
1193     Вызывает check(false)
1196 Объявляет — static TDirtyElementPool<T> ErrorPool;
1197 Возвращает ErrorPool
```

<a id="sym-1409915"></a>

## Chaos::FDirtyPropertiesManager::GetShapePool

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 1201 · function

```
const TDirtyElementPool<T> & Chaos::FDirtyPropertiesManager::GetShapePool() const
```

Границы Ctags · строки 1201–1213

```
1203 Выбор ветви — switch(PropName)
1205   Операция — #define SHAPE_PROPERTY(PropName, Type) case EShapeProperty::PropName: return (TDirtyElementPool<T>&)PropName##ShapePool;
1206   Операция — #include "ShapeProperties.inl"
1207   Операция — #undef SHAPE_PROPERTY
1208   Ветка default
1208     Вызывает check(false)
1211 Объявляет — static TDirtyElementPool<T> ErrorPool;
1212 Возвращает ErrorPool
```

<a id="sym-1409916"></a>

## Chaos::FDirtyChaosProperties::SetParticleBufferType

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 1231 · function

```
void Chaos::FDirtyChaosProperties::SetParticleBufferType(EParticleType Type)
```

Выполняет присваивание ParticleBufferType из Type. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1231–1234

```
1233 Записывает в ParticleBufferType значение Type
```

<a id="sym-1409917"></a>

## Chaos::FDirtyChaosProperties::GetParticleBufferType

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 1238 · function

```
EParticleType Chaos::FDirtyChaosProperties::GetParticleBufferType() const
```

AST · строки 1238–1241

```
1240 Возвращает ParticleBufferType
```

<a id="sym-1409918"></a>

## Chaos::FDirtyChaosProperties::SetFlags

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 1243 · function

```
void Chaos::FDirtyChaosProperties::SetFlags(FDirtyChaosPropertyFlags InFlags)
```

Выполняет присваивание Flags из InFlags. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1243–1246

```
1245 Записывает в Flags значение InFlags
```

<a id="sym-1409919"></a>

## Chaos::FDirtyChaosProperties::GetFlags

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 1248 · function

```
FDirtyChaosPropertyFlags Chaos::FDirtyChaosProperties::GetFlags() const
```

AST · строки 1248–1251

```
1250 Возвращает Flags
```

<a id="sym-1409920"></a>

## Chaos::FDirtyChaosProperties::DirtyFlag

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 1253 · function

```
void Chaos::FDirtyChaosProperties::DirtyFlag(EChaosPropertyFlags Flag)
```

Передаёт управление Flags.MarkDirty с аргументами Flag. Сам вызов записан как отдельная инструкция.

AST · строки 1253–1256

```
1255 Вызывает Flags.MarkDirty(Flag)
```

<a id="sym-1409921"></a>

## Chaos::FDirtyChaosProperties::SyncRemote

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 1259 · function

```
void Chaos::FDirtyChaosProperties::SyncRemote(FDirtyPropertiesManager & Manager,int32 Idx,const T & Val) const
```

AST · строки 1259–1265

```
1261 Если (Flags.IsDirty(ChaosPropertyToFlag(PropName)))
1263   Записывает в Manager.GetChaosPropertyPool<T,PropName>().GetElement(Idx) значение Val
```

<a id="sym-1409922"></a>

## Chaos::FDirtyChaosProperties::Clear

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 1267 · function

```
void Chaos::FDirtyChaosProperties::Clear(FDirtyPropertiesManager & Manager,int32 Idx)
```

AST · строки 1267–1273

```
1269 Операция — #define CHAOS_PROPERTY(PropName, Type, ProxyType) ClearHelper<Type, EChaosProperty::PropName>(Manager, Idx);
1270 Операция — #include "ParticleProperties.inl"
1271 Операция — #undef CHAOS_PROPERTY
1272 Вызывает Flags.Clear()
```

<a id="sym-1409923"></a>

## Chaos::FDirtyChaosProperties::IsDirty

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 1275 · function

```
bool Chaos::FDirtyChaosProperties::IsDirty(EChaosPropertyFlags InBits) const
```

Возвращает результат Flags.IsDirty с аргументами InBits. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1275–1278

```
1277 Возвращает Flags.IsDirty(InBits)
```

<a id="sym-1409924"></a>

## Chaos::FDirtyChaosProperties::MoveData

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 1280 · function

```
void Chaos::FDirtyChaosProperties::MoveData(FDirtyPropertiesManager & Manager,int32 FromIdx,int32 ToIdx)
```

AST · строки 1280–1285

```
1282 Операция — #define CHAOS_PROPERTY(PropName, Type, ProxyType) MoveDataHelper<Type, EChaosProperty::PropName>(Manager, FromIdx, ToIdx);
1283 Операция — #include "ParticleProperties.inl"
1284 Операция — #undef CHAOS_PROPERTY
```

<a id="sym-1409925"></a>

## Chaos::FDirtyChaosProperties::ReadImp

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 1300 · function

```
const T & Chaos::FDirtyChaosProperties::ReadImp(const FDirtyPropertiesManager & Manager,int32 Idx) const
```

Границы Ctags · строки 1300–1304

```
1302 Вызывает ensure(Flags.IsDirty(ChaosPropertyToFlag(PropName)))
1303 Возвращает Manager.GetChaosPropertyPool<T,PropName>().GetElement(Idx)
```

<a id="sym-1409926"></a>

## Chaos::FDirtyChaosProperties::ClearHelper

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 1307 · function

```
void Chaos::FDirtyChaosProperties::ClearHelper(FDirtyPropertiesManager & Manager,int32 Idx)
```

AST · строки 1307–1313

```
1309 Если (Flags.IsDirty(ChaosPropertyToFlag(PropName)))
1311   Вызывает Manager.GetChaosPropertyPool<T, PropName>().Reset(Idx)
```

<a id="sym-1409927"></a>

## Chaos::FDirtyChaosProperties::MoveDataHelper

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 1316 · function

```
void Chaos::FDirtyChaosProperties::MoveDataHelper(FDirtyPropertiesManager & Manager,int32 FromIdx,int32 ToIdx)
```

AST · строки 1316–1323

```
1318 Если (Flags.IsDirty(ChaosPropertyToFlag(PropName)))
1320   Записывает в Manager.GetChaosPropertyPool<T, PropName>().GetElement(ToIdx) значение Manager.GetChaosPropertyPool<T, PropName>().GetElement(FromIdx)
1321   Вызывает Manager.GetChaosPropertyPool<T, PropName>().Reset(FromIdx)
```

<a id="sym-1409928"></a>

## Chaos::FShapeDirtyData::FShapeDirtyData

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 1330 · function

```
Chaos::FShapeDirtyData::FShapeDirtyData(int32 InShapeIdx)
```

AST · строки 1330–1334

```
1331 Инициализирует — : ShapeIdx(InShapeIdx)
1332 Пустое тело функции.
```

<a id="sym-1409929"></a>

## Chaos::FShapeDirtyData::GetShapeIdx

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 1336 · function

```
int32 Chaos::FShapeDirtyData::GetShapeIdx() const
```

AST · строки 1336–1336

```
1336 Возвращает ShapeIdx
```

<a id="sym-1409930"></a>

## Chaos::FShapeDirtyData::SetFlags

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 1338 · function

```
void Chaos::FShapeDirtyData::SetFlags(FShapeDirtyFlags InFlags)
```

Выполняет присваивание Flags из InFlags. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1338–1341

```
1340 Записывает в Flags значение InFlags
```

<a id="sym-1409931"></a>

## Chaos::FShapeDirtyData::SyncRemote

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 1344 · function

```
void Chaos::FShapeDirtyData::SyncRemote(FDirtyPropertiesManager & Manager,int32 Idx,const T & Val) const
```

AST · строки 1344–1350

```
1346 Если (Flags.IsDirty(ShapePropToFlag(PropName)))
1348   Записывает в Manager.GetShapePool<T,PropName>().GetElement(Idx) значение Val
```

<a id="sym-1409932"></a>

## Chaos::FShapeDirtyData::IsDirty

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 1353 · function

```
bool Chaos::FShapeDirtyData::IsDirty() const
```

AST · строки 1353–1356

```
1355 Возвращает Flags.IsDirty(ShapePropToFlag(PropName))
```

<a id="sym-1409933"></a>

## Chaos::FShapeDirtyData::Clear

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 1358 · function

```
void Chaos::FShapeDirtyData::Clear(FDirtyPropertiesManager & Manager,int32 Idx)
```

AST · строки 1358–1364

```
1360 Операция — #define SHAPE_PROPERTY(PropName, Type) ClearHelper<Type, EShapeProperty::PropName>(Manager, Idx);
1361 Операция — #include "ShapeProperties.inl"
1362 Операция — #undef SHAPE_PROPERTY
1363 Вызывает Flags.Clear()
```

<a id="sym-1409934"></a>

## Chaos::FShapeDirtyData::ReadImp

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 1379 · function

```
const T & Chaos::FShapeDirtyData::ReadImp(const FDirtyPropertiesManager & Manager,int32 Idx) const
```

Границы Ctags · строки 1379–1383

```
1381 Вызывает ensure(Flags.IsDirty(ShapePropToFlag(PropName)))
1382 Возвращает Manager.GetShapePool<T,PropName>().GetElement(Idx)
```

<a id="sym-1409935"></a>

## Chaos::FShapeDirtyData::ClearHelper

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 1386 · function

```
void Chaos::FShapeDirtyData::ClearHelper(FDirtyPropertiesManager & Manager,int32 Idx)
```

AST · строки 1386–1392

```
1388 Если (Flags.IsDirty(ShapePropToFlag(PropName)))
1390   Вызывает Manager.GetShapePool<T,PropName>().Reset(Idx)
```

<a id="sym-1409936"></a>

## Chaos::TPropertyPool::AddElement

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 1405 · function

```
T & Chaos::TPropertyPool::AddElement(FPropertyIdx & OutIdx)
```

Границы Ctags · строки 1405–1417

```
1407 Если (FreeList.Num())
1409   Записывает в OutIdx значение FreeList.Pop()
1410   Возвращает Elements[OutIdx]
1412 Иначе
1414   Записывает в OutIdx значение Elements.AddDefaulted(1)
1415   Возвращает Elements[OutIdx]
```

<a id="sym-1409937"></a>

## Chaos::TPropertyPool::RemoveElement

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 1419 · function

```
void Chaos::TPropertyPool::RemoveElement(const FPropertyIdx Idx)
```

AST · строки 1419–1423

```
1421 Записывает в Elements[Idx] значение T()
1422 Вызывает FreeList.Push(Idx)
```

<a id="sym-1409938"></a>

## Chaos::TPropertyPool::GetElement

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 1425 · function

```
T & Chaos::TPropertyPool::GetElement(const FPropertyIdx Idx)
```

Возвращает результат индексирования Elements значением Idx. Проверка допустимости индекса внутри оператора [] зависит от типа Elements.

Границы Ctags · строки 1425–1428

```
1427 Возвращает Elements[Idx]
```

<a id="sym-1409939"></a>

## Chaos::TPropertyPool::GetElement

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 1430 · function

```
const T & Chaos::TPropertyPool::GetElement(const FPropertyIdx Idx) const
```

Возвращает результат индексирования Elements значением Idx. Проверка допустимости индекса внутри оператора [] зависит от типа Elements.

Границы Ctags · строки 1430–1433

```
1432 Возвращает Elements[Idx]
```

<a id="sym-1409940"></a>

## Chaos::TPropertyPool::~TPropertyPool

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 1435 · function

```
Chaos::TPropertyPool::~TPropertyPool()
```

AST · строки 1435–1438

```
1437 Вызывает ensure(Elements.Num() == FreeList.Num())
```

<a id="sym-1409941"></a>

## Chaos::FDirtyPropertiesPool::GetPool

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 1452 · function

```
TPropertyPool<T> & Chaos::FDirtyPropertiesPool::GetPool()
```

Границы Ctags · строки 1452–1464

```
1454 Выбор ветви — switch (PropName)
1456   Операция — #define CHAOS_PROPERTY(PropName, Type, ProxyType) case EChaosProperty::PropName: return (TPropertyPool<T>&)PropName##Pool;
1457   Операция — #include "ParticleProperties.inl"
1458   Операция — #undef CHAOS_PROPERTY
1459   Ветка default
1459     Вызывает check(false)
1462 Объявляет — static TPropertyPool<T> ErrorPool;
1463 Возвращает ErrorPool
```

<a id="sym-1409942"></a>

## Chaos::FDirtyPropertiesPool::GetPool

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleDirtyFlags.h, строка 1467 · function

```
const TPropertyPool<T> & Chaos::FDirtyPropertiesPool::GetPool() const
```

Границы Ctags · строки 1467–1479

```
1469 Выбор ветви — switch (PropName)
1471   Операция — #define CHAOS_PROPERTY(PropName, Type, ProxyType) case EChaosProperty::PropName: return (TPropertyPool<T>&)PropName##Pool;
1472   Операция — #include "ParticleProperties.inl"
1473   Операция — #undef CHAOS_PROPERTY
1474   Ветка default
1474     Вызывает check(false)
1477 Объявляет — static TPropertyPool<T> ErrorPool;
1478 Возвращает ErrorPool
```

<a id="sym-1409943"></a>

## Chaos::CVars::ForceDeepCopyOnModifyGeometry

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 46 · prototype

```
bool Chaos::CVars::ForceDeepCopyOnModifyGeometry()
```

[Разбор связанной реализации](symbols-1399.md#sym-1398196)

<a id="sym-1409944"></a>

## Chaos::FGeometryParticleParameters::FGeometryParticleParameters

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 51 · function

```
Chaos::FGeometryParticleParameters::FGeometryParticleParameters()
```

AST · строки 51–52

```
52 Инициализирует — : bDisabled(false)
52 Пустое тело функции.
```

<a id="sym-1409945"></a>

## Chaos::FKinematicGeometryParticleParameters::FKinematicGeometryParticleParameters

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 61 · function

```
Chaos::FKinematicGeometryParticleParameters::FKinematicGeometryParticleParameters()
```

AST · строки 61–62

```
62 Инициализирует — : FGeometryParticleParameters()
62 Пустое тело функции.
```

<a id="sym-1409946"></a>

## Chaos::FPBDRigidParticleParameters::FPBDRigidParticleParameters

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 71 · function

```
Chaos::FPBDRigidParticleParameters::FPBDRigidParticleParameters()
```

AST · строки 71–76

```
72 Инициализирует — : FKinematicGeometryParticleParameters() , bStartSleeping(false) , bGravityEnabled(true) , bCCDEnabled(false)
76 Пустое тело функции.
```

<a id="sym-1409947"></a>

## Chaos::GeometryParticleDefaultConstruct

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 87 · function

```
void Chaos::GeometryParticleDefaultConstruct(FConcrete & Concrete,const FGeometryParticleParameters & Params)
```

AST · строки 87–94

```
89 Вызывает Concrete.SetX(TVector<T, d>(0))
90 Вызывает Concrete.SetR(TRotation<T, d>::Identity)
91 Вызывает Concrete.SetSpatialIdx(FSpatialAccelerationIdx{ 0,0 })
92 Вызывает Concrete.SetResimType(EResimType::FrozenDuringResim)
93 Вызывает Concrete.SetEnabledDuringResim(true)
```

<a id="sym-1409948"></a>

## Chaos::KinematicGeometryParticleDefaultConstruct

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 99 · function

```
void Chaos::KinematicGeometryParticleDefaultConstruct(FConcrete & Concrete,const FKinematicGeometryParticleParameters & Params)
```

AST · строки 99–111

```
101 Вызывает Concrete.SetV(TVector<T, d>(0))
102 Вызывает Concrete.SetW(TVector<T, d>(0))
103 Если (AccelerationStructureSplitStaticAndDynamic == 1)
105   Вызывает Concrete.SetSpatialIdx(FSpatialAccelerationIdx{ 0,1 })
107 Иначе
109   Вызывает Concrete.SetSpatialIdx(FSpatialAccelerationIdx{ 0,0 })
```

<a id="sym-1409949"></a>

## Chaos::PBDRigidParticleDefaultConstruct

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 113 · function

```
void Chaos::PBDRigidParticleDefaultConstruct(FConcrete & Concrete,const FPBDRigidParticleParameters & Params)
```

AST · строки 113–139

```
116 Вызывает Concrete.SetCollisionGroup(0)
117 Вызывает Concrete.SetLinearImpulseVelocity(TVector<T, d>(0))
118 Вызывает Concrete.SetAngularImpulseVelocity(TVector<T, d>(0))
119 Вызывает Concrete.SetMaxLinearSpeedSq(TNumericLimits<float>::Max())
120 Вызывает Concrete.SetMaxAngularSpeedSq(TNumericLimits<float>::Max())
121 Вызывает Concrete.SetInitialOverlapDepenetrationVelocity(-1.0f)
122 Вызывает Concrete.SetSleepThresholdMultiplier(1.0f)
123 Вызывает Concrete.SetM(1)
124 Вызывает Concrete.SetInvM(1)
125 Вызывает Concrete.SetCenterOfMass(TVector<T,d>(0))
126 Вызывает Concrete.SetRotationOfMass(TRotation<T, d>::FromIdentity())
127 Вызывает Concrete.SetI(TVec3<FRealSingle>(1, 1, 1))
128 Вызывает Concrete.SetInvI(TVec3<FRealSingle>(1, 1, 1))
129 Вызывает Concrete.SetLinearEtherDrag(0.f)
130 Вызывает Concrete.SetAngularEtherDrag(0.f)
131 Вызывает Concrete.SetGravityEnabled(Params.bGravityEnabled)
132 Вызывает Concrete.SetGravityGroupIndex(0)
133 Вызывает Concrete.SetCCDEnabled(Params.bCCDEnabled)
134 Вызывает Concrete.SetMACDEnabled(false)
135 Вызывает Concrete.SetPartialIslandSleepAllowed(true)
136 Вызывает Concrete.SetIterationSettings(Private::FIterationSettings(INDEX_NONE, INDEX_NONE, INDEX_NONE))
137 Вызывает Concrete.SetDisabled(Params.bDisabled)
138 Вызывает Concrete.SetSleepType(ESleepType::MaterialSleep)
```

<a id="sym-1409950"></a>

## Chaos::PBDRigidClusteredParticleDefaultConstruct

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 144 · function

```
void Chaos::PBDRigidClusteredParticleDefaultConstruct(FConcrete & Concrete,const FPBDRigidParticleParameters & Params)
```

AST · строки 144–147

```
145 Пустое тело функции.
```

<a id="sym-1409951"></a>

## Chaos::GeometryParticleSleeping

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 150 · function

```
bool Chaos::GeometryParticleSleeping(const FConcrete & Concrete)
```

AST · строки 150–160

```
152 Если (auto Rigid = Concrete.CastToRigidParticle())
154   Возвращает Rigid->Sleeping()
156 Иначе
158   Возвращает Concrete.ObjectState() == EObjectStateType::Sleeping
```

<a id="sym-1409952"></a>

## Chaos::PrePreQueryFilterImp

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 165 · function

```
bool Chaos::PrePreQueryFilterImp(const FCollisionFilterData & QueryFilterData,const FCollisionFilterData & UnionFilterData)
```

AST · строки 165–185

```
170 Если (QueryFilterData.Word0)
174   Объявляет — const uint32 QuerierChannel = (QueryFilterData.Word3 << 6) >> (32 - 5);
177   Объявляет — const uint32 QuerierBit = (1 << (QuerierChannel));
180   Объявляет — const uint32 TouchOrBlock = (UnionFilterData.Word1 | UnionFilterData.Word2);
181   Возвращает !(QuerierBit & TouchOrBlock)
184 Возвращает false
```

<a id="sym-1409953"></a>

## Chaos::GetChaosCollisionChannelAndExtraFilter

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 188 · function

```
uint32 Chaos::GetChaosCollisionChannelAndExtraFilter(uint32 Word3,uint8 & OutMaskFilter)
```

AST · строки 188–193

```
190 Объявляет — uint32 ChannelMask = (Word3 << ChaosNumExtraFilterBits) >> (32 - ChaosNumCollisionChannelBits);
191 Записывает в OutMaskFilter значение Word3 >> (32 - ChaosNumExtraFilterBits)
192 Возвращает (uint32)ChannelMask
```

<a id="sym-1409954"></a>

## Chaos::PrePreSimFilterImp

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 198 · function

```
bool Chaos::PrePreSimFilterImp(const FCollisionFilterData & SimFilterData,const FCollisionFilterData & OtherSimFilterData)
```

AST с фрагментами · строки 198–217

```
203 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS uint8 QuerierMaskFilter;
205 Объявляет — const uint32 QuerierChannel = GetChaosCollisionChannelAndExtraFilter(SimFilterData.Word3, QuerierMaskFilter);
206 Объявляет — uint8 OtherMaskFilter;
207 Объявляет — const uint32 OtherChannel = GetChaosCollisionChannelAndExtraFilter(OtherSimFilterData.Word3, OtherMaskFilter);
208 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS //uint32 const QuerierBit = ECC_TO_BITFIELD(QuerierChannel); const uint32 QuerierBit = (1 << (QuerierChannel));
212 Объявляет — const uint32 OtherBit = (1 << (OtherChannel));
215 Объявляет — const bool CanCollide = (QuerierBit & OtherSimFilterData.Word1) && (OtherBit & SimFilterData.Word1);
216 Возвращает !CanCollide
```

<a id="sym-1409955"></a>

## Chaos::FAccelerationStructureHandle::FAccelerationStructureHandle

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 225 · prototype

```
Chaos::FAccelerationStructureHandle::FAccelerationStructureHandle(FGeometryParticleHandle * InHandle)
```

[Разбор связанной реализации](symbols-1411.md#sym-1410797)

<a id="sym-1409956"></a>

## Chaos::FAccelerationStructureHandle::FAccelerationStructureHandle

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 228 · prototype

```
Chaos::FAccelerationStructureHandle::FAccelerationStructureHandle(FGeometryParticle * InGeometryParticle=nullptr,bool bUsePrefiltering=true)
```

[Разбор связанной реализации](symbols-1411.md#sym-1410798)

Комментарий исходника

```
@param bUsePrefiltering make sur the prefiltering data is computed. setting it to false may be useful when building a payload for a remove operation
```

<a id="sym-1409957"></a>

## Chaos::FAccelerationStructureHandle::FAccelerationStructureHandle

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 231 · prototype

```
Chaos::FAccelerationStructureHandle::FAccelerationStructureHandle(TGeometryParticleHandleImp<FReal,3,bPersistent> & InHandle)
```

[Разбор связанной реализации](symbols-1411.md#sym-1410799)

<a id="sym-1409958"></a>

## Chaos::FAccelerationStructureHandle::GetExternalGeometryParticle_ExternalThread

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 234 · function

```
FGeometryParticle * Chaos::FAccelerationStructureHandle::GetExternalGeometryParticle_ExternalThread() const
```

AST · строки 234–234

```
234 Возвращает ExternalGeometryParticle
```

<a id="sym-1409959"></a>

## Chaos::FAccelerationStructureHandle::GetGeometryParticleHandle_PhysicsThread

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 237 · function

```
FGeometryParticleHandle * Chaos::FAccelerationStructureHandle::GetGeometryParticleHandle_PhysicsThread() const
```

AST · строки 237–237

```
237 Возвращает GeometryParticleHandle
```

<a id="sym-1409960"></a>

## Chaos::FAccelerationStructureHandle::operator ==

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 239 · function

```
bool Chaos::FAccelerationStructureHandle::operator ==(const FAccelerationStructureHandle & Rhs) const
```

Результат определяет оператор == для левого операнда CachedUniqueIdx и правого операнда Rhs.CachedUniqueIdx.

AST · строки 239–242

```
241 Возвращает CachedUniqueIdx == Rhs.CachedUniqueIdx
```

<a id="sym-1409961"></a>

## Chaos::FAccelerationStructureHandle::operator !=

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 244 · function

```
bool Chaos::FAccelerationStructureHandle::operator !=(const FAccelerationStructureHandle & Rhs) const
```

AST · строки 244–247

```
246 Возвращает !(*this == Rhs)
```

<a id="sym-1409962"></a>

## Chaos::FAccelerationStructureHandle::Serialize

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 249 · prototype

```
void Chaos::FAccelerationStructureHandle::Serialize(FChaosArchive & Ar)
```

[Разбор связанной реализации](symbols-1411.md#sym-1410803)

<a id="sym-1409963"></a>

## Chaos::FAccelerationStructureHandle::UniqueIdx

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 251 · function

```
FUniqueIdx Chaos::FAccelerationStructureHandle::UniqueIdx() const
```

AST · строки 251–254

```
253 Возвращает CachedUniqueIdx
```

<a id="sym-1409964"></a>

## Chaos::FAccelerationStructureHandle::PrePreQueryFilter

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 257 · function

```
bool Chaos::FAccelerationStructureHandle::PrePreQueryFilter(const void * QueryData) const
```

AST с фрагментами · строки 257–271

```
259 Если (bCanPrePreFilter)
261   Если (const FCollisionFilterData* QueryFilterData = static_cast<const FCollisionFilterData*>(QueryData))
263     Объявляет — PRAGMA_DISABLE_INTERNAL_WARNINGS const Chaos::Filter::FQueryFilterData QuerierFilter = Chaos::Filter::FQueryFilterBuilder::BuildFromLegacyQueryFilter(*QueryFilterData);
265     Объявляет — PRAGMA_ENABLE_INTERNAL_WARNINGS return UnionFilter.BroadFilter(QuerierFilter) == Chaos::Filter::EBroadFilterResult::Reject;
270 Возвращает false
```

<a id="sym-1409965"></a>

## Chaos::FAccelerationStructureHandle::PrePreSimFilter

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 274 · function

```
bool Chaos::FAccelerationStructureHandle::PrePreSimFilter(const void * SimData) const
```

AST с фрагментами · строки 274–290

```
276 Если (bCanPrePreFilter)
278   Если (const FCollisionFilterData* SimFilterData = static_cast<const FCollisionFilterData*>(SimData))
280     Объявляет — PRAGMA_DISABLE_INTERNAL_WARNINGS const Chaos::Filter::FShapeFilterData ShapeFilter = Chaos::Filter::FShapeFilterBuilder::BuildFromLegacySimFilter(*SimFilterData);
282     Объявляет — PRAGMA_ENABLE_INTERNAL_WARNINGS Chaos::Filter::FShapeUnionFilterData SimUnionFilter;
284     Вызывает SimUnionFilter.Combine(ShapeFilter)
285     Возвращает UnionFilter.BroadFilter(SimUnionFilter) == Chaos::Filter::EBroadFilterResult::Reject
289 Возвращает false
```

<a id="sym-1409966"></a>

## Chaos::FAccelerationStructureHandle::PrePreFilter

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 292 · function

```
bool Chaos::FAccelerationStructureHandle::PrePreFilter(const Chaos::Filter::FQueryFilterData & QueryFilterData) const
```

AST · строки 292–300

```
294 Если (bCanPrePreFilter)
296   Возвращает UnionFilter.BroadFilter(QueryFilterData) == Chaos::Filter::EBroadFilterResult::Reject
299 Возвращает false
```

<a id="sym-1409967"></a>

## Chaos::FAccelerationStructureHandle::PrePreFilter

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 302 · function

```
bool Chaos::FAccelerationStructureHandle::PrePreFilter(const Chaos::Filter::FShapeUnionFilterData & QuerierFilterData) const
```

AST · строки 302–310

```
304 Если (bCanPrePreFilter)
306   Возвращает UnionFilter.BroadFilter(QuerierFilterData) == Chaos::Filter::EBroadFilterResult::Reject
309 Возвращает false
```

<a id="sym-1409968"></a>

## Chaos::FAccelerationStructureHandle::PrePreFilter

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 312 · function

```
bool Chaos::FAccelerationStructureHandle::PrePreFilter(const FAccelerationStructureHandle & OtherHandle) const
```

Возвращает результат PrePreFilter с аргументами OtherHandle.UnionFilter. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 312–315

```
314 Возвращает PrePreFilter(OtherHandle.UnionFilter)
```

<a id="sym-1409969"></a>

## Chaos::FAccelerationStructureHandle::UpdateFrom

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 317 · function

```
void Chaos::FAccelerationStructureHandle::UpdateFrom(const FAccelerationStructureHandle & InOther)
```

Выполняет присваивание UnionFilter из InOther.UnionFilter. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 317–320

```
319 Записывает в UnionFilter значение InOther.UnionFilter
```

<a id="sym-1409970"></a>

## Chaos::FAccelerationStructureHandle::ComputeParticleQueryFilterDataFromShapes

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 329 · prototype

```
void Chaos::FAccelerationStructureHandle::ComputeParticleQueryFilterDataFromShapes(const TParticle & Particle,FCollisionFilterData & OutQueryFilterData)
```

[Разбор связанной реализации](symbols-1411.md#sym-1410800)

Комментарий исходника

```
compute the aggregated query collision filter from all associated shapes.
NOTE: may not initialize OutQueryFilterData, so it must be cleared before calling if necessary (e.g., when changing overlapping channels)
```

<a id="sym-1409971"></a>

## Chaos::FAccelerationStructureHandle::ComputeFilterDataFromShapes

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 333 · prototype

```
void Chaos::FAccelerationStructureHandle::ComputeFilterDataFromShapes(const TParticle & Particle,Chaos::Filter::FShapeUnionFilterData & OutFilter)
```

[Разбор связанной реализации](symbols-1411.md#sym-1410801)

Комментарий исходника

```
Computes union filter data from the associated shapes.
```

<a id="sym-1409972"></a>

## Chaos::FAccelerationStructureHandle::UpdatePrePreFilter

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 345 · prototype

```
void Chaos::FAccelerationStructureHandle::UpdatePrePreFilter(const TParticle & Particle)
```

[Разбор связанной реализации](symbols-1411.md#sym-1410802)

<a id="sym-1409973"></a>

## Chaos::FAccelerationStructureHandle::DebugDraw

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 349 · prototype

```
void Chaos::FAccelerationStructureHandle::DebugDraw(const bool bExternal,const bool bHit) const
```

[Разбор связанной реализации](symbols-1411.md#sym-1410805)

<a id="sym-1409974"></a>

## Chaos::TParticleHandleBase::TParticleHandleBase

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 363 · function

```
Chaos::TParticleHandleBase::TParticleHandleBase()
```

AST · строки 363–368

```
364 Инициализирует — : SerializableGeometryParticles(TSerializablePtr<TGeometryParticles<T,d>>()) , ParticleIdx(0) , Type(EParticleType::Static)
367 Пустое тело функции.
```

<a id="sym-1409975"></a>

## Chaos::TParticleHandleBase::TParticleHandleBase

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 371 · function

```
Chaos::TParticleHandleBase::TParticleHandleBase(TSerializablePtr<TParticlesType> InParticles,int32 InParticleIdx)
```

AST · строки 371–376

```
372 Инициализирует — : SerializableGeometryParticles(InParticles) , ParticleIdx(InParticleIdx) , Type(InParticles ? InParticles->ParticleType() : EParticleType::Static)
375 Пустое тело функции.
```

<a id="sym-1409976"></a>

## Chaos::TParticleHandleBase::TParticleHandleBase

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 379 · function

```
Chaos::TParticleHandleBase::TParticleHandleBase(TGeometryParticles<T,d> * InParticles,int32 InParticleIdx)
```

AST · строки 379–385

```
380 Инициализирует — : SerializableGeometryParticles(TSerializablePtr<TGeometryParticles<T, d>>()) , ParticleIdx(InParticleIdx) , Type(InParticles ? InParticles->ParticleType() : EParticleType::Static)
384 Записывает в GeometryParticles значение InParticles
```

<a id="sym-1409977"></a>

## Chaos::TParticleHandleBase::~TParticleHandleBase

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 389 · prototype

```
Chaos::TParticleHandleBase::~TParticleHandleBase()
```

Явное объявление · строки 389–389

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1409978"></a>

## Chaos::TParticleHandleBase::Serialize

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 391 · function

```
void Chaos::TParticleHandleBase::Serialize(FChaosArchive & Ar)
```

AST · строки 391–398

```
393 Операция — Ar << ParticleIdx
394 Объявляет — uint8 RawType = (uint8)Type;
395 Операция — Ar << RawType
396 Записывает в Type значение (EParticleType)RawType
397 Операция — Ar << SerializableGeometryParticles
```

<a id="sym-1409979"></a>

## Chaos::TParticleHandleBase::SetSOALowLevel

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 401 · function

```
void Chaos::TParticleHandleBase::SetSOALowLevel(TGeometryParticles<T,d> * InParticles)
```

AST · строки 401–406

```
404 Вызывает ensure(GeometryParticles == nullptr || GeometryParticles == InParticles)
405 Записывает в GeometryParticles значение InParticles
```

<a id="sym-1409980"></a>

## Chaos::TParticleHandleBase::GetParticleType

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 408 · function

```
EParticleType Chaos::TParticleHandleBase::GetParticleType() const
```

AST · строки 408–408

```
408 Возвращает Type
```

<a id="sym-1409981"></a>

## Chaos::GetHandleHelper

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 433 · function

```
TGeometryParticleHandle<T,d> * Chaos::GetHandleHelper(TGeometryParticleHandle<T,d> * Handle)
```

AST · строки 433–433

```
433 Возвращает Handle
```

<a id="sym-1409982"></a>

## Chaos::GetHandleHelper

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 435 · function

```
const TGeometryParticleHandle<T,d> * Chaos::GetHandleHelper(const TGeometryParticleHandle<T,d> * Handle)
```

AST · строки 435–435

```
435 Возвращает Handle
```

<a id="sym-1409983"></a>

## Chaos::GetHandleHelper

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 437 · prototype

```
TGeometryParticleHandle<T,d> * Chaos::GetHandleHelper(TTransientGeometryParticleHandle<T,d> * Handle)
```

[Разбор связанной реализации](symbols-1411.md#sym-1410094)

<a id="sym-1409984"></a>

## Chaos::GetHandleHelper

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 439 · prototype

```
const TGeometryParticleHandle<T,d> * Chaos::GetHandleHelper(const TTransientGeometryParticleHandle<T,d> * Handle)
```

[Разбор связанной реализации](symbols-1411.md#sym-1410095)

<a id="sym-1409985"></a>

## Chaos::TGeometryParticleHandleImp::SerializationFactory

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 460 · prototype

```
TGeometryParticleHandleImp<T,d,bPersistent> * Chaos::TGeometryParticleHandleImp::SerializationFactory(FChaosArchive & Ar,TGeometryParticleHandleImp<T,d,bPersistent> * Handle)
```

[Разбор связанной реализации](symbols-1411.md#sym-1410373)

<a id="sym-1409986"></a>

## Chaos::TGeometryParticleHandleImp::GetPayload

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 463 · function

```
TPayloadType Chaos::TGeometryParticleHandleImp::GetPayload(int32 Idx)
```

AST · строки 463–466

```
465 Возвращает TPayloadType(Handle())
```

<a id="sym-1409987"></a>

## Chaos::TGeometryParticleHandleImp::TGeometryParticleHandleImp

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 471 · function

```
Chaos::TGeometryParticleHandleImp::TGeometryParticleHandleImp()
```

AST · строки 471–475

```
472 Инициализирует — : TParticleHandleBase<T, d>()
474 Вызывает SetConstraintGraphNode(nullptr)
```

<a id="sym-1409988"></a>

## Chaos::TGeometryParticleHandleImp::TGeometryParticleHandleImp

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 477 · function

```
Chaos::TGeometryParticleHandleImp::TGeometryParticleHandleImp(TSerializablePtr<TGeometryParticles<T,d>> InParticles,int32 InParticleIdx,int32 InHandleIdx,const FGeometryParticleParameters & Params)
```

AST · строки 477–487

```
478 Инициализирует — : TParticleHandleBase<T, d>(InParticles, InParticleIdx) , HandleIdx(InHandleIdx)
483 Вызывает GeometryParticleDefaultConstruct<T, d>(*this, Params)
484 Вызывает SetHasBounds(false)
485 Вызывает SetLightWeightDisabled(false)
486 Вызывает SetConstraintGraphNode(nullptr)
```

<a id="sym-1409989"></a>

## Chaos::TGeometryParticleHandleImp::TGeometryParticleHandleImp

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 490 · function

```
Chaos::TGeometryParticleHandleImp::TGeometryParticleHandleImp(TGeometryParticles<T,d> * InParticles,const int32 InParticleIdx)
```

AST · строки 490–493

```
491 Инициализирует — : TParticleHandleBase<T, d>(InParticles, InParticleIdx)
492 Пустое тело функции.
```

<a id="sym-1409990"></a>

## Chaos::TGeometryParticleHandleImp::CreateParticleHandleHelper

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 496 · function

```
TUniquePtr<typename TParticlesType::THandleType> Chaos::TGeometryParticleHandleImp::CreateParticleHandleHelper(TSerializablePtr<TParticlesType> InParticles,int32 InParticleIdx,int32 InHandleIdx,const TParams & Params)
```

AST · строки 496–503

```
498 Вызывает check(bPersistent)
499 Объявляет — auto NewHandle = new typename TParticlesType::THandleType(InParticles, InParticleIdx, InHandleIdx, Params);
500 Объявляет — TUniquePtr<typename TParticlesType::THandleType> Unique(NewHandle);
501 Вызывает const_cast<TParticlesType*>(InParticles.Get())->SetHandle(InParticleIdx, NewHandle)
502 Возвращает Unique
```

<a id="sym-1409991"></a>

## Chaos::TGeometryParticleHandleImp::CreateParticleHandle

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 506 · function

```
TUniquePtr<TGeometryParticleHandleImp<T,d,bPersistent>> Chaos::TGeometryParticleHandleImp::CreateParticleHandle(TSerializablePtr<TGeometryParticles<T,d>> InParticles,int32 InParticleIdx,int32 InHandleIdx,const FGeometryParticleParameters & Params=FGeometryParticleParameters ())
```

AST · строки 506–509

```
508 Возвращает TGeometryParticleHandleImp<T,d,bPersistent>::CreateParticleHandleHelper(InParticles, InParticleIdx, InHandleIdx, Params)
```

<a id="sym-1409992"></a>

## Chaos::TGeometryParticleHandleImp::~TGeometryParticleHandleImp

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 511 · function

```
Chaos::TGeometryParticleHandleImp::~TGeometryParticleHandleImp()
```

AST · строки 511–544

```
513 Если (bPersistent)
516   Вызывает check(GetConstraintGraphNode() == nullptr)
518   Вызывает GeometryParticles->ResetWeakParticleHandle(ParticleIdx)
519   Вызывает GeometryParticles->DestroyParticle(ParticleIdx)
520   Если (static_cast<uint32>(ParticleIdx) < GeometryParticles->Size())
522     Если (GeometryParticles->RemoveParticleBehavior() == ERemoveParticleBehavior::RemoveAtSwap)
524       Записывает в GeometryParticles->Handle(ParticleIdx)->ParticleIdx значение ParticleIdx
526     Иначе
529       Цикл — for (int32 Idx = ParticleIdx; static_cast<uint32>(Idx) < GeometryParticles->Size(); ++Idx)
531         Обновляет GeometryParticles->Handle(Idx)->ParticleIdx операцией -= с 1
537   Записывает в HandleIdx значение INDEX_NONE
538   Записывает в GeometryParticles значение nullptr
539   Записывает в ParticleIdx значение INDEX_NONE
540   Записывает в Type значение EParticleType::Unknown
542   Вызывает CVD_TRACE_INVALIDATE_CACHED_PARTICLE_METADATA(this)
```

<a id="sym-1409993"></a>

## Chaos::TGeometryParticleHandleImp::AsTransient

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 554 · function

```
TGeometryParticleHandleImp<T,d,false> Chaos::TGeometryParticleHandleImp::AsTransient()
```

AST · строки 554–557

```
556 Возвращает TGeometryParticleHandleImp<T, d, false>(GeometryParticles, ParticleIdx)
```

<a id="sym-1409994"></a>

## Chaos::TGeometryParticleHandleImp::TGeometryParticleHandleImp

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 559 · prototype

```
Chaos::TGeometryParticleHandleImp::TGeometryParticleHandleImp(const TGeometryParticleHandleImp &)
```

Явное объявление · строки 559–559

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1409995"></a>

## Chaos::TGeometryParticleHandleImp::X

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 562 · function

```
const TVector<T,d> & Chaos::TGeometryParticleHandleImp::X() const
```

Возвращает результат GeometryParticles->GetX с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 562–562

```
562 Возвращает GeometryParticles->GetX(ParticleIdx)
```

<a id="sym-1409996"></a>

## Chaos::TGeometryParticleHandleImp::X

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 564 · function

```
TVector<T,d> & Chaos::TGeometryParticleHandleImp::X()
```

Границы Ctags с фрагментами · строки 564–567

```
565 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return GeometryParticles->X(ParticleIdx);
567 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1409997"></a>

## Chaos::TGeometryParticleHandleImp::GetX

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 568 · function

```
const TVector<T,d> & Chaos::TGeometryParticleHandleImp::GetX() const
```

Возвращает результат GeometryParticles->GetX с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 568–568

```
568 Возвращает GeometryParticles->GetX(ParticleIdx)
```

<a id="sym-1409998"></a>

## Chaos::TGeometryParticleHandleImp::SetX

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 569 · function

```
void Chaos::TGeometryParticleHandleImp::SetX(const TVector<T,d> & InX,bool bInvalidate=false)
```

Передаёт управление GeometryParticles->SetX с аргументами ParticleIdx, InX. Сам вызов записан как отдельная инструкция.

AST · строки 569–569

```
569 Вызывает GeometryParticles->SetX(ParticleIdx, InX)
```

<a id="sym-1409999"></a>

## Chaos::TGeometryParticleHandleImp::UniqueIdx

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 571 · function

```
FUniqueIdx Chaos::TGeometryParticleHandleImp::UniqueIdx() const
```

Возвращает результат GeometryParticles->UniqueIdx с аргументами ParticleIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 571–571

```
571 Возвращает GeometryParticles->UniqueIdx(ParticleIdx)
```

<a id="sym-1410000"></a>

## Chaos::TGeometryParticleHandleImp::SetUniqueIdx

Source/Runtime/Experimental/Chaos/Public/Chaos/ParticleHandle.h, строка 572 · function

```
void Chaos::TGeometryParticleHandleImp::SetUniqueIdx(const FUniqueIdx UniqueIdx,bool bInvalidate=false) const
```

AST · строки 572–572

```
572 Записывает в GeometryParticles->UniqueIdx(ParticleIdx) значение UniqueIdx
```

