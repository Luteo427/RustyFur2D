# Записи 221001–222000

[По модулям](README.md) · [Предыдущий том](symbols-0221.md) · [Следующий том](symbols-0223.md)

<a id="sym-221001"></a>

## UDeformableSolverComponent::UpdateTickGroup

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableSolverComponent.cpp, строка 52 · function

```
void UDeformableSolverComponent::UpdateTickGroup()
```

AST · строки 52–88

```
59 Если (SolverTiming.ExecutionModel == EDeformableExecutionModel::Chaos_Deformable_PrePhysics)
61   Записывает в PrimaryComponentTick.TickGroup значение TG_PrePhysics
62   Записывает в DeformableEndTickFunction.TickGroup значение TG_PrePhysics
64 Иначе
64   Если (SolverTiming.ExecutionModel == EDeformableExecutionModel::Chaos_Deformable_PostPhysics)
66     Записывает в PrimaryComponentTick.TickGroup значение TG_PostPhysics
67     Записывает в DeformableEndTickFunction.TickGroup значение TG_LastDemotable
69   Иначе
71     Записывает в PrimaryComponentTick.TickGroup значение TG_PrePhysics
72     Записывает в DeformableEndTickFunction.TickGroup значение TG_PostPhysics
75 Записывает в PrimaryComponentTick.bCanEverTick значение true
76 Записывает в PrimaryComponentTick.bTickEvenWhenPaused значение false
78 Если (SolverTiming.bDoThreadedAdvance)
80   Записывает в DeformableEndTickFunction.bCanEverTick значение true
81   Записывает в DeformableEndTickFunction.bStartWithTickEnabled значение true
83 Иначе
85   Записывает в DeformableEndTickFunction.bCanEverTick значение false
86   Записывает в DeformableEndTickFunction.bStartWithTickEnabled значение false
```

<a id="sym-221002"></a>

## UDeformableSolverComponent::GameThreadAccess

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableSolverComponent.cpp, строка 92 · function

```
UDeformableSolverComponent::FDeformableSolver::FGameThreadAccess UDeformableSolverComponent::GameThreadAccess()
```

AST · строки 92–95

```
94 Возвращает FDeformableSolver::FGameThreadAccess(FleshSolverProxy.Solver.Get(), Chaos::Softs::FGameThreadAccessor())
```

<a id="sym-221003"></a>

## UDeformableSolverComponent::PhysicsThreadAccess

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableSolverComponent.cpp, строка 98 · function

```
UDeformableSolverComponent::FDeformableSolver::FPhysicsThreadAccess UDeformableSolverComponent::PhysicsThreadAccess()
```

AST · строки 98–101

```
100 Возвращает FDeformableSolver::FPhysicsThreadAccess(FleshSolverProxy.Solver.Get(), Chaos::Softs::FPhysicsThreadAccessor())
```

<a id="sym-221004"></a>

## UDeformableSolverComponent::IsSimulatable

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableSolverComponent.cpp, строка 103 · function

```
bool UDeformableSolverComponent::IsSimulatable() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 103–106

```
105 Возвращает true
```

<a id="sym-221005"></a>

## UDeformableSolverComponent::IsSimulating

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableSolverComponent.cpp, строка 108 · function

```
bool UDeformableSolverComponent::IsSimulating(UDeformablePhysicsComponent * InComponent) const
```

AST · строки 108–116

```
110 Если (InComponent)
112   Объявляет — const UDeformableSolverComponent* ComponentSolver = InComponent->PrimarySolverComponent.Get();
113   Возвращает (void*)ComponentSolver == (void*)this
115 Возвращает false
```

<a id="sym-221006"></a>

## UDeformableSolverComponent::UpdateDeformableEndTickState

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableSolverComponent.cpp, строка 121 · function

```
void UDeformableSolverComponent::UpdateDeformableEndTickState(bool bRegister)
```

AST · строки 121–155

```
123 Вызывает SCOPE_CYCLE_COUNTER(STAT_ChaosDeformable_UDeformableSolverComponent_UpdateDeformableEndTickState)
124 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ChaosDeformable_UDeformableSolverComponent_UpdateDeformableEndTickState)
126 Обновляет bRegister операцией &= с PrimaryComponentTick.IsTickFunctionRegistered()
127 Если (SolverTiming.bDoThreadedAdvance)
129   Если (bRegister != DeformableEndTickFunction.IsTickFunctionRegistered())
131     Если (bRegister)
133       Объявляет — UWorld* World = GetWorld();
134       Если (World->EndPhysicsTickFunction.IsTickFunctionRegistered() && SetupActorComponentTickFunction(&DeformableEndTickFunction))
136         Записывает в DeformableEndTickFunction.DeformableSolverComponent значение this
138         Если (World != nullptr)
140           Вызывает DeformableEndTickFunction.AddPrerequisite(this, PrimaryComponentTick)
144     Иначе
146       Вызывает DeformableEndTickFunction.UnRegisterTickFunction()
150 Иначе
150   Если (DeformableEndTickFunction.IsTickFunctionRegistered())
152     Вызывает DeformableEndTickFunction.UnRegisterTickFunction()
```

<a id="sym-221007"></a>

## UDeformableSolverComponent::BeginPlay

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableSolverComponent.cpp, строка 157 · function

```
void UDeformableSolverComponent::BeginPlay()
```

AST · строки 157–164

```
159 Вызывает Super::BeginPlay()
160 Если (!SimulationAsset.DataflowAsset)
162   Вызывает BuildSimulationProxy()
```

<a id="sym-221008"></a>

## UDeformableSolverComponent::TickComponent

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableSolverComponent.cpp, строка 166 · function

```
void UDeformableSolverComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

AST · строки 166–201

```
168 Вызывает SCOPE_CYCLE_COUNTER(STAT_ChaosDeformable_UDeformableSolverComponent_TickComponent)
169 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ChaosDeformable_UDeformableSolverComponent_TickComponent)
171 Если (GChaosEngineDeformableCVarParams.bEnableDeformableSolver)
173   Вызывает UpdateTickGroup()
175   Вызывает UpdateDeformableEndTickState(IsSimulatable())
178   Если (!SimulationAsset.DataflowAsset)
180     Если (bSimulationTicking)
182       Вызывает WriteToSimulation(DeltaTime, false)
184       Если (SolverTiming.bDoThreadedAdvance)
187         Объявляет — FGraphEventArray Prerequisites;
188         Вызывает Prerequisites.Add(ParallelDeformableTask)
189         Объявляет — FGraphEventRef DeformableCompletionEvent = TGraphTask<FParallelDeformableTask>::CreateTask(&Prerequisites, ENamedThreads::GameThread).ConstructAndDispatchWhenReady(this, DeltaTime);
190         Вызывает ThisTickFunction->GetCompletionHandle()->DontCompleteUntil(DeformableCompletionEvent)
192       Иначе
194         Вызывает Simulate(DeltaTime)
196         Вызывает ReadFromSimulation(DeltaTime, false)
```

<a id="sym-221009"></a>

## UDeformableSolverComponent::EndPlay

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableSolverComponent.cpp, строка 203 · function

```
void UDeformableSolverComponent::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

AST · строки 203–210

```
205 Вызывает Super::EndPlay(EndPlayReason)
206 Если (!SimulationAsset.DataflowAsset)
208   Вызывает ResetSimulationProxy()
```

<a id="sym-221010"></a>

## UDeformableSolverComponent::ResetSimulationProperties

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableSolverComponent.cpp, строка 212 · function

```
void UDeformableSolverComponent::ResetSimulationProperties(const FSolverTimingGroup & TimingGroup,const FSolverEvolutionGroup & EvolutionGroup,FSolverCollisionsGroup CollisionsGroup,FSolverConstraintsGroup ConstraintsGroup,FSolverForcesGroup ForcesGroup,FSolverDebuggingGroup DebuggingGroup,FSolverMuscleActivationGroup MuscleActivationGroup)
```

AST · строки 212–262

```
216 Записывает в SolverTiming значение TimingGroup
217 Записывает в SolverEvolution значение EvolutionGroup
218 Записывает в SolverCollisions значение CollisionsGroup
219 Записывает в SolverConstraints значение ConstraintsGroup
220 Записывает в SolverForces значение ForcesGroup
221 Записывает в SolverDebugging значение DebuggingGroup
222 Записывает в SolverMuscleActivation значение MuscleActivationGroup
224 Если (FleshSolverProxy.IsValid())
226   Объявляет — FDeformableSolver::FPhysicsThreadAccess PhysicsThreadSolver = PhysicsThreadAccess();
227   Вызывает PhysicsThreadSolver.Reset(Chaos::Softs::FDeformableSolverProperties( SolverTiming.NumSubSteps , SolverTiming.NumSolverIterations , SolverTiming.FixTimeStep , SolverTiming.TimeStepSize , SolverDebugging.CacheToFile , SolverConstraints.bEnableKinematics , SolverCollisions.bUseFloor , false /*SolverCollisions.SolverGridBasedCollisions.bUseGridBasedConstraints*/ , 25. /*SolverCollisions.SolverGridBasedCollisions.GridDx*/ , SolverEvolution.SolverQuasistatics.bDoQuasistatics , SolverConstraints.CorotatedConstraints.bDoBlended , SolverConstraints.CorotatedConstraints.BlendedZeta , SolverForces.bEnableGravity , SolverConstraints.CorotatedConstraints.bEnableCorotatedConstraint , SolverConstraints.bEnablePositionTargets , SolverConstraints.GaussSeidelConstraints.bUseGaussSeidelConstraints , SolverConstraints.GaussSeidelConstraints.bUseSOR , SolverConstraints.GaussSeidelConstraints.OmegaSOR , SolverConstraints.GaussSeidelConstraints.bUseGSNeohookean , SolverConstraints.GaussSeidelConstraints.SpringCollision.bDoSpringCollision , SolverConstraints.GaussSeidelConstraints.SpringCollision.InComponentSpringCollision.bDoInComponentSpringCollision , SolverConstraints.GaussSeidelConstraints.SpringCollision.InComponentSpringCollision.NRingExcluded , SolverConstraints.GaussSeidelConstraints.SpringCollision.CollisionSearchRadius , SolverConstraints.GaussSeidelConstraints.SpringCollision.SpringCollisionStiffness , SolverConstraints.GaussSeidelConstraints.SpringCollision.bAllowSliding , SolverConstraints.GaussSeidelConstraints.SphereRepulsion.bDoSphereRepulsion , SolverConstraints.GaussSeidelConstraints.SphereRepulsion.SphereRepulsionRadius , SolverConstraints.GaussSeidelConstraints.SphereRepulsion.SphereRepulsionStiffness , SolverMuscleActivation.GetDoLengthBasedMuscleActivation() , SolverMuscleActivation.bOverrideMuscleActivationWithAnimatedCurves , SolverConstraints.GaussSeidelConstraints.SpringCollision.bCollideWithFullmesh , SolverConstraints.GaussSeidelConstraints.bEnableDynamicSprings ))
```

<a id="sym-221011"></a>

## UDeformableSolverComponent::BuildSimulationProxy

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableSolverComponent.cpp, строка 264 · function

```
void UDeformableSolverComponent::BuildSimulationProxy()
```

AST · строки 264–317

```
266 Вызывает SCOPE_CYCLE_COUNTER(STAT_ChaosDeformable_UDeformableSolverComponent_Reset)
267 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ChaosDeformable_UDeformableSolverComponent_Reset)
269 Если (GChaosEngineDeformableCVarParams.bEnableDeformableSolver)
271   Записывает в FleshSolverProxy.Solver значение MakeUnique<Chaos::Softs::FDeformableSolver>(Chaos::Softs::FDeformableSolverProperties( SolverTiming.NumSubSteps , SolverTiming.NumSolverIterations , SolverTiming.FixTimeStep , SolverTiming.TimeStepSize , SolverDebugging.CacheToFile , SolverConstraints.bEnableKinematics , SolverCollisions.bUseFloor , false /*SolverCollisions.SolverGridBasedCollisions.bUseGridBasedConstraints*/ , 25. /*SolverCollisions.SolverGridBasedCollisions.GridDx*/ , SolverEvolution.SolverQuasistatics.bDoQuasistatics , SolverConstraints.CorotatedConstraints.bDoBlended , SolverConstraints.CorotatedConstraints.BlendedZeta , SolverForces.bEnableGravity , SolverConstraints.CorotatedConstraints.bEnableCorotatedConstraint , SolverConstraints.bEnablePositionTargets , SolverConstraints.GaussSeidelConstraints.bUseGaussSeidelConstraints , SolverConstraints.GaussSeidelConstraints.bUseSOR , SolverConstraints.GaussSeidelConstraints.OmegaSOR , SolverConstraints.GaussSeidelConstraints.bUseGSNeohookean , SolverConstraints.GaussSeidelConstraints.SpringCollision.bDoSpringCollision , SolverConstraints.GaussSeidelConstraints.SpringCollision.InComponentSpringCollision.bDoInComponentSpringCollision , SolverConstraints.GaussSeidelConstraints.SpringCollision.InComponentSpringCollision.NRingExcluded , SolverConstraints.GaussSeidelConstraints.SpringCollision.CollisionSearchRadius , SolverConstraints.GaussSeidelConstraints.SpringCollision.SpringCollisionStiffness , SolverConstraints.GaussSeidelConstraints.SpringCollision.bAllowSliding , SolverConstraints.GaussSeidelConstraints.SphereRepulsion.bDoSphereRepulsion , SolverConstraints.GaussSeidelConstraints.SphereRepulsion.SphereRepulsionRadius , SolverConstraints.GaussSeidelConstraints.SphereRepulsion.SphereRepulsionStiffness , SolverMuscleActivation.GetDoLengthBasedMuscleActivation() , SolverMuscleActivation.bOverrideMuscleActivationWithAnimatedCurves , SolverConstraints.GaussSeidelConstraints.SpringCollision.bCollideWithFullmesh , SolverConstraints.GaussSeidelConstraints.bEnableDynamicSprings ))
306   Перебор — for (TObjectPtr<UDeformablePhysicsComponent>& DeformableComponent : ConnectedObjects.DeformableComponents)
308     Если ( DeformableComponent )
310       Если (IsSimulating(DeformableComponent))
312         Вызывает AddDeformableProxy(DeformableComponent)
```

<a id="sym-221012"></a>

## UDeformableSolverComponent::ResetSimulationProxy

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableSolverComponent.cpp, строка 319 · function

```
void UDeformableSolverComponent::ResetSimulationProxy()
```

AST · строки 319–332

```
321 Перебор — for (TObjectPtr<UDeformablePhysicsComponent>& DeformableComponent : ConnectedObjects.DeformableComponents)
323   Если ( DeformableComponent )
325     Если (IsSimulating(DeformableComponent))
327       Вызывает RemoveDeformableProxy(DeformableComponent)
331 Вызывает FleshSolverProxy.Solver.Reset()
```

<a id="sym-221013"></a>

## UDeformableSolverComponent::RemoveDeformableProxy

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableSolverComponent.cpp, строка 334 · function

```
void UDeformableSolverComponent::RemoveDeformableProxy(UDeformablePhysicsComponent * InComponent)
```

AST · строки 334–347

```
336 Вызывает SCOPE_CYCLE_COUNTER(STAT_ChaosDeformable_UDeformableSolverComponent_RemoveDeformableProxy)
337 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ChaosDeformable_UDeformableSolverComponent_RemoveDeformableProxy)
339 Если (FleshSolverProxy.Solver && IsSimulating(InComponent))
341   Объявляет — FDeformableSolver::FGameThreadAccess GameThreadSolver = GameThreadAccess();
342   Если (!GameThreadSolver.HasObject(InComponent))
344     Вызывает InComponent->RemoveProxy(GameThreadSolver)
```

<a id="sym-221014"></a>

## UDeformableSolverComponent::AddDeformableProxy

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableSolverComponent.cpp, строка 349 · function

```
void UDeformableSolverComponent::AddDeformableProxy(UDeformablePhysicsComponent * InComponent)
```

AST · строки 349–362

```
351 Вызывает SCOPE_CYCLE_COUNTER(STAT_ChaosDeformable_UDeformableSolverComponent_AddDeformableProxy)
352 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ChaosDeformable_UDeformableSolverComponent_AddDeformableProxy)
354 Если (FleshSolverProxy.Solver && IsSimulating(InComponent))
356   Объявляет — FDeformableSolver::FGameThreadAccess GameThreadSolver = GameThreadAccess();
357   Если (!GameThreadSolver.HasObject(InComponent))
359     Вызывает InComponent->AddProxy(GameThreadSolver)
```

<a id="sym-221015"></a>

## UDeformableSolverComponent::Simulate

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableSolverComponent.cpp, строка 364 · function

```
void UDeformableSolverComponent::Simulate(float DeltaTime)
```

AST · строки 364–378

```
366 Вызывает SCOPE_CYCLE_COUNTER(STAT_ChaosDeformable_UDeformableSolverComponent_Simulate)
367 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ChaosDeformable_UDeformableSolverComponent_Simulate)
369 Если (FleshSolverProxy.Solver)
372   Объявляет — FDeformableSolver::FPhysicsThreadAccess PhysicsThreadSolver = PhysicsThreadAccess();
373   Если (!SimulationAsset.DataflowAsset)
375     Вызывает PhysicsThreadSolver.Simulate(DeltaTime)
```

<a id="sym-221016"></a>

## UDeformableSolverComponent::WriteToSimulation

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableSolverComponent.cpp, строка 380 · function

```
void UDeformableSolverComponent::WriteToSimulation(float DeltaTime,const bool bAsyncTask)
```

AST · строки 380–407

```
382 Вызывает SCOPE_CYCLE_COUNTER(STAT_ChaosDeformable_UDeformableSolverComponent_UpdateFromGameThread)
383 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ChaosDeformable_UDeformableSolverComponent_UpdateFromGameThread)
385 Если (FleshSolverProxy.Solver)
387   Объявляет — FDeformableSolver::FGameThreadAccess GameThreadSolver = GameThreadAccess();
389   Объявляет — Chaos::Softs::FDeformableDataMap DataMap;
390   Перебор — for (TObjectPtr<UDeformablePhysicsComponent>& DeformableComponent : ConnectedObjects.DeformableComponents)
392     Если (DeformableComponent)
394       Если (IsSimulating(DeformableComponent))
396         Вызывает DeformableComponent->PreSolverUpdate()
397         Если (FDataMapValue Value = DeformableComponent->NewDeformableData())
399           Вызывает DataMap.Add(DeformableComponent, Value)
405   Вызывает GameThreadSolver.PushInputPackage(GameThreadSolver.GetFrame(), MoveTemp(DataMap))
```

<a id="sym-221017"></a>

## UDeformableSolverComponent::ReadFromSimulation

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableSolverComponent.cpp, строка 409 · function

```
void UDeformableSolverComponent::ReadFromSimulation(float DeltaTime,const bool bAsyncTask)
```

AST · строки 409–440

```
411 Вызывает SCOPE_CYCLE_COUNTER(STAT_ChaosDeformable_UDeformableSolverComponent_UpdateFromSimulation)
412 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ChaosDeformable_UDeformableSolverComponent_UpdateFromSimulation)
414 Если (FleshSolverProxy.Solver)
416   Объявляет — FDeformableSolver::FGameThreadAccess GameThreadSolver = GameThreadAccess();
417   Объявляет — TUniquePtr<FDeformablePackage> Output(nullptr);
418   Цикл с условием — while (TUniquePtr<FDeformablePackage> SolverOutput = GameThreadSolver.PullOutputPackage())
420     Вызывает Output.Reset(SolverOutput.Release())
423   Если (Output)
425     Перебор — for (TObjectPtr<UDeformablePhysicsComponent>& DeformableComponent : ConnectedObjects.DeformableComponents)
427       Если (DeformableComponent)
429         Если (IsSimulating(DeformableComponent))
431           Если (const FDataMapValue* Buffer = Output->ObjectMap.Find(DeformableComponent))
433             Вызывает DeformableComponent->UpdateFromSimulation(Buffer)
```

<a id="sym-221018"></a>

## UDeformableSolverComponent::ReadRestartData

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableSolverComponent.cpp, строка 442 · function

```
void UDeformableSolverComponent::ReadRestartData()
```

AST · строки 442–466

```
444 Если (FleshSolverProxy.Solver)
446   Объявляет — FDeformableSolver::FGameThreadAccess GameThreadSolver = GameThreadAccess();
448   Объявляет — Chaos::Softs::FDeformableDataMap DataMap;
449   Перебор — for (TObjectPtr<UDeformablePhysicsComponent>& DeformableComponent : ConnectedObjects.DeformableComponents)
451     Если (DeformableComponent)
453       Если (IsSimulating(DeformableComponent))
455         Вызывает DeformableComponent->PreSolverUpdate()
456         Если (FDataMapValue Value = DeformableComponent->WriteRestartDataToSimulation())
458           Вызывает DataMap.Add(DeformableComponent, Value)
464   Вызывает GameThreadSolver.PushRestartPackage(GameThreadSolver.GetFrame(), MoveTemp(DataMap))
```

<a id="sym-221019"></a>

## UDeformableSolverComponent::CanEditChange

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableSolverComponent.cpp, строка 470 · function

```
bool UDeformableSolverComponent::CanEditChange(const FProperty * InProperty) const
```

AST · строки 470–486

```
472 Если (!Super::CanEditChange(InProperty))
474   Возвращает false
477 Объявляет — const FName& Name = InProperty->GetFName();
479 Если (Name == GET_MEMBER_NAME_CHECKED(ThisClass, SimulationAsset))
481   Объявляет — static const auto CVarEnableSimulationDataflow = IConsoleManager::Get().FindConsoleVariable(TEXT("p.Dataflow.EnableSimulation"));
482   Возвращает CVarEnableSimulationDataflow->GetBool()
485 Возвращает true
```

<a id="sym-221020"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableSolverThreading.cpp, строка 8 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogChaosDeformableSolverThreading,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-221021"></a>

## FParallelDeformableTask::DoTask

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableSolverThreading.cpp, строка 18 · function

```
void FParallelDeformableTask::DoTask(ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

AST · строки 18–25

```
20 Вызывает UE_LOGF(LogChaosDeformableSolverThreading, Verbose, "FDeformableTickFunction::ExecuteTick")
21 Если (DeformableSolverComponent)
23   Вызывает DeformableSolverComponent->Simulate(DeltaTime)
```

<a id="sym-221022"></a>

## FParallelDeformableTask::GetDesiredThread

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableSolverThreading.cpp, строка 27 · function

```
ENamedThreads::Type FParallelDeformableTask::GetDesiredThread()
```

AST · строки 27–34

```
29 Если (CChaos_FParallelDeformableTaskPriority.Get() != 0)
31   Возвращает CChaos_FParallelDeformableTaskPriority.Get()
33 Возвращает ENamedThreads::GameThread
```

<a id="sym-221023"></a>

## FParallelDeformableTask::GetSubsequentsMode

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableSolverThreading.cpp, строка 36 · function

```
ESubsequentsMode::Type FParallelDeformableTask::GetSubsequentsMode()
```

AST · строки 36–39

```
38 Возвращает ESubsequentsMode::TrackSubsequents
```

<a id="sym-221024"></a>

## FDeformableEndTickFunction::ExecuteTick

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableSolverThreading.cpp, строка 42 · function

```
void FDeformableEndTickFunction::ExecuteTick(float DeltaTime,enum ELevelTick TickType,ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

AST · строки 42–50

```
44 Вызывает UE_LOGF(LogChaosDeformableSolverThreading, Verbose, "FDeformableTickFunction::ExecuteTick")
46 Если (DeformableSolverComponent)
48   Вызывает DeformableSolverComponent->ReadFromSimulation(DeltaTime,false)
```

<a id="sym-221025"></a>

## FDeformableEndTickFunction::DiagnosticMessage

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableSolverThreading.cpp, строка 52 · function

```
FString FDeformableEndTickFunction::DiagnosticMessage()
```

AST · строки 52–59

```
54 Если (DeformableSolverComponent)
56   Возвращает DeformableSolverComponent->GetFullName() + TEXT("[DeformableSolverComponent]")
58 Возвращает TEXT("<NULL>[DeformableSolverComponent]")
```

<a id="sym-221026"></a>

## FDeformableEndTickFunction::DiagnosticContext

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableSolverThreading.cpp, строка 61 · function

```
FName FDeformableEndTickFunction::DiagnosticContext(bool bDetailed)
```

AST · строки 61–64

```
63 Возвращает FName(TEXT("FDeformableTickFunction"))
```

<a id="sym-221027"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableTetrahedralComponent.cpp, строка 47 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogDeformableTetrahedralComponentInternal,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-221028"></a>

## UDeformableTetrahedralComponent::UDeformableTetrahedralComponent

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableTetrahedralComponent.cpp, строка 50 · function

```
UDeformableTetrahedralComponent::UDeformableTetrahedralComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 50–61

```
51 Инициализирует — : Super(ObjectInitializer) , GPUBufferManager(this)
54 Записывает в Mesh значение ObjectInitializer.CreateDefaultSubobject<UProceduralMeshComponent>(this, TEXT("Flesh Visualization Component"))
55 Записывает в PrimaryComponentTick.TickGroup значение TG_LastDemotable
56 Записывает в PrimaryComponentTick.bCanEverTick значение CVarParams.bDoDrawSimulationMesh
57 Записывает в bTickInEditor значение CVarParams.bDoDrawSimulationMesh
59 Записывает в DynamicCollection значение ObjectInitializer.CreateDefaultSubobject<UFleshDynamicAsset>(this, TEXT("Flesh Dynamic Asset"))
60 Записывает в SimulationCollection значение ObjectInitializer.CreateDefaultSubobject<USimulationAsset>(this, TEXT("Flesh Simulation Asset"))
```

<a id="sym-221029"></a>

## UDeformableTetrahedralComponent::~UDeformableTetrahedralComponent

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableTetrahedralComponent.cpp, строка 63 · function

```
UDeformableTetrahedralComponent::~UDeformableTetrahedralComponent()
```

AST · строки 63–66

```
65 Если (RenderMesh)
65   Операция — delete RenderMesh
```

<a id="sym-221030"></a>

## UDeformableTetrahedralComponent::Invalidate

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableTetrahedralComponent.cpp, строка 68 · function

```
void UDeformableTetrahedralComponent::Invalidate()
```

Выполняет присваивание bBoundsNeedsUpdate из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 68–71

```
70 Записывает в bBoundsNeedsUpdate значение true
```

<a id="sym-221031"></a>

## UDeformableTetrahedralComponent::OnRegister

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableTetrahedralComponent.cpp, строка 73 · function

```
void UDeformableTetrahedralComponent::OnRegister()
```

AST · строки 73–80

```
75 Если (bBoundsNeedsUpdate)
77   Вызывает UpdateLocalBounds()
79 Вызывает Super::OnRegister()
```

<a id="sym-221032"></a>

## UDeformableTetrahedralComponent::EndPlay

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableTetrahedralComponent.cpp, строка 82 · function

```
void UDeformableTetrahedralComponent::EndPlay(const EEndPlayReason::Type ReasonEnd)
```

AST · строки 82–94

```
84 Если (GetDynamicCollection())
86   Вызывает GetDynamicCollection()->Reset()
88 Если (GetSimulationCollection())
90   Вызывает GetSimulationCollection()->Reset()
93 Вызывает Super::EndPlay(ReasonEnd)
```

<a id="sym-221033"></a>

## UDeformableTetrahedralComponent::SetRestCollection

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableTetrahedralComponent.cpp, строка 96 · function

```
void UDeformableTetrahedralComponent::SetRestCollection(const UFleshAsset * InRestCollection)
```

AST · строки 96–105

```
98 Записывает в RestCollection значение InRestCollection
99 Вызывает ResetDynamicCollection()
101 Вызывает RecreatePhysicsState()
102 Вызывает Invalidate()
103 Вызывает UpdateLocalBounds()
104 Вызывает ResetProceduralMesh()
```

<a id="sym-221034"></a>

## UDeformableTetrahedralComponent::NewProxy

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableTetrahedralComponent.cpp, строка 108 · function

```
UDeformablePhysicsComponent::FThreadingProxy * UDeformableTetrahedralComponent::NewProxy()
```

AST · строки 108–147

```
110 Вызывает PERF_SCOPE(STAT_ChaosDeformable_UDeformableTetrahedralComponent_NewProxy)
112 Вызывает UpdateSimSpaceTransformIndex()
113 Если (const UFleshAsset* RestAsset = GetRestCollection())
115   Если (TSharedPtr<const FFleshCollection> Rest = RestAsset->GetFleshCollection())
117     Если (Rest->NumElements(FGeometryCollection::VerticesGroup))
119       Если (!GetDynamicCollection())
121         Записывает в DynamicCollection значение NewObject<UFleshDynamicAsset>(this, TEXT("Flesh Dynamic Asset"))
123       Если (!GetSimulationCollection())
125         Записывает в SimulationCollection значение NewObject<USimulationAsset>(this, TEXT("Flesh Simulation Asset"))
128       Вызывает GetDynamicCollection()->Reset(Rest.Get())
129       Если (const FManagedArrayCollection* Dynamic = GetDynamicCollection()->GetCollection())
133         Объявляет — const FTransform& ComponentToWorldXf = GetComponentTransform();
134         Объявляет — const FTransform ComponentToSimXf = GetSimSpaceRestTransform();
135         Возвращает new FFleshThreadingProxy( this, ComponentToWorldXf, ComponentToSimXf, SimulationSpace.SimSpace, Rest.ToSharedRef(), *Dynamic)
146 Возвращает nullptr
```

<a id="sym-221035"></a>

## UDeformableTetrahedralComponent::NewDeformableData

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableTetrahedralComponent.cpp, строка 149 · function

```
UDeformablePhysicsComponent::FDataMapValue UDeformableTetrahedralComponent::NewDeformableData()
```

AST · строки 149–283

```
151 Вызывает PERF_SCOPE(STAT_ChaosDeformable_UDeformableTetrahedralComponent_NewDeformableData)
153 Объявляет — using namespace GeometryCollection::Facades;
154 Если (GetOwner())
156   Если (const UFleshAsset* FleshAsset = GetRestCollection())
158     Если (TSharedPtr<const FFleshCollection> Rest = FleshAsset->GetFleshCollection())
160       Объявляет — FTransformSource TransformSource(*Rest);
161       Объявляет — FMuscleActivationFacade MuscleActivationFacade(*Rest);
163       Если (TransformSource.IsValid())
165         Объявляет — TArray<USkeletalMeshComponent*> SkeletalMeshComponents;
166         Вызывает GetOwner()->GetComponents<USkeletalMeshComponent>(SkeletalMeshComponents)
168         Если (const TManagedArray<FTransform3f>* RestTransforms = Rest->FindAttribute<FTransform3f>(FTransformCollection::TransformAttribute, FTransformCollection::TransformGroup))
170           Объявляет — auto ToDoubleLocal = [](const TArray<FTransform3f>& Src, TArray<FTransform>& Tar) { // @todo : Push floats through to the solver and avoid the copy. Tar.AddUninitialized(Src.Num()); for (int i = 0; i < Src.Num(); i++) Tar[i] = FTransform(Src[i]); };
176           Объявляет — TArray<FTransform3f> FloatRestTransform = RestTransforms->GetConstArray();
177           Объявляет — TArray<FTransform> AnimationTransforms;
177           Вызывает ToDoubleLocal(FloatRestTransform, AnimationTransforms)
178           Объявляет — TArray<FTransform> ComponentPose;
178           Вызывает ToDoubleLocal(FloatRestTransform, ComponentPose)
179           Объявляет — TArray<int32> OverrideMuscleActivationIndices;
180           Объявляет — TArray<float> OverrideMuscleActivationValues;
183           Перебор — for (const USkeletalMeshComponent* SkeletalMeshComponent : SkeletalMeshComponents)
185             Если (const USkeletalMesh* SkeletalMesh = SkeletalMeshComponent->GetSkeletalMeshAsset())
187               Если (const USkeleton* Skeleton = SkeletalMesh->GetSkeleton())
189                 Объявляет — TSet<int32> Roots = TransformSource.GetTransformSource(Skeleton->GetName(), Skeleton->GetGuid().ToString(), SkeletalMesh->GetName());
190                 Если (!Roots.IsEmpty() && ensureMsgf(Roots.Num() == 1, TEXT("Error: Only supports a single root per skeleton.(%s)"), *Skeleton->GetName()))
192                   Объявляет — TArray<FTransform> ComponentLocalPose;
193                   Вызывает UE::Dataflow::Animation::GlobalTransforms(SkeletalMesh->GetRefSkeleton(), ComponentLocalPose)
195                   Объявляет — const TArray<FTransform>& ComponentTransforms = SkeletalMeshComponent->GetComponentSpaceTransforms();
196                   Если (ComponentLocalPose.Num() == ComponentTransforms.Num())
198                     Цикл — for (int Adx = Roots.Array()[0], Cdx = 0; Adx < AnimationTransforms.Num() && Cdx < ComponentTransforms.Num(); Adx++, Cdx++)
201                       Записывает в AnimationTransforms[Adx] значение ComponentTransforms[Cdx]
202                       Записывает в ComponentPose[Adx] значение ComponentLocalPose[Cdx]
204                       Если (SimulationSpace.SimSpaceTransformGlobalIndex == INDEX_NONE && SimulationSpace.SimSpaceTransformIndex == Cdx && SkeletalMesh == SimulationSpace.SimSpaceSkeletalMesh)
208                         Записывает в SimulationSpace.SimSpaceTransformGlobalIndex значение Adx
218             Если (MuscleActivationFacade.IsValid())
220               Ветка препроцессора — #if WITH_EDITOR
221                 Объявляет — const FBlendedHeapCurve& AnimCurve = SkeletalMeshComponent->GetAnimationCurves();
222                 Вызывает OverrideMuscleActivationIndices.Reserve(AnimCurve.Num())
223                 Вызывает OverrideMuscleActivationValues.Reserve(AnimCurve.Num())
224                 Вызывает AnimCurve.ForEachElement( [&MuscleActivationFacade, &OverrideMuscleActivationIndices, &OverrideMuscleActivationValues] (const UE::Anim::FCurveElement& Element) { for (int32 MuscleIdx : MuscleActivationFacade.FindMuscleIndexByCurveName(Element.Name.ToString())) { OverrideMuscleActivationIndices.Add(MuscleIdx); OverrideMuscleActivationValues.Add(Element.Value); } })
238           Объявляет — FTransform BoneSpaceXf;
239           Если (AnimationTransforms.IsValidIndex(SimulationSpace.SimSpaceTransformGlobalIndex))
241             Записывает в BoneSpaceXf значение FTransform(AnimationTransforms[SimulationSpace.SimSpaceTransformGlobalIndex])
243           Иначе
245             Записывает в BoneSpaceXf значение FTransform::Identity
248           Возвращает FDataMapValue( new Chaos::Softs::FFleshThreadingProxy::FFleshInputBuffer( MoveTemp(*GetSimulationCollection()->GetCollection()), this->GetComponentTransform(), BoneSpaceXf, SimulationSpace.SimSpaceTransformGlobalIndex, MoveTemp(AnimationTransforms), MoveTemp(ComponentPose), BodyForces.bApplyGravity, BodyForces.StiffnessMultiplier, BodyForces.DampingMultiplier, MassMultiplier, BodyForces.IncompressibilityMultiplier, BodyForces.InflationMultiplier, MoveTemp(OverrideMuscleActivationIndices), MoveTemp(OverrideMuscleActivationValues), this))
270 Возвращает FDataMapValue( new Chaos::Softs::FFleshThreadingProxy::FFleshInputBuffer( MoveTemp(*GetSimulationCollection()->GetCollection()), this->GetComponentTransform(), GetSimSpaceRestTransform(), SimulationSpace.SimSpaceTransformGlobalIndex, BodyForces.bApplyGravity, BodyForces.StiffnessMultiplier, BodyForces.DampingMultiplier, MassMultiplier, BodyForces.IncompressibilityMultiplier, BodyForces.InflationMultiplier, this))
```

<a id="sym-221036"></a>

## UDeformableTetrahedralComponent::NewDeformableData::__anonb33464930102

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableTetrahedralComponent.cpp, строка 170 · function

```
UDeformableTetrahedralComponent::NewDeformableData::__anonb33464930102(const TArray<FTransform3f>& Src, TArray<FTransform>& Tar)
```

Лямбда AST · строки 170–174

```
170 Захват лямбды — []
172 Вызывает Tar.AddUninitialized(Src.Num())
173 Цикл — for (int i = 0; i < Src.Num(); i++)
173   Записывает в Tar[i] значение FTransform(Src[i])
```

<a id="sym-221037"></a>

## UDeformableTetrahedralComponent::NewDeformableData::__anonb33464930202

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableTetrahedralComponent.cpp, строка 227 · function

```
UDeformableTetrahedralComponent::NewDeformableData::__anonb33464930202(const UE::Anim::FCurveElement& Element)
```

Лямбда AST · строки 227–233

```
225 Захват лямбды — [&MuscleActivationFacade, &OverrideMuscleActivationIndices, &OverrideMuscleActivationValues]
228 Перебор — for (int32 MuscleIdx : MuscleActivationFacade.FindMuscleIndexByCurveName(Element.Name.ToString()))
230   Вызывает OverrideMuscleActivationIndices.Add(MuscleIdx)
231   Вызывает OverrideMuscleActivationValues.Add(Element.Value)
```

<a id="sym-221038"></a>

## UDeformableTetrahedralComponent::GetSimSpaceBoneNameOptions

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableTetrahedralComponent.cpp, строка 285 · function

```
TArray<FString> UDeformableTetrahedralComponent::GetSimSpaceBoneNameOptions() const
```

AST · строки 285–301

```
287 Объявляет — TArray<FString> Names;
288 Если (RestCollection)
290   Если (RestCollection->SkeletalMesh)
292     Объявляет — const FReferenceSkeleton& RefSkeleton = RestCollection->SkeletalMesh->GetSkeleton()->GetReferenceSkeleton();
293     Вызывает Names.SetNum(RefSkeleton.GetNum())
294     Цикл — for (int32 i = 0; i < RefSkeleton.GetNum(); i++)
296       Записывает в Names[i] значение RefSkeleton.GetBoneName(i).ToString()
300 Возвращает Names
```

<a id="sym-221039"></a>

## UDeformableTetrahedralComponent::UpdateSimSpaceTransformIndex

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableTetrahedralComponent.cpp, строка 303 · function

```
bool UDeformableTetrahedralComponent::UpdateSimSpaceTransformIndex()
```

AST · строки 303–327

```
305 Записывает в SimulationSpace.SimSpaceTransformIndex значение INDEX_NONE
306 Записывает в SimulationSpace.SimSpaceSkeletalMesh значение nullptr
308 Если (SimulationSpace.SimSpace != ChaosDeformableSimSpace::Bone)
310   Возвращает false
313 Если (RestCollection && RestCollection->SkeletalMesh)
315   Объявляет — const FReferenceSkeleton& RefSkeleton = RestCollection->SkeletalMesh->GetSkeleton()->GetReferenceSkeleton();
316   Цикл — for (int32 i = 0; i < RefSkeleton.GetNum(); i++)
318     Если (RefSkeleton.GetBoneName(i).ToString() == SimulationSpace.SimSpaceBoneName.ToString())
320       Записывает в SimulationSpace.SimSpaceSkeletalMesh значение RestCollection->SkeletalMesh
321       Записывает в SimulationSpace.SimSpaceTransformIndex значение i
322       Возвращает true
326 Возвращает false
```

<a id="sym-221040"></a>

## UDeformableTetrahedralComponent::GetSimSpaceRestTransform

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableTetrahedralComponent.cpp, строка 329 · function

```
FTransform UDeformableTetrahedralComponent::GetSimSpaceRestTransform() const
```

AST · строки 329–350

```
331 Если (SimulationSpace.SimSpaceSkeletalMesh == nullptr)
333   Возвращает FTransform::Identity
336 Объявляет — TArray<FTransform> ComponentTransforms;
337 Вызывает ComponentTransforms.SetNum(SimulationSpace.SimSpaceSkeletalMesh->GetRefSkeleton().GetNum())
339 Вызывает SimulationSpace.SimSpaceSkeletalMesh->FillComponentSpaceTransforms( SimulationSpace.SimSpaceSkeletalMesh->GetRefSkeleton().GetRefBonePose(), SimulationSpace.SimSpaceSkeletalMesh->GetResourceForRendering()->LODRenderData[0].RequiredBones, ComponentTransforms)
344 Если (!ComponentTransforms.IsValidIndex(SimulationSpace.SimSpaceTransformIndex))
346   Возвращает FTransform::Identity
348 Объявляет — const FTransform& ComponentToBone = ComponentTransforms[SimulationSpace.SimSpaceTransformIndex];
349 Возвращает ComponentToBone
```

<a id="sym-221041"></a>

## UDeformableTetrahedralComponent::UpdateFromSimulation

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableTetrahedralComponent.cpp, строка 352 · function

```
void UDeformableTetrahedralComponent::UpdateFromSimulation(const FDataMapValue * SimulationBuffer)
```

AST · строки 352–399

```
354 Вызывает PERF_SCOPE(STAT_ChaosDeformable_UDeformableTetrahedralComponent_UpdateFromSimualtion)
355 Если (const FFleshThreadingProxy::FFleshOutputBuffer* FleshBuffer = (*SimulationBuffer)->As<FFleshThreadingProxy::FFleshOutputBuffer>())
357   Если (GetDynamicCollection())
360     Объявляет — auto UEVertd = [](FVector3f V) { return FVector3d(V.X, V.Y, V.Z); };
361     Объявляет — auto UEVertf = [](FVector3d V) { return FVector3f(V.X, V.Y, V.Z); };
363     Объявляет — TManagedArray<FVector3f>& DynamicVertex = GetDynamicCollection()->GetPositions();
364     Объявляет — const TManagedArray<FVector3f>& SimulationVertex = FleshBuffer->Dynamic.GetAttribute<FVector3f>("Vertex", FGeometryCollection::VerticesGroup);
366     Объявляет — TArray<FTransform3f> Transforms;
367     Объявляет — const TManagedArray<int32>& Parent = GetRestCollection()->GetFleshCollection()->GetAttribute<int32>(FTransformCollection::ParentAttribute, FTransformCollection::TransformGroup);
368     Объявляет — const TManagedArray<FTransform3f>& Transform = GetRestCollection()->GetFleshCollection()->GetAttribute<FTransform3f>(FTransformCollection::TransformAttribute, FTransformCollection::TransformGroup);
369     Объявляет — const TManagedArray<int32>& BoneIndex = GetRestCollection()->GetFleshCollection()->GetAttribute<int32>("BoneMap", FGeometryCollection::VerticesGroup);
370     Вызывает GeometryCollectionAlgo::GlobalMatrices(Transform, Parent, Transforms)
372     Цикл — for (int i = DynamicVertex.Num() - 1; i >= 0; i--)
374       Если (0 < BoneIndex[i] && BoneIndex[i] < Transforms.Num())
376         Записывает в DynamicVertex[i] значение Transforms[BoneIndex[i]].TransformPosition(SimulationVertex[i])
378       Иначе
380         Записывает в DynamicVertex[i] значение SimulationVertex[i]
385     Если (CVarParams.bUpdateGPUBuffersOnTick)
388       Вызывает GPUBufferManager.UpdateGPUBuffers()
393     Если (CVarParams.bDoDrawSkeletalMeshBindingPositions)
395       Вызывает DebugDrawSkeletalMeshBindingPositions()
```

<a id="sym-221042"></a>

## UDeformableTetrahedralComponent::UpdateFromSimulation::__anonb33464930302

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableTetrahedralComponent.cpp, строка 360 · function

```
UDeformableTetrahedralComponent::UpdateFromSimulation::__anonb33464930302(FVector3f V)
```

Лямбда AST · строки 360–360

```
360 Захват лямбды — []
360 Возвращает FVector3d(V.X, V.Y, V.Z)
```

<a id="sym-221043"></a>

## UDeformableTetrahedralComponent::UpdateFromSimulation::__anonb33464930402

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableTetrahedralComponent.cpp, строка 361 · function

```
UDeformableTetrahedralComponent::UpdateFromSimulation::__anonb33464930402(FVector3d V)
```

Лямбда AST · строки 361–361

```
361 Захват лямбды — []
361 Возвращает FVector3f(V.X, V.Y, V.Z)
```

<a id="sym-221044"></a>

## UDeformableTetrahedralComponent::WriteRestartDataToSimulation

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableTetrahedralComponent.cpp, строка 401 · function

```
UDeformablePhysicsComponent::FDataMapValue UDeformableTetrahedralComponent::WriteRestartDataToSimulation()
```

AST · строки 401–409

```
403 Если (!GetDynamicCollection())
405   Вызывает ResetDynamicCollection()
407 Возвращает FDataMapValue( new Chaos::Softs::FFleshThreadingProxy::FFleshRestartBuffer(*GetDynamicCollection()->GetCollection(), this))
```

<a id="sym-221045"></a>

## UDeformableTetrahedralComponent::UpdateLocalBounds

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableTetrahedralComponent.cpp, строка 411 · function

```
void UDeformableTetrahedralComponent::UpdateLocalBounds()
```

AST · строки 411–426

```
413 Если (bBoundsNeedsUpdate && RestCollection)
416   Объявляет — FFleshAssetEdit EditObject = RestCollection->EditCollection();
417   Если (FFleshCollection* Collection = EditObject.GetFleshCollection())
419     Вызывает Collection->UpdateBoundingBox()
422   Записывает в BoundingBox значение RestCollection->GetFleshCollection()->GetBoundingBox()
423   Записывает в bBoundsNeedsUpdate значение false
```

<a id="sym-221046"></a>

## UDeformableTetrahedralComponent::CalcBounds

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableTetrahedralComponent.cpp, строка 428 · function

```
FBoxSphereBounds UDeformableTetrahedralComponent::CalcBounds(const FTransform & LocalToWorldIn) const
```

AST · строки 428–431

```
430 Возвращает BoundingBox.TransformBy(GetComponentTransform())
```

<a id="sym-221047"></a>

## UDeformableTetrahedralComponent::ResetDynamicCollection

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableTetrahedralComponent.cpp, строка 433 · function

```
void UDeformableTetrahedralComponent::ResetDynamicCollection()
```

AST · строки 433–449

```
435 Если (const UFleshAsset* RestAsset = GetRestCollection())
437   Если (!GetDynamicCollection())
439     Записывает в DynamicCollection значение NewObject<UFleshDynamicAsset>(this, TEXT("Flesh Dynamic Asset"))
441   Вызывает GetDynamicCollection()->Reset(RestAsset->GetFleshCollection().Get())
443   Если (!GetDynamicCollection()->GetCollection() || !GetDynamicCollection()->GetCollection()->NumElements(FGeometryCollection::VerticesGroup))
446     Вызывает ResetProceduralMesh()
```

<a id="sym-221048"></a>

## UDeformableTetrahedralComponent::BeginPlay

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableTetrahedralComponent.cpp, строка 455 · function

```
void UDeformableTetrahedralComponent::BeginPlay()
```

AST · строки 455–470

```
457 Вызывает Super::BeginPlay()
459 Если (ASkeletalMeshActor* SkeletalMeshActor = Cast<ASkeletalMeshActor>(GetOwner()))
461   Если (USkeletalMeshComponent* SkeletalMeshComponent = SkeletalMeshActor->GetSkeletalMeshComponent())
463     Вызывает PrimaryComponentTick.AddPrerequisite(SkeletalMeshComponent, SkeletalMeshComponent->PrimaryComponentTick)
466 Если (PrimarySolverComponent)
468   Вызывает PrimaryComponentTick.AddPrerequisite(PrimarySolverComponent.Get(), PrimarySolverComponent->PrimaryComponentTick)
```

<a id="sym-221049"></a>

## UDeformableTetrahedralComponent::TickComponent

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableTetrahedralComponent.cpp, строка 472 · function

```
void UDeformableTetrahedralComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

AST · строки 472–485

```
474 Вызывает PERF_SCOPE(STAT_ChaosDeformable_UDeformableTetrahedralComponent_TickComponent)
475 Вызывает Super::TickComponent(DeltaTime, TickType, ThisTickFunction)
477 Если (IsVisible())
479   Вызывает RenderProceduralMesh()
481 Иначе
483   Вызывает ResetProceduralMesh()
```

<a id="sym-221050"></a>

## UDeformableTetrahedralComponent::ResetProceduralMesh

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableTetrahedralComponent.cpp, строка 487 · function

```
void UDeformableTetrahedralComponent::ResetProceduralMesh()
```

AST · строки 487–498

```
489 Если (Mesh && RenderMesh)
491   Вызывает Mesh->ClearAllMeshSections()
493 Если (RenderMesh)
495   Операция — delete RenderMesh
496   Записывает в RenderMesh значение nullptr
```

<a id="sym-221051"></a>

## UDeformableTetrahedralComponent::RenderProceduralMesh

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableTetrahedralComponent.cpp, строка 500 · function

```
void UDeformableTetrahedralComponent::RenderProceduralMesh()
```

AST с фрагментами · строки 500–658

```
502 Объявляет — bool bCanRender = false;
503 Если (const UFleshAsset* FleshAsset = GetRestCollection())
505   Если (IsVisible())
507     Ветка препроцессора — #if WITH_EDITORONLY_DATA
508       Если (FleshAsset->bRenderInEditor)
511         Если (Mesh && CVarParams.bDoDrawSimulationMesh)
513           Вызывает PERF_SCOPE(STAT_ChaosDeformable_UDeformableTetrahedralComponent_RenderProceduralMesh)
515           Если (TSharedPtr<const FFleshCollection> FleshCollection = FleshAsset->GetFleshCollection())
517             Объявляет — const Chaos::FFleshCollectionFacade Flesh(*FleshCollection);
519             Объявляет — int32 NumVertices = Flesh.NumVertices();
520             Объявляет — int32 NumFaces = Flesh.NumFaces();
521             Если (NumFaces && NumVertices)
523               Если (RenderMesh && RenderMesh->Vertices.Num() != NumFaces * 3)
525                 Вызывает ResetProceduralMesh()
528               Если (!RenderMesh)
530                 Записывает в RenderMesh значение new FFleshRenderMesh
531                 Объявляет — TArray<FVector3f> Vertex;
532                 Вызывает Flesh.ComponentSpaceVertices(Vertex)
533                 Объявляет — const TManagedArray<FLinearColor>* Color = FleshCollection->FindAttributeTyped<FLinearColor>(FGeometryCollection::ColorAttribute, FGeometryCollection::VerticesGroup);
534                 Цикл — for (int i = 0; i < NumFaces; ++i)
536                   Объявляет — const auto& P1 = Vertex[Flesh.Indices[i][0]];
537                   Объявляет — const auto& P2 = Vertex[Flesh.Indices[i][1]];
538                   Объявляет — const auto& P3 = Vertex[Flesh.Indices[i][2]];
540                   Вызывает RenderMesh->Vertices.Add(FVector(P1))
541                   Вызывает RenderMesh->Vertices.Add(FVector(P2))
542                   Вызывает RenderMesh->Vertices.Add(FVector(P3))
543                   Если (Color)
545                     Вызывает RenderMesh->Colors.Add((*Color)[Flesh.Indices[i][0]])
546                     Вызывает RenderMesh->Colors.Add((*Color)[Flesh.Indices[i][1]])
547                     Вызывает RenderMesh->Colors.Add((*Color)[Flesh.Indices[i][2]])
549                   Иначе
551                     Вызывает RenderMesh->Colors.Add(FLinearColor::White)
552                     Вызывает RenderMesh->Colors.Add(FLinearColor::White)
553                     Вызывает RenderMesh->Colors.Add(FLinearColor::White)
556                   Вызывает RenderMesh->UVs.Add(FVector2D(0, 0))
557                   Вызывает RenderMesh->UVs.Add(FVector2D(0, 0))
558                   Вызывает RenderMesh->UVs.Add(FVector2D(0, 0))
560                   Вызывает RenderMesh->Triangles.Add(3 * i)
561                   Вызывает RenderMesh->Triangles.Add(3 * i + 1)
562                   Вызывает RenderMesh->Triangles.Add(3 * i + 2)
564                   Объявляет — auto Normal = -Chaos::FVec3::CrossProduct(P3 - P1, P2 - P1);
565                   Вызывает RenderMesh->Normals.Add(Normal)
566                   Вызывает RenderMesh->Normals.Add(Normal)
567                   Вызывает RenderMesh->Normals.Add(Normal)
569                   Объявляет — auto Tangent = (P2 - P1).GetSafeNormal();
570                   Вызывает RenderMesh->Tangents.Add(FProcMeshTangent(Tangent[0], Tangent[1], Tangent[2]))
571                   Записывает в Tangent значение (P3 - P2).GetSafeNormal()
572                   Вызывает RenderMesh->Tangents.Add(FProcMeshTangent(Tangent[0], Tangent[1], Tangent[2]))
573                   Записывает в Tangent значение (P1 - P3).GetSafeNormal()
574                   Вызывает RenderMesh->Tangents.Add(FProcMeshTangent(Tangent[0], Tangent[1], Tangent[2]))
576                 Если (Material)
578                   Вызывает Mesh->SetMaterial(0, Material)
580                 Вызывает Mesh->SetRelativeTransform(GetComponentTransform())
581                 Вызывает Mesh->CreateMeshSection_LinearColor(0, RenderMesh->Vertices, RenderMesh->Triangles, RenderMesh->Normals, RenderMesh->UVs, RenderMesh->Colors, RenderMesh->Tangents, false)
583               Иначе
585                 Объявляет — TArray<FVector3f> RenderVertex;
586                 Вызывает Flesh.ComponentSpaceVertices(RenderVertex)
587                 Объявляет — const UFleshDynamicAsset* ConstDynamicCollection = GetDynamicCollection();
588                 Если (ConstDynamicCollection)
590                   Объявляет — const TManagedArray<FVector3f>* DynamicVertex = ConstDynamicCollection->FindPositions();
591                   Если ((DynamicVertex->Num() > 0) && (DynamicVertex->Num() == RenderVertex.Num()))
592                     Записывает в RenderVertex значение DynamicVertex->GetConstArray()
593                   Объявляет — auto ActivationToColor = [](float Activation) { return FLinearColor(Activation, 0.f, 1.f - Activation); };
595                   Объявляет — const TManagedArray<float>* VertexActivations = ConstDynamicCollection->FindActivations();
596                   Если (VertexActivations && RenderMesh->Colors.Num() == 3 * NumFaces && VertexActivations->Num() == NumVertices)
598                     Цикл — for (int32 i = 0; i < NumFaces; ++i)
600                       Цикл — for (int j = 0; j < 3; ++j)
602                         Объявляет — float Activation = (*VertexActivations)[Flesh.Indices[i][j]];
603                         Если (Activation >= 0)
605                           Записывает в RenderMesh->Colors[3 * i + j] значение ActivationToColor(Activation)
607                         Иначе
609                           Записывает в RenderMesh->Colors[3 * i + j] значение FLinearColor::White
615                 Объявляет — auto InRange = [](int32 Size, int32 Val) { return 0 <= Val && Val < Size; };
618                 Цикл — for (int i = 0; i < NumFaces; ++i)
620                   Объявляет — const auto& P1 = RenderVertex[Flesh.Indices[i][0]];
621                   Объявляет — const auto& P2 = RenderVertex[Flesh.Indices[i][1]];
622                   Объявляет — const auto& P3 = RenderVertex[Flesh.Indices[i][2]];
624                   Записывает в RenderMesh->Vertices[3 * i] значение FVector(P1)
625                   Записывает в RenderMesh->Vertices[3 * i + 1] значение FVector(P2)
626                   Записывает в RenderMesh->Vertices[3 * i + 2] значение FVector(P3)
628                   Объявляет — auto Normal = Chaos::FVec3::CrossProduct(P3 - P1, P2 - P1);
629                   Записывает в RenderMesh->Normals[3 * i] значение Normal
630                   Записывает в RenderMesh->Normals[3 * i + 1] значение Normal
631                   Записывает в RenderMesh->Normals[3 * i + 2] значение Normal
633                   Объявляет — auto Tangent = (P2 - P1).GetSafeNormal();
634                   Записывает в RenderMesh->Tangents[3 * i] значение FProcMeshTangent(Tangent[0], Tangent[1], Tangent[2])
635                   Записывает в Tangent значение (P3 - P2).GetSafeNormal()
636                   Записывает в RenderMesh->Tangents[3 * i + 1] значение FProcMeshTangent(Tangent[0], Tangent[1], Tangent[2])
637                   Записывает в Tangent значение (P1 - P3).GetSafeNormal()
638                   Записывает в RenderMesh->Tangents[3 * i + 2] значение FProcMeshTangent(Tangent[0], Tangent[1], Tangent[2])
641                 Если (!Mesh->GetComponentTransform().Equals(GetComponentTransform()))
642                   Вызывает Mesh->SetRelativeTransform(GetComponentTransform())
644                 Вызывает Mesh->UpdateMeshSection_LinearColor(0, RenderMesh->Vertices, RenderMesh->Normals, RenderMesh->UVs, RenderMesh->Colors, RenderMesh->Tangents, false)
647               Записывает в bCanRender значение true
654 Если (!bCanRender)
656   Вызывает ResetProceduralMesh()
```

<a id="sym-221052"></a>

## UDeformableTetrahedralComponent::RenderProceduralMesh::__anonb33464930502

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableTetrahedralComponent.cpp, строка 593 · function

```
UDeformableTetrahedralComponent::RenderProceduralMesh::__anonb33464930502(float Activation)
```

Лямбда AST · строки 593–593

```
593 Захват лямбды — []
593 Возвращает FLinearColor(Activation, 0.f, 1.f - Activation)
```

<a id="sym-221053"></a>

## UDeformableTetrahedralComponent::RenderProceduralMesh::__anonb33464930602

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableTetrahedralComponent.cpp, строка 615 · function

```
UDeformableTetrahedralComponent::RenderProceduralMesh::__anonb33464930602(int32 Size, int32 Val)
```

Лямбда AST · строки 615–615

```
615 Захват лямбды — []
615 Возвращает 0 <= Val && Val < Size
```

<a id="sym-221054"></a>

## UDeformableTetrahedralComponent::DebugDrawSkeletalMeshBindingPositions

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableTetrahedralComponent.cpp, строка 661 · function

```
void UDeformableTetrahedralComponent::DebugDrawSkeletalMeshBindingPositions() const
```

AST · строки 661–690

```
663 Ветка препроцессора — #if WITH_EDITOR
664   Объявляет — auto UEVertd = [](FVector3f V) { return FVector3d(V.X, V.Y, V.Z); };
665   Объявляет — float SimulationBlendWeight = CVarParams.DrawSkeletalMeshBindingPositionsSimulationBlendWeight;
667   Если (const UFleshAsset* RestAsset = GetRestCollection())
669     Объявляет — const USkeletalMesh* SkeletalMesh = GetRestCollection() && GetRestCollection()->TargetDeformationSkeleton ? GetRestCollection()->TargetDeformationSkeleton : RestAsset->SkeletalMesh;
672     Если (SkeletalMesh)
674       Объявляет — TArray<bool> Influenced;
675       Объявляет — TArray<FVector> PosArray = GetSkeletalMeshEmbeddedPositionsInternal( ChaosDeformableBindingOption::ComponentPos, FTransform::Identity, "", SimulationBlendWeight, &Influenced);
678       Цикл — for (int i = 0; i < PosArray.Num(); i++)
680         Объявляет — const FVector& Pos = PosArray[i];
681         Если (Influenced[i])
683           Вызывает Chaos::FDebugDrawQueue::GetInstance().DrawDebugPoint( GetComponentTransform().TransformPosition(Pos), FColor::Yellow, true, 2.0f, SDPG_Foreground, 10)
```

<a id="sym-221055"></a>

## UDeformableTetrahedralComponent::DebugDrawSkeletalMeshBindingPositions::__anonb33464930702

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableTetrahedralComponent.cpp, строка 664 · function

```
UDeformableTetrahedralComponent::DebugDrawSkeletalMeshBindingPositions::__anonb33464930702(FVector3f V)
```

Лямбда AST · строки 664–664

```
664 Захват лямбды — []
664 Возвращает FVector3d(V.X, V.Y, V.Z)
```

<a id="sym-221056"></a>

## UDeformableTetrahedralComponent::GetSkeletalMeshBindingPositions

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableTetrahedralComponent.cpp, строка 692 · function

```
TArray<FVector> UDeformableTetrahedralComponent::GetSkeletalMeshBindingPositions(const USkeletalMesh * InSkeletalMesh) const
```

Возвращает результат GetSkeletalMeshBindingPositionsInternal с аргументами InSkeletalMesh, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 692–695

```
694 Возвращает GetSkeletalMeshBindingPositionsInternal(InSkeletalMesh, nullptr)
```

<a id="sym-221057"></a>

## UDeformableTetrahedralComponent::GetGeometryCachePositions

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableTetrahedralComponent.cpp, строка 697 · function

```
TArray<FVector3f> UDeformableTetrahedralComponent::GetGeometryCachePositions(const USkeletalMesh * SkeletalMesh) const
```

AST · строки 697–711

```
699 Объявляет — TArray<FVector3f> Positions;
700 Если (RestCollection && DynamicCollection && SkeletalMesh)
702   Объявляет — TSharedPtr<const FFleshCollection> FleshCollection = RestCollection->GetFleshCollection();
703   Объявляет — const TManagedArray<FVector3f>* RestVertices = RestCollection->FindPositions();
704   Объявляет — const TManagedArray<FVector3f>* SimulatedVertices = DynamicCollection->FindPositions();
705   Если (FleshCollection && RestVertices && SimulatedVertices)
707     Вызывает ChaosFlesh::BoundSurfacePositions(SkeletalMesh, FleshCollection.Get(), RestVertices, SimulatedVertices, Positions)
710 Возвращает Positions
```

<a id="sym-221058"></a>

## UDeformableTetrahedralComponent::GetGeometryCachePositions

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableTetrahedralComponent.cpp, строка 713 · function

```
TArray<FVector3f> UDeformableTetrahedralComponent::GetGeometryCachePositions(const UStaticMesh * StaticMesh) const
```

AST · строки 713–727

```
715 Объявляет — TArray<FVector3f> Positions;
716 Если (RestCollection && DynamicCollection && StaticMesh)
718   Объявляет — TSharedPtr<const FFleshCollection> FleshCollection = RestCollection->GetFleshCollection();
719   Объявляет — const TManagedArray<FVector3f>* RestVertices = RestCollection->FindPositions();
720   Объявляет — const TManagedArray<FVector3f>* SimulatedVertices = DynamicCollection->FindPositions();
721   Если (FleshCollection && RestVertices && SimulatedVertices)
723     Вызывает ChaosFlesh::BoundSurfacePositions(StaticMesh, FleshCollection.Get(), RestVertices, SimulatedVertices, Positions)
726 Возвращает Positions
```

<a id="sym-221059"></a>

## UDeformableTetrahedralComponent::GetMeshImportVertexMap

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableTetrahedralComponent.cpp, строка 729 · function

```
TOptional<TArray<int32>> UDeformableTetrahedralComponent::GetMeshImportVertexMap(const USkinnedAsset & SkinnedMeshAsset) const
```

AST · строки 729–807

```
731 Объявляет — constexpr int32 LODIndex = 0;
732 Объявляет — const TOptional<TArray<int32>> None;
733 Ветка препроцессора — #if WITH_EDITOR
734   Объявляет — const FSkeletalMeshModel* const MLDModel = SkinnedMeshAsset.GetImportedModel();
735   Если (!MLDModel)
737     Вызывает UE_LOGF(LogDeformableTetrahedralComponentInternal, Warning, "MLDModel is empty.")
738     Возвращает None
740   Если (!MLDModel->LODModels.IsValidIndex(LODIndex))
742     Вызывает UE_LOGF(LogDeformableTetrahedralComponentInternal, Warning, "LODIndex %d is not a valid index.", LODIndex)
743     Возвращает None
745   Объявляет — const FSkeletalMeshLODModel& MLDLOD = MLDModel->LODModels[LODIndex];
746   Объявляет — const TArray<int32>& Map = MLDLOD.MeshToImportVertexMap;
747   Если (Map.IsEmpty())
749     Вызывает UE_LOGF(LogDeformableTetrahedralComponentInternal, Warning, "MeshToImportVertexMap is empty. MLDeformer Asset should be an imported SkeletalMesh (e.g. from fbx).")
750     Возвращает None
757   Объявляет — TArray<FVector3f> Positions;
759   Объявляет — const USkeletalMesh* SkeletalMeshAsset = Cast<USkeletalMesh>(&SkinnedMeshAsset);
760   Объявляет — const TManagedArray<FVector3f>* RestVertices = RestCollection->FindPositions();
761   Если (SkeletalMeshAsset && RestCollection && RestVertices)
763     Вызывает ChaosFlesh::BoundSurfacePositions(SkeletalMeshAsset, RestCollection->GetFleshCollection().Get(), RestVertices, RestVertices, Positions)
765     Объявляет — int32 NumSections = MLDLOD.Sections.Num();
766     Объявляет — int32 VertexOffset = 0;
767     Объявляет — int32 MLDVertexCount = 0;
768     Цикл — for (int32 SectionIndex = 0; SectionIndex < NumSections; ++SectionIndex)
770       Объявляет — const FSkelMeshSection& MLDSection = MLDLOD.Sections[SectionIndex];
771       Обновляет MLDVertexCount операцией += с MLDSection.NumVertices
773     Объявляет — int32 NumOffVertices = 0;
774     Цикл — for (int32 SectionIndex = 0; SectionIndex < NumSections; ++SectionIndex)
776       Объявляет — const FSkelMeshSection& MLDSection = MLDLOD.Sections[SectionIndex];
777       Если (MLDSection.NumVertices > Positions.Num() || (SectionIndex == NumSections - 1 && VertexOffset + MLDSection.NumVertices != Positions.Num()))
780         Вызывает UE_LOGF(LogDeformableTetrahedralComponentInternal, Warning, "SkeletalMeshAsset and FleshAsset have different number of vertices in section %d. Check if the assets have the same mesh.", SectionIndex)
781         Возвращает None
784       Цикл — for (int32 VertexIndex = 0; VertexIndex < MLDSection.NumVertices; ++VertexIndex)
786         Объявляет — const FVector3f& MLDPosition = MLDSection.SoftVertices[VertexIndex].Position;
787         Объявляет — const FVector3f& FleshPosition = Positions[VertexIndex + VertexOffset];
788         Если (!MLDPosition.Equals(FleshPosition, UE_KINDA_SMALL_NUMBER))
790           Операция — NumOffVertices++
793       Обновляет VertexOffset операцией += с MLDSection.NumVertices
795     Если (NumOffVertices > 0)
797       Вызывает UE_LOGF(LogDeformableTetrahedralComponentInternal, Warning, "%d vertices bound in FleshAsset [%ls] have different vertex positions than SkeletalMeshAsset [%ls]. Check if the assets have the same vertex order or some points are not embedded." , NumOffVertices, *RestCollection->GetName(), *SkeletalMeshAsset->GetName())
803   Возвращает Map
804   Ветка препроцессора — #else
805     Возвращает None
```

<a id="sym-221060"></a>

## UDeformableTetrahedralComponent::IsSkeletalMeshAnimationCompatible

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableTetrahedralComponent.cpp, строка 809 · function

```
bool UDeformableTetrahedralComponent::IsSkeletalMeshAnimationCompatible(const USkeletalMeshComponent * SkeletalMeshComponent) const
```

AST · строки 809–836

```
811 Если (SkeletalMeshComponent)
813   Если (const UFleshAsset* FleshAsset = GetRestCollection())
815     Если (TSharedPtr<const FFleshCollection> Rest = FleshAsset->GetFleshCollection())
817       Объявляет — GeometryCollection::Facades::FTransformSource TransformSource(*Rest);
818       Если (TransformSource.IsValid())
820         Если (const USkeletalMesh* SkeletalMesh = SkeletalMeshComponent->GetSkeletalMeshAsset())
822           Если (const USkeleton* Skeleton = SkeletalMesh->GetSkeleton())
824             Объявляет — TSet<int32> Roots = TransformSource.GetTransformSource(Skeleton->GetName(), Skeleton->GetGuid().ToString(), SkeletalMesh->GetName());
825             Если (!Roots.IsEmpty() && ensureMsgf(Roots.Num() == 1, TEXT("Error: Only supports a single root per skeleton.(%s)"), *Skeleton->GetName()))
827               Возвращает true
835 Возвращает false
```

<a id="sym-221061"></a>

## UDeformableTetrahedralComponent::GetSkeletalMeshEmbeddedPositions

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableTetrahedralComponent.cpp, строка 838 · function

```
TArray<FVector> UDeformableTetrahedralComponent::GetSkeletalMeshEmbeddedPositions(const ChaosDeformableBindingOption Format,const FTransform TargetDeformationSkeletonOffset,const FName TargetBone,const float SimulationBlendWeight) const
```

Возвращает результат GetSkeletalMeshEmbeddedPositionsInternal с аргументами Format, TargetDeformationSkeletonOffset, TargetBone, SimulationBlendWeight, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 838–845

```
844 Возвращает GetSkeletalMeshEmbeddedPositionsInternal(Format, TargetDeformationSkeletonOffset, TargetBone, SimulationBlendWeight, nullptr)
```

<a id="sym-221062"></a>

## UDeformableTetrahedralComponent::GetSkeletalMeshEmbeddedPositionsInternal

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableTetrahedralComponent.cpp, строка 847 · function

```
TArray<FVector> UDeformableTetrahedralComponent::GetSkeletalMeshEmbeddedPositionsInternal(const ChaosDeformableBindingOption Format,const FTransform TargetDeformationSkeletonOffset,const FName TargetBone,const float SimulationBlendWeight,TArray<bool> * OutInfluence) const
```

AST · строки 847–1084

```
854 Если (!GetRestCollection())
856   Вызывает UE_LOGF(LogDeformableTetrahedralComponentInternal, Warning, "'%ls' - GetSkeletalMeshEmbeddedPositionsInternal - RestCollection is not set.", *GetName())
859   Возвращает TArray<FVector>()
861 Если (!GetRestCollection()->TargetDeformationSkeleton)
863   Вызывает UE_LOGF(LogDeformableTetrahedralComponentInternal, Warning, "'%ls' - GetSkeletalMeshEmbeddedPositionsInternal - TargetDeformationSkeleton is not set on the flesh asset.", *GetName())
866   Возвращает TArray<FVector>()
869 Объявляет — TArray<FVector> EmbeddedPosComp;
875 Объявляет — TArray<FVector> TransformPositions;
876 Если (Format == ChaosDeformableBindingOption::WorldDelta || Format == ChaosDeformableBindingOption::ComponentDelta)
879   Объявляет — TArray<FTransform> ComponentPose;
880   Вызывает UE::Dataflow::Animation::GlobalTransforms(GetRestCollection()->TargetDeformationSkeleton->GetRefSkeleton(), ComponentPose)
881   Вызывает TransformPositions.SetNumUninitialized(ComponentPose.Num())
882   Если (TargetDeformationSkeletonOffset.Equals(FTransform::Identity))
884     Цикл — for (int32 i = 0; i < ComponentPose.Num(); i++)
886       Записывает в TransformPositions[i] значение ComponentPose[i].GetTranslation()
889   Иначе
891     Цикл — for (int32 i = 0; i < ComponentPose.Num(); i++)
893       Записывает в TransformPositions[i] значение TargetDeformationSkeletonOffset.TransformPosition( ComponentPose[i].GetTranslation())
899 Иначе
903   Вызывает TransformPositions.SetNum(GetRestCollection()->TargetDeformationSkeleton->GetRefSkeleton().GetNum())
909 Если (Format == ChaosDeformableBindingOption::WorldPos)
912   Записывает в EmbeddedPosComp значение GetEmbeddedPositionsInternal( TransformPositions, FName(GetRestCollection()->TargetDeformationSkeleton->GetName()), // for identifying the binding group SimulationBlendWeight, OutInfluence)
920   Объявляет — const FTransform ComponentXf = GetComponentTransform();
921   Цикл — for (int32 i = 0; i < EmbeddedPosComp.Num(); i++)
923     Записывает в EmbeddedPosComp[i] значение ComponentXf.TransformPosition(EmbeddedPosComp[i])
926 Иначе
926   Если (Format == ChaosDeformableBindingOption::WorldDelta)
929     Записывает в EmbeddedPosComp значение GetEmbeddedPositionsInternal( TransformPositions, FName(GetRestCollection()->TargetDeformationSkeleton->GetName()), // for identifying the binding group 1.f, OutInfluence)
936     Объявляет — const FTransform ComponentXf = GetComponentTransform();
937     Цикл — for (int32 i = 0; i < EmbeddedPosComp.Num(); i++)
939       Записывает в EmbeddedPosComp[i] значение EmbeddedPosComp[i] - TransformPositions[i]
940       Записывает в EmbeddedPosComp[i] значение ComponentXf.TransformVector(EmbeddedPosComp[i])
945   Иначе
945     Если (Format == ChaosDeformableBindingOption::ComponentPos)
947       Записывает в EmbeddedPosComp значение GetEmbeddedPositionsInternal( TransformPositions, FName(GetRestCollection()->TargetDeformationSkeleton->GetName()), // for identifying the binding group 1.f, OutInfluence)
954     Иначе
954       Если (Format == ChaosDeformableBindingOption::ComponentDelta)
957         Записывает в EmbeddedPosComp значение GetEmbeddedPositionsInternal( TransformPositions, FName(GetRestCollection()->TargetDeformationSkeleton->GetName()), // for identifying the binding group 1.f, OutInfluence)
964         Цикл — for (int32 i = 0; i < EmbeddedPosComp.Num(); i++)
966           Записывает в EmbeddedPosComp[i] значение (EmbeddedPosComp[i] - TransformPositions[i]) * SimulationBlendWeight
971       Иначе
973         Записывает в EmbeddedPosComp значение GetEmbeddedPositionsInternal( TransformPositions, FName(GetRestCollection()->TargetDeformationSkeleton->GetName()), // for identifying the binding group SimulationBlendWeight, OutInfluence)
987         Объявляет — TArray<USkeletalMeshComponent*> SkeletalMeshComponents;
988         Вызывает GetOwner()->GetComponents<USkeletalMeshComponent>(SkeletalMeshComponents)
989         Объявляет — USkeletalMeshComponent* TargetDeformationSkeletalMeshComponent = nullptr;
990         Цикл — for (int32 i = 0; i < SkeletalMeshComponents.Num(); i++)
992           Если (SkeletalMeshComponents[i]->GetSkeletalMeshAsset() == GetRestCollection()->TargetDeformationSkeleton)
994             Записывает в TargetDeformationSkeletalMeshComponent значение SkeletalMeshComponents[i]
995             Выходит из ближайшего цикла или switch — break;
999         Если (TargetDeformationSkeletalMeshComponent)
1002           Объявляет — const TArray<FTransform>& TargetDeformationComponentTransforms = TargetDeformationSkeletalMeshComponent->GetComponentSpaceTransforms();
1004           Объявляет — TArray<FVector> AnimTransformPositions;
1005           Вызывает AnimTransformPositions.SetNumUninitialized(TargetDeformationComponentTransforms.Num())
1008           Если (!TargetDeformationSkeletonOffset.Equals(FTransform::Identity) && Format == ChaosDeformableBindingOption::BoneDelta)
1011             Цикл — for (int32 i = 0; i < TargetDeformationComponentTransforms.Num(); i++)
1013               Записывает в AnimTransformPositions[i] значение TargetDeformationSkeletonOffset.TransformPosition( TargetDeformationComponentTransforms[i].GetTranslation())
1018           Иначе
1020             Цикл — for (int32 i = 0; i < TargetDeformationComponentTransforms.Num(); i++)
1022               Записывает в AnimTransformPositions[i] значение TargetDeformationComponentTransforms[i].GetTranslation()
1027           Объявляет — FTransform BoneToComponentXf = FTransform::Identity;
1028           Объявляет — const int32 BoneIndex = GetRestCollection()->TargetDeformationSkeleton->GetRefSkeleton().FindBoneIndex(TargetBone);
1029           Если (TargetDeformationComponentTransforms.IsValidIndex(BoneIndex))
1031             Записывает в BoneToComponentXf значение FTransform(TargetDeformationComponentTransforms[BoneIndex].ToMatrixWithScale().Inverse())
1033           Иначе
1035             Вызывает UE_LOGF(LogDeformableTetrahedralComponentInternal, Warning, "'%ls' - Failed to find a valid bone index (got %d) for bone name '%ls' in TargetDeformationSkeleton '%ls' " "corresponding to SkeletalMeshComponent '%ls', which has %d bones.", *GetName(), BoneIndex, *TargetBone.ToString(), *GetRestCollection()->TargetDeformationSkeleton.GetName(), *TargetDeformationSkeletalMeshComponent->GetName(), TargetDeformationComponentTransforms.Num())
1041             Возвращает TArray<FVector>()
1045           Если (Format == ChaosDeformableBindingOption::BonePos)
1047             Если (!BoneToComponentXf.Equals(FTransform::Identity))
1049               Цикл — for (int32 i = 0; i < EmbeddedPosComp.Num(); i++)
1051                 Записывает в EmbeddedPosComp[i] значение BoneToComponentXf.TransformPosition(EmbeddedPosComp[i])
1055           Иначе
1055             Если (Format == ChaosDeformableBindingOption::BoneDelta)
1057               Если (!BoneToComponentXf.Equals(FTransform::Identity))
1059                 Цикл — for (int32 i = 0; i < EmbeddedPosComp.Num(); i++)
1061                   Записывает в EmbeddedPosComp[i] значение EmbeddedPosComp[i] - AnimTransformPositions[i]
1062                   Записывает в EmbeddedPosComp[i] значение BoneToComponentXf.TransformVector(EmbeddedPosComp[i])
1065               Иначе
1067                 Цикл — for (int32 i = 0; i < EmbeddedPosComp.Num(); i++)
1069                   Записывает в EmbeddedPosComp[i] значение EmbeddedPosComp[i] - AnimTransformPositions[i]
1074         Иначе
1076           Вызывает UE_LOGF(LogDeformableTetrahedralComponentInternal, Warning, "'%ls' - Failed to find SkeletalMeshComponent for TargetDeformationSkeleton '%ls'.", *GetName(), *GetRestCollection()->TargetDeformationSkeleton->GetName())
1080           Возвращает TArray<FVector>()
1083 Возвращает EmbeddedPosComp
```

<a id="sym-221063"></a>

## UDeformableTetrahedralComponent::GetEmbeddedPositionsInternal

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableTetrahedralComponent.cpp, строка 1086 · function

```
TArray<FVector> UDeformableTetrahedralComponent::GetEmbeddedPositionsInternal(const TArray<FVector> & InPositions,const FName SkeletalMeshName,const float SimulationBlendWeight,TArray<bool> * OutInfluence) const
```

AST · строки 1086–1147

```
1092 Объявляет — auto UEVert3d = [](FVector3f V) { return FVector3d(V.X, V.Y, V.Z); };
1093 Объявляет — auto UEVert4d = [](FVector4f V) { return FVector4d(V.X, V.Y, V.Z, V.W); };
1095 Объявляет — TArray<FVector> OutPositions;
1096 Вызывает OutPositions.Init(FVector(0.f), InPositions.Num())
1098 Если (const UFleshAsset* RestAsset = GetRestCollection())
1100   Если (TSharedPtr<const FFleshCollection> Rest = RestAsset->GetFleshCollection())
1102     Объявляет — GeometryCollection::Facades::FTetrahedralSkeletalBindings TetBindings(*Rest);
1104     Объявляет — const TManagedArray<int32>* TetrahedronStart = Rest->FindAttribute<int32>(FTetrahedralCollection::TetrahedronStartAttribute, FGeometryCollection::GeometryGroup);
1105     Объявляет — const TManagedArray<FVector3f>* RestVerts = Rest->FindAttributeTyped<FVector3f>("Vertex", FGeometryCollection::VerticesGroup);
1106     Объявляет — const TManagedArray<FVector3f>* Verts = GetDynamicCollection() ? GetDynamicCollection()->FindPositions() : RestVerts;
1108     Если (ensure(Verts != nullptr) && TetrahedronStart)
1110       Объявляет — auto CalculateBindings = [this, TetBindings, TetrahedronStart, SkeletalMeshName, OutInfluence](const TManagedArray<FVector3f>* Verts, TArray<FVector>& OutPositions) { if (OutInfluence != nullptr) OutInfluence->Init(false, OutPositions.Num()); for (int32 TetMeshIdx = 0; TetMeshIdx < TetrahedronStart->Num(); TetMeshIdx++) { FString MeshBindingsName = GeometryCollection::Facades::FTetrahedralSkeletalBindings::GenerateMeshGroupName(TetMeshIdx, SkeletalMeshName); if (!TetBindings.CalculateBindings(MeshBindingsName, Verts->GetConstArray(), OutPositions, OutInfluence)) { UE_LOGF(LogDeformableTetrahedralComponentInternal, Warning, "'%ls' - GetEmbeddedPositionsInternal - Failed to find mesh bindings for skeletal mesh '%ls'", *GetName(), *SkeletalMeshName.ToString()); } } };
1127       Вызывает CalculateBindings(Verts, OutPositions)
1131       Если (!FMath::IsNearlyEqual(SimulationBlendWeight, 1.0) && GetDynamicCollection())
1133         Объявляет — TArray<FVector> RestPositions = InPositions;
1134         Вызывает CalculateBindings(RestVerts, RestPositions)
1136         Объявляет — float ClampedWeight = FMath::Clamp(SimulationBlendWeight, 0.f, 1.f);
1137         Цикл — for (int i = 0; i < OutPositions.Num(); i++)
1139           Объявляет — FVector V = RestPositions[i] - OutPositions[i];
1140           Обновляет OutPositions[i] операцией += с V * (1.0-ClampedWeight)
1146 Возвращает OutPositions
```

<a id="sym-221064"></a>

## UDeformableTetrahedralComponent::GetEmbeddedPositionsInternal::__anonb33464930802

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableTetrahedralComponent.cpp, строка 1092 · function

```
UDeformableTetrahedralComponent::GetEmbeddedPositionsInternal::__anonb33464930802(FVector3f V)
```

Лямбда AST · строки 1092–1092

```
1092 Захват лямбды — []
1092 Возвращает FVector3d(V.X, V.Y, V.Z)
```

<a id="sym-221065"></a>

## UDeformableTetrahedralComponent::GetEmbeddedPositionsInternal::__anonb33464930902

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableTetrahedralComponent.cpp, строка 1093 · function

```
UDeformableTetrahedralComponent::GetEmbeddedPositionsInternal::__anonb33464930902(FVector4f V)
```

Лямбда AST · строки 1093–1093

```
1093 Захват лямбды — []
1093 Возвращает FVector4d(V.X, V.Y, V.Z, V.W)
```

<a id="sym-221066"></a>

## UDeformableTetrahedralComponent::GetEmbeddedPositionsInternal::__anonb33464930a02

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableTetrahedralComponent.cpp, строка 1111 · function

```
UDeformableTetrahedralComponent::GetEmbeddedPositionsInternal::__anonb33464930a02(const TManagedArray<FVector3f>* Verts, TArray<FVector>& OutPositions)
```

Лямбда AST · строки 1111–1126

```
1110 Захват лямбды — [this, TetBindings, TetrahedronStart, SkeletalMeshName, OutInfluence]
1112 Если (OutInfluence != nullptr)
1113   Вызывает OutInfluence->Init(false, OutPositions.Num())
1114 Цикл — for (int32 TetMeshIdx = 0; TetMeshIdx < TetrahedronStart->Num(); TetMeshIdx++)
1116   Объявляет — FString MeshBindingsName = GeometryCollection::Facades::FTetrahedralSkeletalBindings::GenerateMeshGroupName(TetMeshIdx, SkeletalMeshName);
1118   Если (!TetBindings.CalculateBindings(MeshBindingsName, Verts->GetConstArray(), OutPositions, OutInfluence))
1120     Вызывает UE_LOGF(LogDeformableTetrahedralComponentInternal, Warning, "'%ls' - GetEmbeddedPositionsInternal - Failed to find mesh bindings for skeletal mesh '%ls'", *GetName(), *SkeletalMeshName.ToString())
```

<a id="sym-221067"></a>

## UDeformableTetrahedralComponent::GetSkeletalMeshBindingPositionsInternal

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableTetrahedralComponent.cpp, строка 1149 · function

```
TArray<FVector> UDeformableTetrahedralComponent::GetSkeletalMeshBindingPositionsInternal(const USkeletalMesh * InSkeletalMesh,TArray<bool> * OutInfluence) const
```

AST · строки 1149–1190

```
1151 Объявляет — auto UEVert3d = [](FVector3f V) { return FVector3d(V.X, V.Y, V.Z); };
1152 Объявляет — auto UEVert4d = [](FVector4f V) { return FVector4d(V.X, V.Y, V.Z, V.W); };
1154 Объявляет — TArray<FVector> TransformPositions;
1155 Если (InSkeletalMesh)
1157   Объявляет — FName SkeletalMeshName(InSkeletalMesh->GetName());
1158   Если (const UFleshAsset* RestAsset = GetRestCollection())
1160     Если (TSharedPtr<const FFleshCollection> Rest = RestAsset->GetFleshCollection())
1162       Объявляет — GeometryCollection::Facades::FTetrahedralSkeletalBindings TetBindings(*Rest);
1164       Объявляет — const TManagedArray<int32>* TetrahedronStart = Rest->FindAttribute<int32>(FTetrahedralCollection::TetrahedronStartAttribute, FGeometryCollection::GeometryGroup);
1165       Объявляет — const TManagedArray<FVector3f>* Verts = GetDynamicCollection() ? GetDynamicCollection()->FindPositions() : Rest->FindAttributeTyped<FVector3f>("Vertex", FGeometryCollection::VerticesGroup);
1167       Если (ensure(Verts != nullptr) && TetrahedronStart)
1170         Объявляет — TArray<FTransform> ComponentPose;
1171         Вызывает UE::Dataflow::Animation::GlobalTransforms(InSkeletalMesh->GetRefSkeleton(), ComponentPose)
1173         Вызывает TransformPositions.SetNumUninitialized(ComponentPose.Num())
1174         Цикл — for (int32 i = 0; i < ComponentPose.Num(); i++)
1176           Записывает в TransformPositions[i] значение ComponentPose[i].GetTranslation()
1179         Если (OutInfluence != nullptr)
1179           Вызывает OutInfluence->Init(false, TransformPositions.Num())
1180         Цикл — for (int32 TetMeshIdx = 0; TetMeshIdx < TetrahedronStart->Num(); TetMeshIdx++)
1182           Объявляет — FString MeshBindingsName = GeometryCollection::Facades::FTetrahedralSkeletalBindings::GenerateMeshGroupName(TetMeshIdx, SkeletalMeshName);
1183           Вызывает TetBindings.CalculateBindings(MeshBindingsName, Verts->GetConstArray(), TransformPositions, OutInfluence)
1189 Возвращает TransformPositions
```

<a id="sym-221068"></a>

## UDeformableTetrahedralComponent::GetSkeletalMeshBindingPositionsInternal::__anonb33464930b02

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableTetrahedralComponent.cpp, строка 1151 · function

```
UDeformableTetrahedralComponent::GetSkeletalMeshBindingPositionsInternal::__anonb33464930b02(FVector3f V)
```

Лямбда AST · строки 1151–1151

```
1151 Захват лямбды — []
1151 Возвращает FVector3d(V.X, V.Y, V.Z)
```

<a id="sym-221069"></a>

## UDeformableTetrahedralComponent::GetSkeletalMeshBindingPositionsInternal::__anonb33464930c02

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosDeformableTetrahedralComponent.cpp, строка 1152 · function

```
UDeformableTetrahedralComponent::GetSkeletalMeshBindingPositionsInternal::__anonb33464930c02(FVector4f V)
```

Лямбда AST · строки 1152–1152

```
1152 Захват лямбды — []
1152 Возвращает FVector4d(V.X, V.Y, V.Z, V.W)
```

<a id="sym-221070"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosFleshDeformerBufferManager.cpp, строка 13 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogFleshDeformerBufferManager,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-221071"></a>

## Chaos::Softs::Private::InitBuffer

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosFleshDeformerBufferManager.cpp, строка 41 · function

```
void Chaos::Softs::Private::InitBuffer(T_Buffer & Buffer,const TArray<FIntVector4> * Array,const TArray<T_StoreData> & NullBuffer)
```

AST · строки 41–59

```
46 Если (Buffer.IsInitialized())
48   Вызывает BeginReleaseResource(&Buffer)
50 Если (Array && Array->Num())
52   Вызывает Buffer.Init(Array->GetData(), Array->Num())
54 Иначе
56   Вызывает Buffer.Init(NullBuffer)
58 Вызывает BeginInitResource(&Buffer)
```

<a id="sym-221072"></a>

## Chaos::Softs::Private::InitBuffer

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosFleshDeformerBufferManager.cpp, строка 62 · function

```
void Chaos::Softs::Private::InitBuffer(T_Buffer & Buffer,const TArray<uint32> * Array,const TArray<T_StoreData> & NullBuffer)
```

AST · строки 62–81

```
67 Если (Buffer.IsInitialized())
69   Вызывает BeginReleaseResource(&Buffer)
71 Если (Array && Array->Num())
73   Объявляет — const uint32* Data = Array->GetData();
74   Вызывает Buffer.Init(Data, Array->Num())
76 Иначе
78   Вызывает Buffer.Init(NullBuffer)
80 Вызывает BeginInitResource(&Buffer)
```

<a id="sym-221073"></a>

## Chaos::Softs::Private::InitBuffer

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosFleshDeformerBufferManager.cpp, строка 84 · function

```
void Chaos::Softs::Private::InitBuffer(T_Buffer & Buffer,const TArray<float> * Array,const TArray<T_StoreData> & NullBuffer)
```

AST · строки 84–103

```
89 Если (Buffer.IsInitialized())
91   Вызывает BeginReleaseResource(&Buffer)
93 Если (Array && Array->Num())
95   Объявляет — const float* Data = Array->GetData();
96   Вызывает Buffer.Init(Data, Array->Num())
98 Иначе
100   Вызывает Buffer.Init(NullBuffer)
102 Вызывает BeginInitResource(&Buffer)
```

<a id="sym-221074"></a>

## Chaos::Softs::Private::InitBuffer

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosFleshDeformerBufferManager.cpp, строка 106 · function

```
void Chaos::Softs::Private::InitBuffer(T_Buffer & Buffer,const TArray<FVector3f> * Array,const TArray<T_StoreData> & NullBuffer)
```

AST · строки 106–125

```
111 Если (Buffer.IsInitialized())
113   Вызывает BeginReleaseResource(&Buffer)
115 Если (Array && Array->Num())
117   Объявляет — FVector3f* Data = const_cast<FVector3f*>(Array->GetData());
118   Вызывает Buffer.Init(&(*Data)[0], Array->Num() * 3)
120 Иначе
122   Вызывает Buffer.Init(NullBuffer)
124 Вызывает BeginInitResource(&Buffer)
```

<a id="sym-221075"></a>

## Chaos::Softs::Private::InitBuffer

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosFleshDeformerBufferManager.cpp, строка 128 · function

```
void Chaos::Softs::Private::InitBuffer(T_Buffer & Buffer,const TArray<FVector4f> * Array,const TArray<T_StoreData> & NullBuffer)
```

AST · строки 128–147

```
133 Если (Buffer.IsInitialized())
135   Вызывает BeginReleaseResource(&Buffer)
137 Если (Array && Array->Num())
139   Объявляет — FVector4f* Data = const_cast<FVector4f*>(Array->GetData());
140   Вызывает Buffer.Init(&(*Data)[0], Array->Num() * 4)
142 Иначе
144   Вызывает Buffer.Init(NullBuffer)
146 Вызывает BeginInitResource(&Buffer)
```

<a id="sym-221076"></a>

## Chaos::Softs::Private::InitBuffer

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosFleshDeformerBufferManager.cpp, строка 150 · function

```
void Chaos::Softs::Private::InitBuffer(T_Buffer & Buffer,const TManagedArrayAccessor<T_Data> * ManagedArray,const TArray<T_StoreData> & NullBuffer)
```

AST · строки 150–157

```
155 Объявляет — const TArray<T_Data>* Array = ManagedArray ? &ManagedArray->Get().GetConstArray() : nullptr;
156 Возвращает InitBuffer(Buffer, Array, NullBuffer)
```

<a id="sym-221077"></a>

## Chaos::Softs::Private::UpdateBuffer

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosFleshDeformerBufferManager.cpp, строка 160 · function

```
void Chaos::Softs::Private::UpdateBuffer(T_Buffer & Buffer,const TArray<FVector3f> * Array,const TArray<T_StoreData> & NullBuffer)
```

AST · строки 160–176

```
165 Вызывает check(Buffer.IsInitialized())
166 Если (Array && Array->Num())
168   Объявляет — FVector3f* Data3f = const_cast<FVector3f*>(Array->GetData());
169   Вызывает Buffer.Init(&(*Data3f)[0], Array->Num() * 3)
171 Иначе
173   Вызывает Buffer.Init(NullBuffer)
175 Вызывает BeginUpdateResourceRHI(&Buffer)
```

<a id="sym-221078"></a>

## FChaosFleshDeformableGPUManager::FBindingsBuffer::FBindingsBuffer

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosFleshDeformerBufferManager.cpp, строка 185 · function

```
FChaosFleshDeformableGPUManager::FBindingsBuffer::FBindingsBuffer()
```

Границы Ctags · строки 185–199

```
187 Вызывает VerticesBuffer.SetBufferName(FString("FleshDeformer.SparseTetVertices"))
188 Вызывает RestVerticesBuffer.SetBufferName(FString("FleshDeformer.RestVertices"))
190 Вызывает ParentsBuffer.SetBufferName(FString("FleshDeformer.TetParents"))
191 Вызывает VertsToParentsBuffer.SetBufferName(FString("FleshDeformer.VertsToParents"))
193 Вызывает WeightsBuffer.SetBufferName(FString("FleshDeformer.TetWeights"))
194 Вызывает OffsetsBuffer.SetBufferName(FString("FleshDeformer.SurfaceOffsets"))
195 Вызывает MaskBuffer.SetBufferName(FString("FleshDeformer.Mask"))
198 Вызывает VerticesBuffer.RetainLocalMemory()
```

<a id="sym-221079"></a>

## FChaosFleshDeformableGPUManager::FBindingsBuffer::~FBindingsBuffer

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosFleshDeformerBufferManager.cpp, строка 201 · function

```
FChaosFleshDeformableGPUManager::FBindingsBuffer::~FBindingsBuffer()
```

Передаёт управление DestroyGPUBuffers без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 201–204

```
203 Вызывает DestroyGPUBuffers()
```

<a id="sym-221080"></a>

## FChaosFleshDeformableGPUManager::FBindingsBuffer::DestroyGPUBuffers

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosFleshDeformerBufferManager.cpp, строка 206 · function

```
void FChaosFleshDeformableGPUManager::FBindingsBuffer::DestroyGPUBuffers()
```

Границы Ctags · строки 206–241

```
209 Если (VerticesBuffer.IsInitialized())
211   Вызывает BeginReleaseResource(&VerticesBuffer)
214 Если (RestVerticesBuffer.IsInitialized())
216   Вызывает BeginReleaseResource(&RestVerticesBuffer)
218 Если (ParentsBuffer.IsInitialized())
220   Вызывает BeginReleaseResource(&ParentsBuffer)
222 Если (VertsToParentsBuffer.IsInitialized())
224   Вызывает BeginReleaseResource(&VertsToParentsBuffer)
226 Если (WeightsBuffer.IsInitialized())
228   Вызывает BeginReleaseResource(&WeightsBuffer)
230 Если (OffsetsBuffer.IsInitialized())
232   Вызывает BeginReleaseResource(&OffsetsBuffer)
234 Если (MaskBuffer.IsInitialized())
236   Вызывает BeginReleaseResource(&MaskBuffer)
239 Вызывает RenderResourceDestroyFence.BeginFence()
240 Вызывает RenderResourceDestroyFence.Wait()
```

<a id="sym-221081"></a>

## FChaosFleshDeformableGPUManager::FBindingsBuffer::SetOwnerName

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosFleshDeformerBufferManager.cpp, строка 243 · function

```
void FChaosFleshDeformableGPUManager::FBindingsBuffer::SetOwnerName(const FName & OwnerName)
```

Границы Ctags · строки 243–253

```
245 Вызывает VerticesBuffer.SetOwnerName(OwnerName)
246 Вызывает RestVerticesBuffer.SetOwnerName(OwnerName)
248 Вызывает ParentsBuffer.SetOwnerName(OwnerName)
249 Вызывает VertsToParentsBuffer.SetOwnerName(OwnerName)
250 Вызывает WeightsBuffer.SetOwnerName(OwnerName)
251 Вызывает OffsetsBuffer.SetOwnerName(OwnerName)
252 Вызывает MaskBuffer.SetOwnerName(OwnerName)
```

<a id="sym-221082"></a>

## FChaosFleshDeformableGPUManager::FBindingsBuffer::InitData

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosFleshDeformerBufferManager.cpp, строка 255 · function

```
bool FChaosFleshDeformableGPUManager::FBindingsBuffer::InitData(const TManagedArrayAccessor<FIntVector4> * ParentsArray,const TManagedArrayAccessor<FVector4f> * WeightsArray,const TManagedArrayAccessor<FVector3f> * OffsetArray,const TManagedArrayAccessor<float> * MaskArray,const TManagedArray<FVector3f> * RestVerticesArray,const TManagedArray<FVector3f> * VerticesArray)
```

Границы Ctags · строки 255–419

```
263 Вызывает InitCondensationMapping(*ParentsArray)
266 Вызывает Chaos::Softs::Private::InitBuffer(VertsToParentsBuffer, &VertsToSparseParents, Chaos::Softs::Private::NullIndexBuffer)
267 Вызывает Chaos::Softs::Private::InitBuffer(ParentsBuffer, &SparseParents, Chaos::Softs::Private::NullIndexBuffer)
268 Вызывает Chaos::Softs::Private::InitBuffer(WeightsBuffer, WeightsArray, Chaos::Softs::Private::NullHalfBuffer)
269 Вызывает Chaos::Softs::Private::InitBuffer(OffsetsBuffer, OffsetArray, Chaos::Softs::Private::NullHalfBuffer)
270 Вызывает Chaos::Softs::Private::InitBuffer(MaskBuffer, MaskArray, Chaos::Softs::Private::NullHalfBuffer)
273 Объявляет — const TArray<FVector3f>& DenseRestVertex = RestVerticesArray->GetConstArray();
274 Вызывает UpdateSparseVertices(DenseRestVertex, SparseRestVertices)
275 Вызывает Chaos::Softs::Private::InitBuffer(RestVerticesBuffer, &SparseRestVertices, Chaos::Softs::Private::NullFloatBuffer)
278 Объявляет — const TArray<FVector3f>& DenseVertex = VerticesArray->GetConstArray();
279 Если (DenseVertex.Num() == DenseRestVertex.Num())
281   Вызывает UpdateSparseVertices(DenseVertex, SparseVertices)
283 Иначе
285   Вызывает UpdateSparseVertices(DenseRestVertex, SparseVertices)
287 Вызывает Chaos::Softs::Private::InitBuffer(VerticesBuffer, &SparseVertices, Chaos::Softs::Private::NullFloatBuffer)
289 Ветка препроцессора — #if WITH_EDITOR
290   Если (Local::CVarParams.bTestSparseMappings)
292     Объявляет — TMap<int32, int32> DenseToSparseIndices;
293     Вызывает DenseToSparseIndices.Reserve(SparseToDenseIndices.Num())
294     Цикл — for (int32 i = 0; i < SparseToDenseIndices.Num(); i++)
296       Вызывает DenseToSparseIndices.Add(TTuple<int32, int32>(SparseToDenseIndices[i], i))
298     Вызывает check(DenseToSparseIndices.Num() == SparseToDenseIndices.Num())
300     Объявляет — const TArray<FIntVector4>& DenseParents = ParentsArray->Get().GetConstArray();
301     Цикл — for (int32 i = 0; i < VertsToSparseParents.Num(); i++)
304       Объявляет — const uint32 SparseParentIdx = VertsToSparseParents[i];
305       Вызывает check(SparseParents.IsValidIndex(SparseParentIdx))
306       Объявляет — const FIntVector4& SparseParent = SparseParents[SparseParentIdx];
309       Объявляет — FIntVector4 Parents;
310       Цикл — for (int32 j = 0; j < 4; j++)
312         Объявляет — const int32 SparseIndex = SparseParent[j];
313         Если (SparseIndex == INDEX_NONE)
314           Записывает в Parents[j] значение INDEX_NONE
315         Иначе
317           Вызывает check(SparseToDenseIndices.IsValidIndex(SparseIndex))
318           Записывает в Parents[j] значение SparseToDenseIndices[SparseIndex]
323       Объявляет — const FIntVector4& DenseParent = DenseParents[i];
324       Вызывает check(Parents == DenseParent)
327       Если (DenseVertex.Num() == DenseRestVertex.Num())
329         Цикл — for (int32 j = 0; j < 4; j++)
330           Если (SparseParent[j] == INDEX_NONE || DenseParent[j] == INDEX_NONE)
332             Вызывает check(SparseParent[j] == DenseParent[j])
334           Иначе
336             Вызывает check(SparseVertices[SparseParent[j]] == DenseVertex[DenseParent[j]])
339       Иначе
341         Цикл — for (int32 j = 0; j < 4; j++)
342           Если (SparseParent[j] == INDEX_NONE || DenseParent[j] == INDEX_NONE)
344             Вызывает check(SparseParent[j] == DenseParent[j])
346           Иначе
348             Вызывает check(SparseVertices[SparseParent[j]] == DenseRestVertex[DenseParent[j]])
352     Вызывает UE_LOGF(LogFleshDeformerBufferManager, Log, "FChaosFleshDeformableGPUManager::FBindingsBuffer::InitData() - TEST_SPARSE_MAPPINGS succeeded.")
355   Если (Local::CVarParams.bTestCompressedIndexing)
357     Объявляет — FRHICommandListBase& RHICmdList = FRHICommandListImmediate::Get();
359     Объявляет — TArray<int32> DataRange32;
360     Объявляет — TArray<int32> DataRange16;
361     Объявляет — TArray<int32> DataRange8;
362     Вызывает DataRange32.SetNum(1024)
363     Вызывает DataRange16.SetNum(1024)
364     Вызывает DataRange8.SetNum(1024)
365     Цикл — for (int i = 0; i < 1024; i++)
367       Записывает в DataRange32[i] значение FMath::RandRange(INDEX_NONE, TNumericLimits<uint16>::Max()*2)
368       Записывает в DataRange16[i] значение FMath::RandRange(INDEX_NONE, TNumericLimits<uint16>::Max()-1)
369       Записывает в DataRange8[i] значение FMath::RandRange(INDEX_NONE, TNumericLimits<uint8>::Max()-1)
372     Объявляет — UE::ChaosDeformable::FIndexArrayBufferWithSRV Buffer32;
373     Вызывает Buffer32.SetBufferName("Test_int32")
374     Вызывает Buffer32.Init(DataRange32.GetData(), DataRange32.Num())
375     Вызывает Buffer32.InitRHI(RHICmdList)
378     Объявляет — UE::ChaosDeformable::FIndexArrayBufferWithSRV Buffer16;
379     Вызывает Buffer16.SetBufferName("Test_int16")
380     Вызывает Buffer16.Init(DataRange16.GetData(), DataRange16.Num())
381     Вызывает Buffer16.InitRHI(RHICmdList)
384     Объявляет — UE::ChaosDeformable::FIndexArrayBufferWithSRV Buffer8;
385     Вызывает Buffer8.SetBufferName("Test_int8")
386     Вызывает Buffer8.Init(DataRange8.GetData(), DataRange8.Num())
387     Вызывает Buffer8.InitRHI(RHICmdList)
392 Вызывает UE_LOGF(LogFleshDeformerBufferManager, Log, "FChaosFleshDeformableGPUManager::FBindingsBuffer::InitData() - Data size stats:\n" "    VertsToParentsBuffer: %d\n" "    ParentsBuffer: %d\n" "    WeightsBuffer: %d\n" "    OffsetsBuffer: %d\n" "    MaskBuffer:    %d\n" "    RestVertex:    %d\n" "    VertexBuffer:  %d\n" "    TOTAL:         %d", VertsToParentsBuffer.GetBufferSize(), ParentsBuffer.GetBufferSize(), WeightsBuffer.GetBufferSize(), OffsetsBuffer.GetBufferSize(), MaskBuffer.GetBufferSize(), RestVerticesBuffer.GetBufferSize(), VerticesBuffer.GetBufferSize(), VertsToParentsBuffer.GetBufferSize() + ParentsBuffer.GetBufferSize() + WeightsBuffer.GetBufferSize() + OffsetsBuffer.GetBufferSize() + MaskBuffer.GetBufferSize() + RestVerticesBuffer.GetBufferSize() + VerticesBuffer.GetBufferSize())
418 Возвращает true
```

<a id="sym-221083"></a>

## FChaosFleshDeformableGPUManager::FBindingsBuffer::UpdateVertices

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosFleshDeformerBufferManager.cpp, строка 421 · function

```
bool FChaosFleshDeformableGPUManager::FBindingsBuffer::UpdateVertices(const TArray<FVector3f> & DenseVertex)
```

Границы Ctags · строки 421–429

```
423 Если (UpdateSparseVertices(DenseVertex, SparseVertices))
425   Вызывает Chaos::Softs::Private::UpdateBuffer(VerticesBuffer, &SparseVertices, Chaos::Softs::Private::NullFloatBuffer)
426   Возвращает true
428 Возвращает false
```

<a id="sym-221084"></a>

## FChaosFleshDeformableGPUManager::FBindingsBuffer::UpdateSparseVertices

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosFleshDeformerBufferManager.cpp, строка 431 · function

```
bool FChaosFleshDeformableGPUManager::FBindingsBuffer::UpdateSparseVertices(const TArray<FVector3f> & DenseVertexIn,TArray<FVector3f> & SparseVerticesIn) const
```

Границы Ctags · строки 431–447

```
435 Вызывает SparseVerticesIn.SetNumUninitialized(SparseToDenseIndices.Num())
436 Объявляет — bool bChanged = false;
437 Цикл — for (int32 i = 0; i < SparseToDenseIndices.Num(); i++)
439   Если (!DenseVertexIn.IsValidIndex(SparseToDenseIndices[i]))
441     Возвращает bChanged
443   Обновляет bChanged операцией |= с SparseVerticesIn[i] != DenseVertexIn[SparseToDenseIndices[i]]
444   Записывает в SparseVerticesIn[i] значение DenseVertexIn[SparseToDenseIndices[i]]
446 Возвращает bChanged
```

<a id="sym-221085"></a>

## FChaosFleshDeformableGPUManager::FBindingsBuffer::InitCondensationMapping

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosFleshDeformerBufferManager.cpp, строка 449 · function

```
void FChaosFleshDeformableGPUManager::FBindingsBuffer::InitCondensationMapping(const TManagedArrayAccessor<FIntVector4> & ParentsArray)
```

Границы Ctags · строки 449–525

```
454 Объявляет — TSet<int32> Visited;
455 Объявляет — const TArray<FIntVector4>& DenseParents = ParentsArray.Get().GetConstArray();
456 Цикл — for (int32 i = 0; i < DenseParents.Num(); i++)
458   Объявляет — const FIntVector4& Tet = DenseParents[i];
459   Цикл — for (int32 j = 0; j < 4; j++)
461     Если (Tet[j] >= -1)
463       Вызывает Visited.Add(Tet[j])
468 Объявляет — TArray<int32> VisitedArray;
469 Вызывает VisitedArray.Reserve(Visited.Num())
470 Цикл — for (TSet<int32>::TConstIterator It = Visited.CreateConstIterator(); It; ++It)
472   Объявляет — const int32 Idx = *It;
473   Вызывает ensure(Idx >= -1)
474   Вызывает VisitedArray.Add(Idx)
476 Вызывает VisitedArray.Sort()
481 Вызывает SparseToDenseIndices.Empty()
482 Вызывает SparseToDenseIndices.Reserve(VisitedArray.Num())
483 Объявляет — TMap<int32, int32> DenseToSparseIndices;
484 Вызывает DenseToSparseIndices.Reserve(VisitedArray.Num())
485 Вызывает DenseToSparseIndices.Add(INDEX_NONE, INDEX_NONE)
486 Цикл — for (int32 i = 0; i < VisitedArray.Num(); i++)
488   Если (VisitedArray[i] >= 0)
490     Объявляет — const int32 SparseIndex = SparseToDenseIndices.Add(VisitedArray[i]);
491     Вызывает DenseToSparseIndices.Add(VisitedArray[i], SparseIndex)
498 Вызывает VertsToSparseParents.SetNum(DenseParents.Num())
499 Вызывает SparseParents.Reserve(DenseParents.Num() / 4)
500 Цикл — for (int32 i = 0; i < DenseParents.Num(); i++)
502   Объявляет — FIntVector4 Tet = DenseParents[i];
504   Цикл — for (int32 j = 0; j < 4; j++)
506     Записывает в Tet[j] значение DenseToSparseIndices[Tet[j]]
507     Вызывает ensure(Tet[j] >= -1)
509   Объявляет — int32 Idx = SparseParents.AddUnique(Tet);
510   Записывает в VertsToSparseParents[i] значение Idx
514 Объявляет — float SparseToDenseRatio = static_cast<float>(SparseParents.Num() * 4 + VertsToSparseParents.Num()) / (DenseParents.Num() * 4);
515 Объявляет — float SparseToDensePct = (1.0 - SparseToDenseRatio) * 100.0;
517 Вызывает UE_LOGF(LogFleshDeformerBufferManager, Log, "BindingsBuffer::InitCondensationMapping() - DenseParents: %d (%d); SparseParents: %d (%d) + VertsToSparseParents: %d = %d; %g pct reduction.", DenseParents.Num(), (DenseParents.Num() * 4), SparseParents.Num(), (SparseParents.Num() * 4), VertsToSparseParents.Num(), (SparseParents.Num() * 4 + VertsToSparseParents.Num()), SparseToDensePct)
```

<a id="sym-221086"></a>

## FChaosFleshDeformableGPUManager::FChaosFleshDeformableGPUManager

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosFleshDeformerBufferManager.cpp, строка 531 · function

```
FChaosFleshDeformableGPUManager::FChaosFleshDeformableGPUManager()
```

AST · строки 531–533

```
532 Инициализирует — : Component(nullptr)
533 Пустое тело функции.
```

<a id="sym-221087"></a>

## FChaosFleshDeformableGPUManager::FChaosFleshDeformableGPUManager

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosFleshDeformerBufferManager.cpp, строка 535 · function

```
FChaosFleshDeformableGPUManager::FChaosFleshDeformableGPUManager(UDeformableTetrahedralComponent * InComponent)
```

AST · строки 535–537

```
536 Инициализирует — : Component(InComponent)
537 Пустое тело функции.
```

<a id="sym-221088"></a>

## FChaosFleshDeformableGPUManager::~FChaosFleshDeformableGPUManager

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosFleshDeformerBufferManager.cpp, строка 539 · function

```
FChaosFleshDeformableGPUManager::~FChaosFleshDeformableGPUManager()
```

AST · строки 539–543

```
541 Вызывает GPUBufferConsumers.Empty()
542 Вызывает BufferTable.Empty()
```

<a id="sym-221089"></a>

## FChaosFleshDeformableGPUManager::SetOwner

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosFleshDeformerBufferManager.cpp, строка 545 · function

```
void FChaosFleshDeformableGPUManager::SetOwner(UDeformableTetrahedralComponent * InComponent)
```

Выполняет присваивание Component из InComponent. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 545–548

```
547 Записывает в Component значение InComponent
```

<a id="sym-221090"></a>

## FChaosFleshDeformableGPUManager::UnRegisterGPUBufferConsumer

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosFleshDeformerBufferManager.cpp, строка 550 · function

```
void FChaosFleshDeformableGPUManager::UnRegisterGPUBufferConsumer(const void * ID) const
```

AST · строки 550–571

```
552 Если (GPUBufferConsumers.Num())
554   Вызывает GPUBufferConsumers.Remove(ID)
556   Объявляет — FChaosFleshDeformableGPUManager* NCThis = const_cast<FChaosFleshDeformableGPUManager*>(this);
557   Цикл — for (IdToBuffers::TIterator It = NCThis->BufferTable.CreateIterator(); It;)
559     Если (It->Key.Get<0>() == ID)
561       Объявляет — IdToBuffers::TIterator TargetIt = It;
562       Операция — ++It
563       Вызывает NCThis->BufferTable.Remove(TargetIt->Key)
565     Иначе
567       Операция — ++It
```

<a id="sym-221091"></a>

## FChaosFleshDeformableGPUManager::HasGPUBindingsBuffer

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosFleshDeformerBufferManager.cpp, строка 573 · function

```
bool FChaosFleshDeformableGPUManager::HasGPUBindingsBuffer(const void * ID,const FName MeshName,const int32 LodIndex) const
```

AST · строки 573–580

```
578 Объявляет — TTuple<void*, FName, int32> Key(const_cast<void*>(ID), MeshName, LodIndex);
579 Возвращает BufferTable.Contains(Key)
```

<a id="sym-221092"></a>

## FChaosFleshDeformableGPUManager::InitGPUBindingsBuffer

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosFleshDeformerBufferManager.cpp, строка 582 · function

```
bool FChaosFleshDeformableGPUManager::InitGPUBindingsBuffer(const void * ID,const FName MeshName,const int32 LodIndex,const bool ForceInit)
```

AST · строки 582–659

```
588 Если (!ForceInit && HasGPUBindingsBuffer(ID, MeshName, LodIndex))
590   Возвращает true
593 Если (!Component)
595   Возвращает false
598 Объявляет — const FFleshCollection* RestCollection = GetRestCollection();
599 Если (!RestCollection)
601   Возвращает false
604 Объявляет — GeometryCollection::Facades::FTetrahedralBindings TetBindings(*RestCollection);
605 Объявляет — const int32 TetIndex = TetBindings.GetTetMeshIndex(MeshName, LodIndex);
606 Если (TetIndex != INDEX_NONE)
608   Если (!TetBindings.ReadBindingsGroup(TetIndex, MeshName, LodIndex))
610     Вызывает UE_LOGF(LogFleshDeformerBufferManager, Error, "LogFleshDeformerBufferManager: Failed to read bindings group associated with mesh '%ls' LOD: %d", *MeshName.ToString(), LodIndex)
613     Возвращает false
615   Если (!TetBindings.IsValid())
617     Вызывает UE_LOGF(LogFleshDeformerBufferManager, Error, "LogFleshDeformerBufferManager: Bindings group associated with mesh '%ls' LOD: %d are invalid.", *MeshName.ToString(), LodIndex)
620     Возвращает false
623 Иначе
625   Вызывает UE_LOGF(LogFleshDeformerBufferManager, Error, "LogFleshDeformerBufferManager: Failed to find tet mesh index associated to mesh '%ls' LOD: %d", *MeshName.ToString(), LodIndex)
628   Возвращает false
631 Объявляет — const TManagedArrayAccessor<FIntVector4>* ParentsArray = TetBindings.GetParentsRO();
632 Объявляет — const TManagedArrayAccessor<FVector4f>* WeightsArray = TetBindings.GetWeightsRO();
633 Объявляет — const TManagedArrayAccessor<FVector3f>* OffsetArray = TetBindings.GetOffsetsRO();
634 Объявляет — const TManagedArrayAccessor<float>* MaskArray = TetBindings.GetMaskRO();
635 Если (!ParentsArray || !WeightsArray || !OffsetArray || !MaskArray)
637   Возвращает false
640 Объявляет — const TManagedArray<FVector3f>* RestVertexArray = GetRestVertexArray();
641 Объявляет — const TManagedArray<FVector3f>* VertexArray = GetVertexArray();
642 Если (!RestVertexArray || !VertexArray)
644   Возвращает false
647 Объявляет — TSharedPtr<FBindingsBuffer> Bindings(new FBindingsBuffer());
648 Вызывает Bindings->SetOwnerName(FName(Component->GetName()))
649 Если (Bindings->InitData( ParentsArray, WeightsArray, OffsetArray, MaskArray, RestVertexArray, VertexArray))
653   Объявляет — TTuple<void*, FName, int32> Key(const_cast<void*>(ID), MeshName, LodIndex);
654   Вызывает BufferTable.Add(MoveTemp(Key), MoveTemp(Bindings))
655   Вызывает RegisterGPUBufferConsumer(ID)
656   Возвращает true
658 Возвращает false
```

<a id="sym-221093"></a>

## FChaosFleshDeformableGPUManager::UpdateGPUBuffers

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosFleshDeformerBufferManager.cpp, строка 661 · function

```
bool FChaosFleshDeformableGPUManager::UpdateGPUBuffers()
```

AST · строки 661–683

```
663 Если (!Component || !HasRegisteredGPUBufferConsumer())
665   Возвращает false
668 Объявляет — const TManagedArray<FVector3f>* DenseVertexArray = GetVertexArray();
669 Если (!DenseVertexArray)
671   Возвращает false
673 Объявляет — const TArray<FVector3f>& DenseVertex = DenseVertexArray->GetConstArray();
675 Цикл — for(IdToBuffers::TIterator It = BufferTable.CreateIterator(); It; ++It)
677   Если (TSharedPtr<FBindingsBuffer>& Buffer = It.Value())
679     Вызывает Buffer->UpdateVertices(DenseVertex)
682 Возвращает !BufferTable.IsEmpty()
```

<a id="sym-221094"></a>

## FChaosFleshDeformableGPUManager::GetBindingsBuffer

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosFleshDeformerBufferManager.cpp, строка 685 · function

```
const FChaosFleshDeformableGPUManager::FBindingsBuffer * FChaosFleshDeformableGPUManager::GetBindingsBuffer(const void * ID,const FName MeshName,const int32 LodIndex) const
```

AST · строки 685–693

```
690 Объявляет — TTuple<void*, FName, int32> Key(const_cast<void*>(ID), MeshName, LodIndex);
691 Объявляет — const TSharedPtr<FBindingsBuffer>* Bindings = BufferTable.Find(Key);
692 Возвращает Bindings ? Bindings->Get() : nullptr
```

<a id="sym-221095"></a>

## FChaosFleshDeformableGPUManager::GetBindingsBuffer

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosFleshDeformerBufferManager.cpp, строка 695 · function

```
FChaosFleshDeformableGPUManager::FBindingsBuffer * FChaosFleshDeformableGPUManager::GetBindingsBuffer(const void * ID,const FName MeshName,const int32 LodIndex)
```

AST · строки 695–703

```
700 Объявляет — TTuple<void*, FName, int32> Key(const_cast<void*>(ID), MeshName, LodIndex);
701 Объявляет — TSharedPtr<FBindingsBuffer>* Bindings = BufferTable.Find(Key);
702 Возвращает Bindings ? Bindings->Get() : nullptr
```

<a id="sym-221096"></a>

## FChaosFleshDeformableGPUManager::GetRestCollection

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosFleshDeformerBufferManager.cpp, строка 705 · function

```
const FFleshCollection * FChaosFleshDeformableGPUManager::GetRestCollection() const
```

AST · строки 705–719

```
707 Если (!Component)
709   Возвращает nullptr
712 Объявляет — const UFleshAsset* RestCollectionAsset = Component->GetRestCollection();
713 Если (!RestCollectionAsset)
715   Возвращает nullptr
718 Возвращает RestCollectionAsset->GetFleshCollection().Get()
```

<a id="sym-221097"></a>

## FChaosFleshDeformableGPUManager::GetRestVertexArray

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosFleshDeformerBufferManager.cpp, строка 721 · function

```
const TManagedArray<FVector3f> * FChaosFleshDeformableGPUManager::GetRestVertexArray() const
```

AST · строки 721–733

```
723 Если (!Component)
725   Возвращает nullptr
728 Если (const UFleshAsset* RestCollection = Component->GetRestCollection())
730   Возвращает RestCollection->FindPositions()
732 Возвращает nullptr
```

<a id="sym-221098"></a>

## FChaosFleshDeformableGPUManager::GetVertexArray

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosFleshDeformerBufferManager.cpp, строка 735 · function

```
const TManagedArray<FVector3f> * FChaosFleshDeformableGPUManager::GetVertexArray() const
```

AST · строки 735–756

```
737 Если (!Component)
739   Возвращает nullptr
741 Если (UFleshDynamicAsset* DynamicCollection = Component->GetDynamicCollection())
743   Если (const UFleshAsset* RestCollection = Component->GetRestCollection())
745     Объявляет — const int32 NumRestVertices = DynamicCollection->GetCollection()->NumElements(FGeometryCollection::VerticesGroup);
746     Объявляет — const int32 NumDynVertices = DynamicCollection->GetCollection()->NumElements(FGeometryCollection::VerticesGroup);
747     Если (NumRestVertices == NumDynVertices)
749       Объявляет — const TManagedArray<FVector3f>* RetVal = DynamicCollection->FindPositions();
750       Возвращает RetVal
755 Возвращает GetRestVertexArray()
```

<a id="sym-221099"></a>

## FChaosFleshEnginePlugin::StartupModule

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosFleshEnginePlugin.cpp, строка 18 · prototype

```
void FChaosFleshEnginePlugin::StartupModule()
```

[Разбор связанной реализации](symbols-0222.md#sym-221101)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-221100"></a>

## FChaosFleshEnginePlugin::ShutdownModule

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosFleshEnginePlugin.cpp, строка 19 · prototype

```
void FChaosFleshEnginePlugin::ShutdownModule()
```

[Разбор связанной реализации](symbols-0222.md#sym-221102)

<a id="sym-221101"></a>

## FChaosFleshEnginePlugin::StartupModule

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosFleshEnginePlugin.cpp, строка 26 · function

```
void FChaosFleshEnginePlugin::StartupModule()
```

AST · строки 26–44

```
29 Объявляет — const FString PluginShaderDir = FPaths::Combine( IPluginManager::Get().FindPlugin(TEXT("ChaosFlesh"))->GetBaseDir(), TEXT("Shaders"));
33 Вызывает AddShaderSourceDirectoryMapping(TEXT("/Plugin/ChaosFlesh"), PluginShaderDir)
37 Если (IOptimusCoreModule* OptimusCoreModule = FModuleManager::GetModulePtr<IOptimusCoreModule>("OptimusCore"))
39   Вызывает OptimusCoreModule->RegisterDataInterfaceClass<UDIFleshDeformer>()
42 Записывает в FleshCacheAdapter значение MakeUnique<Chaos::FFleshCacheAdapter>()
43 Вызывает Chaos::RegisterAdapter(FleshCacheAdapter.Get())
```

<a id="sym-221102"></a>

## FChaosFleshEnginePlugin::ShutdownModule

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/ChaosFleshEnginePlugin.cpp, строка 47 · function

```
void FChaosFleshEnginePlugin::ShutdownModule()
```

AST · строки 47–49

```
48 Пустое тело функции.
```

<a id="sym-221103"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/FleshActor.cpp, строка 11 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(AFleshLogging,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-221104"></a>

## AFleshActor::AFleshActor

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/FleshActor.cpp, строка 13 · function

```
AFleshActor::AFleshActor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–20

```
14 Инициализирует — : Super(ObjectInitializer)
17 Записывает в FleshComponent значение CreateDefaultSubobject<UFleshComponent>(TEXT("FleshComponent0"))
18 Записывает в RootComponent значение FleshComponent
19 Записывает в PrimaryActorTick.bCanEverTick значение true
```

<a id="sym-221105"></a>

## AFleshActor::EnableSimulation

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/FleshActor.cpp, строка 22 · function

```
void AFleshActor::EnableSimulation(ADeformableSolverActor * InActor)
```

AST · строки 22–31

```
24 Если (InActor)
26   Если (FleshComponent && FleshComponent->GetRestCollection())
28     Вызывает FleshComponent->EnableSimulation(InActor->GetDeformableSolverComponent())
```

<a id="sym-221106"></a>

## AFleshActor::PreEditChange

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/FleshActor.cpp, строка 35 · function

```
void AFleshActor::PreEditChange(FProperty * PropertyThatWillChange)
```

AST · строки 35–42

```
37 Вызывает Super::PreEditChange(PropertyThatWillChange)
38 Если (PropertyThatWillChange && PropertyThatWillChange->GetFName() == GET_MEMBER_NAME_CHECKED(AFleshActor, PrimarySolver))
40   Записывает в PreEditChangePrimarySolver значение PrimarySolver
```

<a id="sym-221107"></a>

## AFleshActor::PostEditChangeProperty

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/FleshActor.cpp, строка 45 · function

```
void AFleshActor::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 45–84

```
47 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
53 Если (PropertyChangedEvent.Property && PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(AFleshActor, PrimarySolver))
55   Если (PrimarySolver)
57     Если (UDeformableSolverComponent* SolverComponent = PrimarySolver->GetDeformableSolverComponent())
59       Если (FleshComponent)
61         Записывает в FleshComponent->PrimarySolverComponent значение SolverComponent
62         Если (!SolverComponent->ConnectedObjects.DeformableComponents.Contains(FleshComponent))
64           Вызывает SolverComponent->ConnectedObjects.DeformableComponents.Add(TObjectPtr<UDeformablePhysicsComponent>(FleshComponent))
69   Иначе
69     Если (PreEditChangePrimarySolver)
71       Если (UDeformableSolverComponent* SolverComponent = PreEditChangePrimarySolver->GetDeformableSolverComponent())
73         Если (FleshComponent)
75           Записывает в FleshComponent->PrimarySolverComponent значение nullptr
76           Если (SolverComponent->ConnectedObjects.DeformableComponents.Contains(FleshComponent))
78             Вызывает SolverComponent->ConnectedObjects.DeformableComponents.Remove(FleshComponent)
```

<a id="sym-221108"></a>

## AFleshActor::GetReferencedContentObjects

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/FleshActor.cpp, строка 87 · function

```
bool AFleshActor::GetReferencedContentObjects(TArray<UObject * > & Objects) const
```

AST · строки 87–96

```
89 Вызывает Super::GetReferencedContentObjects(Objects)
91 Если (FleshComponent && FleshComponent->GetRestCollection())
93   Вызывает Objects.Add(const_cast<UFleshAsset*>(FleshComponent->GetRestCollection()))
95 Возвращает true
```

<a id="sym-221109"></a>

## AFleshActor::CustomizeDetails

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/FleshActor.cpp, строка 98 · function

```
void AFleshActor::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 98–102

```
100 Объявляет — TSharedPtr<IPropertyHandle> bReplicatePhysicsProperty = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(AFleshActor, bAsyncPhysicsTickEnabled), AActor::StaticClass());
101 Вызывает bReplicatePhysicsProperty->MarkHiddenByCustomization()
```

<a id="sym-221110"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/FleshAsset.cpp, строка 30 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogFleshAssetInternal,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-221111"></a>

## UE::FleshAsset::Private::MakeDefaultRefSkeleton

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/FleshAsset.cpp, строка 35 · function

```
FReferenceSkeleton UE::FleshAsset::Private::MakeDefaultRefSkeleton()
```

AST · строки 35–41

```
37 Объявляет — FReferenceSkeleton DefaultRefSkeleton;
38 Объявляет — FReferenceSkeletonModifier SkeletonModifier(DefaultRefSkeleton, nullptr);
39 Вызывает SkeletonModifier.Add(FMeshBoneInfo(FName("Root"), FString("Root"), INDEX_NONE), FTransform::Identity)
40 Возвращает DefaultRefSkeleton
```

<a id="sym-221112"></a>

## FFleshAssetEdit::FFleshAssetEdit

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/FleshAsset.cpp, строка 46 · function

```
FFleshAssetEdit::FFleshAssetEdit(UFleshAsset * InAsset,FPostEditFunctionCallback InCallback)
```

AST · строки 46–50

```
47 Инициализирует — : PostEditCallback(InCallback) , Asset(InAsset)
49 Пустое тело функции.
```

<a id="sym-221113"></a>

## FFleshAssetEdit::~FFleshAssetEdit

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/FleshAsset.cpp, строка 52 · function

```
FFleshAssetEdit::~FFleshAssetEdit()
```

Передаёт управление PostEditCallback без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 52–55

```
54 Вызывает PostEditCallback()
```

<a id="sym-221114"></a>

## FFleshAssetEdit::GetFleshCollection

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/FleshAsset.cpp, строка 57 · function

```
FFleshCollection * FFleshAssetEdit::GetFleshCollection()
```

AST · строки 57–64

```
59 Если (Asset)
61   Возвращает Asset->FleshCollection.Get()
63 Возвращает nullptr
```

<a id="sym-221115"></a>

## UFleshAsset::UFleshAsset

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/FleshAsset.cpp, строка 68 · function

```
UFleshAsset::UFleshAsset(const FObjectInitializer & ObjectInitializer)
```

AST · строки 68–76

```
69 Инициализирует — : Super(ObjectInitializer) , FleshCollection(new FFleshCollection()) , DataflowInstance(this)
74 Вызывает DataflowInstance.SetDataflowTerminal(UE::FleshAsset::Private::DataflowTerminalNodeName)
```

<a id="sym-221116"></a>

## UFleshAsset::SetCollection

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/FleshAsset.cpp, строка 78 · function

```
void UFleshAsset::SetCollection(FFleshCollection * InCollection)
```

AST · строки 78–82

```
80 Записывает в FleshCollection значение TSharedPtr<FFleshCollection, ESPMode::ThreadSafe>(InCollection)
81 Вызывает Modify()
```

<a id="sym-221117"></a>

## UFleshAsset::SetFleshCollection

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/FleshAsset.cpp, строка 84 · function

```
void UFleshAsset::SetFleshCollection(TUniquePtr<FFleshCollection> && InCollection)
```

AST · строки 84–88

```
86 Записывает в FleshCollection значение TSharedPtr<FFleshCollection, ESPMode::ThreadSafe>(InCollection.Release())
87 Вызывает Modify()
```

<a id="sym-221118"></a>

## BuildLod

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/FleshAsset.cpp, строка 91 · function

```
void BuildLod(FSkeletalMeshLODModel & LODModel,const UFleshAsset & FleshAsset,int32 LodIndex)
```

AST с фрагментами · строки 91–455

```
93 Объявляет — using namespace ::Chaos::Softs;
96 Вызывает LODModel.Empty()
99 Записывает в LODModel.MaxImportVertex значение 0
102 Записывает в LODModel.NumTexCoords значение 1
105 Записывает в LODModel.NumVertices значение 0
108 Объявляет — const int32 MaterialOffset = 0;
110 Объявляет — const TSharedPtr<const FFleshCollection> FleshCollection = FleshAsset.GetFleshCollection();
112 Объявляет — IMeshUtilities& MeshUtilities = FModuleManager::Get().LoadModuleChecked<IMeshUtilities>("MeshUtilities");
115 Объявляет — Chaos::FFleshCollectionFacade FleshFacade(*FleshCollection);
116 Объявляет — const int32 NumLodSimVertices = FleshFacade.NumVertices();
118 Объявляет — TArray<FVector3f> SimPositions;
119 Цикл — for (int32 VertexIndex = 0; VertexIndex < NumLodSimVertices; ++VertexIndex)
121   Вызывает SimPositions.Add(FleshFacade.Vertex[VertexIndex])
123 Объявляет — TArray<uint32> SimIndices;
124 Объявляет — TArray<FIntVector3> SimElements;
125 Цикл — for (int32 TriIndex = 0; TriIndex < FleshFacade.NumFaces(); ++TriIndex)
127   Вызывает SimIndices.Add(uint32(FleshFacade.Indices[TriIndex][0]))
128   Вызывает SimIndices.Add(uint32(FleshFacade.Indices[TriIndex][1]))
129   Вызывает SimIndices.Add(uint32(FleshFacade.Indices[TriIndex][2]))
130   Вызывает SimElements.Add(FleshFacade.Indices[TriIndex])
132 Объявляет — const ClothingMeshUtils::ClothMeshDesc SourceMesh( SimPositions, SimIndices);
135 Объявляет — const bool bIsValidSourceMesh = (SourceMesh.GetPositions().Num() > 0);
137 Объявляет — TArray<FVector3f> RenderPositions;
138 Объявляет — TArray<FIntVector3> RenderElements;
139 Объявляет — TArray<int32> NewToOldVertexMap = ChaosFlesh::CompactSurfaceVertices(SimPositions, SimElements, RenderPositions, RenderElements);
140 Объявляет — const int32 NumRenderVertices = RenderPositions.Num();
141 Объявляет — const int32 NumRenderFaces = RenderElements.Num();
142 Объявляет — const int32 NumRenderIndices = NumRenderFaces * 3;
144 Вызывает LODModel.MeshToImportVertexMap.Reserve(NumRenderVertices)
147 Объявляет — const int32 NumSections = 1;
148 Вызывает LODModel.Sections.SetNum(NumSections)
150 Объявляет — TArray<UE::Tasks::FTask> PendingTasks;
151 Вызывает PendingTasks.Reserve(NumSections)
152 Объявляет — int32 BaseIndex = 0;
154 Объявляет — TArray<TSet<FBoneIndexType>> ActiveBoneIndicesArray;
156 Вызывает ActiveBoneIndicesArray.SetNum(FMath::Max(NumSections, 1))
159 Операция — struct FSkeletalMeshLODModelData { TArray<uint32> IndexBuffer; TArray<int32> MeshToImportVertexMap; int32 MaxImportVertex; uint32 NumTexCoords; }
167 Объявляет — TArray <FSkeletalMeshLODModelData> LODModelDatas;
168 Вызывает LODModelDatas.SetNum(NumSections)
171 Объявляет — UE::FMutex SourceMeshMutex;
172 Цикл — for (int32 SectionIndex = 0; SectionIndex < NumSections; ++SectionIndex)
175   Объявляет — TSet<FBoneIndexType>& ActiveBoneIndices = ActiveBoneIndicesArray[SectionIndex];
176   Вызывает ActiveBoneIndices.Reserve(FleshAsset.GetRefSkeleton().GetNum())
178   Объявляет — FSkelMeshSection& Section = LODModel.Sections[SectionIndex];
179   Записывает в Section.OriginalDataSectionIndex значение SectionIndex
181   Записывает в Section.BaseIndex значение (uint32)BaseIndex
182   Обновляет BaseIndex операцией += с NumRenderIndices
183   Записывает в Section.BaseVertexIndex значение LODModel.NumVertices
184   Обновляет LODModel.NumVertices операцией += с (uint32)NumRenderVertices
186   Объявляет — FSkeletalMeshLODModelData& LODModelData = LODModelDatas[SectionIndex];
188   Объявляет — UE::Tasks::FTask PendingTask = UE::Tasks::Launch(UE_SOURCE_LOCATION, // Instance data per thread, data that are not shared through different threads [SectionIndex, &Section, NumRenderFaces, NumRenderIndices, &LODModelData, &ActiveBoneIndices, &RenderPositions, &NumRenderVertices, &RenderElements, &NewToOldVertexMap, // Const data that should not be modified or protected data by mutex. MaterialOffset, &FleshAsset, &MeshUtilities, bIsValidSourceMesh, &SourceMesh, &SourceMeshMutex, LodIndex]() { const int32 MaterialIndex = MaterialOffset + SectionIndex; // Build the section face data (indices) Section.MaterialIndex = (uint16)MaterialIndex; Section.NumTriangles = (uint32)NumRenderFaces; TArray<uint32> Indices; Indices.SetNumUninitialized(NumRenderIndices); for (int32 FaceIndex = 0; FaceIndex < NumRenderFaces; ++FaceIndex) { const FIntVector3& RenderIndices = RenderElements[FaceIndex]; for (int32 VertexIndex = 0; VertexIndex < 3; ++VertexIndex) { const int32 RenderIndex = RenderIndices[VertexIndex]; Indices[FaceIndex * 3 + VertexIndex] = (uint32)RenderIndex; } } MeshUtilities.CacheOptimizeIndexBuffer(Indices); LODModelData.IndexBuffer.Append(MoveTemp(Indices)); // Build the section vertex data Section.SoftVertices.SetNumUninitialized(NumRenderVertices); Section.NumVertices = NumRenderVertices; // Map reference skeleton bone index to the index in the section's bone map
				TMap<FBoneIndexType, FBoneIndexType> ReferenceToSectionBoneMap;

				// Track how many bones we added to the section's bone map so far int CurSectionBoneMapNum = 0; GeometryCollection::Facades::FVertexBoneWeightsFacade VertexBoneWeightsFacade(*FleshAsset.GetFleshCollection()); const TManagedArray<TArray<int32>>* VertexBoneIndices = VertexBoneWeightsFacade.FindBoneIndices(); const TManagedArray<TArray<float>>* VertexBoneWeights = VertexBoneWeightsFacade.FindBoneWeights(); GeometryCollection::Facades::FCollectionMeshFacade CollectionMeshFacade(*FleshAsset.GetFleshCollection()); LODModelData.NumTexCoords = 1; for (int32 VertexIndex = 0; VertexIndex < NumRenderVertices; ++VertexIndex) { const int32 CollectionVertexIndex = NewToOldVertexMap[VertexIndex]; // Save the original indices for the newly added vertices LODModelData.MeshToImportVertexMap.Add(VertexIndex); LODModelData.MaxImportVertex = VertexIndex; FSoftSkinVertex& SoftVertex = Section.SoftVertices[VertexIndex]; SoftVertex.Position = RenderPositions[VertexIndex]; SoftVertex.TangentX = CollectionMeshFacade.TangentUAttribute.IsValid() && CollectionMeshFacade.TangentUAttribute.IsValidIndex(CollectionVertexIndex) ? CollectionMeshFacade.TangentUAttribute[CollectionVertexIndex] : FVector3f(1, 0, 0); SoftVertex.TangentY = CollectionMeshFacade.TangentVAttribute.IsValid() && CollectionMeshFacade.TangentVAttribute.IsValidIndex(CollectionVertexIndex) ? CollectionMeshFacade.TangentVAttribute[CollectionVertexIndex] : FVector3f(0, 1, 0); SoftVertex.TangentZ = CollectionMeshFacade.NormalAttribute.IsValid() && CollectionMeshFacade.NormalAttribute.IsValidIndex(CollectionVertexIndex) ? CollectionMeshFacade.NormalAttribute[CollectionVertexIndex] : FVector3f(0, 0, 1); constexpr bool bSRGB = false; // Avoid linear to srgb conversion SoftVertex.Color = CollectionMeshFacade.ColorAttribute.IsValid() && CollectionMeshFacade.ColorAttribute.IsValidIndex(CollectionVertexIndex) ? CollectionMeshFacade.ColorAttribute[CollectionVertexIndex].ToFColor(bSRGB) : FColor::Red; const TArray<FVector2f> RenderUVs = TArray<FVector2f>({ FVector2f() }); FMemory::Memzero(SoftVertex.UVs, sizeof(SoftVertex.UVs)); const int32 NumTexCoords = FMath::Min(RenderUVs.Num(), (int32)MAX_TEXCOORDS); for (int32 TexCoord = 0; TexCoord < NumTexCoords; ++TexCoord) { SoftVertex.UVs[TexCoord] = RenderUVs[TexCoord]; } LODModelData.NumTexCoords = FMath::Max(LODModelData.NumTexCoords, (uint32)NumTexCoords); bool HasWeights = VertexBoneIndices && VertexBoneWeights && (*VertexBoneIndices)[CollectionVertexIndex].Num() && (*VertexBoneWeights)[CollectionVertexIndex].Num(); const TArray<int32> BoneIndices = HasWeights ? (*VertexBoneIndices)[CollectionVertexIndex] : TArray<int32>({ 0 }); const TArray<float> BoneWeights = HasWeights ? (*VertexBoneWeights)[CollectionVertexIndex] : TArray<float>({ 1.f });; const int32 NumInfluences = BoneIndices.Num(); // Add all of the bones that have non-zero influence to the section's bone map and keep track of the order
					// that we added the reference bone via CurSectionBoneMapNum
					for (int32 Influence = 0; Influence < NumInfluences; ++Influence)
					{
						const FBoneIndexType InfluenceBone = (FBoneIndexType)BoneIndices[Influence];

						if (ReferenceToSectionBoneMap.Contains(InfluenceBone) == false)
						{
							ReferenceToSectionBoneMap.Add(InfluenceBone, CurSectionBoneMapNum);
							++CurSectionBoneMapNum;
						}
					}

					int32 Influence = 0;
					for (; Influence < NumInfluences; ++Influence)
					{
						const FBoneIndexType InfluenceBone = (FBoneIndexType)BoneIndices[Influence];
						const float InWeight = BoneWeights[Influence];
						const uint16 InfluenceWeight = static_cast<uint16>(InWeight * static_cast<float>(UE::AnimationCore::MaxRawBoneWeight) + 0.5f);

						// FSoftSkinVertex::InfluenceBones contain indices into the section's bone map and not the reference // skeleton, so we need to remap const FBoneIndexType* const MappedIndexPtr = ReferenceToSectionBoneMap.Find(InfluenceBone); // ReferenceToSectionBoneMap should always contain InfluenceBone since it was added above checkSlow(MappedIndexPtr); if (MappedIndexPtr != nullptr) { SoftVertex.InfluenceBones[Influence] = *MappedIndexPtr; SoftVertex.InfluenceWeights[Influence] = InfluenceWeight; } } for (; Influence < MAX_TOTAL_INFLUENCES; ++Influence) { SoftVertex.InfluenceBones[Influence] = 0; SoftVertex.InfluenceWeights[Influence] = 0; } } // Initialize the section bone map Section.BoneMap.SetNumUninitialized(ReferenceToSectionBoneMap.Num()); for (const TPair<FBoneIndexType, FBoneIndexType>& Pair : ReferenceToSectionBoneMap) { Section.BoneMap[Pair.Value] = Pair.Key; } ActiveBoneIndices.Append(Section.BoneMap); // Update max bone influences Section.CalcMaxBoneInfluences(); Section.CalcUse16BitBoneIndex(); // Setup clothing data if (bIsValidSourceMesh) { Section.ClothMappingDataLODs.SetNum(1); // TODO: LODBias maps for raytracing Section.ClothingData.AssetLodIndex = LodIndex; Section.ClothingData.AssetGuid = FleshAsset.GetAssetGuid(); // There is only one cloth asset, Section.CorrespondClothAssetIndex = 0; // this one // Create mapping from scratch TArray<FVector3f> SectionRenderPositions; TArray<FVector3f> SectionRenderNormals; TArray<FVector3f> SectionRenderTangents; SectionRenderPositions.Reserve(NumRenderVertices); SectionRenderNormals.Reserve(NumRenderVertices); SectionRenderTangents.Reserve(NumRenderVertices); for (const FSoftSkinVertex& SoftVert : Section.SoftVertices) { SectionRenderPositions.Add(SoftVert.Position); SectionRenderNormals.Add(SoftVert.TangentZ); SectionRenderTangents.Add(SoftVert.TangentX); } TArray<uint32> SectionRenderIndices; SectionRenderIndices.Reserve(NumRenderIndices); const TArrayView<uint32> SectionIndexBuffer(LODModelData.IndexBuffer.GetData(), NumRenderIndices); for (const uint32 LodModelVertIndex : SectionIndexBuffer) { SectionRenderIndices.Add(LodModelVertIndex - Section.BaseVertexIndex); } const ClothingMeshUtils::ClothMeshDesc TargetMesh( SectionRenderPositions, SectionRenderNormals, SectionRenderTangents, SectionRenderIndices); // SourceMesh has mutable AAbbtree which is modified so this function cannot be multi threaded SourceMeshMutex.Lock(); PRAGMA_DISABLE_DEPRECATION_WARNINGS ClothingMeshUtils::GenerateMeshToMeshVertData( Section.ClothMappingDataLODs[0], TargetMesh, SourceMesh, /*MaxDistances*/ nullptr, /*bSmoothTransition_DEPRECATED*/ true, /*bUseMultipleInfluences_DEPRECATED*/ false, /*SkinningKernelRadius_DEPRECATED*/ 30.f); PRAGMA_ENABLE_DEPRECATION_WARNINGS SourceMeshMutex.Unlock(); } // Compute the overlapping vertices map (inspired from MeshUtilities::BuildSkeletalMesh) const TArray<FSoftSkinVertex>& SoftVertices = Section.SoftVertices; typedef TPair<float, int32> FIndexAndZ; // Acceleration structure, list of vertex Z / index pairs TArray<FIndexAndZ> IndexAndZs; IndexAndZs.Reserve(NumRenderVertices); for (int32 VertexIndex = 0; VertexIndex < NumRenderVertices; ++VertexIndex) { const FVector3f& Position = SoftVertices[VertexIndex].Position; const float Z = 0.30f * Position.X + 0.33f * Position.Y + 0.37f * Position.Z; IndexAndZs.Emplace(Z, VertexIndex); } IndexAndZs.Sort([](const FIndexAndZ& A, const FIndexAndZ& B) { return A.Key < B.Key; }); for (int32 Index0 = 0; Index0 < IndexAndZs.Num(); ++Index0) { const float Z0 = IndexAndZs[Index0].Key; const uint32 VertexIndex0 = IndexAndZs[Index0].Value; const FVector3f& Position0 = SoftVertices[VertexIndex0].Position; // Only need to search forward, since we add pairs both ways for (int32 Index1 = Index0 + 1; Index1 < IndexAndZs.Num() && FMath::Abs(IndexAndZs[Index1].Key - Z0) <= THRESH_POINTS_ARE_SAME; ++Index1) { const uint32 VertexIndex1 = IndexAndZs[Index1].Value; const FVector3f& Position1 = SoftVertices[VertexIndex1].Position; if (PointsEqual(Position0, Position1)) { // Add to the overlapping map TArray<int32>& SrcValueArray = Section.OverlappingVertices.FindOrAdd(VertexIndex0); SrcValueArray.Add(VertexIndex1); TArray<int32>& IterValueArray = Section.OverlappingVertices.FindOrAdd(VertexIndex1); IterValueArray.Add(VertexIndex0); } } } });
421   Вызывает PendingTasks.Add(PendingTask)
423 Вызывает UE::Tasks::Wait(PendingTasks)
425 Цикл — for (int32 SectionIndex = 0; SectionIndex < NumSections; ++SectionIndex)
427   Объявляет — FSkeletalMeshLODModelData& LODModelData = LODModelDatas[SectionIndex];
428   Вызывает LODModel.IndexBuffer.Append(MoveTemp(LODModelData.IndexBuffer))
429   Записывает в LODModel.NumTexCoords значение FMath::Max(LODModel.NumTexCoords, LODModelData.NumTexCoords)
430   Вызывает LODModel.MeshToImportVertexMap.Append(MoveTemp(LODModelData.MeshToImportVertexMap))
431   Записывает в LODModel.MaxImportVertex значение LODModelData.MaxImportVertex
433   Объявляет — FSkelMeshSection& Section = LODModel.Sections[SectionIndex];
436   Вызывает FSkelMeshSourceSectionUserData::GetSourceSectionUserData(LODModel.UserSectionsData, Section)
447 Записывает в LODModel.ActiveBoneIndices значение ActiveBoneIndicesArray[0].Array()
450 Вызывает FleshAsset.GetRefSkeleton().EnsureParentsExistAndSort(LODModel.ActiveBoneIndices)
451 Вызывает LODModel.ActiveBoneIndices.Shrink()
454 Записывает в LODModel.RequiredBones значение LODModel.ActiveBoneIndices
```

<a id="sym-221119"></a>

## BuildLod::__anon93fd33c30102

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/FleshAsset.cpp, строка 194 · function

```
BuildLod::__anon93fd33c30102()
```

Лямбда AST с фрагментами · строки 194–419

```
190 Захват лямбды — [SectionIndex, &Section, NumRenderFaces, NumRenderIndices, &LODModelData, &ActiveBoneIndices, &RenderPositions, &NumRenderVertices, &RenderElements, &NewToOldVertexMap, // Const data that should not be modified or protected data by mutex. MaterialOffset, &FleshAsset, &MeshUtilities, bIsValidSourceMesh, &SourceMesh, &SourceMeshMutex, LodIndex]
195 Объявляет — const int32 MaterialIndex = MaterialOffset + SectionIndex;
198 Записывает в Section.MaterialIndex значение (uint16)MaterialIndex
199 Записывает в Section.NumTriangles значение (uint32)NumRenderFaces
201 Объявляет — TArray<uint32> Indices;
202 Вызывает Indices.SetNumUninitialized(NumRenderIndices)
204 Цикл — for (int32 FaceIndex = 0; FaceIndex < NumRenderFaces; ++FaceIndex)
206   Объявляет — const FIntVector3& RenderIndices = RenderElements[FaceIndex];
207   Цикл — for (int32 VertexIndex = 0; VertexIndex < 3; ++VertexIndex)
209     Объявляет — const int32 RenderIndex = RenderIndices[VertexIndex];
210     Записывает в Indices[FaceIndex * 3 + VertexIndex] значение (uint32)RenderIndex
214 Вызывает MeshUtilities.CacheOptimizeIndexBuffer(Indices)
216 Вызывает LODModelData.IndexBuffer.Append(MoveTemp(Indices))
219 Вызывает Section.SoftVertices.SetNumUninitialized(NumRenderVertices)
220 Записывает в Section.NumVertices значение NumRenderVertices
223 Объявляет — TMap<FBoneIndexType, FBoneIndexType> ReferenceToSectionBoneMap;
226 Объявляет — int CurSectionBoneMapNum = 0;
228 Объявляет — GeometryCollection::Facades::FVertexBoneWeightsFacade VertexBoneWeightsFacade(*FleshAsset.GetFleshCollection());
229 Объявляет — const TManagedArray<TArray<int32>>* VertexBoneIndices = VertexBoneWeightsFacade.FindBoneIndices();
230 Объявляет — const TManagedArray<TArray<float>>* VertexBoneWeights = VertexBoneWeightsFacade.FindBoneWeights();
231 Объявляет — GeometryCollection::Facades::FCollectionMeshFacade CollectionMeshFacade(*FleshAsset.GetFleshCollection());
233 Записывает в LODModelData.NumTexCoords значение 1
234 Цикл — for (int32 VertexIndex = 0; VertexIndex < NumRenderVertices; ++VertexIndex)
236   Объявляет — const int32 CollectionVertexIndex = NewToOldVertexMap[VertexIndex];
238   Вызывает LODModelData.MeshToImportVertexMap.Add(VertexIndex)
239   Записывает в LODModelData.MaxImportVertex значение VertexIndex
241   Объявляет — FSoftSkinVertex& SoftVertex = Section.SoftVertices[VertexIndex];
243   Записывает в SoftVertex.Position значение RenderPositions[VertexIndex]
245   Записывает в SoftVertex.TangentX значение CollectionMeshFacade.TangentUAttribute.IsValid() && CollectionMeshFacade.TangentUAttribute.IsValidIndex(CollectionVertexIndex) ? CollectionMeshFacade.TangentUAttribute[CollectionVertexIndex] : FVector3f(1, 0, 0)
249   Записывает в SoftVertex.TangentY значение CollectionMeshFacade.TangentVAttribute.IsValid() && CollectionMeshFacade.TangentVAttribute.IsValidIndex(CollectionVertexIndex) ? CollectionMeshFacade.TangentVAttribute[CollectionVertexIndex] : FVector3f(0, 1, 0)
253   Записывает в SoftVertex.TangentZ значение CollectionMeshFacade.NormalAttribute.IsValid() && CollectionMeshFacade.NormalAttribute.IsValidIndex(CollectionVertexIndex) ? CollectionMeshFacade.NormalAttribute[CollectionVertexIndex] : FVector3f(0, 0, 1)
258   Объявляет — constexpr bool bSRGB = false;
259   Записывает в SoftVertex.Color значение CollectionMeshFacade.ColorAttribute.IsValid() && CollectionMeshFacade.ColorAttribute.IsValidIndex(CollectionVertexIndex) ? CollectionMeshFacade.ColorAttribute[CollectionVertexIndex].ToFColor(bSRGB) : FColor::Red
264   Объявляет — const TArray<FVector2f> RenderUVs = TArray<FVector2f>({ FVector2f() });
265   Вызывает FMemory::Memzero(SoftVertex.UVs, sizeof(SoftVertex.UVs))
266   Объявляет — const int32 NumTexCoords = FMath::Min(RenderUVs.Num(), (int32)MAX_TEXCOORDS);
267   Цикл — for (int32 TexCoord = 0; TexCoord < NumTexCoords; ++TexCoord)
269     Записывает в SoftVertex.UVs[TexCoord] значение RenderUVs[TexCoord]
271   Записывает в LODModelData.NumTexCoords значение FMath::Max(LODModelData.NumTexCoords, (uint32)NumTexCoords)
273   Объявляет — bool HasWeights = VertexBoneIndices && VertexBoneWeights && (*VertexBoneIndices)[CollectionVertexIndex].Num() && (*VertexBoneWeights)[CollectionVertexIndex].Num();
274   Объявляет — const TArray<int32> BoneIndices = HasWeights ? (*VertexBoneIndices)[CollectionVertexIndex] : TArray<int32>({ 0 });
275   Объявляет — const TArray<float> BoneWeights = HasWeights ? (*VertexBoneWeights)[CollectionVertexIndex] : TArray<float>({ 1.f });
275   Операция — ;
276   Объявляет — const int32 NumInfluences = BoneIndices.Num();
279   Цикл — for (int32 Influence = 0; Influence < NumInfluences; ++Influence)
281     Объявляет — const FBoneIndexType InfluenceBone = (FBoneIndexType)BoneIndices[Influence];
283     Если (ReferenceToSectionBoneMap.Contains(InfluenceBone) == false)
285       Вызывает ReferenceToSectionBoneMap.Add(InfluenceBone, CurSectionBoneMapNum)
286       Операция — ++CurSectionBoneMapNum
290   Объявляет — int32 Influence = 0;
291   Цикл — for (; Influence < NumInfluences; ++Influence)
293     Объявляет — const FBoneIndexType InfluenceBone = (FBoneIndexType)BoneIndices[Influence];
294     Объявляет — const float InWeight = BoneWeights[Influence];
295     Объявляет — const uint16 InfluenceWeight = static_cast<uint16>(InWeight * static_cast<float>(UE::AnimationCore::MaxRawBoneWeight) + 0.5f);
299     Объявляет — const FBoneIndexType* const MappedIndexPtr = ReferenceToSectionBoneMap.Find(InfluenceBone);
302     Вызывает checkSlow(MappedIndexPtr)
303     Если (MappedIndexPtr != nullptr)
305       Записывает в SoftVertex.InfluenceBones[Influence] значение *MappedIndexPtr
306       Записывает в SoftVertex.InfluenceWeights[Influence] значение InfluenceWeight
310   Цикл — for (; Influence < MAX_TOTAL_INFLUENCES; ++Influence)
312     Записывает в SoftVertex.InfluenceBones[Influence] значение 0
313     Записывает в SoftVertex.InfluenceWeights[Influence] значение 0
318 Вызывает Section.BoneMap.SetNumUninitialized(ReferenceToSectionBoneMap.Num())
319 Перебор — for (const TPair<FBoneIndexType, FBoneIndexType>& Pair : ReferenceToSectionBoneMap)
321   Записывает в Section.BoneMap[Pair.Value] значение Pair.Key
324 Вызывает ActiveBoneIndices.Append(Section.BoneMap)
327 Вызывает Section.CalcMaxBoneInfluences()
328 Вызывает Section.CalcUse16BitBoneIndex()
331 Если (bIsValidSourceMesh)
333   Вызывает Section.ClothMappingDataLODs.SetNum(1)
335   Записывает в Section.ClothingData.AssetLodIndex значение LodIndex
336   Записывает в Section.ClothingData.AssetGuid значение FleshAsset.GetAssetGuid()
337   Записывает в Section.CorrespondClothAssetIndex значение 0
340   Объявляет — TArray<FVector3f> SectionRenderPositions;
341   Объявляет — TArray<FVector3f> SectionRenderNormals;
342   Объявляет — TArray<FVector3f> SectionRenderTangents;
343   Вызывает SectionRenderPositions.Reserve(NumRenderVertices)
344   Вызывает SectionRenderNormals.Reserve(NumRenderVertices)
345   Вызывает SectionRenderTangents.Reserve(NumRenderVertices)
346   Перебор — for (const FSoftSkinVertex& SoftVert : Section.SoftVertices)
348     Вызывает SectionRenderPositions.Add(SoftVert.Position)
349     Вызывает SectionRenderNormals.Add(SoftVert.TangentZ)
350     Вызывает SectionRenderTangents.Add(SoftVert.TangentX)
352   Объявляет — TArray<uint32> SectionRenderIndices;
353   Вызывает SectionRenderIndices.Reserve(NumRenderIndices)
354   Объявляет — const TArrayView<uint32> SectionIndexBuffer(LODModelData.IndexBuffer.GetData(), NumRenderIndices);
355   Перебор — for (const uint32 LodModelVertIndex : SectionIndexBuffer)
357     Вызывает SectionRenderIndices.Add(LodModelVertIndex - Section.BaseVertexIndex)
360   Объявляет — const ClothingMeshUtils::ClothMeshDesc TargetMesh( SectionRenderPositions, SectionRenderNormals, SectionRenderTangents, SectionRenderIndices);
367   Вызывает SourceMeshMutex.Lock()
368   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS ClothingMeshUtils::GenerateMeshToMeshVertData( Section.ClothMappingDataLODs[0], TargetMesh, SourceMesh, /*MaxDistances*/ nullptr, /*bSmoothTransition_DEPRECATED*/ true, /*bUseMultipleInfluences_DEPRECATED*/ false, /*SkinningKernelRadius_DEPRECATED*/ 30.f);
377   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS SourceMeshMutex.Unlock();
382 Объявляет — const TArray<FSoftSkinVertex>& SoftVertices = Section.SoftVertices;
384 Операция — typedef TPair<float, int32> FIndexAndZ;
385 Объявляет — TArray<FIndexAndZ> IndexAndZs;
386 Вызывает IndexAndZs.Reserve(NumRenderVertices)
387 Цикл — for (int32 VertexIndex = 0; VertexIndex < NumRenderVertices; ++VertexIndex)
389   Объявляет — const FVector3f& Position = SoftVertices[VertexIndex].Position;
391   Объявляет — const float Z = 0.30f * Position.X + 0.33f * Position.Y + 0.37f * Position.Z;
392   Вызывает IndexAndZs.Emplace(Z, VertexIndex)
394 Вызывает IndexAndZs.Sort([](const FIndexAndZ& A, const FIndexAndZ& B) { return A.Key < B.Key; })
396 Цикл — for (int32 Index0 = 0; Index0 < IndexAndZs.Num(); ++Index0)
398   Объявляет — const float Z0 = IndexAndZs[Index0].Key;
399   Объявляет — const uint32 VertexIndex0 = IndexAndZs[Index0].Value;
400   Объявляет — const FVector3f& Position0 = SoftVertices[VertexIndex0].Position;
403   Цикл — for (int32 Index1 = Index0 + 1; Index1 < IndexAndZs.Num() && FMath::Abs(IndexAndZs[Index1].Key - Z0) <= THRESH_POINTS_ARE_SAME; ++Index1)
405     Объявляет — const uint32 VertexIndex1 = IndexAndZs[Index1].Value;
406     Объявляет — const FVector3f& Position1 = SoftVertices[VertexIndex1].Position;
408     Если (PointsEqual(Position0, Position1))
411       Объявляет — TArray<int32>& SrcValueArray = Section.OverlappingVertices.FindOrAdd(VertexIndex0);
412       Вызывает SrcValueArray.Add(VertexIndex1)
414       Объявляет — TArray<int32>& IterValueArray = Section.OverlappingVertices.FindOrAdd(VertexIndex1);
415       Вызывает IterValueArray.Add(VertexIndex0)
```

<a id="sym-221120"></a>

## BuildLod::__anon93fd33c30102::__anon93fd33c30202

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/FleshAsset.cpp, строка 394 · function

```
BuildLod::__anon93fd33c30102::__anon93fd33c30202(const FIndexAndZ& A, const FIndexAndZ& B)
```

Лямбда AST · строки 394–394

```
394 Захват лямбды — []
394 Возвращает A.Key < B.Key
```

<a id="sym-221121"></a>

## UFleshAsset::BuildResourceForRendering

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/FleshAsset.cpp, строка 457 · function

```
void UFleshAsset::BuildResourceForRendering(FSkeletalMeshRenderData & OutSkeletalMeshRenderData) const
```

AST · строки 457–477

```
460 Объявляет — const int32 NumLods = 1;
462 Объявляет — FSkeletalMeshModel SkelMeshModel;
463 Вызывает SkelMeshModel.LODModels.Reset(NumLods)
465 Цикл — for (int32 LodIndex = 0; LodIndex < NumLods; ++LodIndex)
467   Вызывает SkelMeshModel.LODModels.Add(new FSkeletalMeshLODModel())
469   Вызывает BuildLod(SkelMeshModel.LODModels[LodIndex], *this, LodIndex)
470   Объявляет — const FSkeletalMeshLODModel* LODModel = &(SkelMeshModel.LODModels[LodIndex]);
472   Объявляет — FSkeletalMeshLODRenderData* LODData = new FSkeletalMeshLODRenderData();
473   Вызывает OutSkeletalMeshRenderData.LODRenderData.Add(LODData)
475   Вызывает LODData->BuildFromLODModel(LODModel)
```

<a id="sym-221122"></a>

## UFleshAsset::GetMaterials

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/FleshAsset.cpp, строка 480 · function

```
TArray<FSkeletalMaterial> UFleshAsset::GetMaterials() const
```

AST · строки 480–483

```
482 Возвращает TArray<FSkeletalMaterial>({ UMaterial::GetDefaultMaterial(EMaterialDomain::MD_Surface) })
```

<a id="sym-221123"></a>

## UFleshAsset::GetRefSkeleton

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/FleshAsset.cpp, строка 485 · function

```
const FReferenceSkeleton & UFleshAsset::GetRefSkeleton() const
```

Границы Ctags · строки 485–496

```
487 Если (SkeletalMesh)
489   Возвращает SkeletalMesh->GetRefSkeleton()
491 Иначе
493   Объявляет — static FReferenceSkeleton DefaultRefSkeleton = UE::FleshAsset::Private::MakeDefaultRefSkeleton();
494   Возвращает DefaultRefSkeleton
```

<a id="sym-221124"></a>

## UFleshAsset::GetAssetGuid

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/FleshAsset.cpp, строка 498 · function

```
FGuid UFleshAsset::GetAssetGuid() const
```

AST · строки 498–501

```
500 Возвращает AssetGuid
```

<a id="sym-221125"></a>

## UFleshAsset::PostEditCallback

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/FleshAsset.cpp, строка 503 · function

```
void UFleshAsset::PostEditCallback()
```

AST · строки 503–506

```
504 Пустое тело функции.
```

<a id="sym-221126"></a>

## UFleshAsset::GetPositions

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/FleshAsset.cpp, строка 508 · function

```
TManagedArray<FVector3f> & UFleshAsset::GetPositions()
```

Границы Ctags · строки 508–511

```
510 Возвращает FleshCollection->ModifyAttribute<FVector3f>("Vertex", FGeometryCollection::VerticesGroup)
```

<a id="sym-221127"></a>

## UFleshAsset::FindPositions

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/FleshAsset.cpp, строка 513 · function

```
const TManagedArray<FVector3f> * UFleshAsset::FindPositions() const
```

AST · строки 513–516

```
515 Возвращает FleshCollection->FindAttributeTyped<FVector3f>("Vertex", FGeometryCollection::VerticesGroup)
```

<a id="sym-221128"></a>

## UFleshAsset::GetAssetRegistryTags

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/FleshAsset.cpp, строка 518 · function

```
void UFleshAsset::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

AST · строки 518–524

```
521 Вызывает UE::Dataflow::InstanceUtils::GetAssetRegistryTags(this, Context)
523 Вызывает Super::GetAssetRegistryTags(Context)
```

<a id="sym-221129"></a>

## UFleshAsset::Serialize

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/FleshAsset.cpp, строка 527 · function

```
void UFleshAsset::Serialize(FArchive & Ar)
```

AST · строки 527–534

```
529 Вызывает Super::Serialize(Ar)
531 Объявляет — bool bCreateSimulationData = false;
532 Объявляет — Chaos::FChaosArchive ChaosAr(Ar);
533 Вызывает FleshCollection->Serialize(ChaosAr)
```

<a id="sym-221130"></a>

## UFleshAsset::CreateDataflowContent

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/FleshAsset.cpp, строка 536 · function

```
TObjectPtr<UDataflowBaseContent> UFleshAsset::CreateDataflowContent()
```

AST · строки 536–547

```
538 Объявляет — TObjectPtr<UDataflowFleshContent> SkeletalContent = NewObject<UDataflowFleshContent>(this, UDataflowFleshContent::StaticClass());
539 Вызывает SkeletalContent->SetIsSaved(false)
541 Вызывает SkeletalContent->SetDataflowOwner(this)
542 Вызывает SkeletalContent->SetTerminalAsset(this)
544 Вызывает WriteDataflowContent(SkeletalContent)
546 Возвращает SkeletalContent
```

<a id="sym-221131"></a>

## UFleshAsset::GetDataflowInstance

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/FleshAsset.cpp, строка 549 · function

```
const FDataflowInstance & UFleshAsset::GetDataflowInstance() const
```

Границы Ctags · строки 549–552

```
551 Возвращает DataflowInstance
```

<a id="sym-221132"></a>

## UFleshAsset::GetDataflowInstance

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/FleshAsset.cpp, строка 554 · function

```
FDataflowInstance & UFleshAsset::GetDataflowInstance()
```

Границы Ctags · строки 554–557

```
556 Возвращает DataflowInstance
```

<a id="sym-221133"></a>

## UFleshAsset::SetDataflowAsset

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/FleshAsset.cpp, строка 559 · function

```
void UFleshAsset::SetDataflowAsset(UDataflow * InDataflowAsset)
```

Передаёт управление DataflowInstance.SetDataflowAsset с аргументами InDataflowAsset. Сам вызов записан как отдельная инструкция.

AST · строки 559–562

```
561 Вызывает DataflowInstance.SetDataflowAsset(InDataflowAsset)
```

<a id="sym-221134"></a>

## UFleshAsset::GetDataflowAsset

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/FleshAsset.cpp, строка 564 · function

```
UDataflow * UFleshAsset::GetDataflowAsset() const
```

Возвращает результат DataflowInstance.GetDataflowAsset без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 564–567

```
566 Возвращает DataflowInstance.GetDataflowAsset()
```

<a id="sym-221135"></a>

## UFleshAsset::SetDataflowTerminal

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/FleshAsset.cpp, строка 569 · function

```
void UFleshAsset::SetDataflowTerminal(const FString & InDataflowTerminal)
```

AST · строки 569–572

```
571 Вызывает DataflowInstance.SetDataflowTerminal(FName(InDataflowTerminal))
```

<a id="sym-221136"></a>

## UFleshAsset::GetDataflowTerminal

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/FleshAsset.cpp, строка 574 · function

```
FString UFleshAsset::GetDataflowTerminal() const
```

AST · строки 574–577

```
576 Возвращает DataflowInstance.GetDataflowTerminal().ToString()
```

<a id="sym-221137"></a>

## UFleshAsset::WriteDataflowContent

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/FleshAsset.cpp, строка 579 · function

```
void UFleshAsset::WriteDataflowContent(const TObjectPtr<UDataflowBaseContent> & DataflowContent) const
```

AST · строки 579–599

```
581 Если (const TObjectPtr<UDataflowFleshContent> SkeletalContent = Cast<UDataflowFleshContent>(DataflowContent))
583   Вызывает SkeletalContent->SetDataflowAsset(DataflowInstance.GetDataflowAsset())
584   Вызывает SkeletalContent->SetDataflowTerminal(DataflowInstance.GetDataflowTerminal().ToString())
586   Вызывает SkeletalContent->SetSkeletalMesh(SkeletalMesh, true)
588   Ветка препроцессора — #if WITH_EDITORONLY_DATA
589     Вызывает SkeletalContent->SetAnimationAsset(PreviewAnimationAsset.LoadSynchronous())
590     Записывает в SkeletalContent->SolverTiming значение PreviewSolverTiming
591     Записывает в SkeletalContent->SolverEvolution значение PreviewSolverEvolution
592     Записывает в SkeletalContent->SolverCollisions значение PreviewSolverCollisions
593     Записывает в SkeletalContent->SolverConstraints значение PreviewSolverConstraints
594     Записывает в SkeletalContent->SolverForces значение PreviewSolverForces
595     Записывает в SkeletalContent->SolverDebugging значение PreviewSolverDebugging
596     Записывает в SkeletalContent->SolverMuscleActivation значение PreviewSolverMuscleActivation
```

<a id="sym-221138"></a>

## UFleshAsset::ReadDataflowContent

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/FleshAsset.cpp, строка 601 · function

```
void UFleshAsset::ReadDataflowContent(const TObjectPtr<UDataflowBaseContent> & DataflowContent)
```

AST · строки 601–616

```
603 Если (const TObjectPtr<UDataflowFleshContent> SkeletalContent = Cast<UDataflowFleshContent>(DataflowContent))
605   Ветка препроцессора — #if WITH_EDITORONLY_DATA
606     Записывает в PreviewAnimationAsset значение SkeletalContent->GetAnimationAsset()
607     Записывает в PreviewSolverTiming значение SkeletalContent->SolverTiming
608     Записывает в PreviewSolverEvolution значение SkeletalContent->SolverEvolution
609     Записывает в PreviewSolverCollisions значение SkeletalContent->SolverCollisions
610     Записывает в PreviewSolverConstraints значение SkeletalContent->SolverConstraints
611     Записывает в PreviewSolverForces значение SkeletalContent->SolverForces
612     Записывает в PreviewSolverDebugging значение SkeletalContent->SolverDebugging
613     Записывает в PreviewSolverMuscleActivation значение SkeletalContent->SolverMuscleActivation
```

<a id="sym-221139"></a>

## UFleshAsset::PostLoad

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/FleshAsset.cpp, строка 618 · function

```
void UFleshAsset::PostLoad()
```

AST · строки 618–626

```
620 Вызывает Super::PostLoad()
622 Вызывает DataflowInstance.PostLoad()
625 Вызывает MigrateDeprecatedDataflowData()
```

<a id="sym-221140"></a>

## UFleshAsset::MigrateDeprecatedDataflowData

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/FleshAsset.cpp, строка 628 · function

```
void UFleshAsset::MigrateDeprecatedDataflowData()
```

AST с фрагментами · строки 628–642

```
630 Ветка препроцессора — #if WITH_EDITORONLY_DATA
631   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (DataflowAsset != nullptr)
634   Вызывает DataflowInstance.SetDataflowAsset(DataflowAsset)
635   Вызывает DataflowInstance.SetDataflowTerminal(FName(DataflowTerminal))
637   Записывает в DataflowAsset значение nullptr
638   Вызывает DataflowTerminal.Empty()
640   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-221141"></a>

## UFleshAsset::PostEditChangeProperty

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/FleshAsset.cpp, строка 645 · function

```
void UFleshAsset::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 645–667

```
647 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
649 Объявляет — const FName PropertyName = PropertyChangedEvent.Property->GetFName();
651 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UFleshAsset, SkeletalMesh))
653   Если (SkeletalMesh && (SkeletalMesh->GetSkeleton() != Skeleton))
655     Записывает в Skeleton значение SkeletalMesh->GetSkeleton()
659 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UFleshAsset, Skeleton))
661   Если (SkeletalMesh && (SkeletalMesh->GetSkeleton() != Skeleton))
663     Записывает в SkeletalMesh значение nullptr
666 Вызывает InvalidateDataflowContents()
```

<a id="sym-221142"></a>

## UFleshAsset::PostEditUndo

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/FleshAsset.cpp, строка 669 · function

```
void UFleshAsset::PostEditUndo()
```

AST · строки 669–673

```
671 Вызывает PropagateTransformUpdateToComponents()
672 Вызывает Super::PostEditUndo()
```

<a id="sym-221143"></a>

## UFleshAsset::PropagateTransformUpdateToComponents

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/FleshAsset.cpp, строка 675 · function

```
void UFleshAsset::PropagateTransformUpdateToComponents() const
```

AST · строки 675–686

```
677 Цикл — for (TObjectIterator<UFleshComponent> It(RF_ClassDefaultObject, false, EInternalObjectFlags::Garbage); It; ++It)
679   Если (It->GetRestCollection() == this)
683     Вызывает It->SetRestCollection(this)
```

<a id="sym-221144"></a>

## UDataflowFleshContent::UDataflowFleshContent

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/FleshAsset.cpp, строка 689 · function

```
UDataflowFleshContent::UDataflowFleshContent()
```

AST · строки 689–693

```
689 Инициализирует — : Super()
691 Записывает в bHideSkeletalMesh значение false
692 Записывает в bHideAnimationAsset значение false
```

<a id="sym-221145"></a>

## UDataflowFleshContent::AddReferencedObjects

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/FleshAsset.cpp, строка 695 · function

```
void UDataflowFleshContent::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

AST · строки 695–700

```
697 Вызывает Super::AddReferencedObjects(InThis, Collector)
698 Объявляет — UDataflowFleshContent* This = CastChecked<UDataflowFleshContent>(InThis);
699 Вызывает Super::AddReferencedObjects(InThis, Collector)
```

<a id="sym-221146"></a>

## UDataflowFleshContent::SetActorProperties

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/FleshAsset.cpp, строка 702 · function

```
void UDataflowFleshContent::SetActorProperties(TObjectPtr<AActor> & PreviewActor) const
```

AST · строки 702–712

```
704 Вызывает Super::SetActorProperties(PreviewActor)
705 Вызывает OverrideStructProperty(PreviewActor, SolverTiming, TEXT("SolverTiming"))
706 Вызывает OverrideStructProperty(PreviewActor, SolverEvolution, TEXT("SolverEvolution"))
707 Вызывает OverrideStructProperty(PreviewActor, SolverCollisions, TEXT("SolverCollisions"))
708 Вызывает OverrideStructProperty(PreviewActor, SolverConstraints, TEXT("SolverConstraints"))
709 Вызывает OverrideStructProperty(PreviewActor, SolverForces, TEXT("SolverForces"))
710 Вызывает OverrideStructProperty(PreviewActor, SolverDebugging, TEXT("SolverDebugging"))
711 Вызывает OverrideStructProperty(PreviewActor, SolverMuscleActivation, TEXT("SolverMuscleActivation"))
```

<a id="sym-221147"></a>

## UDataflowFleshContent::PostEditChangeProperty

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/FleshAsset.cpp, строка 716 · function

```
void UDataflowFleshContent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 716–720

```
718 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
719 Вызывает SetSimulationDirty(true)
```

<a id="sym-221148"></a>

## ChaosFlesh::GetMeshId

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/FleshCollectionEngineUtility.cpp, строка 17 · function

```
FString ChaosFlesh::GetMeshId(const USkeletalMesh * SkeletalMesh,const bool bUseImportModel)
```

AST · строки 17–26

```
19 Объявляет — FPrimaryAssetId Id = SkeletalMesh->GetPrimaryAssetId();
20 Объявляет — FString MeshId = Id.IsValid() ? Id.ToString() : SkeletalMesh->GetName();
21 Если (bUseImportModel)
23   Вызывает MeshId.Append(TEXT("_ImportModel"))
25 Возвращает MeshId
```

<a id="sym-221149"></a>

## ChaosFlesh::GetMeshId

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/FleshCollectionEngineUtility.cpp, строка 28 · function

```
FString ChaosFlesh::GetMeshId(const UStaticMesh * StaticMesh)
```

AST · строки 28–33

```
30 Объявляет — FPrimaryAssetId Id = StaticMesh->GetPrimaryAssetId();
31 Объявляет — FString MeshId = Id.IsValid() ? Id.ToString() : StaticMesh->GetName();
32 Возвращает MeshId
```

<a id="sym-221150"></a>

## ChaosFlesh::BoundSurfacePositions

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/FleshCollectionEngineUtility.cpp, строка 35 · function

```
void ChaosFlesh::BoundSurfacePositions(const FString & MeshId,const FFleshCollection * FleshCollection,const TManagedArray<FVector3f> * RestVertices,const TManagedArray<FVector3f> * SimulatedVertices,TArray<FVector3f> & OutPositions)
```

AST · строки 35–88

```
42 Объявляет — GeometryCollection::Facades::FTetrahedralBindings TetBindings(*FleshCollection);
43 Объявляет — FName MeshIdName(MeshId);
45 Объявляет — const int32 LODIndex = 0;
46 Объявляет — const int32 TetIndex = TetBindings.GetTetMeshIndex(MeshIdName, LODIndex);
47 Если (TetIndex == INDEX_NONE)
49   Вызывает UE_LOGF(LogChaosFlesh, Error, "CreateGeometryCache - No tet mesh index associated with mesh '%ls' LOD: %d", *MeshId, LODIndex)
52   Завершает вызов без значения
54 Если (!TetBindings.ReadBindingsGroup(TetIndex, MeshIdName, LODIndex))
56   Вызывает UE_LOGF(LogChaosFlesh, Error, "CreateGeometryCache - Failed to read bindings group associated with mesh '%ls' LOD: %d", *MeshId, LODIndex)
59   Завершает вызов без значения
62 Объявляет — TUniquePtr<GeometryCollection::Facades::FTetrahedralBindings::Evaluator> BindingsEvalPtr = TetBindings.InitEvaluator(RestVertices);
63 Объявляет — const GeometryCollection::Facades::FTetrahedralBindings::Evaluator& BindingsEval = *BindingsEvalPtr.Get();
64 Если (!BindingsEval.IsValid())
66   Вызывает UE_LOGF(LogChaosFlesh, Error, "CreateGeometryCache - Min parent index = %d at tet index %d", BindingsEval.MinIndex(), BindingsEval.MinIndexPosition())
69   Вызывает UE_LOGF(LogChaosFlesh, Error, "CreateGeometryCache - Invalid flesh bindings for mesh [%ls]", *MeshId)
72   Завершает вызов без значения
75 Объявляет — TArray<Chaos::FVec3f> CurrVertices;
76 Вызывает CurrVertices.SetNum(SimulatedVertices->Num())
77 Цикл — for (int32 Index = 0; Index < CurrVertices.Num(); ++Index)
79   Записывает в CurrVertices[Index] значение Chaos::FVec3f((*SimulatedVertices)[Index])
82 Объявляет — const int32 NumVertices = BindingsEval.NumVertices();
83 Вызывает OutPositions.SetNum(NumVertices)
84 Цикл — for (int32 Index = 0; Index < NumVertices; ++Index)
86   Записывает в OutPositions[Index] значение BindingsEval.GetEmbeddedPosition(Index, CurrVertices)
```

<a id="sym-221151"></a>

## ChaosFlesh::BoundSurfacePositions

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/FleshCollectionEngineUtility.cpp, строка 89 · function

```
void ChaosFlesh::BoundSurfacePositions(const USkeletalMesh * SkeletalMesh,const FFleshCollection * FleshCollection,const TManagedArray<FVector3f> * RestVertices,const TManagedArray<FVector3f> * SimulatedVertices,TArray<FVector3f> & OutPositions)
```

AST · строки 89–98

```
96 Объявляет — FString MeshId = GetMeshId(SkeletalMesh, false);
97 Вызывает BoundSurfacePositions(MeshId, FleshCollection, RestVertices, SimulatedVertices, OutPositions)
```

<a id="sym-221152"></a>

## ChaosFlesh::BoundSurfacePositions

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/FleshCollectionEngineUtility.cpp, строка 100 · function

```
void ChaosFlesh::BoundSurfacePositions(const UStaticMesh * StaticMesh,const FFleshCollection * FleshCollection,const TManagedArray<FVector3f> * RestVertices,const TManagedArray<FVector3f> * SimulatedVertices,TArray<FVector3f> & OutPositions)
```

AST · строки 100–109

```
107 Объявляет — FString MeshId = GetMeshId(StaticMesh);
108 Вызывает BoundSurfacePositions(MeshId, FleshCollection, RestVertices, SimulatedVertices, OutPositions)
```

<a id="sym-221153"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/FleshComponent.cpp, строка 8 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogFleshComponentInternal,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-221154"></a>

## UFleshComponent::UFleshComponent

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/FleshComponent.cpp, строка 10 · function

```
UFleshComponent::UFleshComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–13

```
11 Инициализирует — : Super(ObjectInitializer)
12 Пустое тело функции.
```

<a id="sym-221155"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/FleshDynamicAsset.cpp, строка 11 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogFleshDynamicAssetInternal,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-221156"></a>

## UFleshDynamicAsset::UFleshDynamicAsset

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/FleshDynamicAsset.cpp, строка 14 · function

```
UFleshDynamicAsset::UFleshDynamicAsset(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–19

```
15 Инициализирует — : Super(ObjectInitializer) , DynamicCollection(new FManagedArrayCollection())
18 Вызывает Init()
```

<a id="sym-221157"></a>

## UFleshDynamicAsset::Init

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/FleshDynamicAsset.cpp, строка 21 · function

```
void UFleshDynamicAsset::Init()
```

AST · строки 21–26

```
23 Вызывает DynamicCollection->AddAttribute<FVector3f>("Vertex", FGeometryCollection::VerticesGroup)
24 Вызывает DynamicCollection->AddAttribute<int32>("ObjectState", FGeometryCollection::VerticesGroup)
25 Вызывает DynamicCollection->AddAttribute<float>("Activation", FGeometryCollection::VerticesGroup)
```

<a id="sym-221158"></a>

## UFleshDynamicAsset::Reset

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/FleshDynamicAsset.cpp, строка 28 · function

```
void UFleshDynamicAsset::Reset(const FManagedArrayCollection * InCopyFrom)
```

AST · строки 28–38

```
30 Записывает в DynamicCollection значение TSharedPtr<FManagedArrayCollection, ESPMode::ThreadSafe>( new FManagedArrayCollection())
31 Вызывает Init()
33 Если (InCopyFrom)
35   Вызывает GetObjectState().Fill((int32)Chaos::EObjectStateType::Dynamic)
36   Вызывает DynamicCollection->CopyMatchingAttributesFrom(*InCopyFrom)
```

<a id="sym-221159"></a>

## UFleshDynamicAsset::ResetAttributesFrom

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/FleshDynamicAsset.cpp, строка 40 · function

```
void UFleshDynamicAsset::ResetAttributesFrom(const FManagedArrayCollection * InCopyFrom)
```

AST · строки 40–46

```
42 Если (InCopyFrom)
44   Вызывает DynamicCollection->CopyMatchingAttributesFrom(*InCopyFrom)
```

<a id="sym-221160"></a>

## UFleshDynamicAsset::GetPositions

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/FleshDynamicAsset.cpp, строка 49 · function

```
TManagedArray<FVector3f> & UFleshDynamicAsset::GetPositions()
```

Границы Ctags · строки 49–52

```
51 Возвращает DynamicCollection->ModifyAttribute<FVector3f>("Vertex", FGeometryCollection::VerticesGroup)
```

<a id="sym-221161"></a>

## UFleshDynamicAsset::FindPositions

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/FleshDynamicAsset.cpp, строка 54 · function

```
const TManagedArray<FVector3f> * UFleshDynamicAsset::FindPositions() const
```

AST · строки 54–57

```
56 Возвращает DynamicCollection->FindAttributeTyped<FVector3f>("Vertex", FGeometryCollection::VerticesGroup)
```

<a id="sym-221162"></a>

## UFleshDynamicAsset::GetObjectState

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/FleshDynamicAsset.cpp, строка 59 · function

```
TManagedArray<int32> & UFleshDynamicAsset::GetObjectState()
```

Границы Ctags · строки 59–62

```
61 Возвращает DynamicCollection->ModifyAttribute<int32>("ObjectState", FGeometryCollection::VerticesGroup)
```

<a id="sym-221163"></a>

## UFleshDynamicAsset::GetActivations

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/FleshDynamicAsset.cpp, строка 64 · function

```
TManagedArray<float> & UFleshDynamicAsset::GetActivations()
```

Границы Ctags · строки 64–67

```
66 Возвращает DynamicCollection->ModifyAttribute<float>("Activation", FGeometryCollection::VerticesGroup)
```

<a id="sym-221164"></a>

## UFleshDynamicAsset::FindActivations

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/FleshDynamicAsset.cpp, строка 69 · function

```
const TManagedArray<float> * UFleshDynamicAsset::FindActivations() const
```

AST · строки 69–72

```
71 Возвращает DynamicCollection->FindAttributeTyped<float>("Activation", FGeometryCollection::VerticesGroup)
```

<a id="sym-221165"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/SimulationAsset.cpp, строка 11 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogSimulationAssetInternal,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-221166"></a>

## USimulationAsset::USimulationAsset

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/SimulationAsset.cpp, строка 14 · function

```
USimulationAsset::USimulationAsset(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–19

```
15 Инициализирует — : Super(ObjectInitializer) , SimulationCollection(new FManagedArrayCollection())
18 Вызывает Init()
```

<a id="sym-221167"></a>

## USimulationAsset::Init

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/SimulationAsset.cpp, строка 21 · function

```
void USimulationAsset::Init()
```

AST · строки 21–24

```
23 Вызывает SimulationCollection->AddAttribute<int32>("ObjectState", FGeometryCollection::VerticesGroup)
```

<a id="sym-221168"></a>

## USimulationAsset::Reset

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/SimulationAsset.cpp, строка 26 · function

```
void USimulationAsset::Reset(const FManagedArrayCollection * InCopyFrom)
```

AST · строки 26–36

```
28 Записывает в SimulationCollection значение TSharedPtr<FManagedArrayCollection, ESPMode::ThreadSafe>( new FManagedArrayCollection())
29 Вызывает Init()
31 Если (InCopyFrom)
33   Вызывает GetObjectState().Fill((int32)Chaos::EObjectStateType::Dynamic)
34   Вызывает SimulationCollection->CopyMatchingAttributesFrom(*InCopyFrom)
```

<a id="sym-221169"></a>

## USimulationAsset::ResetAttributesFrom

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/SimulationAsset.cpp, строка 38 · function

```
void USimulationAsset::ResetAttributesFrom(const FManagedArrayCollection * InCopyFrom)
```

AST · строки 38–44

```
40 Если (InCopyFrom)
42   Вызывает SimulationCollection->CopyMatchingAttributesFrom(*InCopyFrom)
```

<a id="sym-221170"></a>

## USimulationAsset::GetObjectState

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/ChaosFlesh/SimulationAsset.cpp, строка 46 · function

```
TManagedArray<int32> & USimulationAsset::GetObjectState()
```

Границы Ctags · строки 46–49

```
48 Возвращает SimulationCollection->ModifyAttribute<int32>("ObjectState", FGeometryCollection::VerticesGroup)
```

<a id="sym-221171"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/DataInterfaces/DIFleshDeformer.cpp, строка 22 · prototype

```
DEFINE_LOG_CATEGORY(LogFleshDeformer)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-221172"></a>

## UDIFleshDeformer::~UDIFleshDeformer

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/DataInterfaces/DIFleshDeformer.cpp, строка 28 · function

```
UDIFleshDeformer::~UDIFleshDeformer()
```

AST · строки 28–34

```
30 Если (UDeformableTetrahedralComponent* Component = ProducerComponent.Get())
32   Вызывает Component->GetGPUBufferManager().UnRegisterGPUBufferConsumer(this)
```

<a id="sym-221173"></a>

## UDIFleshDeformer::GetDisplayName

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/DataInterfaces/DIFleshDeformer.cpp, строка 37 · function

```
FString UDIFleshDeformer::GetDisplayName() const
```

Возвращает результат TEXT с аргументами "Flesh Deformer". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает TEXT("Flesh Deformer")
```

<a id="sym-221174"></a>

## UDIFleshDeformer::GetPinDefinitions

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/DataInterfaces/DIFleshDeformer.cpp, строка 43 · function

```
TArray<FOptimusCDIPinDefinition> UDIFleshDeformer::GetPinDefinitions() const
```

AST · строки 43–52

```
45 Объявляет — TArray<FOptimusCDIPinDefinition> Defs;
46 Вызывает Defs.Add({ "Mask", "ReadMask", Optimus::DomainName::Vertex, "ReadNumVertices" })
47 Вызывает Defs.Add({ "Parents", "ReadParents", Optimus::DomainName::Vertex, "ReadNumVertices" })
48 Вызывает Defs.Add({ "Weights", "ReadWeights", Optimus::DomainName::Vertex, "ReadNumVertices" })
49 Вызывает Defs.Add({ "Offset", "ReadOffset", Optimus::DomainName::Vertex, "ReadNumVertices" })
50 Вызывает Defs.Add({ "EmbeddedPos", "GetEmbeddedPos", Optimus::DomainName::Vertex, "ReadNumVertices" })
51 Возвращает Defs
```

<a id="sym-221175"></a>

## UDIFleshDeformer::GetRequiredComponentClass

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/DataInterfaces/DIFleshDeformer.cpp, строка 55 · function

```
TSubclassOf<UActorComponent> UDIFleshDeformer::GetRequiredComponentClass() const
```

Возвращает результат USkinnedMeshComponent::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–58

```
57 Возвращает USkinnedMeshComponent::StaticClass()
```

<a id="sym-221176"></a>

## UDIFleshDeformer::GetSupportedInputs

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/DataInterfaces/DIFleshDeformer.cpp, строка 61 · function

```
void UDIFleshDeformer::GetSupportedInputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

AST · строки 61–92

```
63 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadNumVertices")) .AddReturnType(EShaderFundamentalType::Uint)
67 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadMask")) .AddReturnType(EShaderFundamentalType::Float) .AddParam(EShaderFundamentalType::Uint)
72 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadParents")) .AddReturnType(EShaderFundamentalType::Int, 4) // int4 .AddParam(EShaderFundamentalType::Uint)
77 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadWeights")) .AddReturnType(EShaderFundamentalType::Float, 4) // float4 .AddParam(EShaderFundamentalType::Uint)
82 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("ReadOffset")) .AddReturnType(EShaderFundamentalType::Float, 3) // float4 .AddParam(EShaderFundamentalType::Uint)
87 Вызывает OutFunctions.AddDefaulted_GetRef() .SetName(TEXT("GetEmbeddedPos")) .AddReturnType(EShaderFundamentalType::Float, 3) // float3 .AddParam(EShaderFundamentalType::Uint)
```

<a id="sym-221177"></a>

## SHADER_PARAMETER

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/DataInterfaces/DIFleshDeformer.cpp, строка 95 · function

```
FFleshDeformerDataInterfaceParameters, SHADER_PARAMETER(uint32,NumVertices)
```

Границы Ctags · строки 95–126

```
125 Вызывает InOutBuilder.AddNestedStruct<FFleshDeformerDataInterfaceParameters>(UID)
```

<a id="sym-221178"></a>

## UDIFleshDeformer::GetPermutations

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/DataInterfaces/DIFleshDeformer.cpp, строка 129 · function

```
void UDIFleshDeformer::GetPermutations(FComputeKernelPermutationVector & OutPermutationVector) const
```

AST · строки 129–132

```
131 Вызывает OutPermutationVector.AddPermutation(TEXT("ENABLE_DEFORMER_FLESH"), 2)
```

<a id="sym-221179"></a>

## UDIFleshDeformer::GetShaderHash

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/DataInterfaces/DIFleshDeformer.cpp, строка 135 · function

```
void UDIFleshDeformer::GetShaderHash(FString & InOutKey) const
```

AST · строки 135–141

```
138 Вызывает GetShaderFileHash( TEXT("/Plugin/ChaosFlesh/Private/DIFleshDeformer.ush"), EShaderPlatform::SP_PCD3D_SM5).AppendString(InOutKey)
```

<a id="sym-221180"></a>

## UDIFleshDeformer::GetHLSL

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/DataInterfaces/DIFleshDeformer.cpp, строка 144 · function

```
void UDIFleshDeformer::GetHLSL(FString & OutHLSL,FString const & InDataInterfaceName) const
```

AST · строки 144–156

```
146 Объявляет — TMap<FString, FStringFormatArg> TemplateArgs = { { TEXT("DataInterfaceName"), InDataInterfaceName }, };
151 Объявляет — FString TemplateFile;
152 Вызывает LoadShaderSourceFile( TEXT("/Plugin/ChaosFlesh/Private/DIFleshDeformer.ush"), EShaderPlatform::SP_PCD3D_SM5, &TemplateFile, nullptr)
155 Обновляет OutHLSL операцией += с FString::Format(*TemplateFile, TemplateArgs)
```

<a id="sym-221181"></a>

## UDIFleshDeformer::CreateDataProvider

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/DataInterfaces/DIFleshDeformer.cpp, строка 159 · function

```
UComputeDataProvider * UDIFleshDeformer::CreateDataProvider(TObjectPtr<UObject> InBinding,uint64 InInputMask,uint64 InOutputMask) const
```

AST · строки 159–247

```
161 Объявляет — UDIFleshDeformerDataProvider* Provider = NewObject<UDIFleshDeformerDataProvider>();
163 Если ((Provider->SkinnedMesh = Cast<USkinnedMeshComponent>(InBinding)))
165   Объявляет — AActor* Actor = Provider->SkinnedMesh->GetOwner();
166   Объявляет — const TSet<UActorComponent*>& Components = Actor->GetComponents();
169   Объявляет — int32 NumFleshComponents = 0;
170   Цикл — for (TSet<UActorComponent*>::TConstIterator It = Components.CreateConstIterator(); It; ++It)
172     Обновляет NumFleshComponents операцией += с const_cast<UDeformableTetrahedralComponent*>(Cast<UDeformableTetrahedralComponent>(*It)) != nullptr
176   Цикл — for (TSet<UActorComponent*>::TConstIterator It = Components.CreateConstIterator(); It; ++It)
178     Если (const UActorComponent* Component = *It)
180       Если (UDeformableTetrahedralComponent* FleshComponent = const_cast<UDeformableTetrahedralComponent*>(Cast<UDeformableTetrahedralComponent>(Component)))
182         Если (const UFleshAsset* FleshAsset = FleshComponent->GetRestCollection())
184           Если (FleshAsset->TargetDeformationSkeleton == Cast<USkeletalMesh>(Provider->SkinnedMesh->GetSkinnedAsset()))
186             Записывает в Provider->FleshMesh значение FleshComponent
187             Записывает в ProducerComponent значение FleshComponent
188             Выходит из ближайшего цикла или switch — break;
190           Иначе
190             Если (!FleshAsset->TargetDeformationSkeleton && NumFleshComponents == 1)
195               Вызывает UE_LOGF(LogFleshDeformer, Display, "FleshAsset '%ls.%ls.RestCollection' has no value for 'TargetDeformationSkeleton', " "using it for skeletal mesh '%ls' anyway as it's the only UFleshComponent available.", *Actor->GetName(), *FleshAsset->GetName(), *Provider->SkinnedMesh->GetName())
201               Записывает в Provider->FleshMesh значение FleshComponent
202               Записывает в ProducerComponent значение FleshComponent
203               Выходит из ближайшего цикла или switch — break;
205             Иначе
205               Если (!FleshAsset->TargetDeformationSkeleton)
207                 Вызывает UE_LOGF(LogFleshDeformer, Warning, "FleshAsset '%ls.%ls.RestCollection' has no value for 'TargetDeformationSkeleton'; " "not using it for skeletal mesh '%ls' as there are %d UFleshComponent candidates.", *Actor->GetName(), *FleshAsset->GetName(), *Provider->SkinnedMesh->GetName(), NumFleshComponents)
220   Если (!Provider->FleshMesh)
222     Если (NumFleshComponents)
224       Вызывает UE_LOGF(LogFleshDeformer, Error, "Found %d UFleshComponents under actor '%ls', none of which were associated with skeletal mesh '%ls'. " "Disambiguate the association by setting 'FleshAsset.RestCollection.TargetDeformationSkeleton' to the " "skeletal mesh it should deform.", NumFleshComponents, *Actor->GetName(), *Provider->SkinnedMesh->GetName())
232     Иначе
234       Вызывает UE_LOGF(LogFleshDeformer, Error, "No UFleshComponent found under actor '%ls' for skeletal mesh '%ls'.", *Actor->GetName(), *Provider->SkinnedMesh->GetName())
245 Записывает в Provider->FleshDeformerParameters значение FleshDeformerParameters
246 Возвращает Provider
```

<a id="sym-221182"></a>

## UDIFleshDeformerDataProvider::GetRenderProxy

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/DataInterfaces/DIFleshDeformer.cpp, строка 254 · function

```
FComputeDataProviderRenderProxy * UDIFleshDeformerDataProvider::GetRenderProxy()
```

AST · строки 254–257

```
256 Возвращает new FDIFleshDeformerProviderProxy(SkinnedMesh, FleshMesh, FleshDeformerParameters)
```

<a id="sym-221183"></a>

## FDIFleshDeformerProviderProxy::FDIFleshDeformerProviderProxy

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/DataInterfaces/DIFleshDeformer.cpp, строка 263 · function

```
FDIFleshDeformerProviderProxy::FDIFleshDeformerProviderProxy(USkinnedMeshComponent * SkinnedMeshComponentIn,UDeformableTetrahedralComponent * FleshComponentIn,FFleshDeformerParameters const & FleshDeformerParametersIn)
```

AST · строки 263–285

```
267 Инициализирует — : SkinnedMeshComponent(SkinnedMeshComponentIn) , FleshComponent(FleshComponentIn) , FleshDeformerParameters(FleshDeformerParametersIn)
271 Если (SkinnedMeshComponentIn && SkinnedMeshComponentIn->IsRegistered())
273   Записывает в SceneInterface значение SkinnedMeshComponentIn->GetScene()
274   Записывает в ComponentId значение SkinnedMeshComponentIn->GetPrimitiveSceneId()
277 Если (SkinnedMeshComponent)
279   Если (USkinnedAsset* SkinnedAsset = SkinnedMeshComponent->GetSkinnedAsset())
281     Объявляет — FPrimaryAssetId Id = SkinnedAsset->GetPrimaryAssetId();
282     Записывает в MeshId значение Id.IsValid() ? Id.ToString() : SkinnedAsset->GetName()
```

<a id="sym-221184"></a>

## FDIFleshDeformerProviderProxy::IsValid

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/DataInterfaces/DIFleshDeformer.cpp, строка 288 · function

```
bool FDIFleshDeformerProviderProxy::IsValid(FValidationData const & InValidationData) const
```

AST · строки 288–322

```
290 Если (InValidationData.ParameterStructSize != sizeof(FParameters))
292   Возвращает false
295 Объявляет — FSkeletalMeshObject* SkeletalMeshObject = FSkeletalMeshDeformerHelpers::GetSkeletalMeshObject(SceneInterface, ComponentId);
296 Если (SkinnedMeshComponent == nullptr || !SkeletalMeshObject || FleshComponent == nullptr)
298   Возвращает false
301 Объявляет — const UFleshAsset* RestCollectionAsset = FleshComponent->GetRestCollection();
302 Если (!RestCollectionAsset)
304   Возвращает false
307 Объявляет — TSharedPtr<const FFleshCollection> FleshCollection = RestCollectionAsset->GetFleshCollection();
308 Если (!FleshCollection)
310   Возвращает false
315 Объявляет — FName MeshName(*MeshId, MeshId.Len());
316 Если (!FleshComponent->GetGPUBufferManager().InitGPUBindingsBuffer(SkinnedMeshComponent, MeshName, SkeletalMeshObject->GetLOD()))
318   Возвращает false
321 Возвращает true
```

<a id="sym-221185"></a>

## FFleshDeformerDataInterfacePermutationIds::FFleshDeformerDataInterfacePermutationIds

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/DataInterfaces/DIFleshDeformer.cpp, строка 329 · function

```
FFleshDeformerDataInterfacePermutationIds::FFleshDeformerDataInterfacePermutationIds(FComputeKernelPermutationVector const & PermutationVector)
```

AST · строки 329–336

```
332 Объявляет — static FString Name(TEXT("ENABLE_DEFORMER_FLESH"));
333 Объявляет — static uint32 Hash = GetTypeHash(Name);
334 Записывает в EnableDeformerFlesh значение PermutationVector.GetPermutationBits(Name, Hash, 1)
```

<a id="sym-221186"></a>

## FDIFleshDeformerProviderProxy::GatherPermutations

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/DataInterfaces/DIFleshDeformer.cpp, строка 340 · function

```
void FDIFleshDeformerProviderProxy::GatherPermutations(FPermutationData & InOutPermutationData) const
```

AST · строки 340–347

```
342 Объявляет — FFleshDeformerDataInterfacePermutationIds PermutationIds(InOutPermutationData.PermutationVector);
343 Цикл — for (int32 InvocationIndex = 0; InvocationIndex < InOutPermutationData.NumInvocations; ++InvocationIndex)
345   Обновляет InOutPermutationData.PermutationIds[InvocationIndex] операцией |= с PermutationIds.EnableDeformerFlesh
```

<a id="sym-221187"></a>

## FDIFleshDeformerProviderProxy::AllocateResources

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/DataInterfaces/DIFleshDeformer.cpp, строка 350 · function

```
void FDIFleshDeformerProviderProxy::AllocateResources(FRDGBuilder & GraphBuilder,FAllocationData const & InAllocationData)
```

AST · строки 350–351

```
351 Пустое тело функции.
```

<a id="sym-221188"></a>

## FDIFleshDeformerProviderProxy::GatherDispatchData

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/DataInterfaces/DIFleshDeformer.cpp, строка 354 · function

```
void FDIFleshDeformerProviderProxy::GatherDispatchData(FDispatchData const & InDispatchData)
```

AST · строки 354–433

```
356 Объявляет — FSkeletalMeshObject* SkeletalMeshObject = FSkeletalMeshDeformerHelpers::GetSkeletalMeshObject(SceneInterface, ComponentId);
357 Объявляет — FSkeletalMeshRenderData const& SkeletalMeshRenderData = SkeletalMeshObject->GetSkeletalMeshRenderData();
358 Объявляет — FSkeletalMeshLODRenderData const* LodRenderData = &SkeletalMeshRenderData.LODRenderData[SkeletalMeshObject->GetLOD()];
359 Объявляет — const TStridedView<FParameters> ParameterArray = MakeStridedParameterView<FParameters>(InDispatchData);
361 Объявляет — FName MeshName(*MeshId, MeshId.Len());
362 Объявляет — Chaos::Softs::FChaosFleshDeformableGPUManager& GPUManager = FleshComponent->GetGPUBufferManager();
363 Объявляет — Chaos::Softs::FChaosFleshDeformableGPUManager::FBindingsBuffer* Bindings = GPUManager.GetBindingsBuffer(SkinnedMeshComponent, MeshName, SkeletalMeshObject->GetLOD());
364 Если (!Bindings)
366   Завершает вызов без значения
369 Цикл — for (int32 InvocationIndex = 0; InvocationIndex < ParameterArray.Num(); ++InvocationIndex)
371   Объявляет — FParameters& Parameters = ParameterArray[InvocationIndex];
373   Записывает в Parameters.NumVertices значение LodRenderData->GetNumVertices()
382   Записывает в Parameters.NumTetVertexBuffer значение Bindings->GetVerticesBuffer().GetNumValues()
383   Записывает в Parameters.TetVertexBuffer значение Bindings->GetVerticesBuffer().ShaderResourceViewRHI
392   Записывает в Parameters.NumTetRestVertexBuffer значение Bindings->GetRestVerticesBuffer().GetNumValues()
393   Записывает в Parameters.TetRestVertexBuffer значение Bindings->GetRestVerticesBuffer().ShaderResourceViewRHI
400   Записывает в Parameters.NumVertsToParentsBuffer значение Bindings->GetVertsToParentsBuffer().GetNumValues()
401   Записывает в Parameters.VertsToParentsBufferOffset значение Bindings->GetVertsToParentsBuffer().GetOffset()
402   Записывает в Parameters.VertsToParentsBufferStride значение Bindings->GetVertsToParentsBuffer().GetDataStride()
403   Записывает в Parameters.VertsToParentsBuffer значение Bindings->GetVertsToParentsBuffer().ShaderResourceViewRHI
410   Записывает в Parameters.NumParentsBuffer значение Bindings->GetParentsBuffer().GetNumValues()
411   Записывает в Parameters.ParentsBufferOffset значение Bindings->GetParentsBuffer().GetOffset()
412   Записывает в Parameters.ParentsBufferStride значение Bindings->GetParentsBuffer().GetDataStride()
413   Записывает в Parameters.ParentsBuffer значение Bindings->GetParentsBuffer().ShaderResourceViewRHI
418   Записывает в Parameters.NumWeightsBuffer значение Bindings->GetWeightsBuffer().GetNumValues()
419   Записывает в Parameters.WeightsBuffer значение Bindings->GetWeightsBuffer().ShaderResourceViewRHI
424   Записывает в Parameters.NumOffsetBuffer значение Bindings->GetOffsetsBuffer().GetNumValues()
425   Записывает в Parameters.OffsetBuffer значение Bindings->GetOffsetsBuffer().ShaderResourceViewRHI
430   Записывает в Parameters.NumMaskBuffer значение Bindings->GetMaskBuffer().GetNumValues()
431   Записывает в Parameters.MaskBuffer значение Bindings->GetMaskBuffer().ShaderResourceViewRHI
```

<a id="sym-221189"></a>

## ChaosFlesh::Read

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/GEO/GEO.cpp, строка 31 · function

```
bool ChaosFlesh::Read(std::istream & inref,std::string & buffer,const char delim='"',const bool bracketed=true)
```

AST · строки 31–52

```
33 Вызывает buffer.clear()
34 Объявляет — bool open=!bracketed;
35 Цикл с условием — while(inref.good())
37   Объявляет — char ch;
38   Вызывает inref.get(ch)
39   Если (ch == delim)
41     Если (!open)
42       Записывает в open значение true
43     Иначе
44       Возвращает true
46   Иначе
48     Вызывает buffer.append(1, ch)
51 Возвращает false
```

<a id="sym-221190"></a>

## ChaosFlesh::ReadMatching

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/GEO/GEO.cpp, строка 56 · function

```
bool ChaosFlesh::ReadMatching(std::istream & inref,std::string & buffer,const char openDelim='[',const char closeDelim=']',bool stripBrackets=false)
```

AST · строки 56–116

```
63 Вызывает buffer.clear()
64 Объявляет — int open = 0;
65 Операция — inref >> std::ws
66 Объявляет — bool inQuote = false;
67 Объявляет — const bool sameChar = openDelim == closeDelim;
68 Цикл с условием — while(inref.good())
70   Если (!inQuote)
71     Операция — inref >> std::ws
73   Объявляет — char ch;
74   Вызывает inref.get(ch)
76   Если (sameChar)
78     Если (ch == openDelim)
80       Если (!open)
82         Операция — open++
83         Если (!stripBrackets)
83           Вызывает buffer.append(1, ch)
85       Иначе
87         Операция — open--
88         Если (!stripBrackets)
88           Вызывает buffer.append(1, ch)
91     Иначе
92       Вызывает buffer.append(1, ch)
94   Иначе
96     Если (ch == openDelim)
98       Операция — open++
99       Если (!stripBrackets || (stripBrackets && open > 1))
99         Вызывает buffer.append(1, ch)
101     Иначе
101       Если (ch == closeDelim)
103         Если (!stripBrackets || (stripBrackets && open > 1))
103           Вызывает buffer.append(1, ch)
104         Операция — open--
106       Иначе
107         Вызывает buffer.append(1, ch)
110   Если (ch == '"')
111     Записывает в inQuote значение !inQuote
112   Если (!open)
113     Возвращает true
115 Возвращает false
```

<a id="sym-221191"></a>

## ChaosFlesh::ReadNumeric

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/GEO/GEO.cpp, строка 121 · function

```
bool ChaosFlesh::ReadNumeric(std::istream & inref,std::string & buffer)
```

AST · строки 121–155

```
123 Вызывает buffer.clear()
124 Операция — inref >> std::ws
125 Цикл с условием — while(inref.good())
127   Операция — inref >> std::ws
128   Объявляет — const char nch = inref.peek();
129   Выбор ветви — switch(nch)
131     Ветка '0'
132     Ветка '1'
133     Ветка '2'
134     Ветка '3'
135     Ветка '4'
136     Ветка '5'
137     Ветка '6'
138     Ветка '7'
139     Ветка '8'
140     Ветка '9'
142     Ветка 'e'
143     Ветка 'E'
145     Ветка '.'
146     Ветка '-'
147       Вызывает buffer.append(1, nch)
148       Вызывает inref.ignore()
149       Выходит из ближайшего цикла или switch — break;
150     Ветка default
151       Возвращает !buffer.empty()
154 Возвращает !buffer.empty()
```

<a id="sym-221192"></a>

## ChaosFlesh::ParseString

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/GEO/GEO.cpp, строка 158 · function

```
std::string ChaosFlesh::ParseString(const std::string & str)
```

AST · строки 158–167

```
160 Если (str.empty())
161   Возвращает str
162 Если (str.substr(0, 2) == "\\\"" && str.substr(str.size() - 2, 2) == "\\\"")
163   Возвращает str.substr(2, str.size() - 4)
164 Иначе
164   Если (str.front() == '"' && str.back() == '"')
165     Возвращает str.substr(1, str.size() - 2)
166 Возвращает str
```

<a id="sym-221193"></a>

## ChaosFlesh::ParseGeoKVPairs

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/GEO/GEO.cpp, строка 170 · function

```
bool ChaosFlesh::ParseGeoKVPairs(std::istream & inref,TMap<FString,std::string> & kvp,const char * filename=nullptr,std::ostream * errorStream=nullptr,TArray<std::string> * allValues=nullptr)
```

AST · строки 170–295

```
177 Объявляет — std::string key;
178 Вызывает key.reserve(128)
179 Объявляет — std::string buffer;
180 Вызывает buffer.reserve(2048)
182 Объявляет — bool globalOpenBracket = false;
183 Цикл с условием — while(inref.good())
185   Операция — inref >> std::ws
191   Если (key.empty())
193     Объявляет — const char nch = inref.peek();
194     Выбор ветви — switch(nch)
196       Ветка '['
197       Ветка '{'
199         Если (globalOpenBracket)
200           Переходит к метке — goto error;
201         Записывает в globalOpenBracket значение true
202         Вызывает inref.ignore()
203         Переходит к следующей итерации — continue;
204       Ветка ']'
205       Ветка '}'
207         Если (!globalOpenBracket)
208           Переходит к метке — goto error;
209         Записывает в globalOpenBracket значение false
210         Вызывает inref.ignore()
211         Выходит из ближайшего цикла или switch — break;
212       Ветка '"'
214         Если (!Read(inref, buffer))
215           Переходит к метке — goto error;
216         Записывает в key значение buffer
217         Выходит из ближайшего цикла или switch — break;
220     Если (key.empty())
222       Если (!globalOpenBracket)
225         Выходит из ближайшего цикла или switch — break;
227       Если (errorStream)
228         Операция — *errorStream << "Failed to determine key at file position: " << inref.tellg() << "." << std::endl
229       Переходит к метке — goto error;
231     Переходит к следующей итерации — continue;
238   Вызывает buffer.clear()
239   Объявляет — const char nch = inref.peek();
240   Выбор ветви — switch(nch)
242     Ветка ','
243     Ветка ':'
244       Вызывает inref.ignore()
245       Переходит к следующей итерации — continue;
246     Ветка '"'
247       Если (!Read(inref, buffer))
248         Переходит к метке — goto error;
249       Выходит из ближайшего цикла или switch — break;
250     Ветка '{'
251       Если (!ReadMatching(inref, buffer, '{', '}'))
252         Переходит к метке — goto error;
253       Выходит из ближайшего цикла или switch — break;
254     Ветка '['
255       Если (!ReadMatching(inref, buffer, '[', ']'))
256         Переходит к метке — goto error;
257       Выходит из ближайшего цикла или switch — break;
258     Ветка 't'
259       Записывает в buffer значение "true"
260       Вызывает inref.ignore(4)
261       Если (!inref.good())
262         Переходит к метке — goto error;
263       Выходит из ближайшего цикла или switch — break;
264     Ветка 'f'
265       Записывает в buffer значение "false"
266       Вызывает inref.ignore(5)
267       Если (!inref.good())
268         Переходит к метке — goto error;
269       Выходит из ближайшего цикла или switch — break;
270     Ветка default
271       Если (!ReadNumeric(inref, buffer))
272         Переходит к метке — goto error;
273       Выходит из ближайшего цикла или switch — break;
276   Если (inref.peek()==',')
277     Вызывает inref.ignore()
279   Вызывает kvp.Add(FString(key.c_str()), buffer)
280   Если (allValues)
282     Вызывает allValues->Add(key)
283     Вызывает allValues->Add(buffer)
285   Вызывает key.clear()
286   Вызывает buffer.clear()
289 Возвращает true
291 Операция — error: if(errorStream && filename) *errorStream << "ParseGeoKVPairs(): parse error in file '" << filename << "' at position: " << inref.tellg() << "." << std::endl;
294 Возвращает false
```

<a id="sym-221194"></a>

## ChaosFlesh::ParseKVPairs

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/GEO/GEO.cpp, строка 298 · function

```
bool ChaosFlesh::ParseKVPairs(const std::string & str,TMap<FString,std::string> & kvp,const char * filename=nullptr,std::ostream * errorStream=nullptr,TArray<std::string> * allValues=nullptr)
```

AST · строки 298–307

```
305 Объявляет — std::stringstream ss(str);
306 Возвращает ParseGeoKVPairs(ss, kvp, filename, errorStream, allValues)
```

<a id="sym-221195"></a>

## ChaosFlesh::FormatStringArray

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/GEO/GEO.cpp, строка 310 · function

```
std::string ChaosFlesh::FormatStringArray(const TArray<std::string> & values,const char openBracket='[',const char closeBracket=']')
```

AST · строки 310–321

```
312 Объявляет — std::string retval;
313 Обновляет retval операцией += с openBracket
314 Цикл — for(size_t i=0; i < values.Num(); i++)
316   Если (i > 0)
316     Обновляет retval операцией += с ","
317   Обновляет retval операцией += с '"' + values[i] + '"'
319 Обновляет retval операцией += с closeBracket
320 Возвращает retval
```

<a id="sym-221196"></a>

## ChaosFlesh::ParseArray

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/GEO/GEO.cpp, строка 366 · function

```
bool ChaosFlesh::ParseArray(const std::string & strIn,TArray<std::string> & values,const char openBracket='[',const char closeBracket=']',const bool stripInternalBrackets=false)
```

AST · строки 366–433

```
368 Вызывает values.Empty()
369 Объявляет — bool open = false;
370 Объявляет — std::string buffer;
372 Объявляет — std::stringstream ss(strIn);
373 Операция — ss >> std::ws
375 Цикл с условием — while(ss.good())
377   Операция — ss >> std::ws
378   Объявляет — char ch = ss.peek();
380   Если (ch == openBracket)
382     Если (!open)
384       Вызывает ss.ignore()
385       Записывает в open значение true
386       Переходит к следующей итерации — continue;
388     Иначе
390       Если (ReadMatching(ss, buffer, openBracket, closeBracket, stripInternalBrackets))
391         Вызывает values.Add(buffer)
392       Иначе
393         Возвращает false
396   Иначе
396     Если (ch == '"')
398       Если (ReadMatching(ss, buffer, '"', '"', stripInternalBrackets))
399         Вызывает values.Add(buffer)
400       Иначе
401         Возвращает false
403     Иначе
403       Если (isdigit(ch))
405         Вызывает buffer.resize(0)
406         Тело цикла — do
407           Вызывает buffer.push_back(ch)
408           Вызывает ss.ignore()
409           Если (!ss.good())
410             Выходит из ближайшего цикла или switch — break;
411           Записывает в ch значение ss.peek()
406         Условие продолжения — (isdigit(ch))
413         Вызывает values.Add(buffer)
415       Иначе
415         Если (ch == ',')
417           Вызывает ss.ignore()
418           Переходит к следующей итерации — continue;
420         Иначе
420           Если (ch == closeBracket)
422             Выходит из ближайшего цикла или switch — break;
424           Иначе
426             Операция — std::cout << "ParseArray() - parse failure at position " << ss.tellg() << ", expected '[],', got '" << ch << "', " << " input string: '" << strIn << "'" << std::endl
429             Возвращает false
432 Возвращает true
```

<a id="sym-221197"></a>

## ChaosFlesh::ParseNum

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/GEO/GEO.cpp, строка 440 · function

```
bool ChaosFlesh::ParseNum(const std::string & strIn,double & value)
```

AST · строки 440–448

```
442 Объявляет — const char* str = strIn.c_str();
443 Объявляет — char* strEnd = nullptr;
444 Записывает в value значение std::strtod(str, &strEnd)
445 Если (value == 0. && strEnd == str)
446   Возвращает false
447 Возвращает true
```

<a id="sym-221198"></a>

## ChaosFlesh::ParseNum

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/GEO/GEO.cpp, строка 450 · function

```
bool ChaosFlesh::ParseNum(const std::string & strIn,float & value)
```

AST · строки 450–458

```
452 Объявляет — const char* str = strIn.c_str();
453 Объявляет — char* strEnd = nullptr;
454 Записывает в value значение std::strtof(str, &strEnd)
455 Если (value == 0. && strEnd == str)
456   Возвращает false
457 Возвращает true
```

<a id="sym-221199"></a>

## ChaosFlesh::ParseNum

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/GEO/GEO.cpp, строка 473 · function

```
std::enable_if<std::is_integral<T>::value,bool>::type ChaosFlesh::ParseNum(const std::string & strIn,T & value)
```

AST · строки 473–480

```
477 Если (std::from_chars(strIn.c_str(), strIn.c_str()+strIn.size(), value).ec != std::errc())
478   Возвращает false
479 Возвращает true
```

<a id="sym-221200"></a>

## ChaosFlesh::ParseNumArray

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/GEO/GEO.cpp, строка 490 · function

```
bool ChaosFlesh::ParseNumArray(const std::string & strIn,TArray<T> & values,const char openBracket='[',const char closeBracket=']',const bool debug=false)
```

AST · строки 490–550

```
493 Вызывает values.Empty()
497 Объявляет — std::string str;
497 Вызывает str.reserve(strIn.size())
498 Объявляет — size_t num = 0;
499 Перебор — for(char ch : strIn)
501   Если (!std::isspace(ch))
502     Вызывает str.push_back(ch)
503   Если (ch == ',')
504     Операция — num++
506 Вызывает values.Reserve(num+1)
508 Объявляет — size_t i = str.find_first_of(openBracket);
509 Если (i == std::string::npos)
510   Записывает в i значение 0
511 Иначе
512   Операция — i++
513 Объявляет — std::string delim(",");
513 Обновляет delim операцией += с closeBracket
513 Обновляет delim операцией += с openBracket
514 Цикл с условием — while(i < str.size())
517   Записывает в i значение str.find_first_not_of(delim, i)
518   Если (i == std::string::npos)
519     Выходит из ближайшего цикла или switch — break;
521   Объявляет — size_t j = i+1<str.size() ? str.find_first_of(delim, i+1) : str.size();
522   Если (j == std::string::npos)
523     Записывает в j значение str.size()
525   Объявляет — const size_t len = j-i;
527   Вызывает values.SetNum(values.Num()+1)
528   Если (!ParseNum(str.substr(i, len), values[values.Num()-1]))
530     Если (debug)
531       Операция — std::cout << "ParseNumArray() - std::from_chars() failed on '" << str.substr(i, len) << "' in context [" << std::max(((int)i)-64,0) << ", " << std::min((int)str.size(),((int)i)+128) << "]: " << std::endl << "'" << str.substr(std::max(((int)i)-64,0), std::min((int)str.size(),((int)i)+128)) << "', i: " << i << " j: " << j << " len: " << len << " - delim: '" << delim << "'." << std::endl
536     Возвращает false
539   Записывает в i значение j+1
541 Если (debug)
543   Операция — std::cout << "ParseNumArray() - strIn: '" << strIn.substr(0, 128) << "'" << std::endl
544   Цикл — for(int j=0; j < std::min((int)values.Num(),10); j++)
545     Операция — std::cout << values[j] << ", "
546   Операция — std::cout << std::endl
549 Возвращает true
```

<a id="sym-221201"></a>

## ChaosFlesh::IsNumArray

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/GEO/GEO.cpp, строка 554 · function

```
bool ChaosFlesh::IsNumArray(const std::string & strIn,size_t & numValues,const char openBracket='[',const char closeBracket=']')
```

AST · строки 554–581

```
556 Записывает в numValues значение 0
557 Объявляет — std::string str;
557 Вызывает str.reserve(128)
558 Перебор — for(char ch : strIn)
560   Если (std::isspace(ch))
561     Переходит к следующей итерации — continue;
564   Если (ch == openBracket || ch == closeBracket || ch == ',')
566     Если (!str.empty())
568       Объявляет — double num;
569       Если (!ParseNum(str, num))
570         Возвращает false
571       Операция — numValues++
573     Вызывает str.clear()
575   Иначе
575     Если (ch == '"')
576       Возвращает false
577     Иначе
578       Вызывает str.push_back(ch)
580 Возвращает numValues != 0
```

<a id="sym-221202"></a>

## ChaosFlesh::ParseVector3Array

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/GEO/GEO.cpp, строка 591 · function

```
bool ChaosFlesh::ParseVector3Array(const std::string & strIn,TArray<T> & values,const char openBracket='[',const char closeBracket=']')
```

AST · строки 591–622

```
593 Вызывает values.clear()
594 Объявляет — std::string substr;
594 Вызывает substr.reserve(1024)
595 Объявляет — TArray<T> tmp;
595 Вызывает tmp.Reserve(3)
597 Объявляет — size_t i = strIn.find(openBracket, 0);
598 Объявляет — size_t iEnd = strIn.find_last_of(closeBracket, 0);
599 Если (i == std::string::npos || iEnd == std::string::npos)
600   Возвращает false
601 Цикл с условием — while(i < iEnd)
603   Записывает в i значение strIn.find_first_of(openBracket, i+1)
604   Если (i == std::string::npos)
605     Выходит из ближайшего цикла или switch — break;
606   Объявляет — size_t j = strIn.find_first_of(closeBracket, i+1);
607   Если (j == std::string::npos)
608     Выходит из ближайшего цикла или switch — break;
610   Записывает в substr значение strIn.substr(i, j+1-i)
611   Если (!ParseNumArray(substr, tmp, openBracket, closeBracket) || tmp.Num()!=3)
612     Возвращает false
614   Объявляет — size_t curr = values.size();
615   Вызывает values.SetNum(curr+tmp.Num())
616   Цикл — for(size_t k=0; k < tmp.Num(); k++)
617     Записывает в values[curr+k] значение tmp[k]
619   Записывает в i значение j
621 Возвращает true
```

<a id="sym-221203"></a>

## ChaosFlesh::IsVector3

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/GEO/GEO.cpp, строка 625 · function

```
bool ChaosFlesh::IsVector3(const std::string & str)
```

AST · строки 625–626

```
626 Объявляет — TArray<float> vec;
626 Если (ParseNumArray(str, vec) && vec.Num()==3)
626   Возвращает true
626 Возвращает false
```

<a id="sym-221204"></a>

## ChaosFlesh::ParsePrimitives

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/GEO/GEO.cpp, строка 629 · function

```
bool ChaosFlesh::ParsePrimitives(const std::string & str,TMap<FString,std::string> & flattenedKvp)
```

AST · строки 629–721

```
646 Объявляет — std::string l1str;
648 Объявляет — std::stringstream ss(str);
649 Если (!ReadMatching(ss, l1str, '[', ']', true))
650   Вызывает exit(1)
654 Объявляет — std::stringstream ss(l1str);
655 Цикл с условием — while(ss.good())
657   Операция — ss >> std::ws
658   Если (!ss.good())
659     Выходит из ближайшего цикла или switch — break;
660   Объявляет — char ch = ss.peek();
661   Объявляет — std::string l2str;
662   Выбор ветви — switch (ch)
664     Ветка '['
665       Вызывает ReadMatching(ss, l2str, '[', ']', true)
666       Выходит из ближайшего цикла или switch — break;
667     Ветка ','
668       Вызывает ss.get(ch)
669       Выходит из ближайшего цикла или switch — break;
670     Ветка default
672       Переходит к следующей итерации — continue;
674   Если (l2str.empty())
675     Переходит к следующей итерации — continue;
678   Объявляет — std::string prefix;
679   Объявляет — std::stringstream l2ss(l2str);
680   Цикл с условием — while (l2ss.good())
682     Операция — l2ss >> std::ws
683     Если (!l2ss.good())
684       Выходит из ближайшего цикла или switch — break;
685     Объявляет — char l2ch = l2ss.peek();
686     Объявляет — std::string l3str;
687     Выбор ветви — switch (l2ch)
689       Ветка '['
690         Вызывает ReadMatching(l2ss, l3str, '[', ']', false)
691         Выходит из ближайшего цикла или switch — break;
692       Ветка ','
693         Вызывает l2ss.get(l2ch)
694         Выходит из ближайшего цикла или switch — break;
695       Ветка default
697         Переходит к следующей итерации — continue;
699     Если (l3str.empty())
700       Переходит к следующей итерации — continue;
702     Объявляет — TArray<std::string> values;
703     Если (ParseArray(l3str, values))
705       Цикл — for (int i = 0; i < values.Num() - 1; i++)
707         Объявляет — const std::string key = ParseString(values[i]);
708         Объявляет — const std::string value = ParseString(values[++i]);
709         Если (key == "type")
710           Записывает в prefix значение value + ":"
711         Иначе
713           Объявляет — std::string k = prefix + key;
714           Вызывает flattenedKvp.Add(FString(k.c_str()), value)
720 Возвращает true
```

<a id="sym-221205"></a>

## ChaosFlesh::ParseTopology

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/GEO/GEO.cpp, строка 724 · function

```
bool ChaosFlesh::ParseTopology(const std::string & str,TMap<FString,std::string> & flattenedKvp)
```

AST · строки 724–765

```
735 Объявляет — TMap<FString, std::string> level1kvp;
736 Если (!ParseKVPairs(str, level1kvp))
738   Операция — std::cout << "ParseTopology() - ParseKVPairs() failed at level 1 with str: '" << str << "'" << std::endl
739   Вызывает exit(1)
741 Перебор — for(const auto & [l1key, l1value] : level1kvp)
743   Объявляет — TMap<FString, std::string> level2kvp;
744   Если (!ParseKVPairs(l1value, level2kvp))
746     Операция — std::cout << "ParseTopology() - ParseKVPairs() failed at level 2 with str: '" << l1value << "'" << std::endl
747     Вызывает exit(1)
750   Объявляет — TMap<FString, std::string> level3kvp;
751   Если (!ParseKVPairs(l1value, level3kvp))
753     Операция — std::cout << "ParseTopology() - ParseKVPairs() failed at level 3 with str: '" << l1value << "'" << std::endl
754     Вызывает exit(1)
757   Перебор — for (const auto& [l3key, l3value] : level3kvp)
759     Объявляет — std::string tmp = std::string(TCHAR_TO_UTF8(*l1key)) + "." + std::string(TCHAR_TO_UTF8(*l3key));
760     Вызывает flattenedKvp.Add(FString(tmp.c_str()), l3value)
764 Возвращает true
```

<a id="sym-221206"></a>

## ChaosFlesh::ParseAttributes

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/GEO/GEO.cpp, строка 768 · function

```
bool ChaosFlesh::ParseAttributes(const std::string & str,TMap<FString,TMap<FString,std::string>> & categorizedKvp)
```

AST · строки 768–862

```
775 Объявляет — TMap<FString, std::string> attrCategories;
776 Вызывает ParseKVPairs(str, attrCategories)
777 Цикл — for(auto it = attrCategories.CreateConstIterator(); it; ++it)
779   Объявляет — const FString& category = it.Key();
780   Объявляет — const std::string& catScope = it.Value();
781   Объявляет — TMap<FString, std::string> &kvp = categorizedKvp.Add(category);
783   Объявляет — TArray<std::string> attrNames;
785   Объявляет — TArray<std::string> attrTuples;
786   Если (!ParseArray(catScope, attrTuples))
788     Операция — std::cout << "ParseAttributes() - failed to parse attr tuples." << std::endl
789     Возвращает false
791   Перебор — for(const std::string &attrStr : attrTuples)
793     Объявляет — TArray<std::string> attrBlocks;
794     Если (!ParseArray(attrStr, attrBlocks))
796       Операция — std::cout << "ParseAttributes() - failed to parse attr blocks from str: '" << (attrStr.size()>1024?attrStr.substr(0,1024):attrStr) << "'" << std::endl
798       Выходит из ближайшего цикла или switch — break;
801     Объявляет — std::string attrName;
802     Перебор — for(const std::string &attrBlock : attrBlocks)
804       Объявляет — TMap<FString, std::string> attrVars;
805       Если (!ParseKVPairs(attrBlock, attrVars))
807         Операция — std::cout << "ParseAttributes() - failed to parse attrVars from str: '" << attrStr << "'" << std::endl
808         Выходит из ближайшего цикла или switch — break;
811       Если (attrName.empty())
813         Объявляет — const auto nameIt=attrVars.Find("name");
814         Если (nameIt == nullptr)
816           Операция — std::cout << "ParseAttributes() - failed to find attr name!" << std::endl
817           Выходит из ближайшего цикла или switch — break;
819         Записывает в attrName значение *nameIt
820         Вызывает attrNames.Add(attrName)
823       Объявляет — std::string attrPath = attrName + ".";
824       Перебор — for(const auto & [k, v] : attrVars)
826         Если (k == "values" || k == "indices")
828           Объявляет — TMap<FString, std::string> valuesKvp;
829           Если (!ParseKVPairs(v, valuesKvp))
831             Операция — std::cout << "ParseAttributes() - failed to parse values for attr: '" << std::string(TCHAR_TO_UTF8(*k)) << "' from str: '" << v << "'" << std::endl
833             Выходит из ближайшего цикла или switch — break;
835           Перебор — for(const auto & [valuesK, valuesV] : valuesKvp)
837             Если (valuesK == "arrays" && valuesV.substr(0,2) == "[[")
840               Объявляет — std::string tmp = attrPath + std::string(TCHAR_TO_UTF8(*k)) + '.' + std::string(TCHAR_TO_UTF8(*valuesK));
841               Вызывает kvp.Add(FString(tmp.c_str()), valuesV.substr(1, valuesV.size() - 2))
843             Иначе
845               Объявляет — std::string tmp = attrPath + std::string(TCHAR_TO_UTF8(*k)) + '.' + std::string(TCHAR_TO_UTF8(*valuesK));
846               Вызывает kvp.Add(FString(tmp.c_str()), valuesV)
850         Иначе
852           Объявляет — std::string tmp = attrPath + std::string(TCHAR_TO_UTF8(*k));
853           Вызывает kvp.Add(FString(tmp.c_str()), v)
859   Вызывает kvp.Add("entries", FormatStringArray(attrNames))
861 Возвращает true
```

<a id="sym-221207"></a>

## ChaosFlesh::FlattenDictionaries

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/GEO/GEO.cpp, строка 865 · function

```
bool ChaosFlesh::FlattenDictionaries(TMap<FString,std::string> & kvpIn,TMap<FString,std::string> & kvpOut)
```

AST · строки 865–898

```
869 Вызывает kvpOut.Empty()
870 Цикл — for(auto it=kvpIn.CreateIterator(); it; ++it)
872   Объявляет — const FString& key = it.Key();
873   Объявляет — std::string &value = it.Value();
874   Если (key.IsEmpty() || value.empty())
875     Переходит к следующей итерации — continue;
877   Если (value[0] == '{')
879     Объявляет — TMap<FString,std::string> kvp;
880     Если (!ParseKVPairs(value, kvp))
882       Операция — std::cout << "FlattenKVPairs() - ParseKVPairs returned false on key '" << std::string(TCHAR_TO_UTF8(*key)) << "' value: '" << value << "'" << std::endl
883       Переходит к следующей итерации — continue;
885     Перебор — for (auto& [l2k, l2v] : kvp)
887       Объявляет — std::string tmp = std::string(TCHAR_TO_UTF8(*key)) + '.' + std::string(TCHAR_TO_UTF8(*l2k));
888       Вызывает kvpOut.Add(FString(tmp.c_str()), l2v)
891   Иначе
893     Вызывает kvpOut.Add(key, value)
896 Вызывает kvpIn.Empty()
897 Возвращает true
```

<a id="sym-221208"></a>

## ChaosFlesh::ProcessInfo

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/GEO/GEO.cpp, строка 901 · function

```
void ChaosFlesh::ProcessInfo(TMap<FString,int32> & IntVars,const TMap<FString,std::string> & kvp)
```

AST · строки 901–942

```
905 Объявляет — int count=0;
906 Объявляет — auto it=kvp.Find("pointcount");
907 Если (it != nullptr)
909   Объявляет — const std::string &value = *it;
910   Если (ParseNum(value, count) && count > 0)
912     Вызывает IntVars.Add("pointcount", count)
```

<a id="sym-221209"></a>

## ChaosFlesh::ProcessPrimitivesAndTopology

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/GEO/GEO.cpp, строка 950 · function

```
void ChaosFlesh::ProcessPrimitivesAndTopology(TMap<FString,int32> & IntVars,TMap<FString,TArray<int32>> & IntVectorVars,const TMap<FString,std::string> & prim,const TMap<FString,std::string> & topo)
```

AST · строки 950–993

```
957 Объявляет — std::string type;
958 Цикл — for(auto it=prim.CreateConstIterator(); it; ++it)
960   Объявляет — const FString key=it.Key();
961   Объявляет — const std::string value=it.Value();
963   Объявляет — int vi;
964   Если (ParseNum(value, vi))
966     Объявляет — std::string tmp = std::string(TCHAR_TO_UTF8(*key));
967     Вызывает IntVars.Add(FString(tmp.c_str()), vi)
973 Цикл — for(auto it=topo.CreateConstIterator(); it; ++it)
975   Объявляет — const FString key=it.Key();
976   Объявляет — const std::string value=it.Value();
978   Объявляет — TArray<int> iv;
979   Если (ParseNumArray(value, iv))
981     Вызывает IntVectorVars.Add(key, iv)
983   Иначе
988     Операция — std::cerr << "Unsupported topology attribute '" << std::string(TCHAR_TO_UTF8(*key)) << "' = '" << (value.size()>128?value.substr(0,64)+"<...>"+value.substr(value.size()-64):value) << "'." << std::endl
```

<a id="sym-221210"></a>

## ChaosFlesh::ProcessAttributes

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/GEO/GEO.cpp, строка 996 · function

```
void ChaosFlesh::ProcessAttributes(TMap<FString,int32> & IntVars,TMap<FString,TArray<int32>> & IntVectorVars,TMap<FString,TArray<float>> & FloatVectorVars,TMap<FString,TPair<TArray<std::string>,TArray<int32>>> & IndexedStringVars,const TMap<FString,TMap<FString,std::string>> & catToAttrs)
```

AST · строки 996–1103

```
1003 Цикл — for(auto cIt=catToAttrs.CreateConstIterator(); cIt; ++cIt)
1005   Объявляет — const FString &category = cIt.Key();
1006   Объявляет — const auto &attrs = cIt.Value();
1008   Объявляет — auto it = attrs.Find("entries");
1009   Если (it == nullptr)
1010     Переходит к следующей итерации — continue;
1011   Объявляет — const std::string &attrNamesStr = *it;
1012   Объявляет — TArray<std::string> attrNames;
1013   Вызывает ParseArray(attrNamesStr, attrNames, '[', ']', true)
1016   Перебор — for(const std::string &name : attrNames)
1020     Записывает в it значение attrs.Find(FString(std::string(name+".type").c_str()))
1021     Объявляет — std::string type = it != nullptr ? *it : "";
1022     Если (type == "numeric")
1024       Записывает в it значение attrs.Find(FString(std::string(name+".values.size").c_str()))
1025       Объявляет — std::string sizeStr = it != nullptr ? *it : "";
1026       Объявляет — int size=0;
1027       Если (!ParseNum(sizeStr, size))
1029         Операция — std::cout << "ProcessAttributes() - failed to parse size string '" << sizeStr << "' for attribute: '" << std::string(TCHAR_TO_UTF8(*category)) << "." << name << "'." << std::endl
1031         Переходит к следующей итерации — continue;
1033       Объявляет — std::string dataAttrName = size==1 ? name+".values.arrays" : name+".values.tuples";
1034       Записывает в it значение attrs.Find(FString(dataAttrName.c_str()))
1035       Объявляет — const std::string &dataStr = it != nullptr ? *it : "";
1037       Записывает в it значение attrs.Find(FString(std::string(name+".values.storage").c_str()))
1038       Объявляет — std::string storage = it != nullptr ? *it : "";
1039       Если (storage == "int32")
1041         Объявляет — TArray<int> values;
1042         Если (!ParseNumArray(dataStr, values))
1044           Операция — std::cout << "ProcessAttributes() - failed to parse int array attribute '" << dataAttrName << "' from string: '" << (dataStr.size()>128 ? dataStr.substr(0,64)+"<...>"+dataStr.substr(dataStr.size()-64) : dataStr) << "'." << std::endl
1047           Переходит к следующей итерации — continue;
1049         Вызывает IntVectorVars.Add(FString(name.c_str()), values)
1051       Иначе
1051         Если (storage == "fpreal32")
1053           Объявляет — TArray<float> values;
1054           Если (!ParseNumArray(dataStr, values))
1056             Операция — std::cout << "ProcessAttributes() - failed to parse float array attribute '" << dataAttrName << "' from string: '" << (dataStr.size()>128 ? dataStr.substr(0,64)+"<...>"+dataStr.substr(dataStr.size()-64) : dataStr) << "'." << std::endl
1059             Переходит к следующей итерации — continue;
1061           Вызывает FloatVectorVars.Add(FString(name.c_str()), values)
1063         Иначе
1065           Операция — std::cout << "Unsupported storage format '" << storage << "' for attribute: '" << dataAttrName << "'." << std::endl
1067           Переходит к следующей итерации — continue;
1070     Иначе
1070       Если (type == "string")
1072         Записывает в it значение attrs.Find(FString(std::string(name+".strings").c_str()))
1073         Объявляет — const std::string &stringsStr = it != nullptr ? *it : "";
1074         Объявляет — TArray<std::string> strings;
1075         Если (!ParseArray(stringsStr, strings))
1077           Операция — std::cout << "ProcessAttributes() - failed to parse string array attribute: '" << name << ".strings'" << std::endl
1079           Переходит к следующей итерации — continue;
1081         Записывает в it значение attrs.Find(FString(std::string(name+".indices.arrays").c_str()))
1082         Объявляет — const std::string &indicesStr = it != nullptr ? *it : "";
1083         Объявляет — TArray<int> indices;
1084         Если (!ParseNumArray(indicesStr, indices))
1086           Операция — std::cout << "ProcessAttributes() - failed to parse int array attribute '" << name << ".indices.arrays' from string: '" << (indicesStr.size()>128 ? indicesStr.substr(0,64)+"<...>"+indicesStr.substr(indicesStr.size()-64) : indicesStr) << "'." << std::endl
1090           Переходит к следующей итерации — continue;
1092         Вызывает IndexedStringVars.Add( FString(name.c_str()), TPair<TArray<std::string>, TArray<int32>>(strings, indices))
1096       Иначе
1098         Операция — std::cout << "ProcessAttributes() - unsupported attr type: '" << type << "'." << std::endl
1099         Переходит к следующей итерации — continue;
```

<a id="sym-221211"></a>

## ChaosFlesh::ReadGEO_v19

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/GEO/GEO.cpp, строка 1106 · prototype

```
bool ChaosFlesh::ReadGEO_v19(const std::string & filename,TMap<FString,int32> & IntVars,TMap<FString,TArray<int32>> & IntVectorVars,TMap<FString,TArray<float>> & FloatVectorVars,TMap<FString,TPair<TArray<std::string>,TArray<int32>>> & IndexedStringVars,std::ostream * errorStream)
```

[Разбор связанной реализации](symbols-0222.md#sym-221214)

<a id="sym-221212"></a>

## ChaosFlesh::unzip

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/GEO/GEO.cpp, строка 1115 · function

```
std::unique_ptr<std::istream> ChaosFlesh::unzip(const std::string & filename,std::unique_ptr<IFileHandle> & infile,std::ios::openmode mode=std::ios::in)
```

AST с фрагментами · строки 1115–1138

```
1117 Объявляет — std::unique_ptr<std::istream> stream;
1118 Объявляет — FPlatformFileManager& FileManager = FPlatformFileManager::Get();
1119 Объявляет — IPlatformFile& PlatformFile = FileManager.GetPlatformFile();
1120 Вызывает infile.reset(PlatformFile.OpenRead(*FString(filename.c_str()), false))
1122 Объявляет — FString errmsg;
1123 Ветка препроцессора — #ifdef USE_ZLIB
1124   Если (GZIP_FILE_HEADER header; header.Read(infile.get(), errmsg))
1126     Вызывает infile->Seek(0)
1127     Вызывает stream.reset(new ZIP_FILE_ISTREAM(infile.get(), false))
1129   Фрагмент с неоднозначным синтаксисом — else
1132 Вызывает infile->Seek(0)
1133 Вызывает stream.reset(new IFileStream(infile.get()))
1135 Если (stream)
1136   Вызывает stream->imbue(std::locale::classic())
1137 Возвращает stream
```

<a id="sym-221213"></a>

## ChaosFlesh::ReadGEO

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/GEO/GEO.cpp, строка 1141 · function

```
bool ChaosFlesh::ReadGEO(const std::string & filename,TMap<FString,int32> & IntVars,TMap<FString,TArray<int32>> & IntVectorVars,TMap<FString,TArray<float>> & FloatVectorVars,TMap<FString,TPair<TArray<std::string>,TArray<int32>>> & IndexedStringVars,std::ostream * errorStream)
```

AST · строки 1141–1209

```
1149 Объявляет — std::unique_ptr<IFileHandle> infile = nullptr;
1150 Объявляет — std::unique_ptr<std::istream> input(unzip(filename, infile));
1151 Если (!*input)
1153   Если (errorStream)
1153     Операция — *errorStream<<"ReadGEO(): Can't open GEO file: '"<<filename<<"'"<<endl
1154   Возвращает false
1156 Объявляет — std::istream &inref = *input;
1160 Операция — inref >> std::ws
1161 Объявляет — std::string buffer;
1161 Вызывает buffer.reserve(1024)
1162 Операция — inref >> buffer
1163 Если (buffer == "[")
1165   Операция — inref >> std::ws
1166   Операция — inref >> buffer
1167   Если (buffer.substr(0,13) == "\"fileversion\"")
1169     Вызывает input.reset()
1170     Если (buffer.substr(15, 3) == "19.")
1171       Возвращает ReadGEO_v19(filename, IntVars, IntVectorVars, FloatVectorVars, IndexedStringVars, errorStream)
1172     Иначе
1174       Если (errorStream)
1175         Операция — (*errorStream) << "Warning: using v19 GEO parser for file: '" << filename << "'." << std::endl
1176       Возвращает ReadGEO_v19(filename, IntVars, IntVectorVars, FloatVectorVars, IndexedStringVars, errorStream)
1180 Иначе
1180   Если (buffer == "PGEOMETRY")
1182     Ветка препроцессора — #ifdef READ_GEO_LEGACY
1183       Операция — inref >> std::ws
1184       Операция — inref >> buffer
1185       Вызывает input.reset()
1186       Если (buffer == "V5")
1187         Возвращает readGEO_Legacy(filename, headersOnly, errorStream)
1188       Иначе
1190         Если (errorStream)
1191           Операция — (*errorStream) << "Warning: using legacy V5 GEO parser for file: '" << filename << "'." << std::endl
1192         Возвращает readGEO_Legacy(filename, headersOnly, errorStream)
1194       Ветка препроцессора — #else
1195         Возвращает false
1199 Вызывает infile.reset()
1200 Вызывает input.reset()
1202 Ветка препроцессора — #ifdef READ_GEO_LEGACY
1203   Если (errorStream)
1204     Операция — (*errorStream) << "Warning: Failed to determine GEO file version; using legacy V5 GEO parser for file: '" << filename << "'." << std::endl
1205   Возвращает readGEO_Legacy(filename, headersOnly, errorStream)
1206   Ветка препроцессора — #else
1207     Возвращает false
```

<a id="sym-221214"></a>

## ChaosFlesh::ReadGEO_v19

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/GEO/GEO.cpp, строка 1212 · function

```
bool ChaosFlesh::ReadGEO_v19(const std::string & filename,TMap<FString,int32> & IntVars,TMap<FString,TArray<int32>> & IntVectorVars,TMap<FString,TArray<float>> & FloatVectorVars,TMap<FString,TPair<TArray<std::string>,TArray<int32>>> & IndexedStringVars,std::ostream * errorStream)
```

AST · строки 1212–1288

```
1220 Объявляет — std::unique_ptr<IFileHandle> infile = nullptr;
1221 Объявляет — std::unique_ptr<std::istream> input(unzip(filename, infile));
1222 Если (!*input)
1224   Если (errorStream)
1224     Операция — *errorStream<<"Partio: Can't open GEO file: '"<<filename<<"'"<<endl
1225   Возвращает false
1227 Объявляет — std::istream &inref = *input;
1229 Объявляет — TMap<FString, std::string> kvp;
1230 Если (!ParseGeoKVPairs(inref, kvp, filename.c_str(), errorStream))
1232   Если (errorStream)
1232     Операция — *errorStream<<"Partio: Failed to parse GEO file: '" << filename << "'" << std::endl
1233   Возвращает false
1236 Объявляет — TMap<FString, TMap<FString, std::string>> attributes;
1237 Объявляет — const auto *attributesIt = kvp.Find("attributes");
1238 Если (attributesIt != nullptr)
1240   Если (!ParseAttributes(*attributesIt, attributes))
1241     Возвращает false
1242   Вызывает kvp.Remove("attributes")
1245 Объявляет — TMap<FString, std::string> topology;
1246 Объявляет — const auto topologyIt = kvp.Find("topology");
1247 Если (topologyIt != nullptr)
1249   Если (!ParseTopology(*topologyIt, topology))
1250     Возвращает false
1251   Вызывает kvp.Remove("topology")
1254 Объявляет — TMap<FString, std::string> primitives;
1255 Объявляет — const auto primitivesIt = kvp.Find("primitives");
1256 Если (primitivesIt != nullptr)
1258   Если (!ParsePrimitives(*primitivesIt, primitives))
1259     Возвращает false
1260   Вызывает kvp.Remove("primitives")
1263 Объявляет — TMap<FString, std::string> info;
1264 Если (!FlattenDictionaries(kvp, info))
1266   Если (errorStream)
1266     Операция — *errorStream<<"ReadGEO_v19(): Failed to flatten GEO file: '" << filename << "'" << std::endl
1267   Возвращает false
1283 Вызывает ProcessInfo(IntVars, info)
1284 Вызывает ProcessPrimitivesAndTopology(IntVars, IntVectorVars, primitives, topology)
1285 Вызывает ProcessAttributes(IntVars, IntVectorVars, FloatVectorVars, IndexedStringVars, attributes)
1287 Возвращает true
```

<a id="sym-221215"></a>

## ChaosFlesh::readGEO_Legacy

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/GEO/GEO.cpp, строка 1292 · function

```
ParticlesDataMutable * ChaosFlesh::readGEO_Legacy(const char * filename,const bool headersOnly,std::ostream * errorStream)
```

AST · строки 1292–1411

```
1294 Объявляет — unique_ptr<istream> input(io::unzip(filename));
1295 Если (!*input)
1296   Если (errorStream)
1296     Операция — *errorStream<<"Partio: Can't open particle data file: "<<filename<<endl
1297   Возвращает 0
1299 Объявляет — int NPoints=0, NPointAttrib=0, NIndices;
1301 Объявляет — ParticlesDataMutable* simple=0;
1302 Если (headersOnly)
1302   Записывает в simple значение new ParticleHeaders
1303 Иначе
1303   Записывает в simple значение create()
1306 Объявляет — string word;
1307 Цикл с условием — while(input->good())
1308   Операция — *input>>word
1309   Если (word=="NPoints"||word=="pointcount")
1309     Операция — *input>>NPoints
1310   Иначе
1310     Если (word=="vertexcount")
1310       Операция — *input>>NIndices
1311     Иначе
1311       Если (word=="NPointAttrib")
1313         Операция — *input>>NPointAttrib
1314         Выходит из ближайшего цикла или switch — break;
1318 Цикл с условием — while(input->good())
1319   Операция — *input>>word
1320   Если (word=="PointAttrib")
1320     Выходит из ближайшего цикла или switch — break;
1323 Объявляет — int attrInfoRead = 0;
1325 Объявляет — ParticleAttribute positionAttr=simple->addAttribute("position",VECTOR,3);
1326 Объявляет — ParticleAccessor positionAccessor(positionAttr);
1328 Объявляет — vector<ParticleAttribute> attrs;
1329 Объявляет — vector<ParticleAccessor> accessors;
1330 Цикл с условием — while (input->good() && attrInfoRead < NPointAttrib)
1331   Объявляет — string attrName, attrType;
1332   Объявляет — int nvals = 0;
1333   Операция — *input >> attrName >> nvals >> attrType
1334   Если (attrType=="index")
1335     Если (errorStream)
1335       Операция — *errorStream<<"Partio: attr '"<<attrName<<"' of type index (string) found, treating as integer"<<endl
1336     Объявляет — int nIndices=0;
1337     Операция — *input>>nIndices
1338     Объявляет — ParticleAttribute attribute=simple->addAttribute(attrName.c_str(),INDEXEDSTR,1);
1339     Вызывает attrs.push_back(attribute)
1340     Цикл — for(int j=0;j<nIndices;j++)
1341       Объявляет — string indexName;
1343       Записывает в indexName значение scanString(*input)
1344       Если (!headersOnly)
1345         Объявляет — int id=simple->registerIndexedStr(attribute,indexName.c_str());
1346         Если (id != j)
1347           Если (errorStream)
1347             Операция — *errorStream<<"Partio: error on read, expected registerIndexStr to return index "<<j<<" but got "<<id<<" for string "<<indexName<<endl
1351     Вызывает accessors.push_back(ParticleAccessor(attrs.back()))
1352     Операция — attrInfoRead++
1354   Иначе
1355     Цикл — for (int i=0;i<nvals;i++)
1356       Объявляет — float defval;
1357       Операция — *input>>defval
1359     Объявляет — ParticleAttributeType type;
1361     Если (attrType=="float")
1361       Записывает в type значение FLOAT
1362     Иначе
1362       Если (attrType=="vector")
1362         Записывает в type значение VECTOR
1363       Иначе
1363         Если (attrType=="int")
1363           Записывает в type значение INT
1364         Иначе
1365           Если (errorStream)
1365             Операция — *errorStream<<"Partio: unknown attribute "<<attrType<<" type... aborting"<<endl
1366           Записывает в type значение NONE
1368     Вызывает attrs.push_back(simple->addAttribute(attrName.c_str(),type,nvals))
1369     Вызывает accessors.push_back(ParticleAccessor(attrs.back()))
1370     Операция — attrInfoRead++
1374 Вызывает simple->addParticles(NPoints)
1376 Объявляет — ParticlesDataMutable::iterator iterator=simple->begin();
1377 Вызывает iterator.addAccessor(positionAccessor)
1378 Цикл — for(size_t i=0;i<accessors.size();i++)
1378   Вызывает iterator.addAccessor(accessors[i])
1380 Если (headersOnly)
1380   Возвращает simple
1383 Объявляет — float fval;
1385 Цикл — for(ParticlesDataMutable::iterator end=simple->end();iterator!=end && input->good();++iterator)
1386   Объявляет — float* posInternal=positionAccessor.raw<float>(iterator);
1387   Цикл — for(int i=0;i<3;i++)
1387     Операция — *input>>posInternal[i]
1388   Операция — *input>>fval
1392   Объявляет — char paren = 0;
1393   Операция — *input>> paren
1394   Если (paren != '(')
1394     Выходит из ближайшего цикла или switch — break;
1397   Цикл — for (unsigned int i=0;i<attrs.size();i++)
1398     Выбор ветви — switch(attrs[i].type)
1399       Ветка NONE
1399         Вызывает assert(false)
1399         Выходит из ближайшего цикла или switch — break;
1400       Ветка FLOAT
1400         Вызывает readGeoAttr<FLOAT>(*input,attrs[i],accessors[i],iterator)
1400         Выходит из ближайшего цикла или switch — break;
1401       Ветка VECTOR
1401         Вызывает readGeoAttr<VECTOR>(*input,attrs[i],accessors[i],iterator)
1401         Выходит из ближайшего цикла или switch — break;
1402       Ветка INT
1402         Вызывает readGeoAttr<INT>(*input,attrs[i],accessors[i],iterator)
1402         Выходит из ближайшего цикла или switch — break;
1403       Ветка INDEXEDSTR
1403         Вызывает readGeoAttr<INDEXEDSTR>(*input,attrs[i],accessors[i],iterator)
1403         Выходит из ближайшего цикла или switch — break;
1407   Операция — *input >> paren
1408   Если (paren != ')')
1408     Выходит из ближайшего цикла или switch — break;
1410 Возвращает simple
```

<a id="sym-221216"></a>

## IFileStreamBuf::IFileStreamBuf

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/GEO/IFileStream.cpp, строка 7 · function

```
IFileStreamBuf::IFileStreamBuf(IFileHandle * istream)
```

AST · строки 7–14

```
8 Инициализирует — : istream(istream) , total_read(0) , valid(true)
12 Вызывает setg((char*)in, (char*)in, (char*)in)
13 Вызывает setp(0, 0)
```

<a id="sym-221217"></a>

## IFileStreamBuf::~IFileStreamBuf

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/GEO/IFileStream.cpp, строка 16 · function

```
IFileStreamBuf::~IFileStreamBuf()
```

AST · строки 16–17

```
17 Пустое тело функции.
```

<a id="sym-221218"></a>

## IFileStreamBuf::process

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/GEO/IFileStream.cpp, строка 20 · function

```
int IFileStreamBuf::process()
```

AST · строки 20–27

```
22 Если (!valid)
22   Возвращает -1
23 Объявляет — int count = FGenericPlatformMath::Min<int>(buffer_size-4, istream->Size()-total_read);
24 Вызывает istream->Read((uint8*)(out + 4), count)
25 Обновляет total_read операцией += с count
26 Возвращает count
```

<a id="sym-221219"></a>

## IFileStreamBuf::underflow

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/GEO/IFileStream.cpp, строка 30 · function

```
int IFileStreamBuf::underflow()
```

AST · строки 30–40

```
32 Если (gptr() && (gptr() < egptr()))
32   Возвращает traits_type::to_int_type(*gptr())
33 Объявляет — int put_back_count = (int)(gptr() - eback());
34 Если (put_back_count > 4)
34   Записывает в put_back_count значение 4
35 Вызывает std::memmove(out + (4 - put_back_count), gptr() - put_back_count, put_back_count)
36 Объявляет — int num = process();
37 Вызывает setg((char*)(out + 4 - put_back_count), (char*)(out + 4), (char*)(out + 4 + num))
38 Если (num <= 0)
38   Возвращает EOF
39 Возвращает traits_type::to_int_type(*gptr())
```

<a id="sym-221220"></a>

## IFileStreamBuf::overflow

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/GEO/IFileStream.cpp, строка 43 · function

```
int IFileStreamBuf::overflow(int c)
```

AST · строки 43–46

```
45 Возвращает EOF
```

<a id="sym-221221"></a>

## IFileStream::IFileStream

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/GEO/IFileStream.cpp, строка 48 · function

```
IFileStream::IFileStream(IFileHandle * istream)
```

AST · строки 48–51

```
49 Инициализирует — : std::istream(&buf) , buf(istream)
51 Пустое тело функции.
```

<a id="sym-221222"></a>

## IFileStream::~IFileStream

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/GEO/IFileStream.cpp, строка 53 · function

```
IFileStream::~IFileStream()
```

AST · строки 53–54

```
54 Пустое тело функции.
```

<a id="sym-221223"></a>

## IFileStreamBuf::IFileStreamBuf

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/GEO/IFileStream.h, строка 24 · prototype

```
IFileStreamBuf::IFileStreamBuf(IFileHandle * istream)
```

[Разбор связанной реализации](symbols-0222.md#sym-221216)

<a id="sym-221224"></a>

## IFileStreamBuf::~IFileStreamBuf

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/GEO/IFileStream.h, строка 25 · prototype

```
IFileStreamBuf::~IFileStreamBuf()
```

[Разбор связанной реализации](symbols-0222.md#sym-221217)

<a id="sym-221225"></a>

## IFileStreamBuf::process

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/GEO/IFileStream.h, строка 27 · prototype

```
int IFileStreamBuf::process()
```

[Разбор связанной реализации](symbols-0222.md#sym-221218)

<a id="sym-221226"></a>

## IFileStreamBuf::underflow

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/GEO/IFileStream.h, строка 28 · prototype

```
int IFileStreamBuf::underflow()
```

[Разбор связанной реализации](symbols-0222.md#sym-221219)

<a id="sym-221227"></a>

## IFileStreamBuf::overflow

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/GEO/IFileStream.h, строка 29 · prototype

```
int IFileStreamBuf::overflow(int c=EOF)
```

[Разбор связанной реализации](symbols-0222.md#sym-221220)

<a id="sym-221228"></a>

## IFileStream::IFileStream

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/GEO/IFileStream.h, строка 39 · prototype

```
IFileStream::IFileStream(IFileHandle * istream)
```

[Разбор связанной реализации](symbols-0222.md#sym-221221)

<a id="sym-221229"></a>

## IFileStream::~IFileStream

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Private/GEO/IFileStream.h, строка 40 · prototype

```
IFileStream::~IFileStream()
```

[Разбор связанной реализации](symbols-0222.md#sym-221222)

<a id="sym-221230"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosCache/FleshComponentCacheAdapter.h, строка 20 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogChaosFleshCache,Verbose,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-221231"></a>

## Chaos::FFleshCacheAdapter::GetUSDCacheDirectory

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosCache/FleshComponentCacheAdapter.h, строка 51 · prototype

```
FString Chaos::FFleshCacheAdapter::GetUSDCacheDirectory(const FObservedComponent & InObserved)
```

[Разбор связанной реализации](symbols-0221.md#sym-220924)

<a id="sym-221232"></a>

## Chaos::FFleshCacheAdapter::GetUSDCacheFileName

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosCache/FleshComponentCacheAdapter.h, строка 52 · prototype

```
FString Chaos::FFleshCacheAdapter::GetUSDCacheFileName(const UDeformablePhysicsComponent * FleshComp)
```

[Разбор связанной реализации](symbols-0221.md#sym-220925)

<a id="sym-221233"></a>

## Chaos::FFleshCacheAdapter::GetUSDCacheFilePathRO

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosCache/FleshComponentCacheAdapter.h, строка 53 · prototype

```
FString Chaos::FFleshCacheAdapter::GetUSDCacheFilePathRO(const FObservedComponent & InObserved,const UDeformablePhysicsComponent * FleshComp)
```

[Разбор связанной реализации](symbols-0221.md#sym-220926)

<a id="sym-221234"></a>

## Chaos::FFleshCacheAdapter::GetUSDCacheFilePathRW

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosCache/FleshComponentCacheAdapter.h, строка 54 · prototype

```
FString Chaos::FFleshCacheAdapter::GetUSDCacheFilePathRW(const FObservedComponent & InObserved,const UDeformablePhysicsComponent * FleshComp)
```

[Разбор связанной реализации](symbols-0221.md#sym-220927)

<a id="sym-221235"></a>

## Chaos::FFleshCacheAdapter::~FFleshCacheAdapter

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosCache/FleshComponentCacheAdapter.h, строка 57 · prototype

```
Chaos::FFleshCacheAdapter::~FFleshCacheAdapter()
```

[Разбор связанной реализации](symbols-0221.md#sym-220905)

<a id="sym-221236"></a>

## Chaos::FFleshCacheAdapter::SupportsComponentClass

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosCache/FleshComponentCacheAdapter.h, строка 60 · prototype

```
SupportType Chaos::FFleshCacheAdapter::SupportsComponentClass(UClass * InComponentClass) const
```

[Разбор связанной реализации](symbols-0221.md#sym-220906)

Комментарий исходника

```
~Begin FComponentCacheAdapter interface
```

<a id="sym-221237"></a>

## Chaos::FFleshCacheAdapter::GetDesiredClass

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosCache/FleshComponentCacheAdapter.h, строка 61 · prototype

```
UClass * Chaos::FFleshCacheAdapter::GetDesiredClass() const
```

[Разбор связанной реализации](symbols-0221.md#sym-220907)

<a id="sym-221238"></a>

## Chaos::FFleshCacheAdapter::GetPriority

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosCache/FleshComponentCacheAdapter.h, строка 62 · prototype

```
uint8 Chaos::FFleshCacheAdapter::GetPriority() const
```

[Разбор связанной реализации](symbols-0221.md#sym-220908)

<a id="sym-221239"></a>

## Chaos::FFleshCacheAdapter::GetGuid

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosCache/FleshComponentCacheAdapter.h, строка 63 · prototype

```
FGuid Chaos::FFleshCacheAdapter::GetGuid() const
```

[Разбор связанной реализации](symbols-0221.md#sym-220913)

<a id="sym-221240"></a>

## Chaos::FFleshCacheAdapter::ValidForPlayback

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosCache/FleshComponentCacheAdapter.h, строка 64 · prototype

```
bool Chaos::FFleshCacheAdapter::ValidForPlayback(UPrimitiveComponent * InComponent,UChaosCache * InCache) const
```

[Разбор связанной реализации](symbols-0221.md#sym-220914)

<a id="sym-221241"></a>

## Chaos::FFleshCacheAdapter::SupportsPlayWhileRecording

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosCache/FleshComponentCacheAdapter.h, строка 65 · function

```
bool Chaos::FFleshCacheAdapter::SupportsPlayWhileRecording() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 65–65

```
65 Возвращает true
```

<a id="sym-221242"></a>

## Chaos::FFleshCacheAdapter::GetComponentSolver

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosCache/FleshComponentCacheAdapter.h, строка 66 · prototype

```
Chaos::FPhysicsSolver * Chaos::FFleshCacheAdapter::GetComponentSolver(UPrimitiveComponent * InComponent) const
```

[Разбор связанной реализации](symbols-0221.md#sym-220917)

<a id="sym-221243"></a>

## Chaos::FFleshCacheAdapter::BuildEventsSolver

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosCache/FleshComponentCacheAdapter.h, строка 67 · prototype

```
Chaos::FPhysicsSolverEvents * Chaos::FFleshCacheAdapter::BuildEventsSolver(UPrimitiveComponent * InComponent) const
```

[Разбор связанной реализации](symbols-0221.md#sym-220918)

<a id="sym-221244"></a>

## Chaos::FFleshCacheAdapter::SetRestState

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosCache/FleshComponentCacheAdapter.h, строка 68 · prototype

```
void Chaos::FFleshCacheAdapter::SetRestState(UPrimitiveComponent * InComponent,UChaosCache * InCache,const FTransform & InRootTransform,Chaos::FReal InTime) const
```

[Разбор связанной реализации](symbols-0221.md#sym-220920)

<a id="sym-221245"></a>

## Chaos::FFleshCacheAdapter::InitializeForRecord

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosCache/FleshComponentCacheAdapter.h, строка 69 · prototype

```
bool Chaos::FFleshCacheAdapter::InitializeForRecord(UPrimitiveComponent * InComponent,FObservedComponent & InObserved)
```

[Разбор связанной реализации](symbols-0221.md#sym-220928)

<a id="sym-221246"></a>

## Chaos::FFleshCacheAdapter::InitializeForPlayback

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosCache/FleshComponentCacheAdapter.h, строка 70 · prototype

```
bool Chaos::FFleshCacheAdapter::InitializeForPlayback(UPrimitiveComponent * InComponent,FObservedComponent & InObserved,float InTime)
```

[Разбор связанной реализации](symbols-0221.md#sym-220929)

<a id="sym-221247"></a>

## Chaos::FFleshCacheAdapter::InitializeForLoad

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosCache/FleshComponentCacheAdapter.h, строка 71 · prototype

```
void Chaos::FFleshCacheAdapter::InitializeForLoad(UPrimitiveComponent * InComponent,FObservedComponent & InObserved)
```

[Разбор связанной реализации](symbols-0221.md#sym-220919)

<a id="sym-221248"></a>

## Chaos::FFleshCacheAdapter::Record_PostSolve

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosCache/FleshComponentCacheAdapter.h, строка 72 · prototype

```
void Chaos::FFleshCacheAdapter::Record_PostSolve(UPrimitiveComponent * InComp,const FTransform & InRootTransform,FPendingFrameWrite & OutFrame,Chaos::FReal InTime) const
```

[Разбор связанной реализации](symbols-0221.md#sym-220909)

<a id="sym-221249"></a>

## Chaos::FFleshCacheAdapter::Playback_PreSolve

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosCache/FleshComponentCacheAdapter.h, строка 73 · prototype

```
void Chaos::FFleshCacheAdapter::Playback_PreSolve(UPrimitiveComponent * InComponent,UChaosCache * InCache,Chaos::FReal InTime,FPlaybackTickRecord & TickRecord,TArray<TPBDRigidParticleHandle<Chaos::FReal,3> * > & OutUpdatedRigids) const
```

[Разбор связанной реализации](symbols-0221.md#sym-220911)

<a id="sym-221250"></a>

## Chaos::FFleshCacheAdapter::Finalize

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosCache/FleshComponentCacheAdapter.h, строка 78 · prototype

```
void Chaos::FFleshCacheAdapter::Finalize()
```

[Разбор связанной реализации](symbols-0221.md#sym-220930)

<a id="sym-221251"></a>

## Chaos::FFleshCacheAdapter::GetDeformableSolver

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosCache/FleshComponentCacheAdapter.h, строка 82 · prototype

```
FDeformableSolver * Chaos::FFleshCacheAdapter::GetDeformableSolver(UPrimitiveComponent * InComponent)
```

[Разбор связанной реализации](symbols-0221.md#sym-220915)

Комментарий исходника

```
Get the component deformable solver
```

<a id="sym-221252"></a>

## Chaos::FFleshCacheAdapter::GetParticleRange

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosCache/FleshComponentCacheAdapter.h, строка 85 · prototype

```
Chaos::FRange Chaos::FFleshCacheAdapter::GetParticleRange(UPrimitiveComponent * InComponent,const int32 NumParticles)
```

[Разбор связанной реализации](symbols-0221.md#sym-220916)

Комментарий исходника

```
Get the particle indices range for the component in the evolution particles list on the physics thread
```

<a id="sym-221253"></a>

## Chaos::FFleshCacheAdapter::SupportsRestartSimulation

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosCache/FleshComponentCacheAdapter.h, строка 87 · function

```
bool Chaos::FFleshCacheAdapter::SupportsRestartSimulation() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 87–87

```
87 Возвращает true
```

<a id="sym-221254"></a>

## Chaos::FFleshCacheAdapter::LoadCacheAtTime

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosCache/FleshComponentCacheAdapter.h, строка 91 · prototype

```
void Chaos::FFleshCacheAdapter::LoadCacheAtTime(UPrimitiveComponent * PrimitiveComponent,Chaos::FReal TargetTime,const int32 NumParticles,const bool bNeedsRange,const TFunction<void (const int32,const int32,const FVector3f &,const FVector3f &,const float MuscleActivation)> & LoadFunction) const
```

Комментарий исходника

```
Load the cache for a given component at a specific time
```

<a id="sym-221255"></a>

## ADeformableCollisionsActor::EnableSimulation

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableCollisionsActor.h, строка 26 · prototype

```
void ADeformableCollisionsActor::EnableSimulation(ADeformableSolverActor * Actor)
```

[Разбор связанной реализации](symbols-0221.md#sym-220933)

<a id="sym-221256"></a>

## ADeformableCollisionsActor::GetCollisionsComponent

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableCollisionsActor.h, строка 30 · function

```
UDeformableCollisionsComponent * ADeformableCollisionsActor::GetCollisionsComponent() const
```

AST · строки 30–30

```
30 Возвращает DeformableCollisionsComponent
```

<a id="sym-221257"></a>

## ADeformableCollisionsActor::PreEditChange

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableCollisionsActor.h, строка 43 · prototype

```
void ADeformableCollisionsActor::PreEditChange(FProperty * PropertyThatWillChange)
```

[Разбор связанной реализации](symbols-0221.md#sym-220934)

<a id="sym-221258"></a>

## ADeformableCollisionsActor::PostEditChangeProperty

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableCollisionsActor.h, строка 44 · prototype

```
void ADeformableCollisionsActor::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0221.md#sym-220935)

<a id="sym-221259"></a>

## ADeformableCollisionsActor::CustomizeDetails

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableCollisionsActor.h, строка 45 · prototype

```
void ADeformableCollisionsActor::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0221.md#sym-220932)

<a id="sym-221260"></a>

## UDeformableCollisionsComponent::~UDeformableCollisionsComponent

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableCollisionsComponent.h, строка 28 · function

```
UDeformableCollisionsComponent::~UDeformableCollisionsComponent()
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-221261"></a>

## UDeformableCollisionsComponent::NewProxy

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableCollisionsComponent.h, строка 31 · prototype

```
FThreadingProxy * UDeformableCollisionsComponent::NewProxy()
```

[Разбор связанной реализации](symbols-0221.md#sym-220940)

Комментарий исходника

```
Simulation Interface
```

<a id="sym-221262"></a>

## UDeformableCollisionsComponent::NewDeformableData

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableCollisionsComponent.h, строка 32 · prototype

```
FDataMapValue UDeformableCollisionsComponent::NewDeformableData()
```

[Разбор связанной реализации](symbols-0221.md#sym-220941)

<a id="sym-221263"></a>

## UDeformableCollisionsComponent::AddStaticMeshComponent

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableCollisionsComponent.h, строка 35 · prototype

```
void UDeformableCollisionsComponent::AddStaticMeshComponent(UStaticMeshComponent * StaticMeshComponent)
```

[Разбор связанной реализации](symbols-0221.md#sym-220938)

<a id="sym-221264"></a>

## UDeformableCollisionsComponent::RemoveStaticMeshComponent

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableCollisionsComponent.h, строка 38 · prototype

```
void UDeformableCollisionsComponent::RemoveStaticMeshComponent(UStaticMeshComponent * StaticMeshComponent)
```

[Разбор связанной реализации](symbols-0221.md#sym-220939)

<a id="sym-221265"></a>

## ADeformableConstraintsActor::EnableSimulation

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableConstraintsActor.h, строка 25 · prototype

```
void ADeformableConstraintsActor::EnableSimulation(ADeformableSolverActor * Actor)
```

[Разбор связанной реализации](symbols-0221.md#sym-220943)

<a id="sym-221266"></a>

## ADeformableConstraintsActor::GetConstraintsComponent

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableConstraintsActor.h, строка 29 · function

```
UDeformableConstraintsComponent * ADeformableConstraintsActor::GetConstraintsComponent() const
```

AST · строки 29–29

```
29 Возвращает DeformableConstraintsComponent
```

<a id="sym-221267"></a>

## ADeformableConstraintsActor::PreEditChange

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableConstraintsActor.h, строка 52 · prototype

```
void ADeformableConstraintsActor::PreEditChange(FProperty * PropertyThatWillChange)
```

[Разбор связанной реализации](symbols-0221.md#sym-220945)

<a id="sym-221268"></a>

## ADeformableConstraintsActor::PostEditChangeProperty

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableConstraintsActor.h, строка 53 · prototype

```
void ADeformableConstraintsActor::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0221.md#sym-220946)

<a id="sym-221269"></a>

## ADeformableConstraintsActor::CustomizeDetails

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableConstraintsActor.h, строка 54 · prototype

```
void ADeformableConstraintsActor::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0221.md#sym-220944)

<a id="sym-221270"></a>

## FDeformableConstraintParameters::FDeformableConstraintParameters

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableConstraintsComponent.h, строка 29 · function

```
FDeformableConstraintParameters::FDeformableConstraintParameters(float InStiffness=100000.f,float InDamping=1.f,EDeformableConstraintType InType=EDeformableConstraintType::Kinematic)
```

AST · строки 29–34

```
31 Инициализирует — : Type(InType) , Stiffness(InStiffness) , Damping(InDamping)
34 Пустое тело функции.
```

<a id="sym-221271"></a>

## FDeformableConstraintParameters::ToChaos

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableConstraintsComponent.h, строка 45 · function

```
Chaos::Softs::FDeformableConstraintParameters FDeformableConstraintParameters::ToChaos()
```

AST · строки 45–49

```
47 Возвращает Chaos::Softs::FDeformableConstraintParameters(Stiffness,Damping, (Chaos::Softs::EDeformableConstraintType)Type)
```

<a id="sym-221272"></a>

## FConstraintObject::FConstraintObject

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableConstraintsComponent.h, строка 58 · function

```
FConstraintObject::FConstraintObject(TObjectPtr<UFleshComponent> InSource=nullptr,TObjectPtr<UFleshComponent> InTarget=nullptr,FDeformableConstraintParameters InParameters=FDeformableConstraintParameters ())
```

AST · строки 58–65

```
62 Инициализирует — : Source(InSource) , Target(InTarget) , Parameters(InParameters)
65 Пустое тело функции.
```

<a id="sym-221273"></a>

## FConstraintObject::ToChaos

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableConstraintsComponent.h, строка 76 · function

```
Chaos::Softs::FConstraintObjectKey FConstraintObject::ToChaos()
```

AST · строки 76–82

```
78 Возвращает Chaos::Softs::FConstraintObjectKey( TObjectPtr<UObject>((UObject*)Source.Get()), TObjectPtr<UObject>((UObject*)Target.Get()), Chaos::Softs::EDeformableConstraintType(Parameters.Type))
```

<a id="sym-221274"></a>

## FConstraintObject::operator ==

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableConstraintsComponent.h, строка 84 · function

```
bool FConstraintObject::operator ==(const FConstraintObject & Other) const
```

AST · строки 84–87

```
86 Возвращает Other.Source==Source && Other.Target == Target
```

<a id="sym-221275"></a>

## UDeformableConstraintsComponent::~UDeformableConstraintsComponent

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableConstraintsComponent.h, строка 104 · function

```
UDeformableConstraintsComponent::~UDeformableConstraintsComponent()
```

AST · строки 104–104

```
104 Пустое тело функции.
```

<a id="sym-221276"></a>

## UDeformableConstraintsComponent::NewProxy

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableConstraintsComponent.h, строка 107 · prototype

```
FThreadingProxy * UDeformableConstraintsComponent::NewProxy()
```

[Разбор связанной реализации](symbols-0221.md#sym-220952)

Комментарий исходника

```
Simulation Interface
```

<a id="sym-221277"></a>

## UDeformableConstraintsComponent::NewDeformableData

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableConstraintsComponent.h, строка 108 · prototype

```
FDataMapValue UDeformableConstraintsComponent::NewDeformableData()
```

[Разбор связанной реализации](symbols-0221.md#sym-220954)

<a id="sym-221278"></a>

## UDeformableConstraintsComponent::AddConstrainedBodies

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableConstraintsComponent.h, строка 111 · prototype

```
void UDeformableConstraintsComponent::AddConstrainedBodies(UFleshComponent * SourceComponent,UFleshComponent * TargetComponent,FDeformableConstraintParameters InParameters)
```

[Разбор связанной реализации](symbols-0221.md#sym-220950)

<a id="sym-221279"></a>

## UDeformableConstraintsComponent::RemoveConstrainedBodies

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableConstraintsComponent.h, строка 117 · prototype

```
void UDeformableConstraintsComponent::RemoveConstrainedBodies(UFleshComponent * SourceComponent,UFleshComponent * TargetComponent,FDeformableConstraintParameters InParameters)
```

[Разбор связанной реализации](symbols-0221.md#sym-220951)

<a id="sym-221280"></a>

## UDeformableConstraintsComponent::IsValid

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableConstraintsComponent.h, строка 126 · prototype

```
bool UDeformableConstraintsComponent::IsValid(const FConstraintObject &) const
```

[Разбор связанной реализации](symbols-0221.md#sym-220953)

<a id="sym-221281"></a>

## UE::ChaosDeformable::FFloatArrayBufferWithSRV::SetBufferName

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableGPUBuffers.h, строка 15 · function

```
void UE::ChaosDeformable::FFloatArrayBufferWithSRV::SetBufferName(const FString & InBufferName)
```

Выполняет присваивание BufferName из InBufferName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 15–15

```
15 Записывает в BufferName значение InBufferName
```

<a id="sym-221282"></a>

## UE::ChaosDeformable::FFloatArrayBufferWithSRV::Init

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableGPUBuffers.h, строка 17 · prototype

```
void UE::ChaosDeformable::FFloatArrayBufferWithSRV::Init(const float * InArray,const int32 Num)
```

[Разбор связанной реализации](symbols-0221.md#sym-220956)

<a id="sym-221283"></a>

## UE::ChaosDeformable::FFloatArrayBufferWithSRV::Init

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableGPUBuffers.h, строка 18 · function

```
void UE::ChaosDeformable::FFloatArrayBufferWithSRV::Init(const TArray<float> & InArray)
```

AST · строки 18–18

```
18 Записывает в Array значение InArray
18 Записывает в NumValues значение Array.Num()
```

<a id="sym-221284"></a>

## UE::ChaosDeformable::FFloatArrayBufferWithSRV::Init

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableGPUBuffers.h, строка 19 · function

```
void UE::ChaosDeformable::FFloatArrayBufferWithSRV::Init(TArray<float> && InArray)
```

AST · строки 19–19

```
19 Записывает в Array значение MoveTemp(InArray)
19 Записывает в NumValues значение Array.Num()
```

<a id="sym-221285"></a>

## UE::ChaosDeformable::FFloatArrayBufferWithSRV::GetNumValues

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableGPUBuffers.h, строка 21 · function

```
int32 UE::ChaosDeformable::FFloatArrayBufferWithSRV::GetNumValues() const
```

AST · строки 21–21

```
21 Возвращает NumValues
```

<a id="sym-221286"></a>

## UE::ChaosDeformable::FFloatArrayBufferWithSRV::GetBufferSize

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableGPUBuffers.h, строка 22 · prototype

```
uint32 UE::ChaosDeformable::FFloatArrayBufferWithSRV::GetBufferSize() const
```

[Разбор связанной реализации](symbols-0221.md#sym-220957)

<a id="sym-221287"></a>

## UE::ChaosDeformable::FFloatArrayBufferWithSRV::RetainLocalMemory

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableGPUBuffers.h, строка 25 · function

```
void UE::ChaosDeformable::FFloatArrayBufferWithSRV::RetainLocalMemory()
```

Выполняет присваивание bEmptyArray из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 25–25

```
25 Записывает в bEmptyArray значение false
```

<a id="sym-221288"></a>

## UE::ChaosDeformable::FFloatArrayBufferWithSRV::InitRHI

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableGPUBuffers.h, строка 28 · prototype

```
void UE::ChaosDeformable::FFloatArrayBufferWithSRV::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-0221.md#sym-220958)

Комментарий исходника

```
FRenderResource overrides
```

<a id="sym-221289"></a>

## UE::ChaosDeformable::FFloatArrayBufferWithSRV::GetFriendlyName

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableGPUBuffers.h, строка 29 · function

```
FString UE::ChaosDeformable::FFloatArrayBufferWithSRV::GetFriendlyName() const
```

AST · строки 29–29

```
29 Возвращает BufferName
```

<a id="sym-221290"></a>

## UE::ChaosDeformable::FHalfArrayBufferWithSRV::SetBufferName

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableGPUBuffers.h, строка 44 · function

```
void UE::ChaosDeformable::FHalfArrayBufferWithSRV::SetBufferName(const FString & InBufferName)
```

Выполняет присваивание BufferName из InBufferName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 44–44

```
44 Записывает в BufferName значение InBufferName
```

<a id="sym-221291"></a>

## UE::ChaosDeformable::FHalfArrayBufferWithSRV::Init

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableGPUBuffers.h, строка 46 · prototype

```
void UE::ChaosDeformable::FHalfArrayBufferWithSRV::Init(const FFloat16 * InArray,const int32 Num)
```

[Разбор связанной реализации](symbols-0221.md#sym-220959)

<a id="sym-221292"></a>

## UE::ChaosDeformable::FHalfArrayBufferWithSRV::Init

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableGPUBuffers.h, строка 47 · function

```
void UE::ChaosDeformable::FHalfArrayBufferWithSRV::Init(const TArray<FFloat16> & InArray)
```

AST · строки 47–47

```
47 Вызывает Init(InArray.GetData(), InArray.Num())
```

<a id="sym-221293"></a>

## UE::ChaosDeformable::FHalfArrayBufferWithSRV::Init

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableGPUBuffers.h, строка 48 · prototype

```
void UE::ChaosDeformable::FHalfArrayBufferWithSRV::Init(const float * InArray,const int32 Num)
```

[Разбор связанной реализации](symbols-0221.md#sym-220960)

<a id="sym-221294"></a>

## UE::ChaosDeformable::FHalfArrayBufferWithSRV::Init

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableGPUBuffers.h, строка 49 · prototype

```
void UE::ChaosDeformable::FHalfArrayBufferWithSRV::Init(const TArray<float> & InArray)
```

[Разбор связанной реализации](symbols-0221.md#sym-220961)

<a id="sym-221295"></a>

## UE::ChaosDeformable::FHalfArrayBufferWithSRV::Init

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableGPUBuffers.h, строка 50 · function

```
void UE::ChaosDeformable::FHalfArrayBufferWithSRV::Init(const FVector3f * InArray,const int32 Num)
```

Передаёт управление Init с аргументами Num ? &InArray[0].X : nullptr, Num * 3. Сам вызов записан как отдельная инструкция.

AST · строки 50–50

```
50 Вызывает Init(Num ? &InArray[0].X : nullptr, Num * 3)
```

<a id="sym-221296"></a>

## UE::ChaosDeformable::FHalfArrayBufferWithSRV::Init

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableGPUBuffers.h, строка 51 · function

```
void UE::ChaosDeformable::FHalfArrayBufferWithSRV::Init(const FVector4f * InArray,const int32 Num)
```

Передаёт управление Init с аргументами Num ? &InArray[0].X : nullptr, Num * 4. Сам вызов записан как отдельная инструкция.

AST · строки 51–51

```
51 Вызывает Init(Num ? &InArray[0].X : nullptr, Num * 4)
```

<a id="sym-221297"></a>

## UE::ChaosDeformable::FHalfArrayBufferWithSRV::GetNumValues

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableGPUBuffers.h, строка 53 · function

```
int32 UE::ChaosDeformable::FHalfArrayBufferWithSRV::GetNumValues() const
```

AST · строки 53–53

```
53 Возвращает NumValues
```

<a id="sym-221298"></a>

## UE::ChaosDeformable::FHalfArrayBufferWithSRV::GetBufferSize

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableGPUBuffers.h, строка 54 · prototype

```
uint32 UE::ChaosDeformable::FHalfArrayBufferWithSRV::GetBufferSize() const
```

[Разбор связанной реализации](symbols-0221.md#sym-220962)

<a id="sym-221299"></a>

## UE::ChaosDeformable::FHalfArrayBufferWithSRV::InitRHI

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableGPUBuffers.h, строка 57 · prototype

```
void UE::ChaosDeformable::FHalfArrayBufferWithSRV::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-0221.md#sym-220963)

Комментарий исходника

```
FRenderResource overrides
```

<a id="sym-221300"></a>

## UE::ChaosDeformable::FHalfArrayBufferWithSRV::GetFriendlyName

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableGPUBuffers.h, строка 58 · function

```
FString UE::ChaosDeformable::FHalfArrayBufferWithSRV::GetFriendlyName() const
```

AST · строки 58–58

```
58 Возвращает BufferName
```

<a id="sym-221301"></a>

## UE::ChaosDeformable::FIndexArrayBufferWithSRV::SetBufferName

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableGPUBuffers.h, строка 72 · function

```
void UE::ChaosDeformable::FIndexArrayBufferWithSRV::SetBufferName(const FString & InBufferName)
```

Выполняет присваивание BufferName из InBufferName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 72–72

```
72 Записывает в BufferName значение InBufferName
```

<a id="sym-221302"></a>

## UE::ChaosDeformable::FIndexArrayBufferWithSRV::Init

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableGPUBuffers.h, строка 75 · prototype

```
void UE::ChaosDeformable::FIndexArrayBufferWithSRV::Init(const int32 * InArray,const int32 Num)
```

[Разбор связанной реализации](symbols-0221.md#sym-220964)

Комментарий исходника

```
! Convert float to uint8 with clamping, and optionaly shifting via \p MultOffset.
```

<a id="sym-221303"></a>

## UE::ChaosDeformable::FIndexArrayBufferWithSRV::Init

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableGPUBuffers.h, строка 76 · prototype

```
void UE::ChaosDeformable::FIndexArrayBufferWithSRV::Init(const uint32 * InArray,const int32 Num)
```

[Разбор связанной реализации](symbols-0221.md#sym-220965)

<a id="sym-221304"></a>

## UE::ChaosDeformable::FIndexArrayBufferWithSRV::Init

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableGPUBuffers.h, строка 77 · function

```
void UE::ChaosDeformable::FIndexArrayBufferWithSRV::Init(const TArray<int32> & InArray)
```

AST · строки 77–77

```
77 Вызывает Init(InArray.Num() ? &InArray[0] : nullptr, InArray.Num())
```

<a id="sym-221305"></a>

## UE::ChaosDeformable::FIndexArrayBufferWithSRV::Init

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableGPUBuffers.h, строка 78 · function

```
void UE::ChaosDeformable::FIndexArrayBufferWithSRV::Init(const FIntVector2 * InArray,const int32 Num)
```

Передаёт управление Init с аргументами Num ? &InArray[0].X : nullptr, Num * 2. Сам вызов записан как отдельная инструкция.

AST · строки 78–78

```
78 Вызывает Init(Num ? &InArray[0].X : nullptr, Num * 2)
```

<a id="sym-221306"></a>

## UE::ChaosDeformable::FIndexArrayBufferWithSRV::Init

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableGPUBuffers.h, строка 79 · function

```
void UE::ChaosDeformable::FIndexArrayBufferWithSRV::Init(const FIntVector3 * InArray,const int32 Num)
```

Передаёт управление Init с аргументами Num ? &InArray[0].X : nullptr, Num * 3. Сам вызов записан как отдельная инструкция.

AST · строки 79–79

```
79 Вызывает Init(Num ? &InArray[0].X : nullptr, Num * 3)
```

<a id="sym-221307"></a>

## UE::ChaosDeformable::FIndexArrayBufferWithSRV::Init

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableGPUBuffers.h, строка 80 · function

```
void UE::ChaosDeformable::FIndexArrayBufferWithSRV::Init(const FIntVector4 * InArray,const int32 Num)
```

Передаёт управление Init с аргументами Num ? &InArray[0].X : nullptr, Num * 4. Сам вызов записан как отдельная инструкция.

AST · строки 80–80

```
80 Вызывает Init(Num ? &InArray[0].X : nullptr, Num * 4)
```

<a id="sym-221308"></a>

## UE::ChaosDeformable::FIndexArrayBufferWithSRV::Init

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableGPUBuffers.h, строка 81 · function

```
void UE::ChaosDeformable::FIndexArrayBufferWithSRV::Init(const TArray<FIntVector4> & InArray)
```

AST · строки 81–81

```
81 Вызывает Init(InArray.Num() ? &InArray[0].X : nullptr, InArray.Num() * 4)
```

<a id="sym-221309"></a>

## UE::ChaosDeformable::FIndexArrayBufferWithSRV::Force32BitPacking

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableGPUBuffers.h, строка 83 · function

```
void UE::ChaosDeformable::FIndexArrayBufferWithSRV::Force32BitPacking()
```

Выполняет присваивание bForce32 из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 83–83

```
83 Записывает в bForce32 значение true
```

<a id="sym-221310"></a>

## UE::ChaosDeformable::FIndexArrayBufferWithSRV::GetNumValues

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableGPUBuffers.h, строка 85 · function

```
int32 UE::ChaosDeformable::FIndexArrayBufferWithSRV::GetNumValues() const
```

AST · строки 85–85

```
85 Возвращает NumValues
```

<a id="sym-221311"></a>

## UE::ChaosDeformable::FIndexArrayBufferWithSRV::GetDataStride

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableGPUBuffers.h, строка 86 · function

```
int32 UE::ChaosDeformable::FIndexArrayBufferWithSRV::GetDataStride() const
```

AST · строки 86–86

```
86 Возвращает bForce32 ? sizeof(uint32) : bUint8 ? sizeof(uint8) : bUint16 ? sizeof(uint16) : sizeof(uint32)
```

<a id="sym-221312"></a>

## UE::ChaosDeformable::FIndexArrayBufferWithSRV::GetOffset

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableGPUBuffers.h, строка 87 · function

```
int32 UE::ChaosDeformable::FIndexArrayBufferWithSRV::GetOffset() const
```

AST · строки 87–87

```
87 Возвращает Offset
```

<a id="sym-221313"></a>

## UE::ChaosDeformable::FIndexArrayBufferWithSRV::GetBufferSize

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableGPUBuffers.h, строка 88 · prototype

```
uint32 UE::ChaosDeformable::FIndexArrayBufferWithSRV::GetBufferSize() const
```

[Разбор связанной реализации](symbols-0221.md#sym-220966)

<a id="sym-221314"></a>

## UE::ChaosDeformable::FIndexArrayBufferWithSRV::InitRHI

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableGPUBuffers.h, строка 91 · prototype

```
void UE::ChaosDeformable::FIndexArrayBufferWithSRV::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-0221.md#sym-220970)

Комментарий исходника

```
FRenderResource overrides
```

<a id="sym-221315"></a>

## UE::ChaosDeformable::FIndexArrayBufferWithSRV::GetFriendlyName

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableGPUBuffers.h, строка 92 · function

```
FString UE::ChaosDeformable::FIndexArrayBufferWithSRV::GetFriendlyName() const
```

AST · строки 92–92

```
92 Возвращает BufferName
```

<a id="sym-221316"></a>

## FRigBoundRayCasts::GENERATED_USTRUCT_BODY

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableGameplayComponent.h, строка 18 · prototype

```
FRigBoundRayCasts::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-221317"></a>

## FGameplayColllisions::GENERATED_USTRUCT_BODY

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableGameplayComponent.h, строка 44 · prototype

```
FGameplayColllisions::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-221318"></a>

## UDeformableGameplayComponent::~UDeformableGameplayComponent

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableGameplayComponent.h, строка 60 · prototype

```
UDeformableGameplayComponent::~UDeformableGameplayComponent()
```

[Разбор связанной реализации](symbols-0221.md#sym-220972)

<a id="sym-221319"></a>

## UDeformableGameplayComponent::PreSolverUpdate

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableGameplayComponent.h, строка 63 · prototype

```
void UDeformableGameplayComponent::PreSolverUpdate()
```

[Разбор связанной реализации](symbols-0221.md#sym-220973)

<a id="sym-221320"></a>

## UDeformableGameplayComponent::DetectEnvironmentCollisions

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableGameplayComponent.h, строка 82 · prototype

```
void UDeformableGameplayComponent::DetectEnvironmentCollisions(const int32 MaxNumTests=100,const bool bTestDownOnly=true,const float TestRange=0.0,const ECollisionChannel CollisionChannel=ECollisionChannel::ECC_PhysicsBody)
```

[Разбор связанной реализации](symbols-0221.md#sym-220974)

Комментарий исходника

```
DetectEnvironmentCollisions

Do raycasts against the scene and feed the results into transient constraints in the solver.
Setup data for this method is initialized in the FAuthorSceneCollisionCandidates dataflow node,
stored in the rest collection. The TargetDeformationSkeleton on the rest collection is used
for the origin of the raycasts.

\p MaxNumTests is the upper limit on the number of scene line tests.
\p bTestDownOnly culls line tests that are not in the "down" direction.
\p TestRange indicates how close to "down" tests need to be; 1 means only vectors pointing
   straight down are tested, 0.5 would include any vector about 45 degrees from straight down,
   0.0 means any vector pointing down at all, and negative values up to -1 would include vectors
   pointing up.
\p CollisionChannel denotes which scene objects to collide against.
```

<a id="sym-221321"></a>

## UDeformablePhysicsComponent::~UDeformablePhysicsComponent

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformablePhysicsComponent.h, строка 30 · function

```
UDeformablePhysicsComponent::~UDeformablePhysicsComponent()
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-221322"></a>

## UDeformablePhysicsComponent::EnableSimulation

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformablePhysicsComponent.h, строка 33 · prototype

```
void UDeformablePhysicsComponent::EnableSimulation(UDeformableSolverComponent * DeformableSolverComponent)
```

[Разбор связанной реализации](symbols-0221.md#sym-220990)

<a id="sym-221323"></a>

## UDeformablePhysicsComponent::DisableSimulation

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformablePhysicsComponent.h, строка 36 · prototype

```
void UDeformablePhysicsComponent::DisableSimulation()
```

[Разбор связанной реализации](symbols-0221.md#sym-220989)

<a id="sym-221324"></a>

## UDeformablePhysicsComponent::EnableSimulationFromActor

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformablePhysicsComponent.h, строка 39 · prototype

```
void UDeformablePhysicsComponent::EnableSimulationFromActor(ADeformableSolverActor * DeformableSolverActor)
```

[Разбор связанной реализации](symbols-0221.md#sym-220991)

<a id="sym-221325"></a>

## UDeformablePhysicsComponent::NewProxy

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformablePhysicsComponent.h, строка 41 · function

```
FThreadingProxy * UDeformablePhysicsComponent::NewProxy()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 41–41

```
41 Возвращает nullptr
```

<a id="sym-221326"></a>

## UDeformablePhysicsComponent::AddProxy

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformablePhysicsComponent.h, строка 42 · prototype

```
void UDeformablePhysicsComponent::AddProxy(Chaos::Softs::FDeformableSolver::FGameThreadAccess & GameThreadSolver)
```

[Разбор связанной реализации](symbols-0221.md#sym-220984)

<a id="sym-221327"></a>

## UDeformablePhysicsComponent::RemoveProxy

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformablePhysicsComponent.h, строка 43 · prototype

```
void UDeformablePhysicsComponent::RemoveProxy(Chaos::Softs::FDeformableSolver::FGameThreadAccess & GameThreadSolver)
```

[Разбор связанной реализации](symbols-0221.md#sym-220985)

<a id="sym-221328"></a>

## UDeformablePhysicsComponent::PreSolverUpdate

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformablePhysicsComponent.h, строка 44 · function

```
void UDeformablePhysicsComponent::PreSolverUpdate()
```

Границы Ctags · строки 44–44

```
44 Пустое тело функции.
```

<a id="sym-221329"></a>

## UDeformablePhysicsComponent::NewDeformableData

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformablePhysicsComponent.h, строка 45 · function

```
FDataMapValue UDeformablePhysicsComponent::NewDeformableData()
```

Возвращает результат FDataMapValue с аргументами nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–45

```
45 Возвращает FDataMapValue(nullptr)
```

<a id="sym-221330"></a>

## UDeformablePhysicsComponent::UpdateFromSimulation

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformablePhysicsComponent.h, строка 46 · function

```
void UDeformablePhysicsComponent::UpdateFromSimulation(const FDataMapValue * SimulationBuffer)
```

AST · строки 46–46

```
46 Пустое тело функции.
```

<a id="sym-221331"></a>

## UDeformablePhysicsComponent::WriteRestartDataToSimulation

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformablePhysicsComponent.h, строка 47 · function

```
FDataMapValue UDeformablePhysicsComponent::WriteRestartDataToSimulation()
```

Возвращает результат FDataMapValue с аргументами nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–47

```
47 Возвращает FDataMapValue(nullptr)
```

<a id="sym-221332"></a>

## UDeformablePhysicsComponent::OnCreatePhysicsState

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformablePhysicsComponent.h, строка 49 · prototype

```
void UDeformablePhysicsComponent::OnCreatePhysicsState()
```

[Разбор связанной реализации](symbols-0221.md#sym-220980)

<a id="sym-221333"></a>

## UDeformablePhysicsComponent::OnDestroyPhysicsState

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformablePhysicsComponent.h, строка 50 · prototype

```
void UDeformablePhysicsComponent::OnDestroyPhysicsState()
```

[Разбор связанной реализации](symbols-0221.md#sym-220981)

<a id="sym-221334"></a>

## UDeformablePhysicsComponent::ShouldCreatePhysicsState

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformablePhysicsComponent.h, строка 51 · prototype

```
bool UDeformablePhysicsComponent::ShouldCreatePhysicsState() const
```

[Разбор связанной реализации](symbols-0221.md#sym-220982)

<a id="sym-221335"></a>

## UDeformablePhysicsComponent::HasValidPhysicsState

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformablePhysicsComponent.h, строка 52 · prototype

```
bool UDeformablePhysicsComponent::HasValidPhysicsState() const
```

[Разбор связанной реализации](symbols-0221.md#sym-220983)

<a id="sym-221336"></a>

## UDeformablePhysicsComponent::GetDeformableSolver

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformablePhysicsComponent.h, строка 55 · prototype

```
UDeformableSolverComponent * UDeformablePhysicsComponent::GetDeformableSolver()
```

[Разбор связанной реализации](symbols-0221.md#sym-220986)

Комментарий исходника

```
PrimarySolver
```

<a id="sym-221337"></a>

## UDeformablePhysicsComponent::GetDeformableSolver

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformablePhysicsComponent.h, строка 56 · prototype

```
const UDeformableSolverComponent * UDeformablePhysicsComponent::GetDeformableSolver() const
```

[Разбор связанной реализации](symbols-0221.md#sym-220987)

<a id="sym-221338"></a>

## UDeformablePhysicsComponent::GetPhysicsProxy

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformablePhysicsComponent.h, строка 65 · function

```
const FThreadingProxy * UDeformablePhysicsComponent::GetPhysicsProxy() const
```

AST · строки 65–65

```
65 Возвращает PhysicsProxy
```

<a id="sym-221339"></a>

## UDeformablePhysicsComponent::GetPhysicsProxy

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformablePhysicsComponent.h, строка 66 · function

```
FThreadingProxy * UDeformablePhysicsComponent::GetPhysicsProxy()
```

AST · строки 66–66

```
66 Возвращает PhysicsProxy
```

<a id="sym-221340"></a>

## UDeformablePhysicsComponent::CustomizeDetails

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformablePhysicsComponent.h, строка 69 · prototype

```
void UDeformablePhysicsComponent::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0221.md#sym-220979)

<a id="sym-221341"></a>

## ADeformableSolverActor::GetDeformableSolverComponent

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableSolverActor.h, строка 23 · function

```
UDeformableSolverComponent * ADeformableSolverActor::GetDeformableSolverComponent()
```

AST · строки 23–23

```
23 Возвращает SolverComponent
```

<a id="sym-221342"></a>

## ADeformableSolverActor::GetDeformableSolverComponent

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableSolverActor.h, строка 24 · function

```
const UDeformableSolverComponent * ADeformableSolverActor::GetDeformableSolverComponent() const
```

AST · строки 24–24

```
24 Возвращает SolverComponent
```

<a id="sym-221343"></a>

## ADeformableSolverActor::CustomizeDetails

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableSolverActor.h, строка 36 · prototype

```
void ADeformableSolverActor::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0221.md#sym-220994)

<a id="sym-221344"></a>

## ADeformableSolverActor::CreateBillboardIcon

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableSolverActor.h, строка 40 · prototype

```
void ADeformableSolverActor::CreateBillboardIcon(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0221.md#sym-220995)

<a id="sym-221345"></a>

## FConnectedObjectsGroup::GENERATED_USTRUCT_BODY

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableSolverComponent.h, строка 23 · prototype

```
FConnectedObjectsGroup::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-221346"></a>

## FDataflowFleshSolverProxy::FDataflowFleshSolverProxy

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableSolverComponent.h, строка 34 · function

```
GENERATED_USTRUCT_BODY () FDataflowFleshSolverProxy::FDataflowFleshSolverProxy(Chaos::Softs::FDeformableSolverProperties InProp=Chaos::Softs::FDeformableSolverProperties ())
```

AST · строки 34–37

```
34 Инициализирует — : FDataflowPhysicsSolverProxy()
36 Пустое тело функции.
```

<a id="sym-221347"></a>

## FDataflowFleshSolverProxy::~FDataflowFleshSolverProxy

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableSolverComponent.h, строка 38 · prototype

```
FDataflowFleshSolverProxy::~FDataflowFleshSolverProxy()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-221348"></a>

## FDataflowFleshSolverProxy::AdvanceSolverDatas

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableSolverComponent.h, строка 41 · function

```
void FDataflowFleshSolverProxy::AdvanceSolverDatas(const float DeltaTime)
```

AST · строки 41–45

```
43 Объявляет — Chaos::Softs::FDeformableSolver::FPhysicsThreadAccess PhysicsThreadAccess(Solver.Get(), Chaos::Softs::FPhysicsThreadAccessor());
44 Вызывает PhysicsThreadAccess.Simulate(DeltaTime)
```

<a id="sym-221349"></a>

## FDataflowFleshSolverProxy::GetTimeStep

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableSolverComponent.h, строка 46 · function

```
float FDataflowFleshSolverProxy::GetTimeStep()
```

AST · строки 46–50

```
48 Объявляет — const Chaos::Softs::FDeformableSolver::FPhysicsThreadAccess PhysicsThreadAccess(Solver.Get(), Chaos::Softs::FPhysicsThreadAccessor());
49 Возвращает PhysicsThreadAccess.GetProperties().TimeStepSize
```

<a id="sym-221350"></a>

## FDataflowFleshSolverProxy::IsValid

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableSolverComponent.h, строка 51 · function

```
bool FDataflowFleshSolverProxy::IsValid() const
```

Возвращает результат Solver.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–51

```
51 Возвращает Solver.IsValid()
```

<a id="sym-221351"></a>

## FDataflowFleshSolverProxy::GetScriptStruct

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableSolverComponent.h, строка 53 · function

```
const UScriptStruct * FDataflowFleshSolverProxy::GetScriptStruct() const
```

Возвращает результат StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает StaticStruct()
```

<a id="sym-221352"></a>

## UDeformableSolverComponent::~UDeformableSolverComponent

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableSolverComponent.h, строка 84 · prototype

```
UDeformableSolverComponent::~UDeformableSolverComponent()
```

[Разбор связанной реализации](symbols-0221.md#sym-220999)

<a id="sym-221353"></a>

## UDeformableSolverComponent::UpdateTickGroup

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableSolverComponent.h, строка 85 · prototype

```
void UDeformableSolverComponent::UpdateTickGroup()
```

[Разбор связанной реализации](symbols-0222.md#sym-221001)

<a id="sym-221354"></a>

## UDeformableSolverComponent::GetSimulationName

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableSolverComponent.h, строка 88 · function

```
FString UDeformableSolverComponent::GetSimulationName() const
```

Возвращает результат GetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–88

```
88 Возвращает GetName()
```

<a id="sym-221355"></a>

## UDeformableSolverComponent::GetSimulationAsset

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableSolverComponent.h, строка 89 · function

```
FDataflowSimulationAsset & UDeformableSolverComponent::GetSimulationAsset()
```

Границы Ctags · строки 89–89

```
89 Возвращает SimulationAsset
```

<a id="sym-221356"></a>

## UDeformableSolverComponent::GetSimulationAsset

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableSolverComponent.h, строка 90 · function

```
const FDataflowSimulationAsset & UDeformableSolverComponent::GetSimulationAsset() const
```

Границы Ctags · строки 90–90

```
90 Возвращает SimulationAsset
```

<a id="sym-221357"></a>

## UDeformableSolverComponent::GetSimulationProxy

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableSolverComponent.h, строка 91 · function

```
FDataflowSimulationProxy * UDeformableSolverComponent::GetSimulationProxy()
```

Применяет унарный оператор & к FleshSolverProxy и возвращает результат.

AST · строки 91–91

```
91 Возвращает &FleshSolverProxy
```

<a id="sym-221358"></a>

## UDeformableSolverComponent::GetSimulationProxy

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableSolverComponent.h, строка 92 · function

```
const FDataflowSimulationProxy * UDeformableSolverComponent::GetSimulationProxy() const
```

Применяет унарный оператор & к FleshSolverProxy и возвращает результат.

AST · строки 92–92

```
92 Возвращает &FleshSolverProxy
```

<a id="sym-221359"></a>

## UDeformableSolverComponent::BuildSimulationProxy

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableSolverComponent.h, строка 93 · prototype

```
void UDeformableSolverComponent::BuildSimulationProxy()
```

[Разбор связанной реализации](symbols-0222.md#sym-221011)

<a id="sym-221360"></a>

## UDeformableSolverComponent::ResetSimulationProxy

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableSolverComponent.h, строка 94 · prototype

```
void UDeformableSolverComponent::ResetSimulationProxy()
```

[Разбор связанной реализации](symbols-0222.md#sym-221012)

<a id="sym-221361"></a>

## UDeformableSolverComponent::WriteToSimulation

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableSolverComponent.h, строка 95 · prototype

```
void UDeformableSolverComponent::WriteToSimulation(const float DeltaTime,const bool bAsyncTask)
```

[Разбор связанной реализации](symbols-0222.md#sym-221016)

<a id="sym-221362"></a>

## UDeformableSolverComponent::ReadFromSimulation

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableSolverComponent.h, строка 96 · prototype

```
void UDeformableSolverComponent::ReadFromSimulation(const float DeltaTime,const bool bAsyncTask)
```

[Разбор связанной реализации](symbols-0222.md#sym-221017)

<a id="sym-221363"></a>

## UDeformableSolverComponent::ReadRestartData

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableSolverComponent.h, строка 97 · prototype

```
void UDeformableSolverComponent::ReadRestartData()
```

[Разбор связанной реализации](symbols-0222.md#sym-221018)

<a id="sym-221364"></a>

## UDeformableSolverComponent::CanEditChange

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableSolverComponent.h, строка 102 · prototype

```
bool UDeformableSolverComponent::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0222.md#sym-221019)

<a id="sym-221365"></a>

## UDeformableSolverComponent::ShouldCreatePhysicsState

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableSolverComponent.h, строка 107 · function

```
bool UDeformableSolverComponent::ShouldCreatePhysicsState() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 107–107

```
107 Возвращает true
```

<a id="sym-221366"></a>

## UDeformableSolverComponent::BeginPlay

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableSolverComponent.h, строка 108 · prototype

```
void UDeformableSolverComponent::BeginPlay()
```

[Разбор связанной реализации](symbols-0222.md#sym-221007)

<a id="sym-221367"></a>

## UDeformableSolverComponent::EndPlay

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableSolverComponent.h, строка 109 · prototype

```
void UDeformableSolverComponent::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

[Разбор связанной реализации](symbols-0222.md#sym-221009)

<a id="sym-221368"></a>

## UDeformableSolverComponent::TickComponent

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableSolverComponent.h, строка 110 · prototype

```
void UDeformableSolverComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-0222.md#sym-221008)

<a id="sym-221369"></a>

## UDeformableSolverComponent::GameThreadAccess

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableSolverComponent.h, строка 114 · prototype

```
FDeformableSolver::FGameThreadAccess UDeformableSolverComponent::GameThreadAccess()
```

[Разбор связанной реализации](symbols-0222.md#sym-221002)

Комментарий исходника

```
Game thread access to the solver proxy
```

<a id="sym-221370"></a>

## UDeformableSolverComponent::PhysicsThreadAccess

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableSolverComponent.h, строка 117 · prototype

```
FDeformableSolver::FPhysicsThreadAccess UDeformableSolverComponent::PhysicsThreadAccess()
```

[Разбор связанной реализации](symbols-0222.md#sym-221003)

Комментарий исходника

```
Physics thread access to the solver proxy
```

<a id="sym-221371"></a>

## UDeformableSolverComponent::IsSimulating

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableSolverComponent.h, строка 119 · prototype

```
bool UDeformableSolverComponent::IsSimulating(UDeformablePhysicsComponent *) const
```

[Разбор связанной реализации](symbols-0222.md#sym-221005)

<a id="sym-221372"></a>

## UDeformableSolverComponent::IsSimulatable

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableSolverComponent.h, строка 120 · prototype

```
bool UDeformableSolverComponent::IsSimulatable() const
```

[Разбор связанной реализации](symbols-0222.md#sym-221004)

<a id="sym-221373"></a>

## UDeformableSolverComponent::AddDeformableProxy

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableSolverComponent.h, строка 121 · prototype

```
void UDeformableSolverComponent::AddDeformableProxy(UDeformablePhysicsComponent * InComponent)
```

[Разбор связанной реализации](symbols-0222.md#sym-221014)

<a id="sym-221374"></a>

## UDeformableSolverComponent::RemoveDeformableProxy

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableSolverComponent.h, строка 122 · prototype

```
void UDeformableSolverComponent::RemoveDeformableProxy(UDeformablePhysicsComponent * InComponent)
```

[Разбор связанной реализации](symbols-0222.md#sym-221013)

<a id="sym-221375"></a>

## UDeformableSolverComponent::Simulate

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableSolverComponent.h, строка 123 · prototype

```
void UDeformableSolverComponent::Simulate(float DeltaTime)
```

[Разбор связанной реализации](symbols-0222.md#sym-221015)

<a id="sym-221376"></a>

## UDeformableSolverComponent::SetSimulationTicking

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableSolverComponent.h, строка 124 · function

```
void UDeformableSolverComponent::SetSimulationTicking(const bool InSimulationTicking)
```

Выполняет присваивание bSimulationTicking из InSimulationTicking. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 124–124

```
124 Записывает в bSimulationTicking значение InSimulationTicking
```

<a id="sym-221377"></a>

## UDeformableSolverComponent::UpdateDeformableEndTickState

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableSolverComponent.h, строка 127 · prototype

```
void UDeformableSolverComponent::UpdateDeformableEndTickState(bool bRegister)
```

[Разбор связанной реализации](symbols-0222.md#sym-221006)

Комментарий исходника

```
Callback to trigger the deformable update after the simulation
```

<a id="sym-221378"></a>

## UDeformableSolverComponent::ResetSimulationProperties

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableSolverComponent.h, строка 131 · prototype

```
void UDeformableSolverComponent::ResetSimulationProperties(const FSolverTimingGroup & TimingGroup,const FSolverEvolutionGroup & EvolutionGroup,FSolverCollisionsGroup CollisionsGroup,FSolverConstraintsGroup ConstraintsGroup,FSolverForcesGroup ForcesGroup,FSolverDebuggingGroup DebuggingGroup,FSolverMuscleActivationGroup MuscleActivationGroup)
```

[Разбор связанной реализации](symbols-0222.md#sym-221010)

Комментарий исходника

```
Stop the simulation, and keep the cloth in its last pose.
```

<a id="sym-221379"></a>

## UDeformableSolverComponent::CustomizeDetails

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableSolverComponent.h, строка 168 · prototype

```
void UDeformableSolverComponent::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0221.md#sym-221000)

<a id="sym-221380"></a>

## FSolverForcesGroup::FSolverForcesGroup

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableSolverGroups.h, строка 232 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FSolverForcesGroup::FSolverForcesGroup()
```

Явное объявление · строки 232–232

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-221381"></a>

## FSolverForcesGroup::FSolverForcesGroup

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableSolverGroups.h, строка 233 · prototype

```
FSolverForcesGroup::FSolverForcesGroup(const FSolverForcesGroup &)
```

Явное объявление · строки 233–233

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-221382"></a>

## FSolverForcesGroup::FSolverForcesGroup

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableSolverGroups.h, строка 234 · prototype

```
FSolverForcesGroup::FSolverForcesGroup(FSolverForcesGroup &&)
```

Явное объявление · строки 234–234

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-221383"></a>

## FSolverForcesGroup::operator =

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableSolverGroups.h, строка 235 · prototype

```
FSolverForcesGroup & FSolverForcesGroup::operator =(const FSolverForcesGroup &)
```

Явное объявление · строки 235–235

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-221384"></a>

## FSolverForcesGroup::operator =

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableSolverGroups.h, строка 236 · prototype

```
FSolverForcesGroup & FSolverForcesGroup::operator =(FSolverForcesGroup &&)
```

Явное объявление · строки 236–236

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-221385"></a>

## FSolverMuscleActivationGroup::SetDoLengthBasedMuscleActivation

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableSolverGroups.h, строка 254 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void FSolverMuscleActivationGroup::SetDoLengthBasedMuscleActivation(bool bInDoMuscleActivation)
```

Выполняет присваивание bDoMuscleActivation из bInDoMuscleActivation. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 254–254

```
254 Записывает в bDoMuscleActivation значение bInDoMuscleActivation
```

<a id="sym-221386"></a>

## FSolverMuscleActivationGroup::GetDoLengthBasedMuscleActivation

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableSolverGroups.h, строка 255 · function

```
bool FSolverMuscleActivationGroup::GetDoLengthBasedMuscleActivation() const
```

AST · строки 255–255

```
255 Возвращает bDoMuscleActivation
```

<a id="sym-221387"></a>

## FSolverMuscleActivationGroup::FSolverMuscleActivationGroup

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableSolverGroups.h, строка 256 · prototype

```
FSolverMuscleActivationGroup::FSolverMuscleActivationGroup()
```

Явное объявление · строки 256–256

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-221388"></a>

## FSolverMuscleActivationGroup::~FSolverMuscleActivationGroup

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableSolverGroups.h, строка 257 · prototype

```
FSolverMuscleActivationGroup::~FSolverMuscleActivationGroup()
```

Явное объявление · строки 257–257

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-221389"></a>

## FSolverMuscleActivationGroup::FSolverMuscleActivationGroup

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableSolverGroups.h, строка 258 · prototype

```
FSolverMuscleActivationGroup::FSolverMuscleActivationGroup(const FSolverMuscleActivationGroup &)
```

Явное объявление · строки 258–258

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-221390"></a>

## FSolverMuscleActivationGroup::FSolverMuscleActivationGroup

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableSolverGroups.h, строка 259 · prototype

```
FSolverMuscleActivationGroup::FSolverMuscleActivationGroup(FSolverMuscleActivationGroup &&)
```

Явное объявление · строки 259–259

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-221391"></a>

## FSolverMuscleActivationGroup::operator =

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableSolverGroups.h, строка 260 · prototype

```
FSolverMuscleActivationGroup & FSolverMuscleActivationGroup::operator =(const FSolverMuscleActivationGroup &)
```

Явное объявление · строки 260–260

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-221392"></a>

## FSolverMuscleActivationGroup::operator =

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableSolverGroups.h, строка 261 · prototype

```
FSolverMuscleActivationGroup & FSolverMuscleActivationGroup::operator =(FSolverMuscleActivationGroup &&)
```

Явное объявление · строки 261–261

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-221393"></a>

## FParallelDeformableTask::FParallelDeformableTask

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableSolverThreading.h, строка 20 · function

```
FParallelDeformableTask::FParallelDeformableTask(UDeformableSolverComponent * InDeformableSolverComponent,float InDeltaTime)
```

AST · строки 20–24

```
21 Инициализирует — : DeformableSolverComponent(InDeformableSolverComponent) , DeltaTime(InDeltaTime)
23 Пустое тело функции.
```

<a id="sym-221394"></a>

## FParallelDeformableTask::GetStatId

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableSolverThreading.h, строка 26 · function

```
TStatId FParallelDeformableTask::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FParallelDeformableTask, STATGROUP_TaskGraphTasks. Сам вызов записан как отдельная инструкция.

AST · строки 26–29

```
28 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FParallelDeformableTask, STATGROUP_TaskGraphTasks)
```

<a id="sym-221395"></a>

## FParallelDeformableTask::GetDesiredThread

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableSolverThreading.h, строка 31 · prototype

```
ENamedThreads::Type FParallelDeformableTask::GetDesiredThread()
```

[Разбор связанной реализации](symbols-0222.md#sym-221022)

<a id="sym-221396"></a>

## FParallelDeformableTask::GetSubsequentsMode

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableSolverThreading.h, строка 33 · prototype

```
ESubsequentsMode::Type FParallelDeformableTask::GetSubsequentsMode()
```

[Разбор связанной реализации](symbols-0222.md#sym-221023)

<a id="sym-221397"></a>

## FParallelDeformableTask::DoTask

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableSolverThreading.h, строка 35 · prototype

```
void FParallelDeformableTask::DoTask(ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

[Разбор связанной реализации](symbols-0222.md#sym-221021)

<a id="sym-221398"></a>

## FDeformableEndTickFunction::GENERATED_USTRUCT_BODY

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableSolverThreading.h, строка 45 · prototype

```
FDeformableEndTickFunction::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-221399"></a>

## FDeformableEndTickFunction::ExecuteTick

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableSolverThreading.h, строка 56 · prototype

```
void FDeformableEndTickFunction::ExecuteTick(float DeltaTime,enum ELevelTick TickType,ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

[Разбор связанной реализации](symbols-0222.md#sym-221024)

Комментарий исходника

```
Abstract function to execute the tick.
@param DeltaTime - frame time to advance, in seconds.
@param TickType - kind of tick for this frame.
@param CurrentThread - thread we are executing on, useful to pass along as new tasks are created.
@param MyCompletionGraphEvent - completion event for this task. Useful for holding the completetion of this task until certain child tasks are complete.
```

<a id="sym-221400"></a>

## FDeformableEndTickFunction::DiagnosticMessage

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableSolverThreading.h, строка 58 · prototype

```
FString FDeformableEndTickFunction::DiagnosticMessage()
```

[Разбор связанной реализации](symbols-0222.md#sym-221025)

Комментарий исходника

```
Abstract function to describe this tick. Used to print messages about illegal cycles in the dependency graph.
```

<a id="sym-221401"></a>

## FDeformableEndTickFunction::DiagnosticContext

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableSolverThreading.h, строка 60 · prototype

```
FName FDeformableEndTickFunction::DiagnosticContext(bool bDetailed)
```

[Разбор связанной реализации](symbols-0222.md#sym-221026)

Комментарий исходника

```
Function used to describe this tick for active tick reporting. *
```

<a id="sym-221402"></a>

## FFleshSimulationSpaceGroup::GENERATED_USTRUCT_BODY

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableTetrahedralComponent.h, строка 43 · prototype

```
FFleshSimulationSpaceGroup::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-221403"></a>

## FBodyForcesGroup::GENERATED_USTRUCT_BODY

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableTetrahedralComponent.h, строка 68 · prototype

```
FBodyForcesGroup::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-221404"></a>

## UDeformableTetrahedralComponent::~UDeformableTetrahedralComponent

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableTetrahedralComponent.h, строка 97 · prototype

```
UDeformableTetrahedralComponent::~UDeformableTetrahedralComponent()
```

[Разбор связанной реализации](symbols-0222.md#sym-221029)

<a id="sym-221405"></a>

## UDeformableTetrahedralComponent::BeginPlay

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableTetrahedralComponent.h, строка 100 · prototype

```
void UDeformableTetrahedralComponent::BeginPlay()
```

[Разбор связанной реализации](symbols-0222.md#sym-221048)

Комментарий исходника

```
USceneComponent Interface
```

<a id="sym-221406"></a>

## UDeformableTetrahedralComponent::OnRegister

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableTetrahedralComponent.h, строка 101 · prototype

```
void UDeformableTetrahedralComponent::OnRegister()
```

[Разбор связанной реализации](symbols-0222.md#sym-221031)

<a id="sym-221407"></a>

## UDeformableTetrahedralComponent::TickComponent

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableTetrahedralComponent.h, строка 102 · prototype

```
void UDeformableTetrahedralComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-0222.md#sym-221049)

<a id="sym-221408"></a>

## UDeformableTetrahedralComponent::CalcBounds

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableTetrahedralComponent.h, строка 103 · prototype

```
FBoxSphereBounds UDeformableTetrahedralComponent::CalcBounds(const FTransform & LocalToWorld) const
```

[Разбор связанной реализации](symbols-0222.md#sym-221046)

<a id="sym-221409"></a>

## UDeformableTetrahedralComponent::UpdateLocalBounds

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableTetrahedralComponent.h, строка 104 · prototype

```
void UDeformableTetrahedralComponent::UpdateLocalBounds()
```

[Разбор связанной реализации](symbols-0222.md#sym-221045)

<a id="sym-221410"></a>

## UDeformableTetrahedralComponent::EndPlay

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableTetrahedralComponent.h, строка 105 · prototype

```
void UDeformableTetrahedralComponent::EndPlay(const EEndPlayReason::Type ReasonEnd)
```

[Разбор связанной реализации](symbols-0222.md#sym-221032)

<a id="sym-221411"></a>

## UDeformableTetrahedralComponent::Invalidate

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableTetrahedralComponent.h, строка 106 · prototype

```
void UDeformableTetrahedralComponent::Invalidate()
```

[Разбор связанной реализации](symbols-0222.md#sym-221030)

<a id="sym-221412"></a>

## UDeformableTetrahedralComponent::GetGPUBufferManager

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableTetrahedralComponent.h, строка 112 · function

```
Chaos::Softs::FChaosFleshDeformableGPUManager & UDeformableTetrahedralComponent::GetGPUBufferManager()
```

Границы Ctags · строки 112–112

```
112 Возвращает GPUBufferManager
```

<a id="sym-221413"></a>

## UDeformableTetrahedralComponent::NewProxy

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableTetrahedralComponent.h, строка 115 · prototype

```
FThreadingProxy * UDeformableTetrahedralComponent::NewProxy()
```

[Разбор связанной реализации](symbols-0222.md#sym-221034)

Комментарий исходника

```
Simulation Interface
```

<a id="sym-221414"></a>

## UDeformableTetrahedralComponent::NewDeformableData

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableTetrahedralComponent.h, строка 116 · prototype

```
FDataMapValue UDeformableTetrahedralComponent::NewDeformableData()
```

[Разбор связанной реализации](symbols-0222.md#sym-221035)

<a id="sym-221415"></a>

## UDeformableTetrahedralComponent::UpdateFromSimulation

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableTetrahedralComponent.h, строка 117 · prototype

```
void UDeformableTetrahedralComponent::UpdateFromSimulation(const FDataMapValue * SimulationBuffer)
```

[Разбор связанной реализации](symbols-0222.md#sym-221041)

<a id="sym-221416"></a>

## UDeformableTetrahedralComponent::WriteRestartDataToSimulation

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableTetrahedralComponent.h, строка 118 · prototype

```
FDataMapValue UDeformableTetrahedralComponent::WriteRestartDataToSimulation()
```

[Разбор связанной реализации](symbols-0222.md#sym-221044)

<a id="sym-221417"></a>

## UDeformableTetrahedralComponent::SetRestCollection

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableTetrahedralComponent.h, строка 122 · prototype

```
void UDeformableTetrahedralComponent::SetRestCollection(const UFleshAsset * InRestCollection)
```

[Разбор связанной реализации](symbols-0222.md#sym-221033)

Комментарий исходника

```
RestCollection
```

<a id="sym-221418"></a>

## UDeformableTetrahedralComponent::GetRestCollection

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableTetrahedralComponent.h, строка 125 · function

```
const UFleshAsset * UDeformableTetrahedralComponent::GetRestCollection() const
```

AST · строки 125–125

```
125 Возвращает RestCollection
```

<a id="sym-221419"></a>

## UDeformableTetrahedralComponent::ResetDynamicCollection

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableTetrahedralComponent.h, строка 128 · prototype

```
void UDeformableTetrahedralComponent::ResetDynamicCollection()
```

[Разбор связанной реализации](symbols-0222.md#sym-221047)

Комментарий исходника

```
DynamicCollection
```

<a id="sym-221420"></a>

## UDeformableTetrahedralComponent::GetDynamicCollection

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableTetrahedralComponent.h, строка 129 · function

```
UFleshDynamicAsset * UDeformableTetrahedralComponent::GetDynamicCollection()
```

AST · строки 129–129

```
129 Возвращает DynamicCollection
```

<a id="sym-221421"></a>

## UDeformableTetrahedralComponent::GetDynamicCollection

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableTetrahedralComponent.h, строка 130 · function

```
const UFleshDynamicAsset * UDeformableTetrahedralComponent::GetDynamicCollection() const
```

AST · строки 130–130

```
130 Возвращает DynamicCollection
```

<a id="sym-221422"></a>

## UDeformableTetrahedralComponent::ResetSimulationCollection

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableTetrahedralComponent.h, строка 133 · prototype

```
void UDeformableTetrahedralComponent::ResetSimulationCollection()
```

Комментарий исходника

```
SimulationCollection
```

<a id="sym-221423"></a>

## UDeformableTetrahedralComponent::GetSimulationCollection

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableTetrahedralComponent.h, строка 134 · function

```
USimulationAsset * UDeformableTetrahedralComponent::GetSimulationCollection()
```

AST · строки 134–134

```
134 Возвращает SimulationCollection
```

<a id="sym-221424"></a>

## UDeformableTetrahedralComponent::GetSimulationCollection

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableTetrahedralComponent.h, строка 135 · function

```
const USimulationAsset * UDeformableTetrahedralComponent::GetSimulationCollection() const
```

AST · строки 135–135

```
135 Возвращает SimulationCollection
```

<a id="sym-221425"></a>

## UDeformableTetrahedralComponent::GetSkeletalMeshBindingPositions

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableTetrahedralComponent.h, строка 139 · prototype

```
TArray<FVector> UDeformableTetrahedralComponent::GetSkeletalMeshBindingPositions(const USkeletalMesh * InSkeletalMesh) const
```

[Разбор связанной реализации](symbols-0222.md#sym-221056)

Комментарий исходника

```
@deprecated Use GetSkeletalMeshEmbeddedPositions() instead.
```

<a id="sym-221426"></a>

## UDeformableTetrahedralComponent::GetGeometryCachePositions

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableTetrahedralComponent.h, строка 142 · prototype

```
TArray<FVector3f> UDeformableTetrahedralComponent::GetGeometryCachePositions(const USkeletalMesh * SkeletalMesh) const
```

[Разбор связанной реализации](symbols-0222.md#sym-221057)

Комментарий исходника

```
~ Begin IDataflowGeometryCachable Interface
```

<a id="sym-221427"></a>

## UDeformableTetrahedralComponent::GetGeometryCachePositions

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableTetrahedralComponent.h, строка 143 · prototype

```
TArray<FVector3f> UDeformableTetrahedralComponent::GetGeometryCachePositions(const UStaticMesh * StaticMesh) const
```

[Разбор связанной реализации](symbols-0222.md#sym-221058)

<a id="sym-221428"></a>

## UDeformableTetrahedralComponent::GetMeshImportVertexMap

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableTetrahedralComponent.h, строка 145 · prototype

```
TOptional<TArray<int32>> UDeformableTetrahedralComponent::GetMeshImportVertexMap(const USkinnedAsset & SkinnedMeshAsset) const
```

[Разбор связанной реализации](symbols-0222.md#sym-221059)

<a id="sym-221429"></a>

## UDeformableTetrahedralComponent::IsSkeletalMeshAnimationCompatible

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableTetrahedralComponent.h, строка 147 · prototype

```
bool UDeformableTetrahedralComponent::IsSkeletalMeshAnimationCompatible(const USkeletalMeshComponent * SkeletalMeshComponent) const
```

[Разбор связанной реализации](symbols-0222.md#sym-221060)

<a id="sym-221430"></a>

## UDeformableTetrahedralComponent::SetMaterial

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableTetrahedralComponent.h, строка 150 · function

```
void UDeformableTetrahedralComponent::SetMaterial(int32 Index,UMaterialInterface * InMaterial)
```

Выполняет присваивание Material из InMaterial. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 150–153

```
152 Записывает в Material значение InMaterial
```

<a id="sym-221431"></a>

## UDeformableTetrahedralComponent::GetSkeletalMeshEmbeddedPositions

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableTetrahedralComponent.h, строка 162 · prototype

```
TArray<FVector> UDeformableTetrahedralComponent::GetSkeletalMeshEmbeddedPositions(const ChaosDeformableBindingOption Format,const FTransform TargetDeformationSkeletonOffset,const FName TargetBone="",const float SimulationBlendWeight=1.f) const
```

[Разбор связанной реализации](symbols-0222.md#sym-221061)

Комментарий исходника

```
Get the current positions of the transformation hierarchy from \c TargetDeformationSkeleton,
deformed by the tetrahedral mesh.  Results can be in world space postions/deltas, component space
positions/deltas, or bone space positions/deltas.  If a bone space is desired \p TargetBone
must indicate which bone to use. TargetDeformationSkeletonOffset is an offset transform that moves 
the \c TargetDeformationSkeleton to be co-located with the flesh mesh.
```

<a id="sym-221432"></a>

## UDeformableTetrahedralComponent::GetSimSpaceBoneNameOptions

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableTetrahedralComponent.h, строка 197 · prototype

```
TArray<FString> UDeformableTetrahedralComponent::GetSimSpaceBoneNameOptions() const
```

[Разбор связанной реализации](symbols-0222.md#sym-221038)

Комментарий исходника

```
Returns a list of bone names from the currently selected skeletal mesh.
```

<a id="sym-221433"></a>

## UDeformableTetrahedralComponent::UpdateSimSpaceTransformIndex

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableTetrahedralComponent.h, строка 202 · prototype

```
bool UDeformableTetrahedralComponent::UpdateSimSpaceTransformIndex()
```

[Разбор связанной реализации](symbols-0222.md#sym-221039)

Комментарий исходника

```
! Update \c SimSpaceSkeletalMesh and \c SimSpaceTransformIndex according to
! \c RestCollection->TargetSkeletalMesh and SimSpaceBoneName.
! \ret \c true if a valid sim space transform is found.
```

<a id="sym-221434"></a>

## UDeformableTetrahedralComponent::GetSimSpaceRestTransform

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableTetrahedralComponent.h, строка 206 · prototype

```
FTransform UDeformableTetrahedralComponent::GetSimSpaceRestTransform() const
```

[Разбор связанной реализации](symbols-0222.md#sym-221040)

Комментарий исходника

```
! Return the rest transform to be used as the simulation space.
! \c UpdateSimSpaceTransformIndex() must be called prior to calling this function.
```

<a id="sym-221435"></a>

## UDeformableTetrahedralComponent::RenderProceduralMesh

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableTetrahedralComponent.h, строка 221 · prototype

```
void UDeformableTetrahedralComponent::RenderProceduralMesh()
```

[Разбор связанной реализации](symbols-0222.md#sym-221051)

<a id="sym-221436"></a>

## UDeformableTetrahedralComponent::ResetProceduralMesh

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableTetrahedralComponent.h, строка 222 · prototype

```
void UDeformableTetrahedralComponent::ResetProceduralMesh()
```

[Разбор связанной реализации](symbols-0222.md#sym-221050)

<a id="sym-221437"></a>

## UDeformableTetrahedralComponent::GetSkeletalMeshEmbeddedPositionsInternal

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableTetrahedralComponent.h, строка 229 · prototype

```
TArray<FVector> UDeformableTetrahedralComponent::GetSkeletalMeshEmbeddedPositionsInternal(const ChaosDeformableBindingOption Format,const FTransform TargetDeformationSkeletonOffset,const FName TargetBone="",const float SimulationBlendWeight=1.f,TArray<bool> * OutInfluence=nullptr) const
```

[Разбор связанной реализации](symbols-0222.md#sym-221062)

<a id="sym-221438"></a>

## UDeformableTetrahedralComponent::GetEmbeddedPositionsInternal

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableTetrahedralComponent.h, строка 230 · prototype

```
TArray<FVector> UDeformableTetrahedralComponent::GetEmbeddedPositionsInternal(const TArray<FVector> & InPositions,const FName SkeletalMeshName,const float SimulationBlendWeight=1.f,TArray<bool> * OutInfluence=nullptr) const
```

[Разбор связанной реализации](symbols-0222.md#sym-221063)

<a id="sym-221439"></a>

## UDeformableTetrahedralComponent::GetSkeletalMeshBindingPositionsInternal

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableTetrahedralComponent.h, строка 231 · prototype

```
TArray<FVector> UDeformableTetrahedralComponent::GetSkeletalMeshBindingPositionsInternal(const USkeletalMesh * InSkeletalMesh,TArray<bool> * OutInfluence=nullptr) const
```

[Разбор связанной реализации](symbols-0222.md#sym-221067)

<a id="sym-221440"></a>

## UDeformableTetrahedralComponent::DebugDrawSkeletalMeshBindingPositions

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableTetrahedralComponent.h, строка 232 · prototype

```
void UDeformableTetrahedralComponent::DebugDrawSkeletalMeshBindingPositions() const
```

[Разбор связанной реализации](symbols-0222.md#sym-221054)

<a id="sym-221441"></a>

## FChaosEngineDeformableCVarParams::IsDebugDrawingEnabled

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosDeformableTypes.h, строка 41 · function

```
bool FChaosEngineDeformableCVarParams::IsDebugDrawingEnabled()
```

AST · строки 41–49

```
43 Ветка препроцессора — #if WITH_EDITOR
45   Возвращает Chaos::FDebugDrawQueue::GetInstance().IsDebugDrawingEnabled()
46   Ветка препроцессора — #else
47     Возвращает false
```

<a id="sym-221442"></a>

## Chaos::Softs::FChaosFleshDeformableGPUManager::FBindingsBuffer::FBindingsBuffer

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosFleshDeformerBufferManager.h, строка 19 · prototype

```
Chaos::Softs::FChaosFleshDeformableGPUManager::FBindingsBuffer::FBindingsBuffer()
```

[Разбор связанной реализации](symbols-0222.md#sym-221078)

<a id="sym-221443"></a>

## Chaos::Softs::FChaosFleshDeformableGPUManager::FBindingsBuffer::~FBindingsBuffer

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosFleshDeformerBufferManager.h, строка 20 · prototype

```
Chaos::Softs::FChaosFleshDeformableGPUManager::FBindingsBuffer::~FBindingsBuffer()
```

[Разбор связанной реализации](symbols-0222.md#sym-221079)

<a id="sym-221444"></a>

## Chaos::Softs::FChaosFleshDeformableGPUManager::FBindingsBuffer::SetOwnerName

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosFleshDeformerBufferManager.h, строка 22 · prototype

```
void Chaos::Softs::FChaosFleshDeformableGPUManager::FBindingsBuffer::SetOwnerName(const FName & OwnerName)
```

[Разбор связанной реализации](symbols-0222.md#sym-221081)

<a id="sym-221445"></a>

## Chaos::Softs::FChaosFleshDeformableGPUManager::FBindingsBuffer::InitData

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosFleshDeformerBufferManager.h, строка 25 · prototype

```
bool Chaos::Softs::FChaosFleshDeformableGPUManager::FBindingsBuffer::InitData(const TManagedArrayAccessor<FIntVector4> * ParentsArray,const TManagedArrayAccessor<FVector4f> * WeightsArray,const TManagedArrayAccessor<FVector3f> * OffsetArray,const TManagedArrayAccessor<float> * MaskArray,const TManagedArray<FVector3f> * RestVerticesArray,const TManagedArray<FVector3f> * VerticesArray)
```

[Разбор связанной реализации](symbols-0222.md#sym-221082)

Комментарий исходника

```
Initialize GPU buffers.
```

<a id="sym-221446"></a>

## Chaos::Softs::FChaosFleshDeformableGPUManager::FBindingsBuffer::UpdateVertices

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosFleshDeformerBufferManager.h, строка 31 · prototype

```
bool Chaos::Softs::FChaosFleshDeformableGPUManager::FBindingsBuffer::UpdateVertices(const TArray<FVector3f> & DenseVertex)
```

[Разбор связанной реализации](symbols-0222.md#sym-221083)

Комментарий исходника

```
Update local sparse vertices buffer from dense vertices, and uploads to GPU.
Returns \c true if \p DenseVertex differs from prior values.
```

<a id="sym-221447"></a>

## Chaos::Softs::FChaosFleshDeformableGPUManager::FBindingsBuffer::GetRestVerticesBuffer

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosFleshDeformerBufferManager.h, строка 33 · function

```
UE::ChaosDeformable::FFloatArrayBufferWithSRV & Chaos::Softs::FChaosFleshDeformableGPUManager::FBindingsBuffer::GetRestVerticesBuffer()
```

Границы Ctags · строки 33–33

```
33 Возвращает RestVerticesBuffer
```

<a id="sym-221448"></a>

## Chaos::Softs::FChaosFleshDeformableGPUManager::FBindingsBuffer::GetRestVerticesBuffer

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosFleshDeformerBufferManager.h, строка 34 · function

```
const UE::ChaosDeformable::FFloatArrayBufferWithSRV & Chaos::Softs::FChaosFleshDeformableGPUManager::FBindingsBuffer::GetRestVerticesBuffer() const
```

Границы Ctags · строки 34–34

```
34 Возвращает RestVerticesBuffer
```

<a id="sym-221449"></a>

## Chaos::Softs::FChaosFleshDeformableGPUManager::FBindingsBuffer::GetVerticesBuffer

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosFleshDeformerBufferManager.h, строка 36 · function

```
UE::ChaosDeformable::FFloatArrayBufferWithSRV & Chaos::Softs::FChaosFleshDeformableGPUManager::FBindingsBuffer::GetVerticesBuffer()
```

Границы Ctags · строки 36–36

```
36 Возвращает VerticesBuffer
```

<a id="sym-221450"></a>

## Chaos::Softs::FChaosFleshDeformableGPUManager::FBindingsBuffer::GetVerticesBuffer

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosFleshDeformerBufferManager.h, строка 37 · function

```
const UE::ChaosDeformable::FFloatArrayBufferWithSRV & Chaos::Softs::FChaosFleshDeformableGPUManager::FBindingsBuffer::GetVerticesBuffer() const
```

Границы Ctags · строки 37–37

```
37 Возвращает VerticesBuffer
```

<a id="sym-221451"></a>

## Chaos::Softs::FChaosFleshDeformableGPUManager::FBindingsBuffer::GetParentsBuffer

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosFleshDeformerBufferManager.h, строка 39 · function

```
UE::ChaosDeformable::FIndexArrayBufferWithSRV & Chaos::Softs::FChaosFleshDeformableGPUManager::FBindingsBuffer::GetParentsBuffer()
```

Границы Ctags · строки 39–39

```
39 Возвращает ParentsBuffer
```

<a id="sym-221452"></a>

## Chaos::Softs::FChaosFleshDeformableGPUManager::FBindingsBuffer::GetParentsBuffer

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosFleshDeformerBufferManager.h, строка 40 · function

```
const UE::ChaosDeformable::FIndexArrayBufferWithSRV & Chaos::Softs::FChaosFleshDeformableGPUManager::FBindingsBuffer::GetParentsBuffer() const
```

Границы Ctags · строки 40–40

```
40 Возвращает ParentsBuffer
```

<a id="sym-221453"></a>

## Chaos::Softs::FChaosFleshDeformableGPUManager::FBindingsBuffer::GetVertsToParentsBuffer

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosFleshDeformerBufferManager.h, строка 42 · function

```
UE::ChaosDeformable::FIndexArrayBufferWithSRV & Chaos::Softs::FChaosFleshDeformableGPUManager::FBindingsBuffer::GetVertsToParentsBuffer()
```

Границы Ctags · строки 42–42

```
42 Возвращает VertsToParentsBuffer
```

<a id="sym-221454"></a>

## Chaos::Softs::FChaosFleshDeformableGPUManager::FBindingsBuffer::GetVertsToParentsBuffer

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosFleshDeformerBufferManager.h, строка 43 · function

```
const UE::ChaosDeformable::FIndexArrayBufferWithSRV & Chaos::Softs::FChaosFleshDeformableGPUManager::FBindingsBuffer::GetVertsToParentsBuffer() const
```

Границы Ctags · строки 43–43

```
43 Возвращает VertsToParentsBuffer
```

<a id="sym-221455"></a>

## Chaos::Softs::FChaosFleshDeformableGPUManager::FBindingsBuffer::GetWeightsBuffer

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosFleshDeformerBufferManager.h, строка 45 · function

```
UE::ChaosDeformable::FHalfArrayBufferWithSRV & Chaos::Softs::FChaosFleshDeformableGPUManager::FBindingsBuffer::GetWeightsBuffer()
```

Границы Ctags · строки 45–45

```
45 Возвращает WeightsBuffer
```

<a id="sym-221456"></a>

## Chaos::Softs::FChaosFleshDeformableGPUManager::FBindingsBuffer::GetWeightsBuffer

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosFleshDeformerBufferManager.h, строка 46 · function

```
const UE::ChaosDeformable::FHalfArrayBufferWithSRV & Chaos::Softs::FChaosFleshDeformableGPUManager::FBindingsBuffer::GetWeightsBuffer() const
```

Границы Ctags · строки 46–46

```
46 Возвращает WeightsBuffer
```

<a id="sym-221457"></a>

## Chaos::Softs::FChaosFleshDeformableGPUManager::FBindingsBuffer::GetOffsetsBuffer

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosFleshDeformerBufferManager.h, строка 48 · function

```
UE::ChaosDeformable::FHalfArrayBufferWithSRV & Chaos::Softs::FChaosFleshDeformableGPUManager::FBindingsBuffer::GetOffsetsBuffer()
```

Границы Ctags · строки 48–48

```
48 Возвращает OffsetsBuffer
```

<a id="sym-221458"></a>

## Chaos::Softs::FChaosFleshDeformableGPUManager::FBindingsBuffer::GetOffsetsBuffer

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosFleshDeformerBufferManager.h, строка 49 · function

```
const UE::ChaosDeformable::FHalfArrayBufferWithSRV & Chaos::Softs::FChaosFleshDeformableGPUManager::FBindingsBuffer::GetOffsetsBuffer() const
```

Границы Ctags · строки 49–49

```
49 Возвращает OffsetsBuffer
```

<a id="sym-221459"></a>

## Chaos::Softs::FChaosFleshDeformableGPUManager::FBindingsBuffer::GetMaskBuffer

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosFleshDeformerBufferManager.h, строка 51 · function

```
UE::ChaosDeformable::FHalfArrayBufferWithSRV & Chaos::Softs::FChaosFleshDeformableGPUManager::FBindingsBuffer::GetMaskBuffer()
```

Границы Ctags · строки 51–51

```
51 Возвращает MaskBuffer
```

<a id="sym-221460"></a>

## Chaos::Softs::FChaosFleshDeformableGPUManager::FBindingsBuffer::GetMaskBuffer

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosFleshDeformerBufferManager.h, строка 52 · function

```
const UE::ChaosDeformable::FHalfArrayBufferWithSRV & Chaos::Softs::FChaosFleshDeformableGPUManager::FBindingsBuffer::GetMaskBuffer() const
```

Границы Ctags · строки 52–52

```
52 Возвращает MaskBuffer
```

<a id="sym-221461"></a>

## Chaos::Softs::FChaosFleshDeformableGPUManager::FBindingsBuffer::UpdateSparseVertices

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosFleshDeformerBufferManager.h, строка 60 · prototype

```
bool Chaos::Softs::FChaosFleshDeformableGPUManager::FBindingsBuffer::UpdateSparseVertices(const TArray<FVector3f> & DenseVertexIn,TArray<FVector3f> & SparseVerticesIn) const
```

[Разбор связанной реализации](symbols-0222.md#sym-221084)

<a id="sym-221462"></a>

## Chaos::Softs::FChaosFleshDeformableGPUManager::FBindingsBuffer::InitCondensationMapping

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosFleshDeformerBufferManager.h, строка 66 · prototype

```
void Chaos::Softs::FChaosFleshDeformableGPUManager::FBindingsBuffer::InitCondensationMapping(const TManagedArrayAccessor<FIntVector4> & ParentsArray)
```

[Разбор связанной реализации](symbols-0222.md#sym-221085)

Комментарий исходника

```
Create a mapping that reduces the number of vertices referenced by the parents array,
and the vertices required by culling unreferenced vertices.
```

<a id="sym-221463"></a>

## Chaos::Softs::FChaosFleshDeformableGPUManager::FBindingsBuffer::DestroyGPUBuffers

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosFleshDeformerBufferManager.h, строка 69 · prototype

```
void Chaos::Softs::FChaosFleshDeformableGPUManager::FBindingsBuffer::DestroyGPUBuffers()
```

[Разбор связанной реализации](symbols-0222.md#sym-221080)

Комментарий исходника

```
Release GPU resources.
```

<a id="sym-221464"></a>

## Chaos::Softs::FChaosFleshDeformableGPUManager::FChaosFleshDeformableGPUManager

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosFleshDeformerBufferManager.h, строка 99 · prototype

```
Chaos::Softs::FChaosFleshDeformableGPUManager::FChaosFleshDeformableGPUManager()
```

[Разбор связанной реализации](symbols-0222.md#sym-221086)

<a id="sym-221465"></a>

## Chaos::Softs::FChaosFleshDeformableGPUManager::FChaosFleshDeformableGPUManager

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosFleshDeformerBufferManager.h, строка 100 · prototype

```
Chaos::Softs::FChaosFleshDeformableGPUManager::FChaosFleshDeformableGPUManager(UDeformableTetrahedralComponent * InComponent)
```

[Разбор связанной реализации](symbols-0222.md#sym-221087)

<a id="sym-221466"></a>

## Chaos::Softs::FChaosFleshDeformableGPUManager::~FChaosFleshDeformableGPUManager

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosFleshDeformerBufferManager.h, строка 101 · prototype

```
Chaos::Softs::FChaosFleshDeformableGPUManager::~FChaosFleshDeformableGPUManager()
```

[Разбор связанной реализации](symbols-0222.md#sym-221088)

<a id="sym-221467"></a>

## Chaos::Softs::FChaosFleshDeformableGPUManager::SetOwner

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosFleshDeformerBufferManager.h, строка 103 · prototype

```
void Chaos::Softs::FChaosFleshDeformableGPUManager::SetOwner(UDeformableTetrahedralComponent * InComponent)
```

[Разбор связанной реализации](symbols-0222.md#sym-221089)

<a id="sym-221468"></a>

## Chaos::Softs::FChaosFleshDeformableGPUManager::RegisterGPUBufferConsumer

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosFleshDeformerBufferManager.h, строка 106 · function

```
void Chaos::Softs::FChaosFleshDeformableGPUManager::RegisterGPUBufferConsumer(const void * ID) const
```

Передаёт управление GPUBufferConsumers.AddUnique с аргументами ID. Сам вызов записан как отдельная инструкция.

AST · строки 106–106

```
106 Вызывает GPUBufferConsumers.AddUnique(ID)
```

<a id="sym-221469"></a>

## Chaos::Softs::FChaosFleshDeformableGPUManager::UnRegisterGPUBufferConsumer

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosFleshDeformerBufferManager.h, строка 108 · prototype

```
void Chaos::Softs::FChaosFleshDeformableGPUManager::UnRegisterGPUBufferConsumer(const void * ID) const
```

[Разбор связанной реализации](symbols-0222.md#sym-221090)

Комментарий исходника

```
Remove a registered consumer.
```

<a id="sym-221470"></a>

## Chaos::Softs::FChaosFleshDeformableGPUManager::HasRegisteredGPUBufferConsumer

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosFleshDeformerBufferManager.h, строка 110 · function

```
bool Chaos::Softs::FChaosFleshDeformableGPUManager::HasRegisteredGPUBufferConsumer() const
```

AST · строки 110–110

```
110 Возвращает !GPUBufferConsumers.IsEmpty()
```

<a id="sym-221471"></a>

## Chaos::Softs::FChaosFleshDeformableGPUManager::InitGPUBindingsBuffer

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosFleshDeformerBufferManager.h, строка 113 · prototype

```
bool Chaos::Softs::FChaosFleshDeformableGPUManager::InitGPUBindingsBuffer(const void * ID,const FName MeshName,const int32 LodIndex,const bool ForceInit=false)
```

[Разбор связанной реализации](symbols-0222.md#sym-221092)

Комментарий исходника

```
Initialize the binding data for a render mesh. Will register \p ID as consumer. Returns success.
```

<a id="sym-221472"></a>

## Chaos::Softs::FChaosFleshDeformableGPUManager::HasGPUBindingsBuffer

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosFleshDeformerBufferManager.h, строка 115 · prototype

```
bool Chaos::Softs::FChaosFleshDeformableGPUManager::HasGPUBindingsBuffer(const void * ID,const FName MeshName,const int32 LodIndex) const
```

[Разбор связанной реализации](symbols-0222.md#sym-221091)

Комментарий исходника

```
Returns true if we have a matching bindings buffer.
```

<a id="sym-221473"></a>

## Chaos::Softs::FChaosFleshDeformableGPUManager::UpdateGPUBuffers

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosFleshDeformerBufferManager.h, строка 121 · prototype

```
bool Chaos::Softs::FChaosFleshDeformableGPUManager::UpdateGPUBuffers()
```

[Разбор связанной реализации](symbols-0222.md#sym-221093)

Комментарий исходника

```
If a consumer has been registered, updates time varying data from the component's 
dynamic collection. Returns success.
```

<a id="sym-221474"></a>

## Chaos::Softs::FChaosFleshDeformableGPUManager::GetBindingsBuffer

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosFleshDeformerBufferManager.h, строка 124 · prototype

```
const FBindingsBuffer * Chaos::Softs::FChaosFleshDeformableGPUManager::GetBindingsBuffer(const void * ID,const FName MeshName,const int32 LodIndex) const
```

Комментарий исходника

```
Look up bindings data buffers associated with \p ID, \p MeshName, and \p LodIndex.
```

<a id="sym-221475"></a>

## Chaos::Softs::FChaosFleshDeformableGPUManager::GetBindingsBuffer

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosFleshDeformerBufferManager.h, строка 125 · prototype

```
FBindingsBuffer * Chaos::Softs::FChaosFleshDeformableGPUManager::GetBindingsBuffer(const void * ID,const FName MeshName,const int32 LodIndex)
```

[Разбор связанной реализации](symbols-0222.md#sym-221095)

<a id="sym-221476"></a>

## Chaos::Softs::FChaosFleshDeformableGPUManager::GetRestCollection

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosFleshDeformerBufferManager.h, строка 131 · prototype

```
const FFleshCollection * Chaos::Softs::FChaosFleshDeformableGPUManager::GetRestCollection() const
```

[Разбор связанной реализации](symbols-0222.md#sym-221096)

Комментарий исходника

```
Convenience functions
```

<a id="sym-221477"></a>

## Chaos::Softs::FChaosFleshDeformableGPUManager::GetRestVertexArray

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosFleshDeformerBufferManager.h, строка 132 · prototype

```
const TManagedArray<FVector3f> * Chaos::Softs::FChaosFleshDeformableGPUManager::GetRestVertexArray() const
```

[Разбор связанной реализации](symbols-0222.md#sym-221097)

<a id="sym-221478"></a>

## Chaos::Softs::FChaosFleshDeformableGPUManager::GetVertexArray

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosFleshDeformerBufferManager.h, строка 133 · prototype

```
const TManagedArray<FVector3f> * Chaos::Softs::FChaosFleshDeformableGPUManager::GetVertexArray() const
```

[Разбор связанной реализации](symbols-0222.md#sym-221098)

<a id="sym-221479"></a>

## IChaosFleshEnginePlugin::Get

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosFleshEnginePlugin.h, строка 24 · function

```
IChaosFleshEnginePlugin & IChaosFleshEnginePlugin::Get()
```

Границы Ctags · строки 24–27

```
26 Возвращает FModuleManager::LoadModuleChecked< IChaosFleshEnginePlugin >( "ChaosFleshEnginePlugin" )
```

<a id="sym-221480"></a>

## IChaosFleshEnginePlugin::IsAvailable

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/ChaosFleshEnginePlugin.h, строка 34 · function

```
bool IChaosFleshEnginePlugin::IsAvailable()
```

AST · строки 34–37

```
36 Возвращает FModuleManager::Get().IsModuleLoaded( "ChaosFleshEnginePlugin" )
```

<a id="sym-221481"></a>

## AFleshActor::EnableSimulation

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/FleshActor.h, строка 25 · prototype

```
void AFleshActor::EnableSimulation(ADeformableSolverActor * Actor)
```

[Разбор связанной реализации](symbols-0222.md#sym-221105)

<a id="sym-221482"></a>

## AFleshActor::GetFleshComponent

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/FleshActor.h, строка 29 · function

```
UFleshComponent * AFleshActor::GetFleshComponent() const
```

AST · строки 29–29

```
29 Возвращает FleshComponent
```

<a id="sym-221483"></a>

## AFleshActor::PreEditChange

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/FleshActor.h, строка 36 · prototype

```
void AFleshActor::PreEditChange(FProperty * PropertyThatWillChange)
```

[Разбор связанной реализации](symbols-0222.md#sym-221106)

<a id="sym-221484"></a>

## AFleshActor::PostEditChangeProperty

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/FleshActor.h, строка 37 · prototype

```
void AFleshActor::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0222.md#sym-221107)

<a id="sym-221485"></a>

## AFleshActor::GetReferencedContentObjects

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/FleshActor.h, строка 38 · prototype

```
bool AFleshActor::GetReferencedContentObjects(TArray<UObject * > & Objects) const
```

[Разбор связанной реализации](symbols-0222.md#sym-221108)

<a id="sym-221486"></a>

## AFleshActor::CustomizeDetails

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/FleshActor.h, строка 39 · prototype

```
void AFleshActor::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0222.md#sym-221109)

<a id="sym-221487"></a>

## FFleshAssetEdit::FFleshAssetEdit

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/FleshAsset.h, строка 43 · prototype

```
FFleshAssetEdit::FFleshAssetEdit(UFleshAsset * InAsset,FPostEditFunctionCallback InCallable)
```

[Разбор связанной реализации](symbols-0222.md#sym-221112)

Комментарий исходника

```
@param UFleshAsset				The FAsset to edit
```

<a id="sym-221488"></a>

## FFleshAssetEdit::~FFleshAssetEdit

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/FleshAsset.h, строка 44 · prototype

```
FFleshAssetEdit::~FFleshAssetEdit()
```

[Разбор связанной реализации](symbols-0222.md#sym-221113)

<a id="sym-221489"></a>

## FFleshAssetEdit::GetFleshCollection

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/FleshAsset.h, строка 46 · prototype

```
FFleshCollection * FFleshAssetEdit::GetFleshCollection()
```

[Разбор связанной реализации](symbols-0222.md#sym-221114)

<a id="sym-221490"></a>

## UFleshAsset::PostEditCallback

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/FleshAsset.h, строка 83 · prototype

```
void UFleshAsset::PostEditCallback()
```

[Разбор связанной реализации](symbols-0222.md#sym-221125)

<a id="sym-221491"></a>

## UFleshAsset::UFleshAsset

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/FleshAsset.h, строка 87 · prototype

```
UFleshAsset::UFleshAsset(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-0222.md#sym-221115)

<a id="sym-221492"></a>

## UFleshAsset::PostEditChangeProperty

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/FleshAsset.h, строка 91 · prototype

```
void UFleshAsset::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0222.md#sym-221141)

Комментарий исходника

```
Post edit change property
```

<a id="sym-221493"></a>

## UFleshAsset::PostEditUndo

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/FleshAsset.h, строка 92 · prototype

```
void UFleshAsset::PostEditUndo()
```

[Разбор связанной реализации](symbols-0222.md#sym-221142)

<a id="sym-221494"></a>

## UFleshAsset::PropagateTransformUpdateToComponents

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/FleshAsset.h, строка 94 · prototype

```
void UFleshAsset::PropagateTransformUpdateToComponents() const
```

[Разбор связанной реализации](symbols-0222.md#sym-221143)

Комментарий исходника

```
Propogate the fact that transform have been updated to all components
```

<a id="sym-221495"></a>

## UFleshAsset::BuildResourceForRendering

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/FleshAsset.h, строка 95 · prototype

```
void UFleshAsset::BuildResourceForRendering(FSkeletalMeshRenderData & OutSkeletalMeshRenderData) const
```

[Разбор связанной реализации](symbols-0222.md#sym-221121)

<a id="sym-221496"></a>

## UFleshAsset::SetCollection

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/FleshAsset.h, строка 100 · prototype

```
void UFleshAsset::SetCollection(FFleshCollection * InCollection)
```

[Разбор связанной реализации](symbols-0222.md#sym-221116)

Комментарий исходника

```
Editing the collection should only be through the edit object.
```

<a id="sym-221497"></a>

## UFleshAsset::GetCollection

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/FleshAsset.h, строка 102 · function

```
const FFleshCollection * UFleshAsset::GetCollection() const
```

Возвращает результат FleshCollection.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–102

```
102 Возвращает FleshCollection.Get()
```

<a id="sym-221498"></a>

## UFleshAsset::GetCollection

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/FleshAsset.h, строка 104 · function

```
FFleshCollection * UFleshAsset::GetCollection()
```

Возвращает результат FleshCollection.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–104

```
104 Возвращает FleshCollection.Get()
```

<a id="sym-221499"></a>

## UFleshAsset::SetFleshCollection

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/FleshAsset.h, строка 106 · prototype

```
void UFleshAsset::SetFleshCollection(TUniquePtr<FFleshCollection> && InCollection)
```

[Разбор связанной реализации](symbols-0222.md#sym-221117)

<a id="sym-221500"></a>

## UFleshAsset::GetFleshCollection

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/FleshAsset.h, строка 107 · function

```
TSharedPtr<const FFleshCollection> UFleshAsset::GetFleshCollection() const
```

AST · строки 107–107

```
107 Возвращает FleshCollection
```

<a id="sym-221501"></a>

## UFleshAsset::GetMaterials

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/FleshAsset.h, строка 109 · prototype

```
TArray<FSkeletalMaterial> UFleshAsset::GetMaterials() const
```

[Разбор связанной реализации](symbols-0222.md#sym-221122)

<a id="sym-221502"></a>

## UFleshAsset::GetRefSkeleton

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/FleshAsset.h, строка 110 · prototype

```
const FReferenceSkeleton & UFleshAsset::GetRefSkeleton() const
```

[Разбор связанной реализации](symbols-0222.md#sym-221123)

<a id="sym-221503"></a>

## UFleshAsset::GetAssetGuid

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/FleshAsset.h, строка 111 · prototype

```
FGuid UFleshAsset::GetAssetGuid() const
```

[Разбор связанной реализации](symbols-0222.md#sym-221124)

<a id="sym-221504"></a>

## UFleshAsset::GetPositions

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/FleshAsset.h, строка 113 · prototype

```
TManagedArray<FVector3f> & UFleshAsset::GetPositions()
```

[Разбор связанной реализации](symbols-0222.md#sym-221126)

<a id="sym-221505"></a>

## UFleshAsset::FindPositions

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/FleshAsset.h, строка 114 · prototype

```
const TManagedArray<FVector3f> * UFleshAsset::FindPositions() const
```

[Разбор связанной реализации](symbols-0222.md#sym-221127)

<a id="sym-221506"></a>

## UFleshAsset::EditCollection

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/FleshAsset.h, строка 116 · function

```
FFleshAssetEdit UFleshAsset::EditCollection() const
```

AST · строки 116–119

```
117 Объявляет — UFleshAsset* ThisNC = const_cast<UFleshAsset*>(this);
118 Возвращает FFleshAssetEdit(ThisNC, [ThisNC]() {ThisNC->PostEditCallback(); })
```

<a id="sym-221507"></a>

## UFleshAsset::EditCollection::__anon4a85716c0102

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/FleshAsset.h, строка 118 · function

```
UFleshAsset::EditCollection::__anon4a85716c0102()
```

Лямбда AST · строки 118–118

```
118 Захват лямбды — [ThisNC]
118 Вызывает ThisNC->PostEditCallback()
```

<a id="sym-221508"></a>

## UFleshAsset::Serialize

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/FleshAsset.h, строка 121 · prototype

```
void UFleshAsset::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0222.md#sym-221129)

<a id="sym-221509"></a>

## UFleshAsset::PostLoad

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/FleshAsset.h, строка 122 · prototype

```
void UFleshAsset::PostLoad()
```

[Разбор связанной реализации](symbols-0222.md#sym-221139)

<a id="sym-221510"></a>

## UFleshAsset::GetAssetRegistryTags

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/FleshAsset.h, строка 124 · prototype

```
void UFleshAsset::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-0222.md#sym-221128)

<a id="sym-221511"></a>

## UFleshAsset::CreateDataflowContent

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/FleshAsset.h, строка 127 · prototype

```
TObjectPtr<UDataflowBaseContent> UFleshAsset::CreateDataflowContent()
```

[Разбор связанной реализации](symbols-0222.md#sym-221130)

Комментарий исходника

```
~ Begin IDataflowContentOwner interface
```

<a id="sym-221512"></a>

## UFleshAsset::WriteDataflowContent

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/FleshAsset.h, строка 128 · prototype

```
void UFleshAsset::WriteDataflowContent(const TObjectPtr<UDataflowBaseContent> & DataflowContent) const
```

[Разбор связанной реализации](symbols-0222.md#sym-221137)

<a id="sym-221513"></a>

## UFleshAsset::ReadDataflowContent

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/FleshAsset.h, строка 129 · prototype

```
void UFleshAsset::ReadDataflowContent(const TObjectPtr<UDataflowBaseContent> & DataflowContent)
```

[Разбор связанной реализации](symbols-0222.md#sym-221138)

<a id="sym-221514"></a>

## UFleshAsset::GetDataflowInstance

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/FleshAsset.h, строка 133 · prototype

```
const FDataflowInstance & UFleshAsset::GetDataflowInstance() const
```

[Разбор связанной реализации](symbols-0222.md#sym-221131)

Комментарий исходника

```
~ Begin IDataflowInstanceInterface
```

<a id="sym-221515"></a>

## UFleshAsset::GetDataflowInstance

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/FleshAsset.h, строка 134 · prototype

```
FDataflowInstance & UFleshAsset::GetDataflowInstance()
```

[Разбор связанной реализации](symbols-0222.md#sym-221132)

<a id="sym-221516"></a>

## UFleshAsset::SetDataflowAsset

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/FleshAsset.h, строка 153 · prototype

```
void UFleshAsset::SetDataflowAsset(UDataflow * InDataflowAsset)
```

[Разбор связанной реализации](symbols-0222.md#sym-221133)

<a id="sym-221517"></a>

## UFleshAsset::GetDataflowAsset

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/FleshAsset.h, строка 156 · prototype

```
UDataflow * UFleshAsset::GetDataflowAsset() const
```

[Разбор связанной реализации](symbols-0222.md#sym-221134)

<a id="sym-221518"></a>

## UFleshAsset::SetDataflowTerminal

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/FleshAsset.h, строка 159 · prototype

```
void UFleshAsset::SetDataflowTerminal(const FString & InDataflowTerminal)
```

[Разбор связанной реализации](symbols-0222.md#sym-221135)

<a id="sym-221519"></a>

## UFleshAsset::GetDataflowTerminal

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/FleshAsset.h, строка 162 · prototype

```
FString UFleshAsset::GetDataflowTerminal() const
```

[Разбор связанной реализации](symbols-0222.md#sym-221136)

<a id="sym-221520"></a>

## UFleshAsset::MigrateDeprecatedDataflowData

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/FleshAsset.h, строка 165 · prototype

```
void UFleshAsset::MigrateDeprecatedDataflowData()
```

[Разбор связанной реализации](symbols-0222.md#sym-221140)

<a id="sym-221521"></a>

## UDataflowFleshContent::UDataflowFleshContent

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/FleshAsset.h, строка 253 · prototype

```
UDataflowFleshContent::UDataflowFleshContent()
```

[Разбор связанной реализации](symbols-0222.md#sym-221144)

<a id="sym-221522"></a>

## UDataflowFleshContent::~UDataflowFleshContent

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/FleshAsset.h, строка 254 · function

```
UDataflowFleshContent::~UDataflowFleshContent()
```

AST · строки 254–254

```
254 Пустое тело функции.
```

<a id="sym-221523"></a>

## UDataflowFleshContent::AddReferencedObjects

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/FleshAsset.h, строка 257 · prototype

```
void UDataflowFleshContent::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0222.md#sym-221145)

Комментарий исходника

```
~ UObject interface
```

<a id="sym-221524"></a>

## UDataflowFleshContent::SetActorProperties

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/FleshAsset.h, строка 260 · prototype

```
void UDataflowFleshContent::SetActorProperties(TObjectPtr<AActor> & PreviewActor) const
```

[Разбор связанной реализации](symbols-0222.md#sym-221146)

Комментарий исходника

```
Set all the preview actor exposed properties
```

<a id="sym-221525"></a>

## UDataflowFleshContent::PostEditChangeProperty

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/FleshAsset.h, строка 263 · prototype

```
void UDataflowFleshContent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0222.md#sym-221147)

<a id="sym-221526"></a>

## ChaosFlesh::GetMeshId

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/FleshCollectionEngineUtility.h, строка 14 · prototype

```
FString ChaosFlesh::GetMeshId(const USkeletalMesh * SkeletalMesh,const bool bUseImportModel)
```

[Разбор связанной реализации](symbols-0222.md#sym-221148)

<a id="sym-221527"></a>

## ChaosFlesh::GetMeshId

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/FleshCollectionEngineUtility.h, строка 16 · prototype

```
FString ChaosFlesh::GetMeshId(const UStaticMesh * StaticMesh)
```

[Разбор связанной реализации](symbols-0222.md#sym-221149)

<a id="sym-221528"></a>

## ChaosFlesh::BoundSurfacePositions

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/FleshCollectionEngineUtility.h, строка 18 · prototype

```
void ChaosFlesh::BoundSurfacePositions(const FString & MeshId,const FFleshCollection * FleshCollection,const TManagedArray<FVector3f> * RestVertices,const TManagedArray<FVector3f> * SimulatedVertices,TArray<FVector3f> & OutPositions)
```

[Разбор связанной реализации](symbols-0222.md#sym-221150)

<a id="sym-221529"></a>

## ChaosFlesh::BoundSurfacePositions

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/FleshCollectionEngineUtility.h, строка 25 · prototype

```
void ChaosFlesh::BoundSurfacePositions(const USkeletalMesh * SkeletalMesh,const FFleshCollection * FleshCollection,const TManagedArray<FVector3f> * RestVertices,const TManagedArray<FVector3f> * SimulatedVertices,TArray<FVector3f> & OutPositions)
```

[Разбор связанной реализации](symbols-0222.md#sym-221151)

<a id="sym-221530"></a>

## ChaosFlesh::BoundSurfacePositions

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/FleshCollectionEngineUtility.h, строка 32 · prototype

```
void ChaosFlesh::BoundSurfacePositions(const UStaticMesh * StaticMesh,const FFleshCollection * FleshCollection,const TManagedArray<FVector3f> * RestVertices,const TManagedArray<FVector3f> * SimulatedVertices,TArray<FVector3f> & OutPositions)
```

[Разбор связанной реализации](symbols-0222.md#sym-221152)

<a id="sym-221531"></a>

## UFleshDynamicAsset::UFleshDynamicAsset

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/FleshDynamicAsset.h, строка 28 · prototype

```
UFleshDynamicAsset::UFleshDynamicAsset(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-0222.md#sym-221156)

<a id="sym-221532"></a>

## UFleshDynamicAsset::Init

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/FleshDynamicAsset.h, строка 29 · prototype

```
void UFleshDynamicAsset::Init()
```

[Разбор связанной реализации](symbols-0222.md#sym-221157)

<a id="sym-221533"></a>

## UFleshDynamicAsset::Reset

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/FleshDynamicAsset.h, строка 30 · prototype

```
void UFleshDynamicAsset::Reset(const FManagedArrayCollection * InCopyFrom=nullptr)
```

[Разбор связанной реализации](symbols-0222.md#sym-221158)

<a id="sym-221534"></a>

## UFleshDynamicAsset::ResetAttributesFrom

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/FleshDynamicAsset.h, строка 31 · prototype

```
void UFleshDynamicAsset::ResetAttributesFrom(const FManagedArrayCollection * InCopyFrom)
```

[Разбор связанной реализации](symbols-0222.md#sym-221159)

<a id="sym-221535"></a>

## UFleshDynamicAsset::GetPositions

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/FleshDynamicAsset.h, строка 33 · prototype

```
TManagedArray<FVector3f> & UFleshDynamicAsset::GetPositions()
```

[Разбор связанной реализации](symbols-0222.md#sym-221160)

<a id="sym-221536"></a>

## UFleshDynamicAsset::FindPositions

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/FleshDynamicAsset.h, строка 34 · prototype

```
const TManagedArray<FVector3f> * UFleshDynamicAsset::FindPositions() const
```

[Разбор связанной реализации](symbols-0222.md#sym-221161)

<a id="sym-221537"></a>

## UFleshDynamicAsset::GetObjectState

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/FleshDynamicAsset.h, строка 35 · prototype

```
TManagedArray<int32> & UFleshDynamicAsset::GetObjectState()
```

[Разбор связанной реализации](symbols-0222.md#sym-221162)

<a id="sym-221538"></a>

## UFleshDynamicAsset::GetActivations

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/FleshDynamicAsset.h, строка 36 · prototype

```
TManagedArray<float> & UFleshDynamicAsset::GetActivations()
```

[Разбор связанной реализации](symbols-0222.md#sym-221163)

<a id="sym-221539"></a>

## UFleshDynamicAsset::FindActivations

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/FleshDynamicAsset.h, строка 37 · prototype

```
const TManagedArray<float> * UFleshDynamicAsset::FindActivations() const
```

[Разбор связанной реализации](symbols-0222.md#sym-221164)

<a id="sym-221540"></a>

## UFleshDynamicAsset::GetCollection

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/FleshDynamicAsset.h, строка 39 · function

```
const FManagedArrayCollection * UFleshDynamicAsset::GetCollection() const
```

Возвращает результат DynamicCollection.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–39

```
39 Возвращает DynamicCollection.Get()
```

<a id="sym-221541"></a>

## UFleshDynamicAsset::GetCollection

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/FleshDynamicAsset.h, строка 40 · function

```
FManagedArrayCollection * UFleshDynamicAsset::GetCollection()
```

Возвращает результат DynamicCollection.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–40

```
40 Возвращает DynamicCollection.Get()
```

<a id="sym-221542"></a>

## USimulationAsset::USimulationAsset

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/SimulationAsset.h, строка 23 · prototype

```
USimulationAsset::USimulationAsset(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-0222.md#sym-221166)

<a id="sym-221543"></a>

## USimulationAsset::Init

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/SimulationAsset.h, строка 24 · prototype

```
void USimulationAsset::Init()
```

[Разбор связанной реализации](symbols-0222.md#sym-221167)

<a id="sym-221544"></a>

## USimulationAsset::Reset

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/SimulationAsset.h, строка 25 · prototype

```
void USimulationAsset::Reset(const FManagedArrayCollection * InCopyFrom=nullptr)
```

[Разбор связанной реализации](symbols-0222.md#sym-221168)

<a id="sym-221545"></a>

## USimulationAsset::ResetAttributesFrom

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/SimulationAsset.h, строка 26 · prototype

```
void USimulationAsset::ResetAttributesFrom(const FManagedArrayCollection * InCopyFrom)
```

[Разбор связанной реализации](symbols-0222.md#sym-221169)

<a id="sym-221546"></a>

## USimulationAsset::GetObjectState

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/SimulationAsset.h, строка 28 · prototype

```
TManagedArray<int32> & USimulationAsset::GetObjectState()
```

[Разбор связанной реализации](symbols-0222.md#sym-221170)

<a id="sym-221547"></a>

## USimulationAsset::GetCollection

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/SimulationAsset.h, строка 30 · function

```
const FManagedArrayCollection * USimulationAsset::GetCollection() const
```

Возвращает результат SimulationCollection.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–30

```
30 Возвращает SimulationCollection.Get()
```

<a id="sym-221548"></a>

## USimulationAsset::GetCollection

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/ChaosFlesh/SimulationAsset.h, строка 31 · function

```
FManagedArrayCollection * USimulationAsset::GetCollection()
```

Возвращает результат SimulationCollection.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–31

```
31 Возвращает SimulationCollection.Get()
```

<a id="sym-221549"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/DataInterfaces/DIFleshDeformer.h, строка 18 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogFleshDeformer,Verbose,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-221550"></a>

## UDIFleshDeformer::~UDIFleshDeformer

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/DataInterfaces/DIFleshDeformer.h, строка 36 · prototype

```
UDIFleshDeformer::~UDIFleshDeformer()
```

[Разбор связанной реализации](symbols-0222.md#sym-221172)

<a id="sym-221551"></a>

## UDIFleshDeformer::GetDisplayName

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/DataInterfaces/DIFleshDeformer.h, строка 39 · prototype

```
FString UDIFleshDeformer::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0222.md#sym-221173)

Комментарий исходника

```
~ Begin UOptimusComputeDataInterface Interface
```

<a id="sym-221552"></a>

## UDIFleshDeformer::GetPinDefinitions

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/DataInterfaces/DIFleshDeformer.h, строка 40 · prototype

```
TArray<FOptimusCDIPinDefinition> UDIFleshDeformer::GetPinDefinitions() const
```

[Разбор связанной реализации](symbols-0222.md#sym-221174)

<a id="sym-221553"></a>

## UDIFleshDeformer::GetRequiredComponentClass

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/DataInterfaces/DIFleshDeformer.h, строка 41 · prototype

```
TSubclassOf<UActorComponent> UDIFleshDeformer::GetRequiredComponentClass() const
```

[Разбор связанной реализации](symbols-0222.md#sym-221175)

<a id="sym-221554"></a>

## UDIFleshDeformer::GetClassName

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/DataInterfaces/DIFleshDeformer.h, строка 45 · function

```
TCHAR const * UDIFleshDeformer::GetClassName() const
```

Возвращает результат TEXT с аргументами "FleshDeformer". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–45

```
45 Возвращает TEXT("FleshDeformer")
```

<a id="sym-221555"></a>

## UDIFleshDeformer::GetSupportedInputs

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/DataInterfaces/DIFleshDeformer.h, строка 46 · prototype

```
void UDIFleshDeformer::GetSupportedInputs(TArray<FShaderFunctionDefinition> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0222.md#sym-221176)

<a id="sym-221556"></a>

## UDIFleshDeformer::GetShaderParameters

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/DataInterfaces/DIFleshDeformer.h, строка 47 · prototype

```
void UDIFleshDeformer::GetShaderParameters(TCHAR const * UID,FShaderParametersMetadataBuilder & InOutBuilder,FShaderParametersMetadataAllocations & InOutAllocations) const
```

Реализация для этой записи пока не установлена.

<a id="sym-221557"></a>

## UDIFleshDeformer::GetPermutations

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/DataInterfaces/DIFleshDeformer.h, строка 48 · prototype

```
void UDIFleshDeformer::GetPermutations(FComputeKernelPermutationVector & OutPermutationVector) const
```

[Разбор связанной реализации](symbols-0222.md#sym-221178)

<a id="sym-221558"></a>

## UDIFleshDeformer::GetShaderHash

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/DataInterfaces/DIFleshDeformer.h, строка 49 · prototype

```
void UDIFleshDeformer::GetShaderHash(FString & InOutKey) const
```

[Разбор связанной реализации](symbols-0222.md#sym-221179)

<a id="sym-221559"></a>

## UDIFleshDeformer::GetHLSL

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/DataInterfaces/DIFleshDeformer.h, строка 50 · prototype

```
void UDIFleshDeformer::GetHLSL(FString & OutHLSL,FString const & InDataInterfaceName) const
```

[Разбор связанной реализации](symbols-0222.md#sym-221180)

<a id="sym-221560"></a>

## UDIFleshDeformer::CreateDataProvider

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/DataInterfaces/DIFleshDeformer.h, строка 51 · prototype

```
UComputeDataProvider * UDIFleshDeformer::CreateDataProvider(TObjectPtr<UObject> InBinding,uint64 InInputMask,uint64 InOutputMask) const
```

[Разбор связанной реализации](symbols-0222.md#sym-221181)

<a id="sym-221561"></a>

## UDIFleshDeformerDataProvider::GetRenderProxy

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/DataInterfaces/DIFleshDeformer.h, строка 81 · prototype

```
FComputeDataProviderRenderProxy * UDIFleshDeformerDataProvider::GetRenderProxy()
```

[Разбор связанной реализации](symbols-0222.md#sym-221182)

Комментарий исходника

```
~ Begin UComputeDataProvider Interface
```

<a id="sym-221562"></a>

## FDIFleshDeformerProviderProxy::FDIFleshDeformerProviderProxy

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/DataInterfaces/DIFleshDeformer.h, строка 88 · prototype

```
FDIFleshDeformerProviderProxy::FDIFleshDeformerProviderProxy(USkinnedMeshComponent * SkinnedMeshComponentIn,UDeformableTetrahedralComponent * FleshComponentIn,const FFleshDeformerParameters & FleshDeformerParametersIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-221563"></a>

## FDIFleshDeformerProviderProxy::IsValid

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/DataInterfaces/DIFleshDeformer.h, строка 91 · prototype

```
bool FDIFleshDeformerProviderProxy::IsValid(FValidationData const & InValidationData) const
```

[Разбор связанной реализации](symbols-0222.md#sym-221184)

Комментарий исходника

```
~ Begin FComputeDataProviderRenderProxy Interface
```

<a id="sym-221564"></a>

## FDIFleshDeformerProviderProxy::GatherPermutations

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/DataInterfaces/DIFleshDeformer.h, строка 92 · prototype

```
void FDIFleshDeformerProviderProxy::GatherPermutations(FPermutationData & InOutPermutationData) const
```

[Разбор связанной реализации](symbols-0222.md#sym-221186)

<a id="sym-221565"></a>

## FDIFleshDeformerProviderProxy::AllocateResources

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/DataInterfaces/DIFleshDeformer.h, строка 93 · prototype

```
void FDIFleshDeformerProviderProxy::AllocateResources(FRDGBuilder & GraphBuilder,FAllocationData const & InAllocationData)
```

[Разбор связанной реализации](symbols-0222.md#sym-221187)

<a id="sym-221566"></a>

## FDIFleshDeformerProviderProxy::GatherDispatchData

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/DataInterfaces/DIFleshDeformer.h, строка 94 · prototype

```
void FDIFleshDeformerProviderProxy::GatherDispatchData(FDispatchData const & InDispatchData)
```

[Разбор связанной реализации](symbols-0222.md#sym-221188)

<a id="sym-221567"></a>

## ChaosFlesh::ReadGEO

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshEngine/Public/GEO/GEO.h, строка 11 · prototype

```
bool ChaosFlesh::ReadGEO(const std::string & filename,TMap<FString,int32> & IntVars,TMap<FString,TArray<int32>> & IntVectorVars,TMap<FString,TArray<float>> & FloatVectorVars,TMap<FString,TPair<TArray<std::string>,TArray<int32>>> & IndexedStringVars,std::ostream * errorStream=nullptr)
```

[Разбор связанной реализации](symbols-0222.md#sym-221213)

<a id="sym-221568"></a>

## FAddKinematicParticlesDataflowNode::Evaluate

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshAddKinematicParticlesNode.cpp, строка 16 · function

```
void FAddKinematicParticlesDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 16–126

```
18 Если (Out->IsA<DataType>(&Collection) || Out->IsA<TArray<int32>>(&TargetIndicesOut))
20   Объявляет — DataType InCollection = GetValue<DataType>(Context, &Collection);
21   Объявляет — TArray<int32> TargetIndices;
22   Если (TManagedArray<FVector3f>* Vertices = InCollection.FindAttribute<FVector3f>("Vertex", FGeometryCollection::VerticesGroup))
24     Если (FindInput(&VertexIndicesIn) && FindInput(&VertexIndicesIn)->GetConnection())
26       Объявляет — TArray<int32> BoundVerts;
27       Объявляет — TArray<float> BoundWeights;
29       Перебор — for (int32 SelectionIndex : GetValue<TArray<int32>>(Context, &VertexIndicesIn))
31         Если (0 <= SelectionIndex && SelectionIndex < Vertices->Num())
33           Вызывает BoundVerts.Add(SelectionIndex)
36       Если (BoundVerts.Num())
38         Вызывает BoundWeights.Init(1.0, BoundVerts.Num())
39         Объявляет — GeometryCollection::Facades::FKinematicBindingFacade Kinematics(InCollection);
40         Вызывает Kinematics.AddKinematicBinding(Kinematics.SetBoneBindings(INDEX_NONE, BoundVerts, BoundWeights))
43     Иначе
43       Если (TObjectPtr<USkeletalMesh> SkeletalMesh = GetValue<TObjectPtr<USkeletalMesh>>(Context, &SkeletalMeshIn))
45         Объявляет — int32 IndexValue = GetValue<int32>(Context, &BoneIndexIn);
46         Если (IndexValue != INDEX_NONE)
48           Объявляет — TArray<FTransform> ComponentPose;
49           Вызывает UE::Dataflow::Animation::GlobalTransforms(SkeletalMesh->GetRefSkeleton(), ComponentPose)
51           Объявляет — TArray<int32> BranchIndices;
52           Если (SkeletalSelectionMode == ESkeletalSeletionMode::Dataflow_SkeletalSelection_Branch)
54             Объявляет — TArray<int32> ToProcess;
55             Объявляет — int32 CurrentIndex = IndexValue;
56             Цикл с условием — while (SkeletalMesh->GetRefSkeleton().IsValidIndex(CurrentIndex))
58               Объявляет — TArray<int32> Buffer;
59               Вызывает SkeletalMesh->GetRefSkeleton().GetDirectChildBones(CurrentIndex, Buffer)
61               Если (Buffer.Num())
63                 Вызывает ToProcess.Append(Buffer)
66               Вызывает BranchIndices.Add(CurrentIndex)
68               Записывает в CurrentIndex значение INDEX_NONE
69               Если (ToProcess.Num())
71                 Записывает в CurrentIndex значение ToProcess.Pop()
75           Иначе
77             Вызывает BranchIndices.Add(IndexValue)
81           Объявляет — int32 ParticleIndex = InCollection.AddElements(BranchIndices.Num(), FGeometryCollection::VerticesGroup);
82           Объявляет — TManagedArray<FVector3f>& CurrentVertices = InCollection.ModifyAttribute<FVector3f>("Vertex", FGeometryCollection::VerticesGroup);
84           Цикл — for (int32 Index = 0; Index < BranchIndices.Num(); Index++)
86             Объявляет — const int32 BoneIndex = BranchIndices[Index];
87             Объявляет — FVector3f BonePosition(ComponentPose[BoneIndex].GetTranslation());
89             Записывает в CurrentVertices[ParticleIndex+Index] значение BonePosition
91             Объявляет — TArray<int32> BoundVerts;
92             Объявляет — TArray<float> BoundWeights;
94             Вызывает BoundVerts.Add(ParticleIndex + Index)
95             Вызывает BoundWeights.Add(1.0)
96             Вызывает TargetIndices.Emplace(ParticleIndex + Index)
98             Если (BoundVerts.Num())
100               Объявляет — GeometryCollection::Facades::FKinematicBindingFacade Kinematics(InCollection);
101               Вызывает Kinematics.AddKinematicBinding(Kinematics.SetBoneBindings(BoneIndex, BoundVerts, BoundWeights))
119           Вызывает GeometryCollection::Facades::FVertexBoneWeightsFacade(InCollection).AddBoneWeightsFromKinematicBindings()
123   Вызывает SetValue(Context, MoveTemp(InCollection), &Collection)
124   Вызывает SetValue(Context, MoveTemp(TargetIndices), &TargetIndicesOut)
```

<a id="sym-221569"></a>

## FAppendTetrahedralCollectionDataflowNode_v2::FAppendTetrahedralCollectionDataflowNode_v2

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshAppendTetrahedralCollectionNode.cpp, строка 10 · function

```
FAppendTetrahedralCollectionDataflowNode_v2::FAppendTetrahedralCollectionDataflowNode_v2(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 10–20

```
11 Инициализирует — : FDataflowNode(InParam, InGuid)
13 Вызывает RegisterInputConnection(&Collection)
14 Вызывает RegisterInputConnection(&CollectionToAppend)
15 Вызывает RegisterOutputConnection(&Collection, &Collection)
16 Вызывает RegisterOutputConnection(&CollectionGeometrySelection)
17 Вызывает RegisterOutputConnection(&CollectionToAppendGeometrySelection)
18 Вызывает RegisterOutputConnection(&CollectionGeometryGroupGuids)
19 Вызывает RegisterOutputConnection(&CollectionToAppendGeometryGroupGuids)
```

<a id="sym-221570"></a>

## FAppendTetrahedralCollectionDataflowNode_v2::Evaluate

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshAppendTetrahedralCollectionNode.cpp, строка 22 · function

```
void FAppendTetrahedralCollectionDataflowNode_v2::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 22–87

```
24 Если (Out->IsA(&Collection))
26   Объявляет — TUniquePtr<FFleshCollection> InCollection(GetValue(Context, &Collection).NewCopy<FFleshCollection>());
27   Объявляет — TUniquePtr<FFleshCollection> InCollectionToAppend(GetValue(Context, &CollectionToAppend).NewCopy<FFleshCollection>());
28   Объявляет — TArray<FString> CollectionGeometryGroupGuidsLocal, CollectionToAppendGeometryGroupGuidsLocal;
29   Если (const TManagedArray<FString>* CollectionGuidArray = InCollection->FindAttribute<FString>("Guid", FGeometryCollection::GeometryGroup))
31     Записывает в CollectionGeometryGroupGuidsLocal значение CollectionGuidArray->GetConstArray()
33   Если (const TManagedArray<FString>* CollectionToAppendGuidArray = InCollectionToAppend->FindAttribute<FString>("Guid", FGeometryCollection::GeometryGroup))
35     Записывает в CollectionToAppendGeometryGroupGuidsLocal значение CollectionToAppendGuidArray->GetConstArray()
37   Объявляет — GeometryCollection::Facades::FCollectionTransformFacade InCollectionTransformFacade(*InCollection);
38   Объявляет — GeometryCollection::Facades::FCollectionTransformFacade InCollectionToAppendTransformFacade(*InCollectionToAppend);
39   Объявляет — const TMap<FString, int32> InCollectionBoneNameMap = InCollectionTransformFacade.BoneNameIndexMap();
40   Объявляет — const int32 CollectionNumTransform = InCollectionTransformFacade.Num();
41   Объявляет — const int32 CollectionToAppendNumTransform = InCollectionToAppendTransformFacade.Num();
43   Вызывает InCollectionToAppend->AppendCollection(*InCollection)
45   Если (bMergeTransform)
48     Если (const TManagedArray<FString>* InCollectionBoneNames = InCollectionToAppendTransformFacade.FindBoneNames())
50       Объявляет — TArray<int32> MergeRemapIndex;
51       Объявляет — TArray<int32> SortedMergeList;
52       Цикл — for (int32 Idx = CollectionNumTransform; Idx < InCollectionBoneNames->Num(); ++Idx)
54         Объявляет — const FString& BoneName = (*InCollectionBoneNames)[Idx];
55         Если (InCollectionBoneNameMap.Contains(BoneName) && !InCollectionToAppend->IsGeometry(Idx))
57           Вызывает SortedMergeList.Add(Idx)
58           Вызывает MergeRemapIndex.Add(InCollectionBoneNameMap[BoneName])
61       Вызывает InCollectionToAppend->MergeElements(FTransformCollection::TransformGroup, SortedMergeList, MergeRemapIndex)
64   Объявляет — const int32 CollectionNumGeometries = InCollection->NumElements(FGeometryCollection::GeometryGroup);
65   Объявляет — const int32 TotalNumGeometries = InCollectionToAppend->NumElements(FGeometryCollection::GeometryGroup);
66   Объявляет — FDataflowGeometrySelection InCollectionGeometrySelection;
67   Объявляет — FDataflowGeometrySelection InCollectionToAppendGeometrySelection;
68   Вызывает InCollectionGeometrySelection.Initialize(TotalNumGeometries, false)
69   Вызывает InCollectionToAppendGeometrySelection.Initialize(TotalNumGeometries, false)
70   Цикл — for (int32 GeometryIdx = 0; GeometryIdx < TotalNumGeometries; ++GeometryIdx)
72     Если (GeometryIdx < CollectionNumGeometries)
74       Вызывает InCollectionGeometrySelection.SetSelected(GeometryIdx)
76     Иначе
78       Вызывает InCollectionToAppendGeometrySelection.SetSelected(GeometryIdx)
81   Вызывает SetValue<const FManagedArrayCollection&>(Context, MoveTemp(*InCollectionToAppend), &Collection)
82   Вызывает SetValue(Context, MoveTemp(InCollectionGeometrySelection), &CollectionGeometrySelection)
83   Вызывает SetValue(Context, MoveTemp(InCollectionToAppendGeometrySelection), &CollectionToAppendGeometrySelection)
84   Вызывает SetValue(Context, MoveTemp(CollectionGeometryGroupGuidsLocal), &CollectionGeometryGroupGuids)
85   Вызывает SetValue(Context, MoveTemp(CollectionToAppendGeometryGroupGuidsLocal), &CollectionToAppendGeometryGroupGuids)
```

<a id="sym-221571"></a>

## FAppendTetrahedralCollectionDataflowNode::Evaluate

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshAppendTetrahedralCollectionNode.cpp, строка 89 · function

```
void FAppendTetrahedralCollectionDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 89–149

```
91 Если (Out->IsA<FManagedArrayCollection>(&Collection1))
93   Объявляет — TUniquePtr<FFleshCollection> InCollection1(GetValue<FManagedArrayCollection>(Context, &Collection1).NewCopy<FFleshCollection>());
94   Объявляет — TUniquePtr<FFleshCollection> InCollection2(GetValue<FManagedArrayCollection>(Context, &Collection2).NewCopy<FFleshCollection>());
95   Объявляет — TArray<FString> GeometryGroupGuidsLocal1, GeometryGroupGuidsLocal2;
96   Если (const TManagedArray<FString>* GuidArray1 = InCollection1->FindAttribute<FString>("Guid", FGeometryCollection::GeometryGroup))
98     Записывает в GeometryGroupGuidsLocal1 значение GuidArray1->GetConstArray()
100   Объявляет — GeometryCollection::Facades::FCollectionTransformFacade InTransformFacade1(*InCollection1);
101   Объявляет — GeometryCollection::Facades::FCollectionTransformFacade InTransformFacade2(*InCollection2);
102   Объявляет — const TMap<FString, int32> InBoneNameMap = InTransformFacade1.BoneNameIndexMap();
103   Объявляет — const int32 InNumTransform2 = InTransformFacade2.Num();
104   Объявляет — const int32 InNumTransform1 = InTransformFacade1.Num();
106   Вызывает InCollection1->AppendCollection(*InCollection2)
108   Если (const TManagedArray<FString>* GuidArray2 = InCollection2->FindAttribute<FString>("Guid", FGeometryCollection::GeometryGroup))
110     Записывает в GeometryGroupGuidsLocal2 значение GuidArray2->GetConstArray()
112   Если (bMergeTransform)
115     Объявляет — const TManagedArray<FString>* OutBoneNames = InTransformFacade1.FindBoneNames();
116     Объявляет — TArray<int32> MergeRemapIndex;
117     Объявляет — TArray<int32> SortedMergeList;
118     Цикл — for (int32 Idx = 0; Idx < InNumTransform2; ++Idx)
120       Объявляет — const FString& BoneName = (*OutBoneNames)[Idx];
121       Если (Idx < InNumTransform2 && InBoneNameMap.Contains(BoneName))
123         Вызывает SortedMergeList.Add(Idx)
124         Вызывает MergeRemapIndex.Add(InBoneNameMap[BoneName] + InNumTransform2)
127     Вызывает InCollection1->MergeElements(FTransformCollection::TransformGroup, SortedMergeList, MergeRemapIndex)
129   Объявляет — const int32 NumGeometries = InCollection1->NumElements(FGeometryCollection::GeometryGroup);
130   Объявляет — const int32 NumGeometries2 = InCollection2->NumElements(FGeometryCollection::GeometryGroup);
131   Объявляет — FDataflowGeometrySelection InGeometrySelection1;
132   Объявляет — FDataflowGeometrySelection InGeometrySelection2;
133   Вызывает InGeometrySelection1.Initialize(NumGeometries, false)
134   Вызывает InGeometrySelection2.Initialize(NumGeometries, false)
135   Цикл — for (int32 GeometryIdx = 0; GeometryIdx < NumGeometries2; ++GeometryIdx)
137     Вызывает InGeometrySelection2.SetSelected(GeometryIdx)
139   Цикл — for (int32 GeometryIdx = NumGeometries2; GeometryIdx < NumGeometries; ++GeometryIdx)
141     Вызывает InGeometrySelection1.SetSelected(GeometryIdx)
143   Вызывает SetValue<const FManagedArrayCollection&>(Context, MoveTemp(*InCollection1), &Collection1)
144   Вызывает SetValue<FDataflowGeometrySelection>(Context, MoveTemp(InGeometrySelection1), &GeometrySelection1)
145   Вызывает SetValue<FDataflowGeometrySelection>(Context, MoveTemp(InGeometrySelection2), &GeometrySelection2)
146   Вызывает SetValue(Context, MoveTemp(GeometryGroupGuidsLocal1), &GeometryGroupGuidsOut1)
147   Вызывает SetValue(Context, MoveTemp(GeometryGroupGuidsLocal2), &GeometryGroupGuidsOut2)
```

<a id="sym-221572"></a>

## FDeleteFleshVerticesDataflowNode::Evaluate

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshAppendTetrahedralCollectionNode.cpp, строка 151 · function

```
void FDeleteFleshVerticesDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 151–175

```
153 Если (Out->IsA<FManagedArrayCollection>(&Collection))
155   Объявляет — TUniquePtr<FFleshCollection> InCollection(GetValue<FManagedArrayCollection>(Context, &Collection).NewCopy<FFleshCollection>());
156   Если (IsConnected(&Collection) && IsConnected(&VertexSelection))
158     Объявляет — const FDataflowVertexSelection& InDataflowVertexSelection = GetValue<FDataflowVertexSelection>(Context, &VertexSelection);
159     Если (InDataflowVertexSelection.Num() == InCollection->NumElements(FGeometryCollection::VerticesGroup))
161       Объявляет — TArray<int32> VertexSelected = InDataflowVertexSelection.AsArray();
162       Вызывает InCollection->RemoveVertices(VertexSelected)
164     Иначе
166       Вызывает Context.Warning(FString::Printf( TEXT("DeleteFleshVertices Node: VertexSelection has different size (%d) than the number of vertices (%d) in the Collection."), InDataflowVertexSelection.Num(), InCollection->NumElements(FGeometryCollection::VerticesGroup)), this, Out)
173   Вызывает SetValue<const FManagedArrayCollection&>(Context, MoveTemp(*InCollection), &Collection)
```

<a id="sym-221573"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshAuthorSceneCollisionCandidatesNode.cpp, строка 11 · prototype

```
DEFINE_LOG_CATEGORY(LogAuthorSceneCollisionCandidates)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-221574"></a>

## FAuthorSceneCollisionCandidates::Evaluate

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshAuthorSceneCollisionCandidatesNode.cpp, строка 14 · function

```
void FAuthorSceneCollisionCandidates::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 14–89

```
16 Если (Out->IsA<DataType>(&Collection))
18   Объявляет — DataType InCollection = GetValue<DataType>(Context, &Collection);
19   Объявляет — const int32 BoneIndex = GetValue<int32>(Context, &OriginBoneIndex);
21   Объявляет — int32 Num = 0;
22   Объявляет — GeometryCollection::Facades::FConstraintOverrideCandidateFacade CnstrCandidates(InCollection);
23   Вызывает CnstrCandidates.DefineSchema()
25   Если (IsConnected(&VertexIndices))
27     Если (TManagedArray<FVector3f>* Vertices = InCollection.FindAttribute<FVector3f>("Vertex", FGeometryCollection::VerticesGroup))
29       Объявляет — const TArray<int32>& Indices = GetValue<TArray<int32>>(Context, &VertexIndices);
30       Цикл — for (int32 i = 0; i < Indices.Num(); i++)
32         Если (Indices[i] >= 0 && Indices[i] < Vertices->Num())
34           Объявляет — GeometryCollection::Facades::FConstraintOverridesCandidateData Data;
35           Записывает в Data.VertexIndex значение Indices[i]
36           Записывает в Data.BoneIndex значение BoneIndex
37           Вызывает CnstrCandidates.Add(Data)
38           Операция — Num++
43   Иначе
45     Объявляет — TSet<int32> UniqueIndices;
46     Если (bSurfaceVerticesOnly)
48       Если (TManagedArray<FIntVector>* Indices = InCollection.FindAttribute<FIntVector>("Indices", FGeometryCollection::FacesGroup))
51         Цикл — for (int32 i = 0; i < Indices->Num(); i++)
53           Цикл — for (int32 j = 0; j < 3; j++)
55             Вызывает UniqueIndices.Add((*Indices)[i][j])
60     Иначе
62       Если (TManagedArray<FIntVector4>* Indices = InCollection.FindAttribute<FIntVector4>( FTetrahedralCollection::TetrahedronAttribute, FTetrahedralCollection::TetrahedralGroup))
66         Цикл — for (int32 i = 0; i < Indices->Num(); i++)
68           Цикл — for (int32 j = 0; j < 4; j++)
70             Вызывает UniqueIndices.Add((*Indices)[i][j])
75     Цикл — for (TSet<int32>::TConstIterator It = UniqueIndices.CreateConstIterator(); It; ++It)
77       Объявляет — GeometryCollection::Facades::FConstraintOverridesCandidateData Data;
78       Записывает в Data.VertexIndex значение *It
79       Записывает в Data.BoneIndex значение BoneIndex
80       Вызывает CnstrCandidates.Add(Data)
81       Операция — Num++
84   Вызывает UE_LOGF(LogAuthorSceneCollisionCandidates, Display, "'%ls' - Added %d scene collision candidates.", *GetName().ToString(), Num)
87   Вызывает SetValue(Context, MoveTemp(InCollection), &Collection)
```

<a id="sym-221575"></a>

## FCalculateTetMetrics::Evaluate

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshCalculateTetrehedralMetricsNode.cpp, строка 17 · function

```
void FCalculateTetMetrics::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 17–101

```
19 Если (Out->IsA<DataType>(&Collection))
21   Объявляет — TUniquePtr<FFleshCollection> InCollection(GetValue<DataType>(Context, &Collection).NewCopy<FFleshCollection>());
23   Объявляет — TManagedArray<FIntVector4>* TetMesh = InCollection->FindAttribute<FIntVector4>( FTetrahedralCollection::TetrahedronAttribute, FTetrahedralCollection::TetrahedralGroup);
26   Объявляет — TManagedArray<int32>* TetrahedronStart = InCollection->FindAttribute<int32>( FTetrahedralCollection::TetrahedronStartAttribute, FGeometryCollection::GeometryGroup);
29   Объявляет — TManagedArray<int32>* TetrahedronCount = InCollection->FindAttribute<int32>( FTetrahedralCollection::TetrahedronCountAttribute, FGeometryCollection::GeometryGroup);
33   Объявляет — TManagedArray<FVector3f>* Vertex = InCollection->FindAttribute<FVector3f>( "Vertex", "Vertices");
37   Объявляет — GeometryCollection::Facades::FTetrahedralMetrics TetMetrics(*InCollection);
38   Объявляет — TManagedArrayAccessor<float>& SignedVolume = TetMetrics.GetSignedVolume();
39   Объявляет — TManagedArrayAccessor<float>& AspectRatio = TetMetrics.GetAspectRatio();
41   Цикл — for (int32 TetMeshIdx = 0; TetMeshIdx < TetrahedronStart->Num(); TetMeshIdx++)
43     Объявляет — const int32 TetMeshStart = (*TetrahedronStart)[TetMeshIdx];
44     Объявляет — const int32 TetMeshCount = (*TetrahedronCount)[TetMeshIdx];
46     Объявляет — float MinVol = TNumericLimits<float>::Max();
47     Объявляет — float MaxVol = -TNumericLimits<float>::Max();
48     Объявляет — double AvgVol = 0.0;
50     Объявляет — float MinAR = TNumericLimits<float>::Max();
51     Объявляет — float MaxAR = -TNumericLimits<float>::Max();
52     Объявляет — double AvgAR = 0.0;
54     Цикл — for (int32 i = 0; i < TetMeshCount; i++)
56       Объявляет — const int32 Idx = TetMeshStart + i;
57       Объявляет — const FIntVector4& Tet = (*TetMesh)[Idx];
58       Объявляет — Chaos::TTetrahedron<Chaos::FReal> Tetrahedron( (*Vertex)[Tet[0]], (*Vertex)[Tet[1]], (*Vertex)[Tet[2]], (*Vertex)[Tet[3]]);
64       Объявляет — float Vol = Tetrahedron.GetSignedVolume();
65       Вызывает SignedVolume.ModifyAt(Idx, Vol)
66       Записывает в MinVol значение MinVol < Vol ? MinVol : Vol
67       Записывает в MaxVol значение MaxVol < Vol ? Vol : MaxVol
68       Обновляет AvgVol операцией += с Vol
70       Объявляет — float AR = Tetrahedron.GetAspectRatio();
71       Вызывает AspectRatio.ModifyAt(Idx, AR)
72       Записывает в MinAR значение MinAR < AR ? MinAR : AR
73       Записывает в MaxAR значение MaxAR < AR ? AR : MaxAR
74       Обновляет AvgAR операцией += с AR
76     Если (TetMeshCount)
78       Обновляет AvgVol операцией /= с TetMeshCount
79       Обновляет AvgAR операцией /= с TetMeshCount
81     Иначе
83       Записывает в MinVol значение MaxVol = 0.0f
84       Записывает в MinAR значение MaxAR = 0.0f
87     Вызывает UE_LOGF(LogChaosFlesh, Display, "'%ls' - Tet mesh %d of %d stats:\n" "    Num Tetrahedra: %d\n" "    Volume (min, avg, max): %g, %g, %g\n" "    Aspect ratio (min, avg, max): %g, %g, %g", *GetName().ToString(), (TetMeshIdx+1), TetrahedronStart->Num(), TetMeshCount, MinVol, AvgVol, MaxVol, MinAR, AvgAR, MaxAR)
99   Вызывает SetValue<const DataType&>(Context, *InCollection, &Collection)
```

<a id="sym-221576"></a>

## FKinematicBodySetupInitializationDataflowNode::Evaluate

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshCollisionBodyConstraintNode.cpp, строка 14 · function

```
void FKinematicBodySetupInitializationDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 14–79

```
16 Если (Out->IsA<DataType>(&Collection))
18   Объявляет — DataType InCollection = GetValue<DataType>(Context, &Collection);
20   Если (TManagedArray<FVector3f>* Vertices = InCollection.FindAttribute<FVector3f>("Vertex", FGeometryCollection::VerticesGroup))
22     Если (TObjectPtr<USkeletalMesh> SkeletalMesh = GetValue<TObjectPtr<USkeletalMesh>>(Context, &SkeletalMeshIn))
24       Если (UPhysicsAsset* PhysicsAsset = SkeletalMesh->GetPhysicsAsset())
26         Объявляет — TArray<TObjectPtr<USkeletalBodySetup>> SkeletalBodySetups = PhysicsAsset->SkeletalBodySetups;
27         Объявляет — TArray<FTransform> ComponentPose;
28         Вызывает UE::Dataflow::Animation::GlobalTransforms(SkeletalMesh->GetRefSkeleton(), ComponentPose)
29         Перебор — for (const TObjectPtr<USkeletalBodySetup>& BodySetup : SkeletalBodySetups)
31           Объявляет — TArray<FKSphylElem> SphylElems = BodySetup->AggGeom.SphylElems;
32           Объявляет — int32 BoneIndex = SkeletalMesh->GetRefSkeleton().FindBoneIndex(BodySetup->BoneName);
33           Если (0 <= BoneIndex && BoneIndex < ComponentPose.Num())
35             Объявляет — TArray<int32> BoundVerts;
36             Объявляет — TArray<float> BoundWeights;
37             Перебор — for (FKSphylElem Capsule : SphylElems)
39               Цикл — for (int32 i = 0; i < Vertices->Num(); ++i)
41                 Объявляет — float DistanceToCapsule = Capsule.GetShortestDistanceToPoint(FVector((*Vertices)[i]), Capsule.GetTransform());
42                 Записывает в DistanceToCapsule значение Capsule.GetShortestDistanceToPoint(FVector((*Vertices)[i]), ComponentPose[BoneIndex])
43                 Если (DistanceToCapsule < UE_SMALL_NUMBER)
45                   Если (BoundVerts.Find(i) == INDEX_NONE)
47                     Вызывает BoundVerts.Add(i)
48                     Вызывает BoundWeights.Add(1.0)
54             Операция — typedef GeometryCollection::Facades::FKinematicBindingFacade FKinematics;
55             Объявляет — FKinematics Kinematics(InCollection);
55             Вызывает Kinematics.DefineSchema()
56             Если (Kinematics.IsValid())
58               Объявляет — FKinematics::FBindingKey Binding = Kinematics.SetBoneBindings(BoneIndex, BoundVerts, BoundWeights);
59               Объявляет — TManagedArray<TArray<FVector3f>>& LocalPos = InCollection.AddAttribute<TArray<FVector3f>>("LocalPosition", Binding.GroupName);
60               Вызывает Kinematics.AddKinematicBinding(Binding)
62               Объявляет — auto FloatVert = [](FVector3d V) { return FVector3f(V.X, V.Y, V.Z); };
63               Объявляет — auto DoubleVert = [](FVector3f V) { return FVector3d(V.X, V.Y, V.Z); };
64               Вызывает LocalPos[Binding.Index].SetNum(BoundVerts.Num())
65               Цикл — for (int32 i = 0; i < BoundVerts.Num(); i++)
67                 Объявляет — FVector3f Temp = (*Vertices)[BoundVerts[i]];
68                 Записывает в LocalPos[Binding.Index][i] значение FloatVert(ComponentPose[BoneIndex].InverseTransformPosition(DoubleVert(Temp)))
74       Вызывает GeometryCollection::Facades::FVertexBoneWeightsFacade(InCollection).AddBoneWeightsFromKinematicBindings()
77   Вызывает SetValue(Context, MoveTemp(InCollection), &Collection)
```

<a id="sym-221577"></a>

## FKinematicBodySetupInitializationDataflowNode::Evaluate::__anon1bd2194b0102

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshCollisionBodyConstraintNode.cpp, строка 62 · function

```
FKinematicBodySetupInitializationDataflowNode::Evaluate::__anon1bd2194b0102(FVector3d V)
```

Лямбда AST · строки 62–62

```
62 Захват лямбды — []
62 Возвращает FVector3f(V.X, V.Y, V.Z)
```

<a id="sym-221578"></a>

## FKinematicBodySetupInitializationDataflowNode::Evaluate::__anon1bd2194b0202

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshCollisionBodyConstraintNode.cpp, строка 63 · function

```
FKinematicBodySetupInitializationDataflowNode::Evaluate::__anon1bd2194b0202(FVector3f V)
```

Лямбда AST · строки 63–63

```
63 Захват лямбды — []
63 Возвращает FVector3d(V.X, V.Y, V.Z)
```

<a id="sym-221579"></a>

## FComputeFiberFieldNode::Evaluate

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshComputeFiberFieldNode.cpp, строка 15 · function

```
void FComputeFiberFieldNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 15–281

```
17 Если (Out->IsA(&Collection))
22   Объявляет — FManagedArrayCollection InCollection = GetValue(Context, &Collection);
23   Если (!IsConnected(&OriginIndices) || !IsConnected(&InsertionIndices))
25     Объявляет — const FText ErrorMessage = LOCTEXT("IndicesNotConnected", "OriginIndices/InsertionIndices is not connected.");
26     Вызывает Context.Error(ErrorMessage, this, Out)
27     Вызывает SetValue(Context, MoveTemp(InCollection), &Collection)
28     Завершает вызов без значения
30   Объявляет — TArray<int32> InOriginIndices = GetValue(Context, &OriginIndices);
31   Объявляет — TArray<int32> InInsertionIndices = GetValue(Context, &InsertionIndices);
34   Объявляет — const TManagedArray<FIntVector4>* Elements = InCollection.FindAttributeTyped<FIntVector4>( FTetrahedralCollection::TetrahedronAttribute, FTetrahedralCollection::TetrahedralGroup);
36   Если (!Elements)
38     Объявляет — const FText ErrorMessage = FText::Format( LOCTEXT("MissingElements", "ComputeFiberFieldNode: Failed to find geometry collection attr '{0}' in group '{1}'"), FText::FromName(FTetrahedralCollection::TetrahedronAttribute), FText::FromName(FTetrahedralCollection::TetrahedralGroup) );
43     Вызывает Context.Error(ErrorMessage, this, Out)
44     Вызывает SetValue(Context, MoveTemp(InCollection), &Collection)
45     Завершает вызов без значения
49   Объявляет — TManagedArray<FVector3f>* Vertex = InCollection.FindAttribute<FVector3f>("Vertex", "Vertices");
50   Если (!Vertex)
52     Объявляет — const FText ErrorMessage = LOCTEXT("NoVertexAttr", "Failed to find geometry collection attr 'Vertex' in group 'Vertices'");
53     Вызывает Context.Error(ErrorMessage, this, Out)
54     Вызывает SetValue(Context, MoveTemp(InCollection), &Collection)
55     Завершает вызов без значения
59   Объявляет — TManagedArray<TArray<int32>>* IncidentElements = InCollection.FindAttribute<TArray<int32>>( FTetrahedralCollection::IncidentElementsAttribute, FGeometryCollection::VerticesGroup);
61   Если (!IncidentElements)
63     Объявляет — const FText ErrorMessage = FText::Format( LOCTEXT("MissingIncidentElements", "Failed to find geometry collection attr '{0}' in group '{1}'"), FText::FromName(FTetrahedralCollection::IncidentElementsAttribute), FText::FromName(FTetrahedralCollection::VerticesGroup) );
68     Вызывает Context.Error(ErrorMessage, this, Out)
69     Вызывает SetValue(Context, MoveTemp(InCollection), &Collection)
70     Завершает вызов без значения
72   Объявляет — TManagedArray<TArray<int32>>* IncidentElementsLocalIndex = InCollection.FindAttribute<TArray<int32>>( FTetrahedralCollection::IncidentElementsLocalIndexAttribute, FGeometryCollection::VerticesGroup);
74   Если (!IncidentElementsLocalIndex)
76     Объявляет — const FText ErrorMessage = FText::Format( LOCTEXT("MissingIncidentElementsIndex", "Failed to find geometry collection attr '{0}' in group '{1}'"), FText::FromName(FTetrahedralCollection::IncidentElementsLocalIndexAttribute), FText::FromName(FTetrahedralCollection::VerticesGroup) );
81     Вызывает Context.Error(ErrorMessage, this, Out)
82     Вызывает SetValue(Context, MoveTemp(InCollection), &Collection)
83     Завершает вызов без значения
92   Объявляет — const TManagedArray<int32>* Origin = nullptr;
93   Объявляет — const TManagedArray<int32>* Insertion = nullptr;
94   Если (InOriginIndices.IsEmpty() || InInsertionIndices.IsEmpty())
97     Если (OriginInsertionGroupName.IsEmpty())
99       Объявляет — const FText ErrorMessage = LOCTEXT("OriginNameEmpty", "Attr 'OriginInsertionGroupName' cannot be empty.");
100       Вызывает Context.Error(ErrorMessage, this, Out)
101       Вызывает SetValue(Context, MoveTemp(InCollection), &Collection)
102       Завершает вызов без значения
106     Если (InOriginIndices.IsEmpty())
108       Если (OriginVertexFieldName.IsEmpty())
110         Объявляет — const FText ErrorMessage = LOCTEXT("OriginVertexNameEmpty", "Attr 'OriginVertexFieldName' cannot be empty.");
111         Вызывает Context.Error(ErrorMessage, this, Out)
112         Вызывает SetValue(Context, MoveTemp(InCollection), &Collection)
113         Завершает вызов без значения
115       Записывает в Origin значение InCollection.FindAttribute<int32>(FName(OriginVertexFieldName), FName(OriginInsertionGroupName))
116       Если (!Origin)
118         Объявляет — const FText ErrorMessage = FText::Format( LOCTEXT("MissingIncidentElementsIndex", "Failed to find geometry collection attr '{0}' in group '{1}'"), FText::FromString(OriginVertexFieldName), FText::FromString(OriginInsertionGroupName) );
123         Вызывает Context.Error(ErrorMessage, this, Out)
124         Вызывает SetValue(Context, MoveTemp(InCollection), &Collection)
125         Завершает вызов без значения
127       Иначе
129         Записывает в InOriginIndices значение Origin->GetConstArray()
134     Если (InInsertionIndices.IsEmpty())
136       Если (InsertionVertexFieldName.IsEmpty())
138         Объявляет — const FText ErrorMessage = LOCTEXT("InsertionVertexNameEmpty", "Attr 'InsertionVertexFieldName' cannot be empty.");
139         Вызывает Context.Error(ErrorMessage, this, Out)
140         Вызывает SetValue(Context, MoveTemp(InCollection), &Collection)
141         Завершает вызов без значения
143       Записывает в Insertion значение InCollection.FindAttribute<int32>(FName(InsertionVertexFieldName), FName(OriginInsertionGroupName))
144       Если (!Insertion)
146         Объявляет — const FText ErrorMessage = FText::Format( LOCTEXT("InsertionNameEmpty", "Failed to find geometry collection attr '{0}' in group '{1}'"), FText::FromString(InsertionVertexFieldName), FText::FromString(OriginInsertionGroupName) );
151         Вызывает Context.Error(ErrorMessage, this, Out)
152         Вызывает SetValue(Context, MoveTemp(InCollection), &Collection)
153         Завершает вызов без значения
155       Иначе
157         Записывает в InInsertionIndices значение Insertion->GetConstArray()
163   Объявляет — TSet<int32> MuscleGeometries;
164   Объявляет — GeometryCollection::Facades::FCollectionMeshFacade MeshFacade(InCollection);
165   Объявляет — TArray<int32> GeometryIndex = MeshFacade.GetGeometryGroupIndexArray();
166   Перебор — for (int32 OriginIdx : InOriginIndices)
169     Если (!Vertex->IsValidIndex(OriginIdx))
171       Объявляет — const FText ErrorMessage = FText::Format( LOCTEXT("InvalidOriginVertexIndex", "OriginIdx {0} is not a valid vertex index for vertex group size {1}"), FText::AsNumber(OriginIdx), FText::AsNumber(Vertex->Num()) );
176       Вызывает Context.Error(ErrorMessage, this, Out)
177       Вызывает SetValue(Context, MoveTemp(InCollection), &Collection)
178       Завершает вызов без значения
180     Если (GeometryIndex.IsValidIndex(OriginIdx))
182       Вызывает MuscleGeometries.Add(GeometryIndex[OriginIdx])
185   Перебор — for (int32 InsertionIdx : InInsertionIndices)
188     Если (!Vertex->IsValidIndex(InsertionIdx))
190       Объявляет — const FText ErrorMessage = FText::Format( LOCTEXT("InvalidInsertionVertexIndex", "InsertionIdx {0} is not a valid vertex index for vertex group size {1}"), FText::AsNumber(InsertionIdx), FText::AsNumber(Vertex->Num()) );
195       Вызывает Context.Error(ErrorMessage, this, Out)
196       Вызывает SetValue(Context, MoveTemp(InCollection), &Collection)
197       Завершает вызов без значения
199     Если (GeometryIndex.IsValidIndex(InsertionIdx))
201       Вызывает MuscleGeometries.Add(GeometryIndex[InsertionIdx])
204   Объявляет — TArray<int32> MuscleElementIndices;
205   Объявляет — TArray<FIntVector4> MuscleElements;
207   Объявляет — TManagedArray<int32>* TetrahedronStart = InCollection.FindAttribute<int32>( FTetrahedralCollection::TetrahedronStartAttribute, FTetrahedralCollection::GeometryGroup);
209   Объявляет — TManagedArray<int32>* TetrahedronCount = InCollection.FindAttribute<int32>( FTetrahedralCollection::TetrahedronCountAttribute, FTetrahedralCollection::GeometryGroup);
211   Объявляет — TArray<TArray<int32>> MuscleConstraints;
212   Если (TetrahedronStart && TetrahedronCount)
214     Перебор — for (int32 GeometryIdx : MuscleGeometries)
216       Если (TetrahedronStart->IsValidIndex(GeometryIdx))
218         Цикл — for (int32 ElemIdx = (*TetrahedronStart)[GeometryIdx]; ElemIdx < (*TetrahedronStart)[GeometryIdx] + (*TetrahedronCount)[GeometryIdx]; ++ElemIdx)
220           Вызывает MuscleElementIndices.Add(ElemIdx)
221           Вызывает MuscleElements.Add((*Elements)[ElemIdx])
226   Вызывает MuscleConstraints.SetNum(MuscleElements.Num())
227   Цикл — for (int32 LocalIdx = 0; LocalIdx < MuscleElements.Num(); ++LocalIdx)
229     Цикл — for (int32 Index = 0; Index < 4; ++Index)
231       Вызывает MuscleConstraints[LocalIdx].Add(MuscleElements[LocalIdx][Index])
234   Объявляет — TArray<TArray<int32>> MuscleIncidentElementsLocalIndex;
235   Объявляет — TArray<TArray<int32>> MuscleIncidentElements = Chaos::Utilities::ComputeIncidentElements(MuscleConstraints, &MuscleIncidentElementsLocalIndex);
240   Объявляет — TArray<FVector3f> MuscleFiberDirs;
241   Объявляет — TArray<float> MuscleAttachmentScalarFieldTArray;
242   Вызывает Chaos::ComputeFiberField<float>( MuscleElements, Vertex->GetConstArray(), MuscleIncidentElements, MuscleIncidentElementsLocalIndex, InOriginIndices, InInsertionIndices, MuscleFiberDirs, MuscleAttachmentScalarFieldTArray, MaxIterations, Tolerance)
258   Объявляет — TManagedArray<FVector3f>& FiberDirections = InCollection.AddAttribute<FVector3f>("FiberDirection", FTetrahedralCollection::TetrahedralGroup);
260   Вызывает FiberDirections.Fill(FVector3f(0, 0, 0))
261   Цикл — for (int32 LocalIdx = 0; LocalIdx < MuscleElements.Num(); ++LocalIdx)
263     Записывает в FiberDirections[MuscleElementIndices[LocalIdx]] значение MuscleFiberDirs[LocalIdx]
266   Если (bShowMuscleColor)
268     Объявляет — TManagedArray<FLinearColor>& Color = InCollection.AddAttribute<FLinearColor>("Color", FGeometryCollection::VerticesGroup);
270     Цикл — for (int32 Index = 0; Index < Color.Num(); ++Index)
272       Объявляет — const float Value = MuscleAttachmentScalarFieldTArray[Index];
273       Если (1 <= Value && Value <= 2)
275         Записывает в Color[Index] значение FLinearColor(FVector(Value - 1, 0, 2 - Value))
279   Вызывает Out->SetValue(MoveTemp(InCollection), Context)
```

<a id="sym-221580"></a>

## FComputeFiberFieldNode::GetNonZeroIndices

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshComputeFiberFieldNode.cpp, строка 284 · function

```
TArray<int32> FComputeFiberFieldNode::GetNonZeroIndices(const TArray<uint8> & Map) const
```

AST · строки 284–304

```
286 Объявляет — int32 NumNonZero = 0;
287 Перебор — for (uint8 Value: Map)
289   Если (Value)
291     Операция — NumNonZero++
294 Объявляет — TArray<int32> Indices;
294 Вызывает Indices.AddUninitialized(NumNonZero)
295 Объявляет — int32 Idx = 0;
296 Цикл — for (int32 Index = 0; Index < Map.Num(); Index++)
298   Если (Map[Index])
300     Записывает в Indices[Idx++] значение Index
303 Возвращает Indices
```

<a id="sym-221581"></a>

## FComputeFiberStreamlineNode::Evaluate

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshComputeFiberFieldNode.cpp, строка 306 · function

```
void FComputeFiberStreamlineNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 306–420

```
308 Если (Out->IsA(&Collection))
310   Вызывает SafeForwardInput(Context, &Collection, &Collection)
312 Иначе
312   Если (Out->IsA(&VectorField))
318     Объявляет — const FManagedArrayCollection& InCollection = GetValue<FManagedArrayCollection>(Context, &Collection);
319     Объявляет — FFieldCollection OutVectorField;
320     Объявляет — TArray<int32> InOriginIndices = GetValue<TArray<int32>>(Context, &OriginIndices);
321     Объявляет — TArray<int32> InInsertionIndices = GetValue<TArray<int32>>(Context, &InsertionIndices);
329     Объявляет — const TManagedArray<int32>* Origin = nullptr;
330     Объявляет — const TManagedArray<int32>* Insertion = nullptr;
331     Если (InOriginIndices.IsEmpty() || InInsertionIndices.IsEmpty())
334       Если (OriginInsertionGroupName.IsEmpty())
336         Вызывает Context.Error(LOCTEXT("OriginInsertionGroupEmpty", "Attr 'OriginInsertionGroupName' cannot be empty."), this, Out)
337         Вызывает SetValue(Context, MoveTemp(OutVectorField), &VectorField)
338         Завершает вызов без значения
342       Если (InOriginIndices.IsEmpty())
344         Если (OriginVertexFieldName.IsEmpty())
346           Вызывает Context.Error(LOCTEXT("OriginVertexFieldEmpty", "Attr 'OriginVertexFieldName' cannot be empty."), this, Out)
347           Вызывает SetValue(Context, MoveTemp(OutVectorField), &VectorField)
348           Завершает вызов без значения
350         Записывает в Origin значение InCollection.FindAttribute<int32>(FName(OriginVertexFieldName), FName(OriginInsertionGroupName))
351         Если (!Origin)
353           Объявляет — const FText ErrorMessage = FText::Format( LOCTEXT("NullOrigin", "Failed to find geometry collection attr '{0}' in group '{1}'"), FText::FromString(OriginVertexFieldName), FText::FromString(OriginInsertionGroupName));
357           Вызывает Context.Error(ErrorMessage, this, Out)
358           Вызывает SetValue(Context, MoveTemp(OutVectorField), &VectorField)
359           Завершает вызов без значения
364       Если (InInsertionIndices.IsEmpty())
366         Если (InsertionVertexFieldName.IsEmpty())
368           Вызывает Context.Error(LOCTEXT("InsertionVertexFieldNameEmpty", "Attr 'InsertionVertexFieldName' cannot be empty."), this, Out)
369           Вызывает SetValue(Context, MoveTemp(OutVectorField), &VectorField)
370           Завершает вызов без значения
372         Записывает в Insertion значение InCollection.FindAttributeTyped<int32>(FName(InsertionVertexFieldName), FName(OriginInsertionGroupName))
373         Если (!Insertion)
375           Объявляет — const FText ErrorMessage = FText::Format( LOCTEXT("NullOrigin", "Failed to find geometry collection attr '{0}' in group '{1}'"), FText::FromString(InsertionVertexFieldName), FText::FromString(OriginInsertionGroupName));
379           Вызывает Context.Error(ErrorMessage, this, Out)
380           Вызывает SetValue(Context, MoveTemp(OutVectorField), &VectorField)
381           Завершает вызов без значения
386     Записывает в InOriginIndices значение Origin ? Origin->GetConstArray() : InOriginIndices
387     Записывает в InInsertionIndices значение Insertion ? Insertion->GetConstArray() : InInsertionIndices
388     Если (InOriginIndices.Num() == 0 || InInsertionIndices.Num() == 0)
390       Вызывает Context.Warning(LOCTEXT("ZeroIndices", "Origin or Insertion array empty, no fiber to compute"), this, Out)
391       Вызывает SetValue(Context, MoveTemp(OutVectorField), &VectorField)
392       Завершает вызов без значения
398     Объявляет — GeometryCollection::Facades::FMuscleActivationFacade MuscleActivation(InCollection);
400     Объявляет — TArray<TArray<TArray<FVector3f>>> Streamlines = MuscleActivation.BuildStreamlines(Origin ? Origin->GetConstArray() : InOriginIndices, Insertion ? Insertion->GetConstArray() : InInsertionIndices, NumLinesMultiplier, MaxStreamlineIterations, MaxPointsPerLine);
404     Цикл — for (int32 i = 0; i < Streamlines.Num(); ++i)
406       Цикл — for (int32 j = 0; j < Streamlines[i].Num(); ++j)
408         Цикл — for (int32 k = 1; k < Streamlines[i][j].Num(); ++k)
410           Вызывает OutVectorField.AddVectorToField(Streamlines[i][j][k - 1], Streamlines[i][j][k])
418     Вызывает SetValue(Context, MoveTemp(OutVectorField), &VectorField)
```

<a id="sym-221582"></a>

## FComputeIslandsNode::Evaluate

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshComputeIslandsNode.cpp, строка 10 · function

```
void FComputeIslandsNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 10–54

```
12 Если (Out->IsA<FManagedArrayCollection>(&Collection))
14   Объявляет — FManagedArrayCollection InCollection = GetValue<FManagedArrayCollection>(Context, &Collection);
16   Объявляет — TManagedArray<int32>& ParticleComponentIndex = InCollection.AddAttribute<int32>("ComponentIndex", FGeometryCollection::VerticesGroup);
17   Объявляет — TManagedArray<FIntVector4>* Elements = InCollection.FindAttribute<FIntVector4>( FTetrahedralCollection::TetrahedronAttribute, FTetrahedralCollection::TetrahedralGroup);
21   Если (Elements)
24     Объявляет — int32 VertsNum = InCollection.NumElements(FGeometryCollection::VerticesGroup);
25     Объявляет — int32 TetsNum = InCollection.NumElements(FTetrahedralCollection::TetrahedralGroup);
26     Если (VertsNum && TetsNum)
28       Объявляет — TArray<TArray<int32>> ConnectedComponents;
29       Вызывает Chaos::Utilities::FindConnectedRegions(Elements->GetConstArray(), ConnectedComponents)
30       Объявляет — TManagedArray<int32>& ComponentIndex = InCollection.ModifyAttribute<int32>("ComponentIndex", FGeometryCollection::VerticesGroup);
32       Вызывает ComponentIndex.Fill(INDEX_NONE)
34       Цикл — for (int32 i = 0; i < ConnectedComponents.Num(); i++)
36         Цикл — for (int32 j = 0; j < ConnectedComponents[i].Num(); j++)
38           Объявляет — int32 ElementIndex = ConnectedComponents[i][j];
39           Цикл — for (int32 ie = 0; ie < 4; ie++)
41             Объявляет — int32 ParticleIndex = (*Elements)[ElementIndex][ie];
42             Если (ComponentIndex[ParticleIndex] == INDEX_NONE)
44               Записывает в ComponentIndex[ParticleIndex] значение i
52   Вызывает SetValue(Context, MoveTemp(InCollection), &Collection)
```

<a id="sym-221583"></a>

## FComputeMuscleActivationDataNode::Evaluate

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshComputeMuscleActivationNode.cpp, строка 23 · function

```
void FComputeMuscleActivationDataNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 23–36

```
25 Объявляет — using namespace GeometryCollection::Facades;
26 Если (Out->IsA(&Collection))
28   Объявляет — FManagedArrayCollection InCollection = GetValue(Context, &Collection);
29   Объявляет — const TArray<int32>& InOriginIndices = GetValue(Context, &OriginIndicesIn);
30   Объявляет — const TArray<int32>& InInsertionIndices = GetValue(Context, &InsertionIndicesIn);
32   Объявляет — FMuscleActivationFacade MuscleActivation(InCollection);
33   Вызывает MuscleActivation.SetUpMuscleActivation(InOriginIndices, InInsertionIndices, ContractionVolumeScale)
34   Вызывает Out->SetValue(MoveTemp(InCollection), Context)
```

<a id="sym-221584"></a>

## FComputeMuscleActivationDataNode_v2::Evaluate

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshComputeMuscleActivationNode.cpp, строка 38 · function

```
void FComputeMuscleActivationDataNode_v2::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 38–54

```
40 Объявляет — using namespace GeometryCollection::Facades;
41 Если (Out->IsA(&Collection))
43   Объявляет — FManagedArrayCollection InCollection = GetValue(Context, &Collection);
44   Объявляет — TArray<int32> InOriginIndices = GetValue(Context, &OriginIndicesIn);
45   Объявляет — TArray<int32> InInsertionIndices = GetValue(Context, &InsertionIndicesIn);
47   Объявляет — FMuscleActivationFacade MuscleActivation(InCollection);
48   Если (!MuscleActivation.SetUpMuscleActivation(InOriginIndices, InInsertionIndices))
50     Вызывает Context.Warning(TEXT("Setup failed, please check the Log for more info."), this, Out)
52   Вызывает Out->SetValue(MoveTemp(InCollection), Context)
```

<a id="sym-221585"></a>

## FindLowestMuscleLengthRatio

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshComputeMuscleActivationNode.cpp, строка 56 · function

```
bool FindLowestMuscleLengthRatio(const FManagedArrayCollection & InCollection,const UAnimSequence & InAnimationAsset,const USkeletalMesh & InSkeletalMesh,TArray<float> & MinLengthRatio)
```

AST · строки 56–213

```
59 Ветка препроцессора — #if WITH_EDITOR
60   Объявляет — using namespace GeometryCollection::Facades;
61   Объявляет — const TManagedArray<FVector3f>* Vertex = InCollection.FindAttributeTyped<FVector3f>("Vertex", FGeometryCollection::VerticesGroup);
62   Если (!Vertex)
64     Вызывает UE_LOGF(LogChaosFlesh, Error, "FindLowestMuscleLengthRatio: No Vertex attribute in the Collection.")
65     Возвращает false
68   Объявляет — FTransformSource TransformSource(InCollection);
69   Если (!TransformSource.IsValid())
71     Вызывает UE_LOGF(LogChaosFlesh, Error, "FindLowestMuscleLengthRatio: TransformSource group in the Collection is not valid.")
72     Возвращает false
74   Объявляет — TSet<int32> Roots;
75   Объявляет — const USkeleton* Skeleton = InSkeletalMesh.GetSkeleton();
76   Объявляет — const FReferenceSkeleton& ReferenceSkeleton = InSkeletalMesh.GetRefSkeleton();
77   Если (Skeleton)
79     Записывает в Roots значение TransformSource.GetTransformSource(Skeleton->GetName(), Skeleton->GetGuid().ToString(), InSkeletalMesh.GetName())
80     Если (Roots.IsEmpty())
82       Вызывает UE_LOGF(LogChaosFlesh, Error, "FindLowestMuscleLengthRatio: The root in the TransformSource group is incompatible with the SkeletalMesh.")
83       Возвращает false
85     Иначе
87       Вызывает ensureMsgf(Roots.Num() == 1, TEXT("Only supports a single root per skeleton.(%s)"), *Skeleton->GetName())
90   Иначе
92     Вызывает UE_LOGF(LogChaosFlesh, Error, "FindLowestMuscleLengthRatio: There's no skeleton in the SkeletalMesh.")
93     Возвращает false
95   Объявляет — const int32 RootTransformOffset = Roots.Array()[0];
96   Объявляет — auto RootShift = [&RootTransformOffset](int32 Transform) { return Transform - RootTransformOffset; };
98   Объявляет — FCollectionTransformFacade TransformFacade(InCollection);
99   Объявляет — TArray<FTransform> RestTransforms = TransformFacade.ComputeCollectionSpaceTransforms();
102   Объявляет — FMemMark Mark(FMemStack::Get());
103   Объявляет — const int32 NumBones = ReferenceSkeleton.GetNum();
104   Объявляет — TArray<FBoneIndexType> BoneIndices;
105   Вызывает BoneIndices.SetNumUninitialized(NumBones)
106   Цикл — for (int32 Index = 0; Index < NumBones; ++Index)
108     Объявляет — int32 SkeletonBoneIndex = Skeleton->GetReferenceSkeleton().FindBoneIndex(ReferenceSkeleton.GetBoneName(Index));
109     Записывает в BoneIndices[Index] значение StaticCast<FBoneIndexType>(SkeletonBoneIndex)
112   Объявляет — FBoneContainer BoneContainer;
113   Вызывает BoneContainer.SetUseRAWData(true)
114   Вызывает BoneContainer.InitializeTo(BoneIndices, UE::Anim::FCurveFilterSettings(), *Skeleton)
116   Объявляет — FCompactPose CompactPose;
117   Вызывает CompactPose.SetBoneContainer(&BoneContainer)
119   Объявляет — FBlendedCurve BlendedCurve;
120   Вызывает BlendedCurve.InitFrom(BoneContainer)
122   Объявляет — UE::Anim::FStackAttributeContainer TempAttributes;
123   Объявляет — FAnimationPoseData AnimationPoseData(CompactPose, BlendedCurve, TempAttributes);
126   Объявляет — FVertexBoneWeightsFacade WeightsFacade(InCollection);
127   Если (!WeightsFacade.IsValid())
129     Вызывает UE_LOGF(LogChaosFlesh, Error, "FindLowestMuscleLengthRatio: No kinematics information in the Collection.")
130     Возвращает false
132   Объявляет — const FMuscleActivationFacade MuscleActivation(InCollection);
133   Если (!MuscleActivation.IsValid())
135     Вызывает UE_LOGF(LogChaosFlesh, Error, "FindLowestMuscleLengthRatio: No muscle activation information in the Collection.")
136     Возвращает false
138   Объявляет — const int32 NumMuscles = MuscleActivation.NumMuscles();
139   Объявляет — TArray<TArray<int32>> OriginBoneIndices, InsertionBoneIndices;
140   Объявляет — TArray<TArray<float>> OriginBoneWeights, InsertionBoneWeights;
141   Объявляет — TArray<FVector3d> OriginPosition, InsertionPosition;
142   Объявляет — TArray<float> OIRestLength;
143   Вызывает OriginBoneIndices.SetNum(NumMuscles)
144   Вызывает InsertionBoneIndices.SetNum(NumMuscles)
145   Вызывает OriginBoneWeights.SetNum(NumMuscles)
146   Вызывает InsertionBoneWeights.SetNum(NumMuscles)
147   Вызывает OriginPosition.SetNum(NumMuscles)
148   Вызывает InsertionPosition.SetNum(NumMuscles)
149   Вызывает OIRestLength.SetNum(NumMuscles)
150   Вызывает MinLengthRatio.Init(FLT_MAX, NumMuscles)
151   Объявляет — auto ChaosVert = [](FVector3f V) { return Chaos::FVec3(V.X, V.Y, V.Z); };
152   Объявляет — auto DoubleVert = [](FVector3f V) { return FVector3d(V.X, V.Y, V.Z); };
153   Цикл — for (int32 MuscleIdx = 0; MuscleIdx < NumMuscles; ++MuscleIdx)
155     Объявляет — const FMuscleActivationData MuscleActivationData = MuscleActivation.GetMuscleActivationData(MuscleIdx);
156     Объявляет — const int32 OriginIdx = MuscleActivationData.OriginInsertionPair[0];
157     Объявляет — const int32 InsertionIdx = MuscleActivationData.OriginInsertionPair[1];
158     Если (ensureMsgf(WeightsFacade.GetBoneIndices().IsValidIndex(OriginIdx), TEXT("Origin index %d is not a valid index in WeightsFacade BoneIndices"), OriginIdx) && ensureMsgf(WeightsFacade.GetBoneIndices().IsValidIndex(InsertionIdx), TEXT("Insertion index %d is not a valid index in WeightsFacade BoneIndices"), InsertionIdx) && ensureMsgf(Vertex->IsValidIndex(OriginIdx), TEXT("Origin index %d is not a valid index in Vertex"), OriginIdx) && ensureMsgf(Vertex->IsValidIndex(InsertionIdx), TEXT("Insertion index %d is not a valid index in Vertex"), InsertionIdx))
163       Записывает в OriginBoneIndices[MuscleIdx] значение WeightsFacade.GetBoneIndices()[OriginIdx]
164       Записывает в InsertionBoneIndices[MuscleIdx] значение WeightsFacade.GetBoneIndices()[InsertionIdx]
165       Записывает в OriginBoneWeights[MuscleIdx] значение WeightsFacade.GetBoneWeights()[OriginIdx]
166       Записывает в InsertionBoneWeights[MuscleIdx] значение WeightsFacade.GetBoneWeights()[InsertionIdx]
167       Записывает в OriginPosition[MuscleIdx] значение DoubleVert((*Vertex)[OriginIdx])
168       Записывает в InsertionPosition[MuscleIdx] значение DoubleVert((*Vertex)[InsertionIdx])
169       Записывает в OIRestLength[MuscleIdx] значение ((*Vertex)[OriginIdx] - (*Vertex)[InsertionIdx]).Size()
173   Цикл — for (int32 Frame = 0; Frame < InAnimationAsset.GetNumberOfSampledKeys(); ++Frame)
175     Объявляет — const FAnimExtractContext ExtractionContext(double(InAnimationAsset.GetTimeAtFrame(Frame)));
176     Вызывает InAnimationAsset.GetAnimationPose(AnimationPoseData, ExtractionContext)
177     Объявляет — TArray<FTransform> ComponentSpaceTransforms;
178     Вызывает FAnimationRuntime::FillUpComponentSpaceTransforms(ReferenceSkeleton, AnimationPoseData.GetPose().GetBones(), ComponentSpaceTransforms)
180     Цикл — for (int32 MuscleIdx = 0; MuscleIdx < NumMuscles; ++MuscleIdx)
182       Объявляет — FVector3d OriginPos(0.f), InsertionPos(0.f);
183       Цикл — for (int32 InfluenceIdx = 0; InfluenceIdx < OriginBoneIndices[MuscleIdx].Num(); ++InfluenceIdx)
185         Объявляет — const int32 OBoneIdx = OriginBoneIndices[MuscleIdx][InfluenceIdx];
186         Объявляет — const float OBoneWeight = OriginBoneWeights[MuscleIdx][InfluenceIdx];
187         Объявляет — const int32 ShiftedOBoneIdx = RootShift(OBoneIdx);
188         Если (RestTransforms.IsValidIndex(OBoneIdx) && ComponentSpaceTransforms.IsValidIndex(ShiftedOBoneIdx))
191           Обновляет OriginPos операцией += с ComponentSpaceTransforms[ShiftedOBoneIdx].TransformPosition(RestTransforms[OBoneIdx].InverseTransformPosition(OriginPosition[MuscleIdx])) * OBoneWeight
194       Цикл — for (int32 InfluenceIdx = 0; InfluenceIdx < InsertionBoneIndices[MuscleIdx].Num(); ++InfluenceIdx)
196         Объявляет — const int32 IBoneIdx = InsertionBoneIndices[MuscleIdx][InfluenceIdx];
197         Объявляет — const float IBoneWeight = InsertionBoneWeights[MuscleIdx][InfluenceIdx];
198         Объявляет — const int32 ShiftedIBoneIdx = RootShift(IBoneIdx);
199         Если (RestTransforms.IsValidIndex(IBoneIdx) && ComponentSpaceTransforms.IsValidIndex(ShiftedIBoneIdx))
202           Обновляет InsertionPos операцией += с ComponentSpaceTransforms[ShiftedIBoneIdx].TransformPosition(RestTransforms[IBoneIdx].InverseTransformPosition(InsertionPosition[MuscleIdx])) * IBoneWeight
205       Объявляет — float Ratio = (OriginPos - InsertionPos).Size() / OIRestLength[MuscleIdx];
206       Записывает в MinLengthRatio[MuscleIdx] значение FMath::Min(MinLengthRatio[MuscleIdx], Ratio)
209   Возвращает true
210   Ветка препроцессора — #else
211     Возвращает false
```

<a id="sym-221586"></a>

## FindLowestMuscleLengthRatio::__anon603c77040102

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshComputeMuscleActivationNode.cpp, строка 96 · function

```
FindLowestMuscleLengthRatio::__anon603c77040102(int32 Transform)
```

Лямбда AST · строки 96–96

```
96 Захват лямбды — [&RootTransformOffset]
96 Возвращает Transform - RootTransformOffset
```

<a id="sym-221587"></a>

## FindLowestMuscleLengthRatio::__anon603c77040202

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshComputeMuscleActivationNode.cpp, строка 151 · function

```
FindLowestMuscleLengthRatio::__anon603c77040202(FVector3f V)
```

Лямбда AST · строки 151–151

```
151 Захват лямбды — []
151 Возвращает Chaos::FVec3(V.X, V.Y, V.Z)
```

<a id="sym-221588"></a>

## FindLowestMuscleLengthRatio::__anon603c77040302

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshComputeMuscleActivationNode.cpp, строка 152 · function

```
FindLowestMuscleLengthRatio::__anon603c77040302(FVector3f V)
```

Лямбда AST · строки 152–152

```
152 Захват лямбды — []
152 Возвращает FVector3d(V.X, V.Y, V.Z)
```

<a id="sym-221589"></a>

## __anon603c77040402

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshComputeMuscleActivationNode.cpp, строка 219 · function

```
__anon603c77040402(UE::Dataflow::FContext& Context)
```

Лямбда AST · строки 219–222

```
218 Захват лямбды — [this]
221 Записывает в ParameterMethod значение EParameterMethod::Global
```

<a id="sym-221590"></a>

## __anon603c77040502

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshComputeMuscleActivationNode.cpp, строка 225 · function

```
__anon603c77040502(UE::Dataflow::FContext& Context)
```

Лямбда AST · строки 225–284

```
224 Захват лямбды — [this]
226 Объявляет — TObjectPtr<UAnimSequence> InAnimationAsset = GetValue(Context, &AnimationAsset);
227 Объявляет — TObjectPtr<USkeletalMesh> InSkeletalMesh = GetValue(Context, &SkeletalMesh);
228 Если (InAnimationAsset && InSkeletalMesh)
230   Объявляет — const FManagedArrayCollection& InCollection = GetValue(Context, &Collection);
231   Объявляет — GeometryCollection::Facades::FMuscleActivationFacade MuscleActivation(InCollection);
232   Объявляет — TArray<float> MinLengthRatio;
233   Объявляет — auto ScaledMinLength = [this](float Length) { return 1.f - (1.f - Length) * ThresholdScalingPercent / 100.f; };
237   Если (FindLowestMuscleLengthRatio(InCollection, *InAnimationAsset, *InSkeletalMesh, MinLengthRatio))
239     Объявляет — const int32 NumMuscles = MinLengthRatio.Num();
240     Цикл — for (int32 Idx = 0; Idx < ParameterArray.Num(); ++Idx)
242       Объявляет — const FString MuscleName = ParameterArray[Idx].MuscleName;
243       Объявляет — const int32 MuscleIndex = MuscleActivation.FindMuscleIndexByName(MuscleName);
244       Если (MinLengthRatio.IsValidIndex(MuscleIndex))
246         Объявляет — const float ScaledRatio = ScaledMinLength(MinLengthRatio[MuscleIndex]);
247         Если (ScaledRatio > 0 && ScaledRatio < 1)
249           Записывает в ParameterArray[Idx].MuscleLengthRatioThresholdForMaxActivation значение ScaledRatio
251         Иначе
253           Если (MinLengthRatio[MuscleIndex] > 0 && MinLengthRatio[MuscleIndex] < 1)
255             Вызывает UE_LOGF(LogChaosFlesh, Error, "SetMuscleActivationParameter::ImportLowestMuscleLengthRatio: Muscle [%ls] index [%d] has minimum origin-insertion length ratio %.2f (scaled to %.2f) across the whole animation.", *MuscleName, MuscleIndex, MinLengthRatio[MuscleIndex], ScaledRatio)
259           Иначе
261             Вызывает UE_LOGF(LogChaosFlesh, Warning, "SetMuscleActivationParameter::ImportLowestMuscleLengthRatio: Muscle [%ls] index [%d] has minimum origin-insertion length ratio %.2f across the whole animation.", *MuscleName, MuscleIndex, MinLengthRatio[MuscleIndex])
267       Иначе
269         Вызывает UE_LOGF(LogChaosFlesh, Error, "SetMuscleActivationParameter::ImportLowestMuscleLengthRatio: Geometry [%ls] is not a valid muscle.", *MuscleName)
272         Вызывает Context.Error(FString::Printf( TEXT("ImportLowestMuscleLengthRatio: Geometry [%s] is not a valid muscle."), *MuscleName), this)
279   Иначе
281     Вызывает Context.Error(TEXT("FindLowestMuscleLengthRatio failed, please check the Log for more info."), this)
```

<a id="sym-221591"></a>

## __anon603c77040502::__anon603c77040602

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshComputeMuscleActivationNode.cpp, строка 233 · function

```
__anon603c77040502::__anon603c77040602(float Length)
```

Лямбда AST · строки 233–235

```
233 Захват лямбды — [this]
234 Возвращает 1.f - (1.f - Length) * ThresholdScalingPercent / 100.f
```

<a id="sym-221592"></a>

## __anon603c77040702

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshComputeMuscleActivationNode.cpp, строка 287 · function

```
__anon603c77040702(UE::Dataflow::FContext& Context)
```

Лямбда AST · строки 287–312

```
286 Захват лямбды — [this]
288 Объявляет — using namespace GeometryCollection::Facades;
289 Объявляет — const FManagedArrayCollection& InCollection = GetValue(Context, &Collection);
290 Объявляет — const FMuscleActivationFacade MuscleActivation(InCollection);
291 Вызывает ParameterArray.SetNum(MuscleActivation.NumMuscles())
292 Цикл — for (int32 MuscleIdx = 0; MuscleIdx < MuscleActivation.NumMuscles(); ++MuscleIdx)
294   Записывает в ParameterArray[MuscleIdx].MuscleName значение MuscleActivation.FindMuscleName(MuscleIdx)
296   Если (MuscleActivation.IsValid())
298     Объявляет — const FMuscleActivationData MuscleActivationData = MuscleActivation.GetMuscleActivationData(MuscleIdx);
299     Записывает в ParameterArray[MuscleIdx].ContractionVolumeScale значение MuscleActivationData.ContractionVolumeScale.Num() ? MuscleActivationData.ContractionVolumeScale[0] : ContractionVolumeScale
300     Записывает в ParameterArray[MuscleIdx].FiberLengthRatioAtMaxActivation значение MuscleActivationData.FiberLengthRatioAtMaxActivation
301     Записывает в ParameterArray[MuscleIdx].MuscleLengthRatioThresholdForMaxActivation значение MuscleActivationData.MuscleLengthRatioThresholdForMaxActivation
302     Записывает в ParameterArray[MuscleIdx].InflationVolumeScale значение MuscleActivationData.InflationVolumeScale
304   Иначе
306     Записывает в ParameterArray[MuscleIdx].ContractionVolumeScale значение ContractionVolumeScale
307     Записывает в ParameterArray[MuscleIdx].FiberLengthRatioAtMaxActivation значение GlobalFiberLengthRatioAtMaxActivation
308     Записывает в ParameterArray[MuscleIdx].MuscleLengthRatioThresholdForMaxActivation значение GlobalMuscleLengthRatioThresholdForMaxActivation
309     Записывает в ParameterArray[MuscleIdx].InflationVolumeScale значение GlobalInflationVolumeScale
```

<a id="sym-221593"></a>

## __anon603c77040802

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshComputeMuscleActivationNode.cpp, строка 315 · function

```
__anon603c77040802(UE::Dataflow::FContext& Context)
```

Лямбда AST · строки 315–323

```
314 Захват лямбды — [this]
316 Цикл — for (int32 Idx = 0; Idx < ParameterArray.Num(); ++Idx)
318   Записывает в ParameterArray[Idx].ContractionVolumeScale значение ContractionVolumeScale
319   Записывает в ParameterArray[Idx].FiberLengthRatioAtMaxActivation значение GlobalFiberLengthRatioAtMaxActivation
320   Записывает в ParameterArray[Idx].MuscleLengthRatioThresholdForMaxActivation значение GlobalMuscleLengthRatioThresholdForMaxActivation
321   Записывает в ParameterArray[Idx].InflationVolumeScale значение GlobalInflationVolumeScale
```

<a id="sym-221594"></a>

## __anon603c77040902

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshComputeMuscleActivationNode.cpp, строка 326 · function

```
__anon603c77040902(UE::Dataflow::FContext& Context)
```

Лямбда AST · строки 326–329

```
325 Захват лямбды — [this]
328 Записывает в ParameterMethod значение EParameterMethod::Custom
```

<a id="sym-221595"></a>

## FSetMuscleActivationParameterNode::FSetMuscleActivationParameterNode

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshComputeMuscleActivationNode.cpp, строка 215 · function

```
FSetMuscleActivationParameterNode::FSetMuscleActivationParameterNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 215–341

```
216 Инициализирует — : FDataflowNode(InParam, InGuid) , ApplyGlobalParameters( FDataflowFunctionProperty::FDelegate::CreateLambda([this](UE::Dataflow::FContext& Context) { // triggers node invalidation ParameterMethod = EParameterMethod::Global; })) , ImportLowestMuscleLengthRatio( FDataflowFunctionProperty::FDelegate::CreateLambda([this](UE::Dataflow::FContext& Context) { TObjectPtr<UAnimSequence> InAnimationAsset = GetValue(Context, &AnimationAsset); TObjectPtr<USkeletalMesh> InSkeletalMesh = GetValue(Context, &SkeletalMesh); if (InAnimationAsset && InSkeletalMesh) { const FManagedArrayCollection& InCollection = GetValue(Context, &Collection); GeometryCollection::Facades::FMuscleActivationFacade MuscleActivation(InCollection); TArray<float> MinLengthRatio; auto ScaledMinLength = [this](float Length) { return 1.f - (1.f - Length) * ThresholdScalingPercent / 100.f; }; if (FindLowestMuscleLengthRatio(InCollection, *InAnimationAsset, *InSkeletalMesh, MinLengthRatio)) //success { const int32 NumMuscles = MinLengthRatio.Num(); for (int32 Idx = 0; Idx < ParameterArray.Num(); ++Idx) { const FString MuscleName = ParameterArray[Idx].MuscleName; const int32 MuscleIndex = MuscleActivation.FindMuscleIndexByName(MuscleName); if (MinLengthRatio.IsValidIndex(MuscleIndex)) { const float ScaledRatio = ScaledMinLength(MinLengthRatio[MuscleIndex]); if (ScaledRatio > 0 && ScaledRatio < 1) { ParameterArray[Idx].MuscleLengthRatioThresholdForMaxActivation = ScaledRatio; } else { if (MinLengthRatio[MuscleIndex] > 0 && MinLengthRatio[MuscleIndex] < 1) { UE_LOGF(LogChaosFlesh, Error, "SetMuscleActivationParameter::ImportLowestMuscleLengthRatio: Muscle [%ls] index [%d] has minimum origin-insertion length ratio %.2f (scaled to %.2f) across the whole animation.", *MuscleName, MuscleIndex, MinLengthRatio[MuscleIndex], ScaledRatio); } else { UE_LOGF(LogChaosFlesh, Warning, "SetMuscleActivationParameter::ImportLowestMuscleLengthRatio: Muscle [%ls] index [%d] has minimum origin-insertion length ratio %.2f across the whole animation.", *MuscleName, MuscleIndex, MinLengthRatio[MuscleIndex]); } } } else { UE_LOGF(LogChaosFlesh, Error, "SetMuscleActivationParameter::ImportLowestMuscleLengthRatio: Geometry [%ls] is not a valid muscle.", *MuscleName); Context.Error(FString::Printf( TEXT("ImportLowestMuscleLengthRatio: Geometry [%s] is not a valid muscle."), *MuscleName), this); } } } else { Context.Error(TEXT("FindLowestMuscleLengthRatio failed, please check the Log for more info."), this); } } })) , ImportAllMuscleNames( FDataflowFunctionProperty::FDelegate::CreateLambda([this](UE::Dataflow::FContext& Context) { using namespace GeometryCollection::Facades; const FManagedArrayCollection& InCollection = GetValue(Context, &Collection); const FMuscleActivationFacade MuscleActivation(InCollection); ParameterArray.SetNum(MuscleActivation.NumMuscles()); for (int32 MuscleIdx = 0; MuscleIdx < MuscleActivation.NumMuscles(); ++MuscleIdx) { ParameterArray[MuscleIdx].MuscleName = MuscleActivation.FindMuscleName(MuscleIdx); // load existing attributes if (MuscleActivation.IsValid()) { const FMuscleActivationData MuscleActivationData = MuscleActivation.GetMuscleActivationData(MuscleIdx); ParameterArray[MuscleIdx].ContractionVolumeScale = MuscleActivationData.ContractionVolumeScale.Num() ? MuscleActivationData.ContractionVolumeScale[0] : ContractionVolumeScale; ParameterArray[MuscleIdx].FiberLengthRatioAtMaxActivation = MuscleActivationData.FiberLengthRatioAtMaxActivation; ParameterArray[MuscleIdx].MuscleLengthRatioThresholdForMaxActivation = MuscleActivationData.MuscleLengthRatioThresholdForMaxActivation; ParameterArray[MuscleIdx].InflationVolumeScale = MuscleActivationData.InflationVolumeScale; } else { ParameterArray[MuscleIdx].ContractionVolumeScale = ContractionVolumeScale; ParameterArray[MuscleIdx].FiberLengthRatioAtMaxActivation = GlobalFiberLengthRatioAtMaxActivation; ParameterArray[MuscleIdx].MuscleLengthRatioThresholdForMaxActivation = GlobalMuscleLengthRatioThresholdForMaxActivation; ParameterArray[MuscleIdx].InflationVolumeScale = GlobalInflationVolumeScale; } } })) , ResetToGlobalParameters( FDataflowFunctionProperty::FDelegate::CreateLambda([this](UE::Dataflow::FContext& Context) { for (int32 Idx = 0; Idx < ParameterArray.Num(); ++Idx) { ParameterArray[Idx].ContractionVolumeScale = ContractionVolumeScale; ParameterArray[Idx].FiberLengthRatioAtMaxActivation = GlobalFiberLengthRatioAtMaxActivation; ParameterArray[Idx].MuscleLengthRatioThresholdForMaxActivation = GlobalMuscleLengthRatioThresholdForMaxActivation; ParameterArray[Idx].InflationVolumeScale = GlobalInflationVolumeScale; } })) , ApplyCustomParameters( FDataflowFunctionProperty::FDelegate::CreateLambda([this](UE::Dataflow::FContext& Context) { // triggers node invalidation ParameterMethod = EParameterMethod::Custom; }))
331 Вызывает RegisterInputConnection(&Collection)
332 Вызывает RegisterInputConnection(&AnimationAsset) .SetCanHidePin(true) .SetPinIsHidden(true)
335 Вызывает RegisterInputConnection(&SkeletalMesh) .SetCanHidePin(true) .SetPinIsHidden(true)
338 Вызывает RegisterOutputConnection(&Collection, &Collection)
340 Вызывает FLengthActivationUtils::SetDefaultLengthActivationCurve(GlobalLengthActivationCurve)
```

<a id="sym-221596"></a>

## FSetMuscleActivationParameterNode::Evaluate

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshComputeMuscleActivationNode.cpp, строка 344 · function

```
void FSetMuscleActivationParameterNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 344–391

```
346 Объявляет — using namespace GeometryCollection::Facades;
347 Если (Out->IsA(&Collection))
349   Объявляет — FManagedArrayCollection InCollection = GetValue(Context, &Collection);
350   Если (IsConnected(&Collection))
352     Объявляет — FMuscleActivationFacade MuscleActivation(InCollection);
353     Вызывает MuscleActivation.UpdateGlobalMuscleActivationParameters( ContractionVolumeScale, GlobalFiberLengthRatioAtMaxActivation, GlobalMuscleLengthRatioThresholdForMaxActivation, GlobalInflationVolumeScale)
358     Если (bUseLengthActivationCurve)
360       Объявляет — Chaos::FLinearCurve ChaosCurve;
361       Вызывает GlobalLengthActivationCurve.GetRichCurveConst()->ConvertToChaosCurve(ChaosCurve)
362       Вызывает MuscleActivation.UpdateGlobalLengthActivationCurve(ChaosCurve)
364     Если (ParameterMethod == EParameterMethod::Custom)
367       Цикл — for (int32 Idx = 0; Idx < ParameterArray.Num(); ++Idx)
369         Объявляет — FPerMuscleParameter Params = ParameterArray[Idx];
370         Объявляет — int32 MuscleIndex = MuscleActivation.FindMuscleIndexByName(Params.MuscleName);
371         Если (MuscleActivation.IsValidMuscleIndex(MuscleIndex))
373           Вызывает MuscleActivation.UpdateMuscleActivationParameters( MuscleIndex, Params.ContractionVolumeScale, Params.FiberLengthRatioAtMaxActivation, Params.MuscleLengthRatioThresholdForMaxActivation, Params.InflationVolumeScale)
379           Если (Params.bUseLengthActivationCurve)
381             Объявляет — Chaos::FLinearCurve ChaosCurve;
382             Вызывает Params.LengthActivationCurve.GetRichCurveConst()->ConvertToChaosCurve(ChaosCurve)
383             Вызывает MuscleActivation.UpdateLengthActivationCurve(MuscleIndex, ChaosCurve)
389   Вызывает Out->SetValue(MoveTemp(InCollection), Context)
```

<a id="sym-221597"></a>

## FSetMuscleActivationParameterNode::ShouldInvalidateOnPropertyChanged

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshComputeMuscleActivationNode.cpp, строка 393 · function

```
bool FSetMuscleActivationParameterNode::ShouldInvalidateOnPropertyChanged(const FPropertyChangedEvent & InPropertyChangedEvent) const
```

AST · строки 393–405

```
395 Объявляет — const FName ChangedPropertyName = InPropertyChangedEvent.GetMemberPropertyName();
396 Если (ChangedPropertyName == GET_MEMBER_NAME_CHECKED(FSetMuscleActivationParameterNode, ParameterArray) || ChangedPropertyName == GET_MEMBER_NAME_CHECKED(FSetMuscleActivationParameterNode, ImportAllMuscleNames) || ChangedPropertyName == GET_MEMBER_NAME_CHECKED(FSetMuscleActivationParameterNode, ResetToGlobalParameters) || ChangedPropertyName == GET_MEMBER_NAME_CHECKED(FSetMuscleActivationParameterNode, ThresholdScalingPercent) || ChangedPropertyName == GET_MEMBER_NAME_CHECKED(FSetMuscleActivationParameterNode, ImportLowestMuscleLengthRatio))
402   Возвращает false
404 Возвращает Super::ShouldInvalidateOnPropertyChanged(InPropertyChangedEvent)
```

<a id="sym-221598"></a>

## __anon603c77040a02

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshComputeMuscleActivationNode.cpp, строка 411 · function

```
__anon603c77040a02(UE::Dataflow::FContext& Context)
```

Лямбда AST · строки 411–433

```
410 Захват лямбды — [this]
412 Вызывает CurveMuscleNameArray.Empty()
413 Если (TObjectPtr<const USkeletalMesh> InSkeletalMesh = GetValue(Context, &SkeletalMesh))
415   Перебор — for (const UAssetUserData* AssetUserData : *InSkeletalMesh->GetAssetUserDataArray())
417     Если (const UAnimCurveMetaData* AnimCurveMetaData = Cast<UAnimCurveMetaData>(AssetUserData))
419       Объявляет — TArray<FName> CurveNamesArray;
420       Вызывает AnimCurveMetaData->GetCurveMetaDataNames(CurveNamesArray)
421       Вызывает CurveNamesArray.Sort([](const FName& A, const FName& B) { return A.ToString() < B.ToString(); })
426       Перебор — for (FName Curvename : CurveNamesArray)
428         Вызывает CurveMuscleNameArray.Add(FCurveMuscleName(Curvename.ToString(), FString()))
```

<a id="sym-221599"></a>

## __anon603c77040a02::__anon603c77040b02

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshComputeMuscleActivationNode.cpp, строка 422 · function

```
__anon603c77040a02::__anon603c77040b02(const FName& A, const FName& B)
```

Лямбда AST · строки 422–424

```
421 Захват лямбды — []
423 Возвращает A.ToString() < B.ToString()
```

<a id="sym-221600"></a>

## __anon603c77040c02

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshComputeMuscleActivationNode.cpp, строка 436 · function

```
__anon603c77040c02(UE::Dataflow::FContext& Context)
```

Лямбда AST · строки 436–438

```
435 Захват лямбды — [this]
436 Пустое тело функции.
```

<a id="sym-221601"></a>

## FReadSkeletalMeshCurvesDataflowNode::FReadSkeletalMeshCurvesDataflowNode

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshComputeMuscleActivationNode.cpp, строка 407 · function

```
FReadSkeletalMeshCurvesDataflowNode::FReadSkeletalMeshCurvesDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 407–444

```
408 Инициализирует — : FDataflowNode(InParam, InGuid) , ImportSKMCurveNames( FDataflowFunctionProperty::FDelegate::CreateLambda([this](UE::Dataflow::FContext& Context) { CurveMuscleNameArray.Empty(); if (TObjectPtr<const USkeletalMesh> InSkeletalMesh = GetValue(Context, &SkeletalMesh)) { for (const UAssetUserData* AssetUserData : *InSkeletalMesh->GetAssetUserDataArray()) { if (const UAnimCurveMetaData* AnimCurveMetaData = Cast<UAnimCurveMetaData>(AssetUserData)) { TArray<FName> CurveNamesArray; AnimCurveMetaData->GetCurveMetaDataNames(CurveNamesArray); CurveNamesArray.Sort([](const FName& A, const FName& B) { return A.ToString() < B.ToString(); }); for (FName Curvename : CurveNamesArray) { CurveMuscleNameArray.Add(FCurveMuscleName(Curvename.ToString(), FString())); } } } } })) , AssignSKMCurveToMuscle( FDataflowFunctionProperty::FDelegate::CreateLambda([this](UE::Dataflow::FContext& Context) { // just triggers node invalidation }))
440 Вызывает RegisterInputConnection(&Collection)
441 Вызывает RegisterInputConnection(&SkeletalMesh)
442 Вызывает RegisterOutputConnection(&Collection, &Collection)
443 Вызывает RegisterOutputConnection(&GeometrySelection)
```

<a id="sym-221602"></a>

## FReadSkeletalMeshCurvesDataflowNode::Evaluate

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshComputeMuscleActivationNode.cpp, строка 446 · function

```
void FReadSkeletalMeshCurvesDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 446–477

```
448 Объявляет — using namespace GeometryCollection::Facades;
449 Если (Out->IsA(&Collection) || Out->IsA(&GeometrySelection))
451   Объявляет — FManagedArrayCollection InCollection = GetValue(Context, &Collection);
452   Объявляет — FMuscleActivationFacade MuscleActivationFacade(InCollection);
453   Объявляет — TArray<int32> MuscleCurveGeometry;
454   Если (MuscleActivationFacade.IsValid())
456     Перебор — for (const FCurveMuscleName& CurveMuscleName : CurveMuscleNameArray)
458       Объявляет — const int32 MuscleIdx = MuscleActivationFacade.AssignCurveName(CurveMuscleName.CurveName, CurveMuscleName.MuscleName);
459       Если (MuscleIdx != INDEX_NONE)
461         Вызывает MuscleCurveGeometry.Add(MuscleActivationFacade.FindMuscleGeometryIndex(MuscleIdx))
463       Иначе
465         Вызывает UE_LOGF(LogChaosFlesh, Error, "ReadSkeletalMeshCurves: Geometry %ls (connecting to curve %ls) is not an active muscle.", *CurveMuscleName.MuscleName, *CurveMuscleName.CurveName)
471   Объявляет — FDataflowGeometrySelection OutGeometrySelection;
472   Вызывает OutGeometrySelection.Initialize(InCollection.NumElements(FGeometryCollection::GeometryGroup), false)
473   Вызывает OutGeometrySelection.SetFromArray(MuscleCurveGeometry)
474   Вызывает SetValue(Context, MoveTemp(InCollection), &Collection)
475   Вызывает SetValue(Context, MoveTemp(OutGeometrySelection), &GeometrySelection)
```

<a id="sym-221603"></a>

## FReadSkeletalMeshCurvesDataflowNode::ShouldInvalidateOnPropertyChanged

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshComputeMuscleActivationNode.cpp, строка 479 · function

```
bool FReadSkeletalMeshCurvesDataflowNode::ShouldInvalidateOnPropertyChanged(const FPropertyChangedEvent & InPropertyChangedEvent) const
```

AST · строки 479–488

```
481 Объявляет — const FName ChangedPropertyName = InPropertyChangedEvent.GetMemberPropertyName();
482 Если (ChangedPropertyName == GET_MEMBER_NAME_CHECKED(FReadSkeletalMeshCurvesDataflowNode, CurveMuscleNameArray) || ChangedPropertyName == GET_MEMBER_NAME_CHECKED(FReadSkeletalMeshCurvesDataflowNode, ImportSKMCurveNames))
485   Возвращает false
487 Возвращает Super::ShouldInvalidateOnPropertyChanged(InPropertyChangedEvent)
```

<a id="sym-221604"></a>

## FCreateTetrahedronDataflowNode::Evaluate

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshCreateTetrahedronNode.cpp, строка 40 · function

```
void FCreateTetrahedronDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 40–190

```
42 Если (Out->IsA<DataType>(&Collection))
44   Объявляет — TUniquePtr<FFleshCollection> InCollectionVal(GetValue<DataType>(Context, &Collection).NewCopy<FFleshCollection>());
45   Объявляет — Chaos::FFleshCollectionFacade Target(*InCollectionVal.Get());
47   Объявляет — TUniquePtr<FFleshCollection> InSourceCollectionVal(GetValue<DataType>(Context, &SourceCollection).NewCopy<FFleshCollection>());
48   Объявляет — Chaos::FFleshCollectionFacade Source(*InSourceCollectionVal.Get());
50   Если (Source.IsValid() && Target.IsValid())
52     Объявляет — auto GetParentIndex = [&Target, &Source](int32 Gdx) { if (Gdx >= 0) { if (Target.IsHierarchyValid()) { if (Gdx < Source.GeometryToTransformIndex.Num() && Gdx < Target.GeometryToTransformIndex.Num()) { int32 SrcTdx = Source.GeometryToTransformIndex[Gdx], Tdx = Target.GeometryToTransformIndex[Gdx]; if (0 <= SrcTdx && SrcTdx < Source.BoneName.Num() && 0 <= Tdx && Tdx < Target.BoneName.Num()) { if (Source.BoneName[SrcTdx].Equals(Target.BoneName[Tdx])) { return Target.Parent[Tdx]; } } } } } return (int32)INDEX_NONE; };
74     Объявляет — TArray<int32> ProcessGeometryIndices = UE::Dataflow::GetMatchingMeshIndices(Selection, InSourceCollectionVal.Get());
76     Объявляет — TArray<TUniquePtr<FFleshCollection>> CollectionBuffer;
77     Цикл — for (int32 Gdx = 0; Gdx < Source.NumGeometry(); Gdx++)
79       Если (ProcessGeometryIndices.Contains(Gdx))
81         Вызывает CollectionBuffer.Add(TUniquePtr<FFleshCollection>(new FFleshCollection()))
83       Иначе
84         Вызывает CollectionBuffer.Add(nullptr)
87     Объявляет — TArray<FTransform> ComponentTransform;
88     Вызывает Source.GlobalMatrices(ComponentTransform)
90     Вызывает ParallelFor(ProcessGeometryIndices.Num(), [&](int32 i) { int32 Gdx = ProcessGeometryIndices[i]; int32 Tdx = Source.GeometryToTransformIndex[Gdx]; FFleshCollection& TetCollection = *CollectionBuffer[Gdx]; UE::Geometry::FDynamicMesh3 DynamicMesh; int32 vStart = Source.VertexStart[Gdx], vEnd = vStart + Source.VertexCount[Gdx]; for (int Vdx = vStart; Vdx < vEnd; Vdx++) DynamicMesh.AppendVertex(ComponentTransform[Tdx].TransformPosition(FVector(Source.Vertex[Vdx]))); int32 fStart = Source.FaceStart[Gdx], fEnd = fStart + Source.FaceCount[Gdx]; for (int Fdx = fStart; Fdx < fEnd; Fdx++) DynamicMesh.AppendTriangle(Source.Indices[Fdx] - FIntVector(vStart)); DynamicMesh.CompactInPlace(); if (Method == TetMeshingMethod::IsoStuffing) { EvaluateIsoStuffing(Context, TetCollection, DynamicMesh); } else if (Method == TetMeshingMethod::TetWild) { EvaluateTetWild(Context, TetCollection, DynamicMesh); } if (TetCollection.NumElements(FGeometryCollection::VerticesGroup)) { TSet<int32> VertexToDeleteSet; GeometryCollectionAlgo::ComputeStaleVertices(&TetCollection, VertexToDeleteSet); TArray<int32> SortedVertices = VertexToDeleteSet.Array(); SortedVertices.Sort(); if (VertexToDeleteSet.Num()) TetCollection.RemoveElements(FGeometryCollection::VerticesGroup, SortedVertices); } }, ProcessGeometryIndices.Num() < 2? EParallelForFlags::ForceSingleThread : EParallelForFlags::None)
121     Объявляет — auto AppendProcessedGeometry = [&ProcessGeometryIndices, &CollectionBuffer, &Source, &Target]() { // find the index in the to transform group based on name auto FindParentIndexFromName = [&Target](FString fpName) { if (!fpName.IsEmpty()) { for (int32 i = 0; i < Target.BoneName.Num(); i++) if (Target.BoneName[i].Equals(fpName)) return i; } return (int32)INDEX_NONE; }; for (int32 Sdx = 0; Sdx < ProcessGeometryIndices.Num(); Sdx++) { int32 Gdx = ProcessGeometryIndices[Sdx]; if (CollectionBuffer[Gdx] && CollectionBuffer[Gdx]->NumElements(FGeometryCollection::GeometryGroup)) { int32 GeomIndex = Target.AppendGeometry(*CollectionBuffer[Gdx]); // source data int32 SourceNumTransforms = Source.NumTransforms(); int32 SourceTransformIndex = Source.GeometryToTransformIndex[Gdx]; int32 SourceTransformParent = (0 <= SourceTransformIndex && SourceTransformIndex < SourceNumTransforms) ? Source.Parent[SourceTransformIndex] : INDEX_NONE; FString SourceParentName = (0 <= SourceTransformParent && SourceTransformParent < SourceNumTransforms) ? Source.BoneName[SourceTransformParent] : FString(""); // target data int32 ToNumTransforms = Target.NumTransforms(); int32 ToGeomTransformIndex = Target.GeometryToTransformIndex[GeomIndex]; FString TetName = FString::Printf(TEXT("Tet%d"), GeomIndex); if (0 <= SourceTransformIndex && SourceTransformIndex < SourceNumTransforms) { if (!Source.BoneName[SourceTransformIndex].IsEmpty()) { TetName = FString::Printf(TEXT("%s_%s"), *Source.BoneName[SourceTransformIndex], *TetName); } } if (0 <= ToGeomTransformIndex && ToGeomTransformIndex < ToNumTransforms) { // set the name Target.BoneName.ModifyAt(ToGeomTransformIndex,TetName); // set transform to geometry and geometry to transform mappings Target.TransformToGeometryIndex.ModifyAt(ToGeomTransformIndex, GeomIndex); Target.GeometryToTransformIndex.ModifyAt(GeomIndex, ToGeomTransformIndex); // set the parent and child mappings Target.Parent.ModifyAt(ToGeomTransformIndex,FindParentIndexFromName(SourceParentName)); if (Target.Parent[ToGeomTransformIndex] != INDEX_NONE) { Target.Child.Modify()[Target.Parent[ToGeomTransformIndex]].Add(ToGeomTransformIndex); } if (ToGeomTransformIndex != INDEX_NONE) { int32 VertexEnd = Target.VertexStart[GeomIndex] + Target.VertexCount[GeomIndex]; FTransform3f ParentTransform = Target.GlobalMatrix3f(ToGeomTransformIndex); for (int Vdx = Target.VertexStart[GeomIndex]; Vdx < VertexEnd; Vdx++) { Target.Vertex.ModifyAt(Vdx,ParentTransform.InverseTransformPosition(Target.Vertex[Vdx])); } } } } } };
184     Вызывает AppendProcessedGeometry()
186     Вызывает GeometryCollection::Facades::FCollectionTransformFacade(*InCollectionVal.Get()).EnforceSingleRoot("root")
188   Вызывает SetValue<const DataType&>(Context, *InCollectionVal, &Collection)
```

<a id="sym-221605"></a>

## FCreateTetrahedronDataflowNode::Evaluate::__anon1ef782e00102

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshCreateTetrahedronNode.cpp, строка 53 · function

```
FCreateTetrahedronDataflowNode::Evaluate::__anon1ef782e00102(int32 Gdx)
```

Лямбда AST · строки 53–72

```
52 Захват лямбды — [&Target, &Source]
54 Если (Gdx >= 0)
56   Если (Target.IsHierarchyValid())
58     Если (Gdx < Source.GeometryToTransformIndex.Num() && Gdx < Target.GeometryToTransformIndex.Num())
60       Объявляет — int32 SrcTdx = Source.GeometryToTransformIndex[Gdx], Tdx = Target.GeometryToTransformIndex[Gdx];
61       Если (0 <= SrcTdx && SrcTdx < Source.BoneName.Num() && 0 <= Tdx && Tdx < Target.BoneName.Num())
63         Если (Source.BoneName[SrcTdx].Equals(Target.BoneName[Tdx]))
65           Возвращает Target.Parent[Tdx]
71 Возвращает (int32)INDEX_NONE
```

<a id="sym-221606"></a>

## FCreateTetrahedronDataflowNode::Evaluate::__anon1ef782e00202

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshCreateTetrahedronNode.cpp, строка 91 · function

```
FCreateTetrahedronDataflowNode::Evaluate::__anon1ef782e00202(int32 i)
```

Лямбда AST · строки 91–119

```
90 Захват лямбды — [&]
92 Объявляет — int32 Gdx = ProcessGeometryIndices[i];
93 Объявляет — int32 Tdx = Source.GeometryToTransformIndex[Gdx];
94 Объявляет — FFleshCollection& TetCollection = *CollectionBuffer[Gdx];
96 Объявляет — UE::Geometry::FDynamicMesh3 DynamicMesh;
97 Объявляет — int32 vStart = Source.VertexStart[Gdx], vEnd = vStart + Source.VertexCount[Gdx];
98 Цикл — for (int Vdx = vStart; Vdx < vEnd; Vdx++)
98   Вызывает DynamicMesh.AppendVertex(ComponentTransform[Tdx].TransformPosition(FVector(Source.Vertex[Vdx])))
99 Объявляет — int32 fStart = Source.FaceStart[Gdx], fEnd = fStart + Source.FaceCount[Gdx];
100 Цикл — for (int Fdx = fStart; Fdx < fEnd; Fdx++)
100   Вызывает DynamicMesh.AppendTriangle(Source.Indices[Fdx] - FIntVector(vStart))
101 Вызывает DynamicMesh.CompactInPlace()
103 Если (Method == TetMeshingMethod::IsoStuffing)
105   Вызывает EvaluateIsoStuffing(Context, TetCollection, DynamicMesh)
107 Иначе
107   Если (Method == TetMeshingMethod::TetWild)
109     Вызывает EvaluateTetWild(Context, TetCollection, DynamicMesh)
112 Если (TetCollection.NumElements(FGeometryCollection::VerticesGroup))
114   Объявляет — TSet<int32> VertexToDeleteSet;
115   Вызывает GeometryCollectionAlgo::ComputeStaleVertices(&TetCollection, VertexToDeleteSet)
116   Объявляет — TArray<int32> SortedVertices = VertexToDeleteSet.Array();
116   Вызывает SortedVertices.Sort()
117   Если (VertexToDeleteSet.Num())
117     Вызывает TetCollection.RemoveElements(FGeometryCollection::VerticesGroup, SortedVertices)
```

<a id="sym-221607"></a>

## FCreateTetrahedronDataflowNode::Evaluate::__anon1ef782e00302

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshCreateTetrahedronNode.cpp, строка 122 · function

```
FCreateTetrahedronDataflowNode::Evaluate::__anon1ef782e00302()
```

Лямбда AST · строки 122–183

```
121 Захват лямбды — [&ProcessGeometryIndices, &CollectionBuffer, &Source, &Target]
124 Объявляет — auto FindParentIndexFromName = [&Target](FString fpName) { if (!fpName.IsEmpty()) { for (int32 i = 0; i < Target.BoneName.Num(); i++) if (Target.BoneName[i].Equals(fpName)) return i; } return (int32)INDEX_NONE; };
133 Цикл — for (int32 Sdx = 0; Sdx < ProcessGeometryIndices.Num(); Sdx++)
135   Объявляет — int32 Gdx = ProcessGeometryIndices[Sdx];
136   Если (CollectionBuffer[Gdx] && CollectionBuffer[Gdx]->NumElements(FGeometryCollection::GeometryGroup))
138     Объявляет — int32 GeomIndex = Target.AppendGeometry(*CollectionBuffer[Gdx]);
140     Объявляет — int32 SourceNumTransforms = Source.NumTransforms();
141     Объявляет — int32 SourceTransformIndex = Source.GeometryToTransformIndex[Gdx];
142     Объявляет — int32 SourceTransformParent = (0 <= SourceTransformIndex && SourceTransformIndex < SourceNumTransforms) ? Source.Parent[SourceTransformIndex] : INDEX_NONE;
143     Объявляет — FString SourceParentName = (0 <= SourceTransformParent && SourceTransformParent < SourceNumTransforms) ? Source.BoneName[SourceTransformParent] : FString("");
145     Объявляет — int32 ToNumTransforms = Target.NumTransforms();
146     Объявляет — int32 ToGeomTransformIndex = Target.GeometryToTransformIndex[GeomIndex];
148     Объявляет — FString TetName = FString::Printf(TEXT("Tet%d"), GeomIndex);
149     Если (0 <= SourceTransformIndex && SourceTransformIndex < SourceNumTransforms)
151       Если (!Source.BoneName[SourceTransformIndex].IsEmpty())
153         Записывает в TetName значение FString::Printf(TEXT("%s_%s"), *Source.BoneName[SourceTransformIndex], *TetName)
156     Если (0 <= ToGeomTransformIndex && ToGeomTransformIndex < ToNumTransforms)
159       Вызывает Target.BoneName.ModifyAt(ToGeomTransformIndex,TetName)
162       Вызывает Target.TransformToGeometryIndex.ModifyAt(ToGeomTransformIndex, GeomIndex)
163       Вызывает Target.GeometryToTransformIndex.ModifyAt(GeomIndex, ToGeomTransformIndex)
165       Вызывает Target.Parent.ModifyAt(ToGeomTransformIndex,FindParentIndexFromName(SourceParentName))
166       Если (Target.Parent[ToGeomTransformIndex] != INDEX_NONE)
168         Вызывает Target.Child.Modify()[Target.Parent[ToGeomTransformIndex]].Add(ToGeomTransformIndex)
171       Если (ToGeomTransformIndex != INDEX_NONE)
173         Объявляет — int32 VertexEnd = Target.VertexStart[GeomIndex] + Target.VertexCount[GeomIndex];
174         Объявляет — FTransform3f ParentTransform = Target.GlobalMatrix3f(ToGeomTransformIndex);
175         Цикл — for (int Vdx = Target.VertexStart[GeomIndex]; Vdx < VertexEnd; Vdx++)
177           Вызывает Target.Vertex.ModifyAt(Vdx,ParentTransform.InverseTransformPosition(Target.Vertex[Vdx]))
```

<a id="sym-221608"></a>

## FCreateTetrahedronDataflowNode::Evaluate::__anon1ef782e00302::__anon1ef782e00402

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshCreateTetrahedronNode.cpp, строка 125 · function

```
FCreateTetrahedronDataflowNode::Evaluate::__anon1ef782e00302::__anon1ef782e00402(FString fpName)
```

Лямбда AST · строки 125–131

```
124 Захват лямбды — [&Target]
126 Если (!fpName.IsEmpty())
128   Цикл — for (int32 i = 0; i < Target.BoneName.Num(); i++)
128     Если (Target.BoneName[i].Equals(fpName))
128       Возвращает i
130 Возвращает (int32)INDEX_NONE
```

<a id="sym-221609"></a>

## FCreateTetrahedronDataflowNode::EvaluateIsoStuffing

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshCreateTetrahedronNode.cpp, строка 192 · function

```
void FCreateTetrahedronDataflowNode::EvaluateIsoStuffing(UE::Dataflow::FContext & Context,FFleshCollection & InCollection,const UE::Geometry::FDynamicMesh3 & DynamicMesh) const
```

AST · строки 192–247

```
197 Ветка препроцессора — #if WITH_EDITORONLY_DATA
198   Если (NumCells > 0 && (-.5 <= OffsetPercent && OffsetPercent <= 0.5))
201     Объявляет — UE::Geometry::TIsosurfaceStuffing<double> IsosurfaceStuffing;
202     Объявляет — UE::Geometry::FDynamicMeshAABBTree3 Spatial(&DynamicMesh);
203     Объявляет — UE::Geometry::TFastWindingTree<UE::Geometry::FDynamicMesh3> FastWinding(&Spatial);
204     Объявляет — UE::Geometry::FAxisAlignedBox3d Bounds = Spatial.GetBoundingBox();
205     Записывает в IsosurfaceStuffing.Bounds значение FBox(Bounds)
206     Объявляет — double CellSize = Bounds.MaxDim() / NumCells;
207     Записывает в IsosurfaceStuffing.CellSize значение CellSize
208     Записывает в IsosurfaceStuffing.IsoValue значение .5 + OffsetPercent
209     Записывает в IsosurfaceStuffing.Implicit значение [&FastWinding, &Spatial](FVector3d Pos) { FVector3d Nearest = Spatial.FindNearestPoint(Pos); double WindingSign = FastWinding.FastWindingNumber(Pos) - .5; return FVector3d::Distance(Nearest, Pos) * FMathd::SignNonZero(WindingSign); }
216     Вызывает UE_LOGF(LogChaosFlesh, Display, "Generating tet mesh via IsoStuffing...")
217     Вызывает IsosurfaceStuffing.Generate()
218     Если (IsosurfaceStuffing.Tets.Num() > 0)
220       Объявляет — TArray<FVector> Vertices;
220       Вызывает Vertices.SetNumUninitialized(IsosurfaceStuffing.Vertices.Num())
221       Объявляет — TArray<FIntVector4> Elements;
221       Вызывает Elements.SetNumUninitialized(IsosurfaceStuffing.Tets.Num())
222       Объявляет — TArray<FIntVector3> SurfaceElements = UE::Dataflow::GetSurfaceTriangles(IsosurfaceStuffing.Tets, !bDiscardInteriorTriangles);
224       Цикл — for (int32 Tdx = 0; Tdx < IsosurfaceStuffing.Tets.Num(); ++Tdx)
226         Записывает в Elements[Tdx] значение IsosurfaceStuffing.Tets[Tdx]
228       Цикл — for (int32 Vdx = 0; Vdx < IsosurfaceStuffing.Vertices.Num(); ++Vdx)
230         Записывает в Vertices[Vdx] значение IsosurfaceStuffing.Vertices[Vdx]
233       Объявляет — TUniquePtr<FTetrahedralCollection> TetCollection(FTetrahedralCollection::NewTetrahedralCollection(Vertices, SurfaceElements, Elements));
234       Вызывает InCollection.AppendGeometry(*TetCollection.Get())
236       Вызывает UE_LOGF(LogChaosFlesh, Display, "Generated tet mesh via IsoStuffing, num vertices: %d num tets: %d", Vertices.Num(), Elements.Num())
239     Иначе
241       Вызывает UE_LOGF(LogChaosFlesh, Warning, "IsoStuffing produced 0 tetrahedra.")
244   Ветка препроцессора — #else
245     Вызывает ensureMsgf(false, TEXT("FCreateTetrahedronDataflowNodes is an editor only node."))
```

<a id="sym-221610"></a>

## FCreateTetrahedronDataflowNode::EvaluateIsoStuffing::__anon1ef782e00502

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshCreateTetrahedronNode.cpp, строка 210 · function

```
FCreateTetrahedronDataflowNode::EvaluateIsoStuffing::__anon1ef782e00502(FVector3d Pos)
```

Лямбда AST · строки 210–214

```
209 Захват лямбды — [&FastWinding, &Spatial]
211 Объявляет — FVector3d Nearest = Spatial.FindNearestPoint(Pos);
212 Объявляет — double WindingSign = FastWinding.FastWindingNumber(Pos) - .5;
213 Возвращает FVector3d::Distance(Nearest, Pos) * FMathd::SignNonZero(WindingSign)
```

<a id="sym-221611"></a>

## FCreateTetrahedronDataflowNode::EvaluateTetWild

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshCreateTetrahedronNode.cpp, строка 249 · function

```
void FCreateTetrahedronDataflowNode::EvaluateTetWild(UE::Dataflow::FContext & Context,FFleshCollection & InCollection,const UE::Geometry::FDynamicMesh3 & DynamicMesh) const
```

AST · строки 249–304

```
254 Ветка препроцессора — #if WITH_EDITORONLY_DATA
255   Если (/* placeholder for conditions for exec */true)
258     Объявляет — TArray<FVector> Verts;
259     Объявляет — TArray<FIntVector3> Tris;
260     Перебор — for (FVector V : DynamicMesh.VerticesItr())
262       Вызывает Verts.Add(V)
264     Перебор — for (UE::Geometry::FIndex3i Tri : DynamicMesh.TrianglesItr())
266       Вызывает Tris.Emplace(Tri.A, Tri.B, Tri.C)
270     Объявляет — UE::Geometry::FTetWild::FTetMeshParameters Params;
271     Записывает в Params.bCoarsen значение bCoarsen
272     Записывает в Params.bExtractManifoldBoundarySurface значение bExtractManifoldBoundarySurface
273     Записывает в Params.bSkipSimplification значение bSkipSimplification
275     Записывает в Params.EpsRel значение EpsRel
276     Записывает в Params.MaxIts значение MaxIterations
277     Записывает в Params.StopEnergy значение StopEnergy
278     Записывает в Params.IdealEdgeLengthRel значение IdealEdgeLengthRel
280     Записывает в Params.bInvertOutputTets значение bInvertOutputTets
282     Объявляет — TArray<FVector> TetVerts;
283     Объявляет — TArray<FIntVector4> Tets;
284     Объявляет — FProgressCancel Progress;
285     Вызывает UE_LOGF(LogChaosFlesh, Display,"Generating tet mesh via TetWild...")
286     Если (UE::Geometry::FTetWild::ComputeTetMesh(Params, Verts, Tris, TetVerts, Tets, &Progress) && Tets.Num() > 0)
288       Объявляет — TArray<FIntVector3> SurfaceElements = UE::Dataflow::GetSurfaceTriangles(Tets, !bDiscardInteriorTriangles);
289       Объявляет — TUniquePtr<FTetrahedralCollection> TetCollection(FTetrahedralCollection::NewTetrahedralCollection(TetVerts, SurfaceElements, Tets));
290       Вызывает InCollection.AppendGeometry(*TetCollection.Get())
292       Вызывает UE_LOGF(LogChaosFlesh, Display, "Generated tet mesh via TetWild, num vertices: %d num tets: %d", TetVerts.Num(), Tets.Num())
295     Иначе
297       Вызывает UE_LOGF(LogChaosFlesh, Error, "TetWild tetrahedral mesh generation failed.")
301   Ветка препроцессора — #else
302     Вызывает ensureMsgf(false, TEXT("FCreateTetrahedronDataflowNodes is an editor only node."))
```

<a id="sym-221612"></a>

## FFleshAssetTerminalDataflowNode::SetAssetValue

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshFleshAssetTerminalNode.cpp, строка 14 · function

```
void FFleshAssetTerminalDataflowNode::SetAssetValue(TObjectPtr<UObject> Asset,UE::Dataflow::FContext & Context) const
```

AST · строки 14–25

```
16 Если (UFleshAsset* InFleshAsset = Cast<UFleshAsset>(Asset.Get()))
18   Объявляет — const FManagedArrayCollection& InCollection = GetValue<FManagedArrayCollection>(Context, &Collection);
19   Объявляет — TUniquePtr<FFleshCollection> NewFleshCollection(InCollection.NewCopy<FFleshCollection>());
20   Вызывает InFleshAsset->SetFleshCollection(MoveTemp(NewFleshCollection))
21   Ветка препроцессора — #if WITH_EDITOR
22     Вызывает InFleshAsset->PropagateTransformUpdateToComponents()
```

<a id="sym-221613"></a>

## FFleshAssetTerminalDataflowNode::Evaluate

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshFleshAssetTerminalNode.cpp, строка 27 · function

```
void FFleshAssetTerminalDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 27–31

```
29 Объявляет — const FManagedArrayCollection& InCollection = GetValue<FManagedArrayCollection>(Context, &Collection);
30 Вызывает SetValue(Context, InCollection, &Collection)
```

<a id="sym-221614"></a>

## FCurveSamplingAnimationAssetTerminalNode::Evaluate

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshFleshAssetTerminalNode.cpp, строка 33 · function

```
void FCurveSamplingAnimationAssetTerminalNode::Evaluate(UE::Dataflow::FContext & Context) const
```

AST · строки 33–37

```
35 Объявляет — TObjectPtr<USkeletalMesh> InSkeletalMesh = GetValue(Context, &SkeletalMeshAsset);
36 Объявляет — TObjectPtr<UAnimSequence> InAnimationAsset = GetValue(Context, &AnimationAsset);
```

<a id="sym-221615"></a>

## FCurveSamplingAnimationAssetTerminalNode::SetAssetValue

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshFleshAssetTerminalNode.cpp, строка 40 · function

```
void FCurveSamplingAnimationAssetTerminalNode::SetAssetValue(TObjectPtr<UObject> Asset,UE::Dataflow::FContext & Context) const
```

AST · строки 40–226

```
43 Если (TObjectPtr<USkeletalMesh> InSkeletalMesh = GetValue(Context, &SkeletalMeshAsset))
45   Объявляет — UAnimSequence* AssetToSet = Cast<UAnimSequence>(Asset.Get());
46   Если (!AssetToSet)
49     Записывает в AssetToSet значение GetValue(Context, &AnimationAsset)
51   Ветка препроцессора — #if WITH_EDITOR
52     Если (AssetToSet)
54       Если (!InSkeletalMesh->GetSkeleton())
56         Вызывает Context.Error(FString::Printf( TEXT("Input skeletal Mesh [%s] has no skeleton."), *InSkeletalMesh->GetName()), this)
60         Завершает вызов без значения
62       Объявляет — static bool bTransactRecording = false;
65       Вызывает AssetToSet->SetSkeleton(InSkeletalMesh->GetSkeleton())
67       Если (!AssetToSet->BoneCompressionSettings)
69         Записывает в AssetToSet->BoneCompressionSettings значение FAnimationUtils::GetDefaultAnimationRecorderBoneCompressionSettings()
71       Объявляет — const int32 NumBones = InSkeletalMesh->GetRefSkeleton().GetNum();
72       Объявляет — TArray<FTransform> RestTransforms;
73       Вызывает InSkeletalMesh->GetRefSkeleton().GetBoneAbsoluteTransforms(RestTransforms)
75       Объявляет — TArray<FName> CurveNamesArray;
76       Перебор — for (const UAssetUserData* AssetUserData : *InSkeletalMesh->GetAssetUserDataArray())
78         Если (const UAnimCurveMetaData* AnimCurveMetaData = Cast<UAnimCurveMetaData>(AssetUserData))
80           Вызывает AnimCurveMetaData->GetCurveMetaDataNames(CurveNamesArray)
83       Объявляет — const int32 NumCurves = CurveNamesArray.Num();
84       Объявляет — IAnimationDataController& Controller = AssetToSet->GetController();
85       Вызывает Controller.SetModel(AssetToSet->GetDataModelInterface())
86       Вызывает Controller.InitializeModel()
87       Вызывает Controller.RemoveAllCurvesOfType(ERawCurveTrackTypes::RCT_Float)
88       Вызывает Controller.RemoveAllBoneTracks(bTransactRecording)
89       Вызывает AssetToSet->ResetAnimation()
90       Объявляет — TArray<FRawAnimSequenceTrack> RawTracks;
92       Объявляет — USkeleton* AnimSkeleton = AssetToSet->GetSkeleton();
94       Цикл — for (int32 BoneIndex = 0; BoneIndex < NumBones; ++BoneIndex)
97         Объявляет — const int32 BoneTreeIndex = AnimSkeleton->GetSkeletonBoneIndexFromMeshBoneIndex( InSkeletalMesh, BoneIndex);
99         Если (BoneTreeIndex != INDEX_NONE)
102           Объявляет — const FName BoneTreeName = AnimSkeleton->GetReferenceSkeleton().GetBoneName(BoneTreeIndex);
103           Вызывает Controller.AddBoneCurve(BoneTreeName, bTransactRecording)
104           Вызывает RawTracks.AddDefaulted()
108       Записывает в AssetToSet->RetargetSource значение AnimSkeleton->GetRetargetSourceForMesh(InSkeletalMesh)
112       Объявляет — TArray<FName> TrackNames;
113       Объявляет — const IAnimationDataModel* DataModel = AssetToSet->GetDataModel();
114       Вызывает DataModel->GetBoneTrackNames(TrackNames)
117       Цикл — for (int32 TrackIndex = 0; TrackIndex < TrackNames.Num(); ++TrackIndex)
119         Объявляет — const FName& TrackName = TrackNames[TrackIndex];
120         Объявляет — FRawAnimSequenceTrack& RawTrack = RawTracks[TrackIndex];
123         Объявляет — const int32 BoneTreeIndex = AnimSkeleton->GetReferenceSkeleton().FindBoneIndex(TrackName);
124         Если (BoneTreeIndex != INDEX_NONE)
126           Объявляет — const int32 BoneIndex = AnimSkeleton->GetMeshBoneIndexFromSkeletonBoneIndex(InSkeletalMesh, BoneTreeIndex);
127           Объявляет — const int32 ParentIndex = InSkeletalMesh->GetRefSkeleton().GetParentIndex(BoneIndex);
129           Объявляет — FTransform LocalTransform = RestTransforms[BoneIndex];
130           Если (ParentIndex != INDEX_NONE)
132             Вызывает LocalTransform.SetToRelativeTransform(RestTransforms[ParentIndex])
135           Вызывает RawTrack.PosKeys.Add(FVector3f(LocalTransform.GetTranslation()))
136           Вызывает RawTrack.RotKeys.Add(FQuat4f(LocalTransform.GetRotation()))
137           Вызывает RawTrack.ScaleKeys.Add(FVector3f(LocalTransform.GetScale3D()))
141       Объявляет — const int32 NumFrames = NumFramesPerMuscle * NumCurves;
144       Записывает в AssetToSet->Interpolation значение EAnimInterpolationType::Linear
145       Объявляет — const FFrameRate RecordingRate = FFrameRate(FrameRate, 1);
147       Вызывает Controller.SetFrameRate(RecordingRate, bTransactRecording)
148       Вызывает Controller.SetNumberOfFrames(NumFrames, bTransactRecording)
151       Объявляет — static int32 NumKeys = 3;
153       Цикл — for (int32 CurveIdx = 0; CurveIdx < CurveNamesArray.Num(); ++CurveIdx)
155         Объявляет — FName CurveName = CurveNamesArray[CurveIdx];
156         Объявляет — const FFloatCurve* FloatCurveData = nullptr;
158         Объявляет — TArray<float> TimesToRecord;
159         Объявляет — TArray<float> ValuesToRecord;
160         Вызывает TimesToRecord.SetNum(NumKeys)
161         Вызывает ValuesToRecord.SetNum(NumKeys)
163         Объявляет — bool bSeenThisCurve = false;
164         Объявляет — int32 WriteIndex = 0;
165         Цикл — for (int32 KeyIndex = 0; KeyIndex < NumKeys; ++KeyIndex)
167           Объявляет — const float TimeToRecord = RecordingRate.AsSeconds(NumFramesPerMuscle * CurveIdx + NumFramesPerMuscle * KeyIndex / 2);
168           Объявляет — bool bIsCurveValid = false;
169           Объявляет — const float CurCurveValue = KeyIndex == 1 ? 1 : 0;
170           Если (!bSeenThisCurve)
172             Записывает в bSeenThisCurve значение true
173             Объявляет — const FAnimationCurveIdentifier CurveId(CurveName, ERawCurveTrackTypes::RCT_Float);
174             Вызывает Controller.AddCurve(CurveId, AACF_DefaultCurve, bTransactRecording)
175             Записывает в FloatCurveData значение AssetToSet->GetDataModel()->FindFloatCurve(CurveId)
178           Если (FloatCurveData)
180             Записывает в TimesToRecord[WriteIndex] значение TimeToRecord
181             Записывает в ValuesToRecord[WriteIndex] значение CurCurveValue
182             Операция — ++WriteIndex
187         Если (FloatCurveData)
189           Объявляет — TArray<FRichCurveKey> Keys;
190           Цикл — for (int32 Index = 0; Index < WriteIndex; ++Index)
192             Объявляет — FRichCurveKey Key(TimesToRecord[Index], ValuesToRecord[Index]);
193             Записывает в Key.InterpMode значение ERichCurveInterpMode::RCIM_Linear
194             Записывает в Key.TangentMode значение ERichCurveTangentMode::RCTM_SmartAuto
195             Вызывает Keys.Add(Key)
198           Объявляет — const FAnimationCurveIdentifier CurveId(FloatCurveData->GetName(), ERawCurveTrackTypes::RCT_Float);
199           Вызывает Controller.SetCurveKeys(CurveId, Keys, bTransactRecording)
204       Цикл — for (int32 TrackIndex = 0; TrackIndex < TrackNames.Num(); ++TrackIndex)
206         Объявляет — const FRawAnimSequenceTrack& RawTrack = RawTracks[TrackIndex];
207         Объявляет — FName BoneName = TrackNames[TrackIndex];
208         Вызывает Controller.SetBoneTrackKeys(BoneName, RawTrack.PosKeys, RawTrack.RotKeys, RawTrack.ScaleKeys, bTransactRecording)
211       Вызывает AssetToSet->PostEditChange()
212       Вызывает AssetToSet->MarkPackageDirty()
215       Объявляет — UPackage* const Package = AssetToSet->GetOutermost();
216       Объявляет — FString const PackageName = Package->GetName();
217       Объявляет — FString const PackageFileName = FPackageName::LongPackageNameToFilename(PackageName, FPackageName::GetAssetPackageExtension());
219       Объявляет — FSavePackageArgs SaveArgs;
220       Записывает в SaveArgs.TopLevelFlags значение RF_Standalone
221       Записывает в SaveArgs.SaveFlags значение SAVE_NoError
222       Вызывает UPackage::SavePackage(Package, nullptr, *PackageFileName, SaveArgs)
```

<a id="sym-221616"></a>

## FGenerateOriginInsertionNode::Evaluate

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshGenerateOriginInsertionNode.cpp, строка 11 · function

```
void FGenerateOriginInsertionNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 11–122

```
13 Если (Out->IsA<FManagedArrayCollection>(&Collection))
19   Объявляет — FManagedArrayCollection InCollection = GetValue<FManagedArrayCollection>(Context, &Collection);
20   Объявляет — TArray<int32> InOriginIndices = GetValue<TArray<int32>>(Context, &OriginIndicesIn);
21   Объявляет — TArray<int32> InInsertionIndices = GetValue<TArray<int32>>(Context, &InsertionIndicesIn);
22   Объявляет — TArray<int32> OutOriginIndices;
23   Объявляет — TArray<int32> OutInsertionIndices;
25   Объявляет — TManagedArray<FIntVector4>* Elements = InCollection.FindAttribute<FIntVector4>( FTetrahedralCollection::TetrahedronAttribute, FTetrahedralCollection::TetrahedralGroup);
27   Если (!Elements)
29     Вызывает UE_LOGF(LogChaosFlesh, Warning, "GenerateOriginInsertionNode: Failed to find geometry collection attr '%ls' in group '%ls'", *FTetrahedralCollection::TetrahedronAttribute.ToString(), *FTetrahedralCollection::TetrahedralGroup.ToString())
32     Вызывает Out->SetValue(MoveTemp(InCollection), Context)
33     Завершает вызов без значения
37   Объявляет — TManagedArray<FVector3f>* Vertex = InCollection.FindAttribute<FVector3f>("Vertex", "Vertices");
39   Если (!Vertex)
41     Вызывает UE_LOGF(LogChaosFlesh, Warning, "GenerateOriginInsertionNode: Failed to find geometry collection attr 'Vertex' in group 'Vertices'")
43     Вызывает Out->SetValue(MoveTemp(InCollection), Context)
44     Завершает вызов без значения
48   Объявляет — TManagedArray<TArray<int32>>* IncidentElements = InCollection.FindAttribute<TArray<int32>>( FTetrahedralCollection::IncidentElementsAttribute, FGeometryCollection::VerticesGroup);
50   Если (!IncidentElements)
52     Вызывает UE_LOGF(LogChaosFlesh, Warning, "GenerateOriginInsertionNode: Failed to find geometry collection attr '%ls' in group '%ls'", *FTetrahedralCollection::IncidentElementsAttribute.ToString(), *FGeometryCollection::VerticesGroup.ToString())
55     Вызывает Out->SetValue(MoveTemp(InCollection), Context)
56     Завершает вызов без значения
58   Объявляет — TManagedArray<TArray<int32>>* IncidentElementsLocalIndex = InCollection.FindAttribute<TArray<int32>>( FTetrahedralCollection::IncidentElementsLocalIndexAttribute, FGeometryCollection::VerticesGroup);
60   Если (!IncidentElementsLocalIndex)
62     Вызывает UE_LOGF(LogChaosFlesh, Warning, "GenerateOriginInsertionNode: Failed to find geometry collection attr '%ls' in group '%ls'", *FTetrahedralCollection::IncidentElementsLocalIndexAttribute.ToString(), *FGeometryCollection::VerticesGroup.ToString())
65     Вызывает Out->SetValue(MoveTemp(InCollection), Context)
66     Завершает вызов без значения
73   Объявляет — auto DoubleVert = [](FVector3f V) { return FVector3d(V.X, V.Y, V.Z); };
74   Объявляет — GeometryCollection::Facades::FCollectionMeshFacade MeshFacade(InCollection);
75   Объявляет — TArray<int32> ComponentIndex = MeshFacade.GetGeometryGroupIndexArray();
77   Если (!InOriginIndices.IsEmpty())
79     Цикл — for (int32 i = 0; i < InOriginIndices.Num(); ++i)
81       Если (InOriginIndices[i] < Vertex->Num())
83         Цикл — for (int32 j = 0; j < Vertex->Num(); ++j)
85           Если (ComponentIndex[InOriginIndices[i]] == ComponentIndex[j] && ComponentIndex[InOriginIndices[i]] >= 0 && ComponentIndex[j] >= 0 && ((*Vertex)[InOriginIndices[i]] - (*Vertex)[j]).Size() < Radius)
90             Вызывает OutOriginIndices.Add(j)
98   Если (!InInsertionIndices.IsEmpty())
100     Цикл — for (int32 i = 0; i < InInsertionIndices.Num(); ++i)
102       Если (InInsertionIndices[i] < Vertex->Num())
104         Цикл — for (int32 j = 0; j < Vertex->Num(); ++j)
106           Если (ComponentIndex[InInsertionIndices[i]] == ComponentIndex[j] && ComponentIndex[InInsertionIndices[i]] >= 0 && ComponentIndex[j] >= 0 && ((*Vertex)[InInsertionIndices[i]] - (*Vertex)[j]).Size() < Radius)
111             Вызывает OutInsertionIndices.Add(j)
118   Вызывает SetValue(Context, MoveTemp(InCollection), &Collection)
119   Вызывает SetValue(Context, MoveTemp(OutOriginIndices), &OriginIndicesOut)
120   Вызывает SetValue(Context, MoveTemp(OutInsertionIndices), &InsertionIndicesOut)
```

<a id="sym-221617"></a>

## FGenerateOriginInsertionNode::Evaluate::__anon6db779ba0102

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshGenerateOriginInsertionNode.cpp, строка 73 · function

```
FGenerateOriginInsertionNode::Evaluate::__anon6db779ba0102(FVector3f V)
```

Лямбда AST · строки 73–73

```
73 Захват лямбды — []
73 Возвращает FVector3d(V.X, V.Y, V.Z)
```

<a id="sym-221618"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshGenerateSkeletalBindingsNode.cpp, строка 19 · prototype

```
DEFINE_LOG_CATEGORY(LogSkeletalBindings)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-221619"></a>

## UE::Dataflow::ChildIndices

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshGenerateSkeletalBindingsNode.cpp, строка 25 · function

```
TArray<int32> UE::Dataflow::ChildIndices(TObjectPtr<const USkeletalMesh> SkeletalMesh,int32 StartIndex)
```

AST · строки 25–54

```
27 Объявляет — int32 IndexCount = 0;
28 Объявляет — TArray<int32> BranchIndices;
30 Объявляет — TArray<int32> ToProcess;
31 Объявляет — int32 CurrentIndex = StartIndex;
32 Цикл с условием — while (SkeletalMesh->GetRefSkeleton().IsValidIndex(CurrentIndex))
34   Объявляет — TArray<int32> Buffer;
35   Вызывает SkeletalMesh->GetRefSkeleton().GetDirectChildBones(CurrentIndex, Buffer)
37   Если (Buffer.Num())
39     Вызывает ToProcess.Append(Buffer)
42   Если (!IndexCount)
44     Вызывает BranchIndices.Add(CurrentIndex)
47   Записывает в CurrentIndex значение INDEX_NONE
48   Если (ToProcess.Num())
50     Записывает в CurrentIndex значение ToProcess.Pop()
53 Возвращает BranchIndices
```

<a id="sym-221620"></a>

## FGenerateSkeletalBindings::Evaluate

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshGenerateSkeletalBindingsNode.cpp, строка 59 · function

```
void FGenerateSkeletalBindings::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 59–178

```
61 Объявляет — auto UEVertd = [](FVector3f V) { return FVector3d(V.X, V.Y, V.Z); };
62 Объявляет — auto UEVertf = [](FVector3d V) { return FVector3f(V.X, V.Y, V.Z); };
64 Если (Out->IsA<DataType>(&Collection))
66   Объявляет — DataType OutCollection = GetValue<DataType>(Context, &Collection);
68   Объявляет — TManagedArray<FIntVector4>* Tetrahedron = OutCollection.FindAttribute<FIntVector4>(FTetrahedralCollection::TetrahedronAttribute, FTetrahedralCollection::TetrahedralGroup);
69   Объявляет — TManagedArray<int32>* TetrahedronStart =OutCollection.FindAttribute<int32>(FTetrahedralCollection::TetrahedronStartAttribute, FGeometryCollection::GeometryGroup);
70   Объявляет — TManagedArray<int32>* TetrahedronCount =OutCollection.FindAttribute<int32>(FTetrahedralCollection::TetrahedronCountAttribute, FGeometryCollection::GeometryGroup);
71   Объявляет — TManagedArray<TArray<int32>>* IncidentElements = OutCollection.FindAttribute<TArray<int32>>(FTetrahedralCollection::IncidentElementsAttribute, FGeometryCollection::VerticesGroup);
72   Объявляет — TManagedArray<FVector3f>* Vertex = OutCollection.FindAttribute<FVector3f>("Vertex", "Vertices");
74   Объявляет — TObjectPtr<const USkeletalMesh> SkeletalMesh = GetValue<TObjectPtr<const USkeletalMesh>>(Context, &SkeletalMeshIn);
75   Если (SkeletalMesh && Tetrahedron && TetrahedronStart && TetrahedronCount && Vertex)
78     Цикл — for (int32 TetMeshIdx = 0; TetMeshIdx < TetrahedronStart->Num(); TetMeshIdx++)
80       Объявляет — const int32 TetMeshStart = (*TetrahedronStart)[TetMeshIdx];
81       Объявляет — const int32 TetMeshCount = (*TetrahedronCount)[TetMeshIdx];
84       Объявляет — TArray<Chaos::TTetrahedron<Chaos::FReal>> Tets;
85       Объявляет — TArray<Chaos::TTetrahedron<Chaos::FReal>*> BVHTetPtrs;
86       Вызывает Tets.SetNumUninitialized(TetMeshCount)
87       Вызывает BVHTetPtrs.SetNumUninitialized(TetMeshCount)
88       Цикл — for (int32 i = 0; i < TetMeshCount; i++)
90         Объявляет — const int32 Idx = TetMeshStart + i;
91         Объявляет — const FIntVector4& Tet = (*Tetrahedron)[Idx];
92         Записывает в Tets[i] значение Chaos::TTetrahedron<Chaos::FReal>( (*Vertex)[Tet[0]], (*Vertex)[Tet[1]], (*Vertex)[Tet[2]], (*Vertex)[Tet[3]])
97         Записывает в BVHTetPtrs[i] значение &Tets[i]
101       Объявляет — Chaos::TBoundingVolumeHierarchy< TArray<Chaos::TTetrahedron<Chaos::FReal>*>, TArray<int32>, Chaos::FReal, 3> TetBVH(BVHTetPtrs);
107       Объявляет — FName SkeletalMeshName = FName(SkeletalMesh->GetName());
108       Объявляет — TArray<FTransform> ComponentPose;
109       Вызывает UE::Dataflow::Animation::GlobalTransforms(SkeletalMesh->GetRefSkeleton(), ComponentPose)
110       Объявляет — TArray<int32> Indices = UE::Dataflow::ChildIndices(SkeletalMesh, GetValue<int32>(Context, &BoneIndexIn));
116       Объявляет — int CurrentIndex = 0;
117       Объявляет — TArray<int32> TetIndex;
117       Вызывает TetIndex.SetNum(Indices.Num())
118       Объявляет — TArray<FVector4f> Weights;
118       Вызывает Weights.SetNum(Indices.Num())
119       Объявляет — TArray<FVector3f> Offsets;
119       Вызывает Offsets.SetNum(Indices.Num())
120       Объявляет — TArray<int32> IndexKey;
120       Вызывает IndexKey.SetNum(Indices.Num())
122       Объявляет — TArray<int32> TetIntersections;
122       Вызывает TetIntersections.Reserve(64)
123       Цикл — for (int32 i = 0; i < Indices.Num(); i++)
125         Объявляет — int32 TransformIndex = Indices[i];
127         Объявляет — FVector TestPosition = ComponentPose[TransformIndex].GetTranslation();
128         Записывает в TetIntersections значение TetBVH.FindAllIntersections(TestPosition)
129         Цикл — for (int32 j = 0; j < TetIntersections.Num(); j++)
131           Объявляет — const int32 TetIdx = TetIntersections[j];
132           Если (!Tets[TetIdx].Outside(TestPosition, 1.0e-2))
134             Объявляет — Chaos::TVector<Chaos::FReal, 4> WeightsD = Tets[TetIdx].GetBarycentricCoordinates(TestPosition);
135             Записывает в Weights[CurrentIndex] значение FVector4f(WeightsD[0], WeightsD[1], WeightsD[2], WeightsD[3])
136             Записывает в TetIndex[CurrentIndex] значение TetIdx + TetMeshStart
137             Записывает в IndexKey[CurrentIndex] значение TransformIndex
141             Объявляет — FIntVector4 Parent = (*Tetrahedron)[TetIndex[CurrentIndex]];
142             Объявляет — FVector3f EmbeddedPos = (*Vertex)[Parent[0]] * Weights[CurrentIndex][0] + (*Vertex)[Parent[1]] * Weights[CurrentIndex][1] + (*Vertex)[Parent[2]] * Weights[CurrentIndex][2] + (*Vertex)[Parent[3]] * Weights[CurrentIndex][3];
147             Вызывает ensureMsgf((UEVertf(TestPosition) - EmbeddedPos).SquaredLength() < 1.0, TEXT("ERROR: Skeletal Bindings mis alignment."))
148             Вызывает check((UEVertf(TestPosition) - EmbeddedPos).SquaredLength() < 1.0)
151             Операция — CurrentIndex++
152             Выходит из ближайшего цикла или switch — break;
156       Вызывает TetIndex.SetNum(CurrentIndex, EAllowShrinking::No)
157       Вызывает Weights.SetNum(CurrentIndex, EAllowShrinking::No)
158       Вызывает IndexKey.SetNum(CurrentIndex, EAllowShrinking::No)
160       Вызывает UE_LOGF(LogSkeletalBindings, Display, "'%ls' - Generated mesh bindings between tet mesh index %d and skeletal mesh - stats:\n" "    Skeletal transforms num: %d\n" "    Transforms in tetrahedra: %d", *(SkeletalMeshName.ToString()), TetMeshIdx, Indices.Num(), CurrentIndex)
167       Если (TetIndex.Num())
169         Объявляет — using namespace GeometryCollection::Facades;
170         Объявляет — GeometryCollection::Facades::FTetrahedralSkeletalBindings TetBindings(OutCollection);
171         Объявляет — FString MeshBindingsName = FTetrahedralSkeletalBindings::GenerateMeshGroupName(TetMeshIdx, SkeletalMeshName);
172         Вызывает TetBindings.SetBindings(MeshBindingsName, TetIndex, Weights, IndexKey)
176   Вызывает SetValue(Context, MoveTemp(OutCollection), &Collection)
```

<a id="sym-221621"></a>

## FGenerateSkeletalBindings::Evaluate::__anon3650aa1a0102

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshGenerateSkeletalBindingsNode.cpp, строка 61 · function

```
FGenerateSkeletalBindings::Evaluate::__anon3650aa1a0102(FVector3f V)
```

Лямбда AST · строки 61–61

```
61 Захват лямбды — []
61 Возвращает FVector3d(V.X, V.Y, V.Z)
```

<a id="sym-221622"></a>

## FGenerateSkeletalBindings::Evaluate::__anon3650aa1a0202

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshGenerateSkeletalBindingsNode.cpp, строка 62 · function

```
FGenerateSkeletalBindings::Evaluate::__anon3650aa1a0202(FVector3d V)
```

Лямбда AST · строки 62–62

```
62 Захват лямбды — []
62 Возвращает FVector3f(V.X, V.Y, V.Z)
```

<a id="sym-221623"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshGenerateSurfaceBindingsNode.cpp, строка 32 · prototype

```
DEFINE_LOG_CATEGORY(LogMeshBindings)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-221624"></a>

## BuildVertexToVertexAdjacencyBuffer

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshGenerateSurfaceBindingsNode.cpp, строка 35 · function

```
void BuildVertexToVertexAdjacencyBuffer(const UE::Geometry::FDynamicMesh3 DynamicMesh,TArray<TArray<uint32>> & OutNeighborNodes)
```

AST · строки 35–53

```
39 Вызывает OutNeighborNodes.SetNum(DynamicMesh.VertexCount())
40 Цикл — for (int32 TriIdx = 0; TriIdx < DynamicMesh.TriangleCount(); ++TriIdx)
42   Объявляет — const UE::Geometry::FIndex3i& Tri = DynamicMesh.GetTriangle(TriIdx);
43   Объявляет — TArray<uint32>& N0 = OutNeighborNodes[Tri[0]];
44   Вызывает N0.AddUnique(Tri[1])
45   Вызывает N0.AddUnique(Tri[2])
46   Объявляет — TArray<uint32>& N1 = OutNeighborNodes[Tri[1]];
47   Вызывает N1.AddUnique(Tri[0])
48   Вызывает N1.AddUnique(Tri[2])
49   Объявляет — TArray<uint32>& N2 = OutNeighborNodes[Tri[2]];
50   Вызывает N2.AddUnique(Tri[0])
51   Вызывает N2.AddUnique(Tri[1])
```

<a id="sym-221625"></a>

## UnloadMeshDescription

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshGenerateSurfaceBindingsNode.cpp, строка 55 · function

```
void UnloadMeshDescription(const FMeshDescription & SourceMesh,TArray<FVector3f> & OutVertices,TArray<FIntVector> & OutTriangles,TArray<TArray<uint32>> & OutNeighborNodes)
```

AST · строки 55–77

```
58 Объявляет — FDynamicMesh3 DynamicMesh;
59 Объявляет — FMeshDescriptionToDynamicMesh Converter;
60 Вызывает Converter.Convert(&SourceMesh, DynamicMesh)
62 Вызывает OutVertices.SetNumUninitialized(DynamicMesh.VertexCount())
63 Цикл — for (int32 VertexIdx = 0; VertexIdx < DynamicMesh.VertexCount(); ++VertexIdx)
65   Объявляет — const FVector3d& Pos = DynamicMesh.GetVertex(VertexIdx);
66   Вызывает OutVertices[VertexIdx].Set(Pos[0], Pos[1], Pos[2])
69 Вызывает OutTriangles.SetNumUninitialized(DynamicMesh.TriangleCount())
70 Цикл — for (int32 TriIdx = 0; TriIdx < DynamicMesh.TriangleCount(); ++TriIdx)
72   Объявляет — const UE::Geometry::FIndex3i& Tri = DynamicMesh.GetTriangle(TriIdx);
73   Записывает в OutTriangles[TriIdx] значение FIntVector(Tri[0], Tri[1], Tri[2])
76 Вызывает BuildVertexToVertexAdjacencyBuffer(DynamicMesh, OutNeighborNodes)
```

<a id="sym-221626"></a>

## BuildVertexToVertexAdjacencyBuffer

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshGenerateSurfaceBindingsNode.cpp, строка 80 · function

```
void BuildVertexToVertexAdjacencyBuffer(const FSkeletalMeshLODRenderData & LodRenderData,TArray<TArray<uint32>> & OutNeighborNodes)
```

AST · строки 80–156

```
84 Объявляет — const FRawStaticIndexBuffer16or32Interface* IndexBuffer = LodRenderData.MultiSizeIndexContainer.GetIndexBuffer();
85 Объявляет — const uint32 IndexCount = IndexBuffer->Num();
87 Объявляет — const FPositionVertexBuffer& VertexBuffer = LodRenderData.StaticVertexBuffers.PositionVertexBuffer;
88 Объявляет — const uint32 VertexCount = LodRenderData.StaticVertexBuffers.PositionVertexBuffer.GetNumVertices();
90 Вызывает OutNeighborNodes.SetNum(0)
91 Вызывает OutNeighborNodes.SetNum(VertexCount)
93 Объявляет — int32 BaseTriangle = 0;
94 Объявляет — int32 BaseVertex = 0;
95 Цикл — for (int32 SectionIndex = 0; SectionIndex < LodRenderData.RenderSections.Num(); ++SectionIndex)
97   Объявляет — FSkelMeshRenderSection const& RenderSection = LodRenderData.RenderSections[SectionIndex];
98   Объявляет — int32 NumTriangles = RenderSection.NumTriangles;
99   Объявляет — int32 NumVertices = RenderSection.NumVertices;
101   Объявляет — TArray<uint32> RedirectionArray;
102   Вызывает RedirectionArray.SetNum(VertexCount)
103   Объявляет — TMap<FVector, int32 /*UniqueVertexIndex*/> UniqueIndexMap;
105   Цикл — for (int32 TriangleIt = BaseTriangle; TriangleIt < BaseTriangle + NumTriangles; ++TriangleIt)
107     Объявляет — const uint32 V[3] = { IndexBuffer->Get(TriangleIt * 3 + 0), IndexBuffer->Get(TriangleIt * 3 + 1), IndexBuffer->Get(TriangleIt * 3 + 2) };
114     Объявляет — const FVector P[3] = { (FVector)VertexBuffer.VertexPosition(V[0]), (FVector)VertexBuffer.VertexPosition(V[1]), (FVector)VertexBuffer.VertexPosition(V[2]) };
121     Цикл — for (int32 i = 0; i < 3; ++i)
123       Объявляет — const uint32 VertexIndex = RedirectionArray[V[i]] = UniqueIndexMap.FindOrAdd(P[i], V[i]);
124       Объявляет — TArray<uint32>& AdjacentVertices = OutNeighborNodes[VertexIndex];
125       Цикл — for (int32 a = 1; a < 3; ++a)
127         Объявляет — const uint32 AdjacentVertexIndex = V[(i + a) % 3];
128         Если (VertexIndex != AdjacentVertexIndex)
130           Вызывает AdjacentVertices.AddUnique(AdjacentVertexIndex)
136   Цикл — for (int32 VertexIt = BaseVertex + 1; VertexIt < BaseVertex + NumVertices; ++VertexIt)
139     Объявляет — const int32 SiblingIndex = RedirectionArray[VertexIt];
140     Если (SiblingIndex != VertexIt)
142       Цикл — for (int32 i = 0; i < OutNeighborNodes[SiblingIndex].Num(); i++)
144         Объявляет — const uint32 OtherNode = OutNeighborNodes[SiblingIndex][i];
145         Если (OtherNode != VertexIt)
147           Вызывает OutNeighborNodes[VertexIt].AddUnique(OtherNode)
153   Обновляет BaseTriangle операцией += с NumTriangles
154   Обновляет BaseVertex операцией += с NumVertices
```

<a id="sym-221627"></a>

## BuildTriangles

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshGenerateSurfaceBindingsNode.cpp, строка 159 · function

```
void BuildTriangles(const FSkeletalMeshLODRenderData & LodRenderData,TArray<FIntVector> & TriangleMesh)
```

AST · строки 159–185

```
163 Объявляет — const FRawStaticIndexBuffer16or32Interface* IndexBuffer = LodRenderData.MultiSizeIndexContainer.GetIndexBuffer();
164 Объявляет — const uint32 IndexCount = IndexBuffer->Num();
166 Вызывает TriangleMesh.Empty()
168 Объявляет — int32 BaseTriangle = 0;
169 Цикл — for (int32 SectionIndex = 0; SectionIndex < LodRenderData.RenderSections.Num(); ++SectionIndex)
171   Объявляет — FSkelMeshRenderSection const& RenderSection = LodRenderData.RenderSections[SectionIndex];
172   Объявляет — int32 NumTriangles = RenderSection.NumTriangles;
173   Вызывает TriangleMesh.SetNum(BaseTriangle + NumTriangles)
174   Цикл — for (int32 TriangleIt = BaseTriangle; TriangleIt < BaseTriangle + NumTriangles; ++TriangleIt)
176     Записывает в TriangleMesh[TriangleIt] значение FIntVector ( IndexBuffer->Get(TriangleIt * 3 + 0), IndexBuffer->Get(TriangleIt * 3 + 1), IndexBuffer->Get(TriangleIt * 3 + 2) )
183   Обновляет BaseTriangle операцией += с NumTriangles
```

<a id="sym-221628"></a>

## FGenerateSurfaceBindings::Evaluate

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshGenerateSurfaceBindingsNode.cpp, строка 188 · function

```
void FGenerateSurfaceBindings::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST с фрагментами · строки 188–837

```
190 Объявляет — using namespace UE::Geometry;
191 Объявляет — auto FloatVert = [](FVector3d V) { return FVector3f(V.X, V.Y, V.Z); };
192 Объявляет — auto DoubleVert = [](FVector3f V) { return FVector3d(V.X, V.Y, V.Z); };
193 Объявляет — auto TVec3Vert = [](FVector3f V) { return Chaos::TVec3<Chaos::FRealDouble>(V.X, V.Y, V.Z); };
195 Если (Out->IsA(&Collection) || Out->IsA(&SKMDynamicMesh))
197   Объявляет — TUniquePtr<FTetrahedralCollection> InCollection(GetValue(Context, &Collection).NewCopy<FTetrahedralCollection>());
198   Объявляет — const TManagedArray<FIntVector4>* Tetrahedron = InCollection->FindAttribute<FIntVector4>( FTetrahedralCollection::TetrahedronAttribute, FTetrahedralCollection::TetrahedralGroup);
201   Объявляет — const TManagedArray<int32>* TetrahedronStart = InCollection->FindAttribute<int32>( FTetrahedralCollection::TetrahedronStartAttribute, FGeometryCollection::GeometryGroup);
204   Объявляет — const TManagedArray<int32>* TetrahedronCount = InCollection->FindAttribute<int32>( FTetrahedralCollection::TetrahedronCountAttribute, FGeometryCollection::GeometryGroup);
207   Объявляет — const TManagedArray<TArray<int32>>* IncidentElements = InCollection->FindAttribute<TArray<int32>>( FTetrahedralCollection::IncidentElementsAttribute, FGeometryCollection::VerticesGroup);
211   Объявляет — const TManagedArray<FIntVector>* Triangle = InCollection->FindAttribute<FIntVector>( "Indices", FGeometryCollection::FacesGroup);
214   Объявляет — const TManagedArray<int32>* FacesStart = InCollection->FindAttribute<int32>( "FaceStart", FGeometryCollection::GeometryGroup);
217   Объявляет — const TManagedArray<int32>* FacesCount = InCollection->FindAttribute<int32>( "FaceCount", FGeometryCollection::GeometryGroup);
221   Объявляет — const TManagedArray<FVector3f>* Vertex = InCollection->FindAttribute<FVector3f>( "Vertex", "Vertices");
225   Объявляет — TObjectPtr<const USkeletalMesh> SkeletalMesh = GetValue(Context, &SkeletalMeshIn);
226   Объявляет — TObjectPtr<const UStaticMesh> StaticMesh = GetValue(Context, &StaticMeshIn);
227   Объявляет — TObjectPtr<UDynamicMesh> OutSKMDynamicMesh = NewObject<UDynamicMesh>();
228   Вызывает OutSKMDynamicMesh->Reset()
229   Объявляет — FDynamicMesh3& OutSKMDynamicMesh3 = OutSKMDynamicMesh->GetMeshRef();
231   Объявляет — const bool UseSkeletalMesh = SkeletalMesh != nullptr;
232   Объявляет — const bool UseStaticMesh = StaticMesh != nullptr;
233   Если (IsConnected(&Collection) && (UseSkeletalMesh || UseStaticMesh) && Tetrahedron && TetrahedronStart && TetrahedronCount && Triangle && FacesStart && FacesCount && Vertex)
239     Объявляет — FString MeshId;
240     Объявляет — TArray<TArray<FVector3f>> RenderMeshVertices;
241     Объявляет — TArray<TArray<FIntVector>> RenderMeshTriangles;
242     Объявляет — TArray<TArray<TArray<uint32>>> RenderMeshNeighborNodes;
243     Если (UseSkeletalMesh)
245       Объявляет — FPrimaryAssetId Id = SkeletalMesh->GetPrimaryAssetId();
246       Записывает в MeshId значение ChaosFlesh::GetMeshId(SkeletalMesh, bUseSkeletalMeshImportModel)
248       Если (!bUseSkeletalMeshImportModel)
250         Объявляет — FSkeletalMeshRenderData* RenderData = SkeletalMesh->GetResourceForRendering();
252         Вызывает RenderMeshVertices.SetNum(RenderData->LODRenderData.Num())
253         Вызывает RenderMeshTriangles.SetNum(RenderData->LODRenderData.Num())
254         Вызывает RenderMeshNeighborNodes.SetNum(RenderData->LODRenderData.Num())
255         Цикл — for (int32 i = 0; i < RenderData->LODRenderData.Num(); i++)
257           Объявляет — FSkeletalMeshLODRenderData* LODRenderData = &RenderData->LODRenderData[i];
258           Объявляет — const FPositionVertexBuffer& PositionVertexBuffer = LODRenderData->StaticVertexBuffers.PositionVertexBuffer;
261           Объявляет — TArray<FVector3f>& Vertices = RenderMeshVertices[i];
262           Вызывает Vertices.SetNumUninitialized(PositionVertexBuffer.GetNumVertices())
263           Цикл — for (uint32 j = 0; j < PositionVertexBuffer.GetNumVertices(); j++)
265             Объявляет — const FVector3f& Pos = PositionVertexBuffer.VertexPosition(j);
266             Записывает в Vertices[j] значение Pos
269           Объявляет — TArray<TArray<uint32>>& NeighborNodes = RenderMeshNeighborNodes[i];
270           Вызывает BuildVertexToVertexAdjacencyBuffer(*LODRenderData, NeighborNodes)
271           Вызывает BuildTriangles(*LODRenderData, RenderMeshTriangles[i])
274       Ветка препроцессора — #if WITH_EDITOR
275         Операция — else // Import Model { const int32 LODIndex = 0; RenderMeshVertices.SetNum(1); RenderMeshTriangles.SetNum(1); RenderMeshNeighborNodes.SetNum(1)
283         Объявляет — FMeshDescription SourceMesh;
284         Ветка препроцессора — #if WITH_EDITORONLY_DATA
285           Если (SkeletalMesh->HasMeshDescription(LODIndex))
287             Вызывает SkeletalMesh->CloneMeshDescription(LODIndex, SourceMesh)
289           Фрагмент с неоднозначным синтаксисом — else
295         Объявляет — const FSkeletalMeshModel* SkeletalMeshModel = SkeletalMesh->GetImportedModel();
296         Если (SkeletalMeshModel && SkeletalMeshModel->LODModels.IsValidIndex(LODIndex))
298           Вызывает SkeletalMeshModel->LODModels[LODIndex].GetMeshDescription(SkeletalMesh, LODIndex, SourceMesh)
301         Вызывает UnloadMeshDescription(SourceMesh, RenderMeshVertices[LODIndex], RenderMeshTriangles[LODIndex], RenderMeshNeighborNodes[LODIndex])
302         Фрагмент с неоднозначным синтаксисом — }
305     Иначе
307       Записывает в MeshId значение ChaosFlesh::GetMeshId(StaticMesh)
308       Объявляет — const int32 LODIndex = 0;
309       Вызывает RenderMeshVertices.SetNum(1)
310       Вызывает RenderMeshTriangles.SetNum(1)
311       Вызывает RenderMeshNeighborNodes.SetNum(1)
312       Объявляет — FMeshDescription* MeshDescription = FGeometryCollectionEngineConversion::GetMaxResMeshDescriptionWithNormalsAndTangents(StaticMesh);
314       Если (MeshDescription)
316         Вызывает UnloadMeshDescription(*MeshDescription, RenderMeshVertices[LODIndex], RenderMeshTriangles[LODIndex], RenderMeshNeighborNodes[LODIndex])
318       Иначе
320         Вызывает Context.Warning(FString::Printf( TEXT("No MeshDescription found in Static Mesh [%s]."), *StaticMesh->GetName()), this, Out)
326     Объявляет — TArray<FString> GeometryGroupGuidsLocal = GetValue(Context, &GeometryGroupGuidsIn);
327     Объявляет — const TManagedArray<FString>* Guids = InCollection->FindAttribute<FString>("Guid", FGeometryCollection::GeometryGroup);
330     Объявляет — TArray<Chaos::TTetrahedron<Chaos::FReal>> Tets;
331     Объявляет — TArray<Chaos::TTetrahedron<Chaos::FReal>*> BVHTetPtrs;
336     Объявляет — TArray<FIntVector> Triangles;
337     Объявляет — Chaos::FTriangleMesh SurfaceMesh;
338     Объявляет — Chaos::FTriangleMesh::TBVHType<Chaos::FRealDouble> TetBoundaryBVH;
339     Объявляет — TArray<Chaos::FVec3> VertexD;
340     Объявляет — TConstArrayView<Chaos::TVec3<Chaos::FRealDouble>> VertexDView(VertexD);
341     Объявляет — TArray<Chaos::FVec3> PointNormals;
343     Объявляет — Chaos::THierarchicalSpatialHash<int32, Chaos::FRealDouble> SpatialHash;
345     Объявляет — TArray<int32> GeometryGroupSelected;
346     Если (IsConnected(&TransformSelection))
348       Объявляет — FDataflowTransformSelection InTransformSelection = GetValue(Context, &TransformSelection);
349       Если (InTransformSelection.Num() == InCollection->NumElements(FGeometryCollection::TransformGroup))
351         Записывает в GeometryGroupSelected значение InCollection->TransformSelectionToGeometryIndices(InTransformSelection.AsArray())
353       Иначе
355         Вызывает UE_LOGF(LogMeshBindings, Error, "TransformSelection size: %d is different from Collection Transform group size: %d", InTransformSelection.Num(), InCollection->NumElements(FGeometryCollection::TransformGroup))
359         Завершает вызов без значения
362     Иначе
364       Цикл — for (int32 GeometryIdx = 0; GeometryIdx < TetrahedronStart->Num(); ++GeometryIdx)
366         Вызывает GeometryGroupSelected.Add(GeometryIdx)
369     Объявляет — TArray<int32> UsedTetsIndexToGlobalTetIndex;
370     Объявляет — TArray<int32> GlobalTetIndexToUsedTetsIndex;
371     Вызывает GlobalTetIndexToUsedTetsIndex.Init(INDEX_NONE, Tetrahedron->Num())
372     Объявляет — int32 NumGuidHit = 0;
373     Перебор — for (const int32& GeometryIdx: GeometryGroupSelected)
375       Если (GeometryGroupGuidsLocal.Num() && Guids)
377         Если (!(*Guids)[GeometryIdx].IsEmpty() && !GeometryGroupGuidsLocal.Contains((*Guids)[GeometryIdx]))
379           Переходит к следующей итерации — continue;
381         Иначе
383           Операция — NumGuidHit++
386       Объявляет — const int32 TetMeshStart = (*TetrahedronStart)[GeometryIdx];
387       Объявляет — const int32 TetMeshCount = (*TetrahedronCount)[GeometryIdx];
388       Вызывает Tets.Reserve(Tets.Num() + TetMeshCount)
389       Вызывает UsedTetsIndexToGlobalTetIndex.Reserve(UsedTetsIndexToGlobalTetIndex.Num() + TetMeshCount)
390       Цикл — for (int32 i = 0; i < TetMeshCount; i++)
392         Объявляет — const int32 Idx = TetMeshStart + i;
393         Объявляет — const FIntVector4& Tet = (*Tetrahedron)[Idx];
394         Записывает в GlobalTetIndexToUsedTetsIndex[Idx] значение Tets.Num()
395         Вызывает Tets.Add(Chaos::TTetrahedron<Chaos::FReal>( (*Vertex)[Tet[0]], (*Vertex)[Tet[1]], (*Vertex)[Tet[2]], (*Vertex)[Tet[3]]))
400         Вызывает UsedTetsIndexToGlobalTetIndex.Add(Idx)
402       Если (bDoSurfaceProjection)
404         Вызывает Triangles.Reserve(Triangles.Num() + (*FacesCount)[GeometryIdx])
405         Цикл — for (int32 FaceIdx = (*FacesStart)[GeometryIdx]; FaceIdx < (*FacesStart)[GeometryIdx] + (*FacesCount)[GeometryIdx]; ++FaceIdx)
407           Вызывает Triangles.Add((*Triangle)[FaceIdx])
411     Если (GeometryGroupGuidsLocal.Num() && NumGuidHit == 0)
413       Вызывает UE_LOGF(LogMeshBindings, Error, "GeometryGroupGuids contains %d guids but none was matched (empty guids are ignored).", GeometryGroupGuidsLocal.Num())
416       Завершает вызов без значения
419     Вызывает BVHTetPtrs.SetNumUninitialized(Tets.Num())
420     Цикл — for (int32 TetIdx = 0; TetIdx < Tets.Num(); ++TetIdx)
422       Записывает в BVHTetPtrs[TetIdx] значение &Tets[TetIdx]
424     Объявляет — Chaos::TBoundingVolumeHierarchy< TArray<Chaos::TTetrahedron<Chaos::FReal>*>, TArray<int32>, Chaos::FReal, 3> TetBVH(BVHTetPtrs);
431     Если (bDoSurfaceProjection)
434       Вызывает SurfaceMesh.Init( reinterpret_cast<const TArray<Chaos::TVec3<int32>>&>(Triangles), 0, -1, false)
438       Вызывает VertexD.SetNumUninitialized(Vertex->Num())
439       Цикл — for (int32 i = 0; i < VertexD.Num(); i++)
441         Записывает в VertexD[i] значение Chaos::FVec3((*Vertex)[i][0], (*Vertex)[i][1], (*Vertex)[i][2])
443       Записывает в VertexDView значение TConstArrayView<Chaos::TVec3<Chaos::FRealDouble>>(VertexD)
445       Записывает в PointNormals значение SurfaceMesh.GetPointNormals(VertexDView, false, true)
446       Вызывает SurfaceMesh.BuildBVH(VertexDView, TetBoundaryBVH)
449       Вызывает SurfaceMesh.BuildSpatialHash(VertexDView, SpatialHash, Chaos::FRealDouble(SurfaceProjectionSearchRadius))
456     Объявляет — TArray<TArray<FIntVector4>> Parents;
456     Вызывает Parents.SetNum(RenderMeshVertices.Num())
457     Объявляет — TArray<TArray<FVector4f>> Weights;
457     Вызывает Weights.SetNum(RenderMeshVertices.Num())
458     Объявляет — TArray<TArray<FVector3f>> Offsets;
458     Вызывает Offsets.SetNum(RenderMeshVertices.Num())
459     Объявляет — TArray<TArray<float>> Masks;
459     Вызывает Masks.SetNum(RenderMeshVertices.Num())
460     Объявляет — TArray<int32> LOD0Orphans;
462     Цикл — for (int32 LOD = 0; LOD < RenderMeshVertices.Num(); LOD++)
464       Вызывает Parents[LOD].SetNumUninitialized(RenderMeshVertices[LOD].Num())
465       Вызывает Weights[LOD].SetNumUninitialized(RenderMeshVertices[LOD].Num())
466       Вызывает Offsets[LOD].SetNumUninitialized(RenderMeshVertices[LOD].Num())
467       Вызывает Masks[LOD].SetNumUninitialized(RenderMeshVertices[LOD].Num())
468       Цикл — for (int32 i = 0; i < RenderMeshVertices[LOD].Num(); i++)
470         Записывает в Parents[LOD][i] значение FIntVector4(INDEX_NONE)
471         Записывает в Weights[LOD][i] значение FVector4f(0)
472         Записывает в Offsets[LOD][i] значение FVector3f(0)
473         Записывает в Masks[LOD][i] значение 0.0
475       Если (SkeletalMeshLODList.Num() && !SkeletalMeshLODList.Contains(LOD))
477         Переходит к следующей итерации — continue;
479       Объявляет — TArray<int32> Orphans;
480       Объявляет — int32 TetHits = 0;
481       Объявляет — int32 TriHits = 0;
482       Объявляет — int32 Adoptions = 0;
483       Объявляет — int32 NumOrphans = 0;
484       Объявляет — int32 NumTetNotCollocated = 0;
486       Объявляет — TArray<int32> TetIntersections;
486       Вызывает TetIntersections.Reserve(64)
487       Цикл — for (int32 i = 0; i < RenderMeshVertices[LOD].Num(); i++)
489         Объявляет — const FVector3f& Pos = RenderMeshVertices[LOD][i];
490         Объявляет — Chaos::TVec3<Chaos::FReal> PosD(Pos[0], Pos[1], Pos[2]);
491         Записывает в TetIntersections значение TetBVH.FindAllIntersections(PosD)
492         Объявляет — int32 j = 0;
493         Цикл — for (; j < TetIntersections.Num(); j++)
495           Объявляет — const int32 TetIdx = TetIntersections[j];
496           Если (!Tets[TetIdx].Outside(Pos, 0.f))
498             Объявляет — Chaos::TVector<Chaos::FReal, 4> WeightsD = Tets[TetIdx].GetBarycentricCoordinates(Pos);
499             Объявляет — const int32 GlobalTetIndex = UsedTetsIndexToGlobalTetIndex[TetIdx];
500             Объявляет — FVector3f EmbeddedPos = (*Vertex)[(*Tetrahedron)[GlobalTetIndex][0]] * WeightsD[0] + (*Vertex)[(*Tetrahedron)[GlobalTetIndex][1]] * WeightsD[1] + (*Vertex)[(*Tetrahedron)[GlobalTetIndex][2]] * WeightsD[2] + (*Vertex)[(*Tetrahedron)[GlobalTetIndex][3]] * WeightsD[3];
505             Если ((Pos - EmbeddedPos).SquaredLength() < UE_SMALL_NUMBER)
507               Операция — TetHits++
508               Записывает в Parents[LOD][i] значение (*Tetrahedron)[GlobalTetIndex]
509               Записывает в Weights[LOD][i] значение FVector4f(WeightsD[0], WeightsD[1], WeightsD[2], WeightsD[3])
510               Записывает в Offsets[LOD][i] значение FVector3f(0)
511               Записывает в Masks[LOD][i] значение 1.0
512               Выходит из ближайшего цикла или switch — break;
514             Иначе
516               Операция — NumTetNotCollocated++
517               Если (NumTetNotCollocated == 1)
519                 Вызывает UE_LOGF(LogMeshBindings, Error, "Vertex position does not collocate with interpolated position, for example LOD %d, SKM vertex %d, tetrahedron %d, distance = %.4f)", LOD, i, TetIdx, (Pos - EmbeddedPos).Length())
529         Если (j == TetIntersections.Num())
531           Объявляет — bool bSuccess = false;
532           Если (bDoSurfaceProjection)
534             Объявляет — TArray<Chaos::TTriangleCollisionPoint<Chaos::FRealDouble>> Result;
536             Если (SurfaceMesh.PointClosestTriangleQuery(SpatialHash, VertexDView, i, TVec3Vert(Pos), Chaos::FRealDouble(SurfaceProjectionSearchRadius), Chaos::FRealDouble(SurfaceProjectionSearchRadius), [](const int32 PointIndex, const int32 TriangleIndex)->bool { // use all nearby triangles return true; }, Result))
544               Если (Result.Num() > 0)
546                 Объявляет — const Chaos::TTriangleCollisionPoint<Chaos::FRealDouble>& CollisionPoint = Result[0];
547                 Объявляет — const FIntVector& Tri = Triangles[CollisionPoint.Indices[1]];
548                 Операция — TriHits++
549                 Записывает в Parents[LOD][i][0] значение Tri[0]
550                 Записывает в Parents[LOD][i][1] значение Tri[1]
551                 Записывает в Parents[LOD][i][2] значение Tri[2]
552                 Записывает в Parents[LOD][i][3] значение INDEX_NONE
554                 Записывает в Weights[LOD][i][0] значение CollisionPoint.Bary[1]
555                 Записывает в Weights[LOD][i][1] значение CollisionPoint.Bary[2]
556                 Записывает в Weights[LOD][i][2] значение CollisionPoint.Bary[3]
557                 Записывает в Weights[LOD][i][3] значение 0.0
559                 Объявляет — const FVector3f EmbeddedPos = Weights[LOD][i][0] * Vertex->GetConstArray()[Tri[0]] + Weights[LOD][i][1] * Vertex->GetConstArray()[Tri[1]] + Weights[LOD][i][2] * Vertex->GetConstArray()[Tri[2]];
563                 Записывает в Offsets[LOD][i] значение EmbeddedPos - Pos
564                 Записывает в Masks[LOD][i] значение 1.0
565                 Записывает в bSuccess значение true
569           Если (!bSuccess)
572             Вызывает Orphans.Add(i)
574             Записывает в Parents[LOD][i][0] значение INDEX_NONE
575             Записывает в Parents[LOD][i][1] значение INDEX_NONE
576             Записывает в Parents[LOD][i][2] значение INDEX_NONE
577             Записывает в Parents[LOD][i][3] значение INDEX_NONE
579             Записывает в Weights[LOD][i][0] значение 0.0
580             Записывает в Weights[LOD][i][1] значение 0.0
581             Записывает в Weights[LOD][i][2] значение 0.0
582             Записывает в Weights[LOD][i][3] значение 0.0
584             Записывает в Offsets[LOD][i][0] значение 0.0
585             Записывает в Offsets[LOD][i][1] значение 0.0
586             Записывает в Offsets[LOD][i][2] значение 0.0
588             Записывает в Masks[LOD][i] значение 0.0
596       Если (!RenderMeshNeighborNodes.IsValidIndex(LOD))
598         Переходит к следующей итерации — continue;
600       Объявляет — const TArray<TArray<uint32>>& NeighborNodes = RenderMeshNeighborNodes[LOD];
601       Если (LOD == 0)
603         Записывает в LOD0Orphans значение Orphans
605       Объявляет — TBitArray<> IsOrphan(false, RenderMeshVertices[LOD].Num());
606       Цикл с условием — while (bDoOrphanReparenting && Orphans.Num())
608         Перебор — for (int32 Orphan : Orphans)
610           Записывает в IsOrphan[Orphan] значение true
614         Объявляет — int32 Orphan = INDEX_NONE;
615         Объявляет — int32 NumOrphanNeighbors = TNumericLimits<int32>::Max();
616         Объявляет — int32 NumNonOrphanNeighbors = 0;
617         Цикл — for (int32 i = 0; i < Orphans.Num(); i++)
619           Объявляет — int32 CurrOrphan = Orphans[i];
620           Если (!NeighborNodes.IsValidIndex(CurrOrphan))
622             Переходит к следующей итерации — continue;
624           Объявляет — const TArray<uint32>& Neighbors = NeighborNodes[CurrOrphan];
625           Объявляет — int32 OrphanCount = 0;
626           Объявляет — int32 NonOrphanCount = 0;
627           Цикл — for (int32 j = 0; j < Neighbors.Num(); j++)
629             Если (IsOrphan[Neighbors[j]])
631               Операция — OrphanCount++
633             Иначе
635               Операция — NonOrphanCount++
638           Если (OrphanCount <= NumOrphanNeighbors && NonOrphanCount > NumNonOrphanNeighbors)
640             Записывает в Orphan значение CurrOrphan
641             Записывает в NumOrphanNeighbors значение OrphanCount
642             Записывает в NumNonOrphanNeighbors значение NonOrphanCount
645         Если (Orphan == INDEX_NONE)
648           Выходит из ближайшего цикла или switch — break;
650         Объявляет — const FVector3f& Pos = RenderMeshVertices[LOD][Orphan];
651         Объявляет — Chaos::TVec3<Chaos::FReal> PosD(Pos[0], Pos[1], Pos[2]);
654         Объявляет — Chaos::FReal CurrDist = TNumericLimits<Chaos::FReal>::Max();
655         Объявляет — const TArray<uint32>& Neighbors = NeighborNodes[Orphan];
656         Объявляет — bool FoundBinding = false;
657         Цикл — for (int32 i = 0; i < Neighbors.Num(); i++)
659           Объявляет — const uint32 Neighbor = Neighbors[i];
660           Если (IsOrphan[Neighbor])
662             Переходит к следующей итерации — continue;
665           Объявляет — const FIntVector4& P = Parents[LOD][Neighbor];
666           Объявляет — int32 NumValid = 0;
667           Цикл — for (int32 j = 0; j < 4; j++)
669             Обновляет NumValid операцией += с P[j] != INDEX_NONE ? 1 : 0
672           Если (NumValid == 0)
674             Переходит к следующей итерации — continue;
676           Иначе
679             Цикл — for (int32 j = 0; j < 4; j++)
681               Объявляет — const int32 ParentIdx = P[j];
682               Если (IncidentElements->GetConstArray().IsValidIndex(ParentIdx))
684                 Объявляет — const TArray<int32>& NeighborTets = (*IncidentElements)[ParentIdx];
685                 Цикл — for (int32 k = 0; k < NeighborTets.Num(); k++)
687                   Объявляет — const int32 TetIdx = NeighborTets[k];
688                   Объявляет — const int32 UsedTetIdx = GlobalTetIndexToUsedTetsIndex[TetIdx];
689                   Если (ensure(Tets.IsValidIndex(UsedTetIdx)))
691                     Объявляет — const Chaos::FTetrahedron& Tet = Tets[UsedTetIdx];
693                     Объявляет — Chaos::TVec4<Chaos::FReal> W;
694                     Объявляет — Chaos::TVec3<Chaos::FReal> EmbeddedPos = Tet.FindClosestPointAndBary(PosD, W, 0 /*Tolerance*/);
695                     Объявляет — Chaos::TVec3<Chaos::FReal> O = EmbeddedPos - PosD;
696                     Объявляет — Chaos::FReal Dist = O.SquaredLength();
697                     Если (Dist < CurrDist)
699                       Записывает в CurrDist значение Dist
700                       Записывает в Parents[LOD][Orphan] значение (*Tetrahedron)[TetIdx]
701                       Записывает в Weights[LOD][Orphan] значение FVector4f(W[0], W[1], W[2], W[3])
702                       Записывает в Offsets[LOD][Orphan] значение FVector3f(O[0], O[1], O[2])
703                       Записывает в Masks[LOD][i] значение 1.0
704                       Записывает в FoundBinding значение true
714         Записывает в IsOrphan[Orphan] значение false
715         Вызывает Orphans.Remove(Orphan)
716         Если (FoundBinding)
718           Операция — Adoptions++
720         Иначе
722           Операция — NumOrphans++
725       Обновляет NumOrphans операцией += с Orphans.Num()
727       Если (Orphans.Num() > 0)
729         Вызывает UE_LOGF(LogMeshBindings, Error, "'%ls' - Generated mesh bindings between tet mesh and %ls mesh of '%ls' LOD %d - stats:\n" "    Render vertices num: %d\n" "    Vertices in tetrahedra: %d\n" "    Vertices bound to tet surface: %d\n" "    Orphaned vertices reparented: %d\n" "    Vertices orphaned: %d", *GetName().ToString(), bUseSkeletalMeshImportModel ? TEXT("import") : TEXT("render"), *MeshId, LOD, RenderMeshVertices[LOD].Num(), TetHits, TriHits, Adoptions, NumOrphans)
740         Вызывает Context.Warning(FString::Printf( TEXT("GenerateSurfaceBindings Node: There are %d orphans."), Orphans.Num()), this, Out)
745       Иначе
747         Вызывает UE_LOGF(LogMeshBindings, Display, "'%ls' - Generated mesh bindings between tet mesh and %ls mesh of '%ls' LOD %d - stats:\n" "    Render vertices num: %d\n" "    Vertices in tetrahedra: %d\n" "    Vertices bound to tet surface: %d\n" "    Orphaned vertices reparented: %d\n" "    Vertices orphaned: %d", *GetName().ToString(), bUseSkeletalMeshImportModel ? TEXT("import") : TEXT("render"), * MeshId, LOD, RenderMeshVertices[LOD].Num(), TetHits, TriHits, Adoptions, NumOrphans)
759       Если (NumTetNotCollocated)
761         Вызывает UE_LOGF(LogMeshBindings, Error, "%d vertex positions do not collocate with interpolated position for LOD %d", NumTetNotCollocated, LOD)
770     Объявляет — GeometryCollection::Facades::FTetrahedralBindings TetBindings(*InCollection);
771     Вызывает TetBindings.DefineSchema()
772     Объявляет — FName MeshName(*MeshId, MeshId.Len());
773     Цикл — for (int32 LOD = 0; LOD < RenderMeshVertices.Num(); LOD++)
775       Вызывает TetBindings.AddBindingsGroup(/*TetMeshIdx = */ 0, MeshName, LOD)
776       Вызывает TetBindings.SetBindingsData(Parents[LOD], Weights[LOD], Offsets[LOD], Masks[LOD])
780     Если (RenderMeshVertices.Num())
782       Вызывает OutSKMDynamicMesh3.EnableAttributes()
783       Вызывает OutSKMDynamicMesh3.EnableVertexColors(FVector3f(1, 0, 0))
784       Объявляет — TBitArray<> WasOrphan(false, RenderMeshVertices[0].Num());
785       Перебор — for (int32 OrphanIdx : LOD0Orphans)
787         Записывает в WasOrphan[OrphanIdx] значение true
789       Цикл — for (int32 VertexIndex = 0; VertexIndex < RenderMeshVertices[0].Num(); ++VertexIndex)
791         Объявляет — FVertexInfo VertexInfo;
792         Записывает в VertexInfo.Position значение DoubleVert(RenderMeshVertices[0][VertexIndex])
793         Записывает в VertexInfo.bHaveC значение true
794         Если (Parents[0][VertexIndex][0] == INDEX_NONE)
796           Записывает в VertexInfo.Color значение FVector3f(1, 0, 0)
798         Иначе
800           Если (Parents[0][VertexIndex][3] == INDEX_NONE)
802             Записывает в VertexInfo.Color значение FVector3f(0, 0, 1)
804           Иначе
806             Записывает в VertexInfo.Color значение FVector3f(0, 1, 0)
808           Если (WasOrphan[VertexIndex])
810             Обновляет VertexInfo.Color операцией += с FVector3f(1, 0, 0)
813         Вызывает OutSKMDynamicMesh3.AppendVertex(VertexInfo)
816       Цикл — for (int32 TriangleIndex = 0; TriangleIndex < RenderMeshTriangles[0].Num(); ++TriangleIndex)
818         Вызывает OutSKMDynamicMesh3.AppendTriangle(FIndex3i( RenderMeshTriangles[0][TriangleIndex][0], RenderMeshTriangles[0][TriangleIndex][1], RenderMeshTriangles[0][TriangleIndex][2]) )
825       Вызывает OutSKMDynamicMesh3.EnableVertexNormals(FVector3f(1, 0, 0))
826       Объявляет — FMeshNormals MeshNormals(&OutSKMDynamicMesh3);
827       Вызывает MeshNormals.ComputeVertexNormals()
828       Цикл — for (int32 VertexIndex = 0; VertexIndex < RenderMeshVertices[0].Num(); ++VertexIndex)
830         Вызывает OutSKMDynamicMesh3.SetVertexNormal(VertexIndex, FloatVert(MeshNormals[VertexIndex]))
834   Вызывает SetValue<const FManagedArrayCollection&>(Context, *InCollection, &Collection)
835   Вызывает SetValue(Context, OutSKMDynamicMesh, &SKMDynamicMesh)
```

<a id="sym-221629"></a>

## FGenerateSurfaceBindings::Evaluate::__anon2c856bee0102

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshGenerateSurfaceBindingsNode.cpp, строка 191 · function

```
FGenerateSurfaceBindings::Evaluate::__anon2c856bee0102(FVector3d V)
```

Лямбда AST · строки 191–191

```
191 Захват лямбды — []
191 Возвращает FVector3f(V.X, V.Y, V.Z)
```

<a id="sym-221630"></a>

## FGenerateSurfaceBindings::Evaluate::__anon2c856bee0202

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshGenerateSurfaceBindingsNode.cpp, строка 192 · function

```
FGenerateSurfaceBindings::Evaluate::__anon2c856bee0202(FVector3f V)
```

Лямбда AST · строки 192–192

```
192 Захват лямбды — []
192 Возвращает FVector3d(V.X, V.Y, V.Z)
```

<a id="sym-221631"></a>

## FGenerateSurfaceBindings::Evaluate::__anon2c856bee0302

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshGenerateSurfaceBindingsNode.cpp, строка 193 · function

```
FGenerateSurfaceBindings::Evaluate::__anon2c856bee0302(FVector3f V)
```

Лямбда AST · строки 193–193

```
193 Захват лямбды — []
193 Возвращает Chaos::TVec3<Chaos::FRealDouble>(V.X, V.Y, V.Z)
```

<a id="sym-221632"></a>

## FGenerateSurfaceBindings::Evaluate::__anon2c856bee0402

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshGenerateSurfaceBindingsNode.cpp, строка 538 · function

```
bool FGenerateSurfaceBindings::Evaluate::__anon2c856bee0402(const int32 PointIndex, const int32 TriangleIndex)
```

Лямбда AST · строки 538–541

```
537 Захват лямбды — []
540 Возвращает true
```

<a id="sym-221633"></a>

## FGetFleshAssetDataflowNode::Evaluate

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshGetFleshAssetNode.cpp, строка 7 · function

```
void FGetFleshAssetDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 7–31

```
9 Если (Out->IsA<FManagedArrayCollection>(&Output))
11   Объявляет — FManagedArrayCollection Collection;
12   Вызывает SetValue(Context, MoveTemp(Collection), &Output)
14   Объявляет — const UFleshAsset* FleshAssetValue = FleshAsset;
15   Если (!FleshAssetValue)
17     Если (const UE::Dataflow::FEngineContext* EngineContext = Context.AsType<UE::Dataflow::FEngineContext>())
19       Записывает в FleshAssetValue значение Cast<UFleshAsset>(EngineContext->Owner)
23   Если (FleshAssetValue)
25     Если (TSharedPtr<const FFleshCollection> AssetCollection = FleshAssetValue->GetFleshCollection())
27       Вызывает SetValue(Context, (const FManagedArrayCollection&)(*AssetCollection), &Output)
```

<a id="sym-221634"></a>

## FGetSurfaceIndicesNode::Evaluate

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshGetSurfaceIndicesNode.cpp, строка 7 · function

```
void FGetSurfaceIndicesNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 7–60

```
9 Объявляет — const FManagedArrayCollection InCollection = GetValue<FManagedArrayCollection>(Context, &Collection);
10 Если (const TManagedArray<FVector3f>* Vertex = InCollection.FindAttribute<FVector3f>("Vertex", FGeometryCollection::VerticesGroup))
12   Объявляет — FDataflowVertexSelection SurfaceVertexSelectionOut;
13   Вызывает SurfaceVertexSelectionOut.Initialize(Vertex->Num(), false)
14   Объявляет — TArray<int32> SurfaceIndicesLocal;
15   Если (const TManagedArray<FIntVector>* Indices = InCollection.FindAttribute<FIntVector>("Indices", FGeometryCollection::FacesGroup))
17     Если (FindInput(&GeometryGroupGuidsIn) && FindInput(&GeometryGroupGuidsIn)->GetConnection())
19       Объявляет — const TArray<FString> GeometryGroupGuidsLocal = GetValue<TArray<FString>>(Context, &GeometryGroupGuidsIn);
20       Объявляет — const TManagedArray<int32>* IndicesStart = InCollection.FindAttribute<int32>("FaceStart", FGeometryCollection::GeometryGroup);
21       Объявляет — const TManagedArray<int32>* IndicesCount = InCollection.FindAttribute<int32>("FaceCount", FGeometryCollection::GeometryGroup);
22       Если (const TManagedArray<FString>* Guids = InCollection.FindAttribute<FString>("Guid", FGeometryCollection::GeometryGroup))
24         Цикл — for (int32 Idx = 0; Idx < IndicesStart->Num(); Idx++)
26           Если (GeometryGroupGuidsLocal.Num() && Guids)
28             Если (GeometryGroupGuidsLocal.Contains((*Guids)[Idx]))
30               Цикл — for (int32 i = (*IndicesStart)[Idx]; i < (*IndicesStart)[Idx] + (*IndicesCount)[Idx]; i++)
32                 Цикл — for (int32 j = 0; j < 3; j++)
34                   Вызывает SurfaceIndicesLocal.AddUnique((*Indices)[i][j])
42     Иначе
44       Цикл — for (int32 i = 0; i < Indices->Num(); i++)
46         Цикл — for (int32 j = 0; j < 3; j++)
48           Вызывает SurfaceIndicesLocal.AddUnique((*Indices)[i][j])
52     Вызывает SurfaceVertexSelectionOut.SetFromArray(SurfaceIndicesLocal)
54   Вызывает SetValue(Context, MoveTemp(SurfaceVertexSelectionOut), &SurfaceVertexSelection)
56 Иначе
58   Вызывает SetValue(Context, FDataflowVertexSelection(), &SurfaceVertexSelection)
```

<a id="sym-221635"></a>

## FIsolateComponentNode::Evaluate

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshIsolateComponentNode.cpp, строка 7 · function

```
void FIsolateComponentNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 7–45

```
9 Если (Out->IsA<FManagedArrayCollection>(&Collection))
11   Объявляет — FManagedArrayCollection InCollection = GetValue<FManagedArrayCollection>(Context, &Collection);
12   Объявляет — TArray<int32> DeleteList;
13   Объявляет — TManagedArray<FIntVector>* Indices = InCollection.FindAttribute<FIntVector>("Indices", FGeometryCollection::FacesGroup);
14   Объявляет — TManagedArray<bool>*FaceVisibility = InCollection.FindAttribute<bool>("Visible", FGeometryCollection::FacesGroup);
15   Объявляет — TManagedArray<int32>* FaceStart = InCollection.FindAttribute<int32>("FaceStart", FGeometryCollection::GeometryGroup);
16   Объявляет — TManagedArray<int32>* FaceCount = InCollection.FindAttribute<int32>("FaceCount", FGeometryCollection::GeometryGroup);
17   Если (Indices && FaceVisibility && FaceStart && FaceCount)
19     Вызывает FaceVisibility->Fill(false)
20     Объявляет — TSet<int32> GeometrySet;
21     Объявляет — TArray<FString> StrArray;
22     Вызывает TargetGeometryIndex.ParseIntoArray(StrArray, *FString(" "))
23     Перебор — for (FString GeometryIdx : StrArray)
25       Если (GeometryIdx.Len() && FCString::IsNumeric(*GeometryIdx))
27         Вызывает GeometrySet.Add(FCString::Atoi(*GeometryIdx))
30     Цикл — for (TSet<int32>::TConstIterator It = GeometrySet.CreateConstIterator(); It; ++It)
32       Цикл — for (int32 FaceIdx = (*FaceStart)[*It]; FaceIdx < (*FaceStart)[*It] + (*FaceCount)[*It]; FaceIdx++)
34         Записывает в (*FaceVisibility)[FaceIdx] значение true
35         Вызывает DeleteList.Add(FaceIdx)
38     Если (bDeleteHiddenFaces)
40       Вызывает InCollection.RemoveElements(FGeometryCollection::FacesGroup, DeleteList)
43   Вызывает SetValue(Context, MoveTemp(InCollection), &Collection)
```

<a id="sym-221636"></a>

## FKinematicInitializationDataflowNode::Evaluate

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshKinematicConstraintNode.cpp, строка 12 · function

```
void FKinematicInitializationDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 12–105

```
14 Если (Out->IsA<DataType>(&Collection))
16   Объявляет — DataType InCollection = GetValue<DataType>(Context, &Collection);
18   Если (TManagedArray<FVector3f>* Vertices = InCollection.FindAttribute<FVector3f>("Vertex", FGeometryCollection::VerticesGroup))
20     Если (FindInput(&VertexIndicesIn) && FindInput(&VertexIndicesIn)->GetConnection())
22       Объявляет — GeometryCollection::Facades::FVertexBoneWeightsFacade VertexBoneWeightsFacade(InCollection);
23       Перебор — for (int32 SelectionIndex : GetValue<TArray<int32>>(Context, &VertexIndicesIn))
25         Если (Vertices->IsValidIndex(SelectionIndex))
27           Вызывает VertexBoneWeightsFacade.SetVertexKinematic(SelectionIndex)
31     Иначе
31       Если (TObjectPtr<USkeletalMesh> SkeletalMesh = GetValue<TObjectPtr<USkeletalMesh>>(Context, &SkeletalMeshIn))
33         Объявляет — int32 IndexValue = GetValue<int32>(Context, &BoneIndexIn);
34         Если (IndexValue != INDEX_NONE)
36           Объявляет — TArray<FTransform> ComponentPose;
37           Вызывает UE::Dataflow::Animation::GlobalTransforms(SkeletalMesh->GetRefSkeleton(), ComponentPose)
39           Объявляет — TArray<int32> BranchIndices;
40           Если (SkeletalSelectionMode == ESkeletalSeletionMode::Dataflow_SkeletalSelection_Branch)
42             Объявляет — TArray<int32> ToProcess;
43             Объявляет — int32 CurrentIndex = IndexValue;
44             Цикл с условием — while (SkeletalMesh->GetRefSkeleton().IsValidIndex(CurrentIndex))
46               Объявляет — TArray<int32> Buffer;
47               Вызывает SkeletalMesh->GetRefSkeleton().GetDirectChildBones(CurrentIndex, Buffer)
49               Если (Buffer.Num())
51                 Вызывает ToProcess.Append(Buffer)
54               Вызывает BranchIndices.Add(CurrentIndex)
56               Записывает в CurrentIndex значение INDEX_NONE
57               Если (ToProcess.Num())
59                 Записывает в CurrentIndex значение ToProcess.Pop()
63           Иначе
65             Вызывает BranchIndices.Add(IndexValue)
68           Объявляет — TSet<int32> ProcessedVertices;
69           Перебор — for (const int32 Index : BranchIndices)
71             Объявляет — TArray<int32> BoundVerts;
72             Объявляет — TArray<float> BoundWeights;
74             Если (0 <= Index && Index < ComponentPose.Num())
76               Объявляет — FVector3f BonePosition(ComponentPose[Index].GetTranslation());
78               Объявляет — int NumVertices = Vertices->Num();
79               Цикл — for (int i = Vertices->Num() - 1; i > 0; i--)
81                 Если ((BonePosition - (*Vertices)[i]).Length() < Radius)
83                   Если (!ProcessedVertices.Contains(i))
85                     Вызывает ProcessedVertices.Add(i)
86                     Вызывает BoundVerts.Add(i)
87                     Вызывает BoundWeights.Add(1.0)
92               Если (BoundVerts.Num())
94                 Объявляет — GeometryCollection::Facades::FKinematicBindingFacade Kinematics(InCollection);
95                 Вызывает Kinematics.AddKinematicBinding(Kinematics.SetBoneBindings(Index, BoundVerts, BoundWeights))
99           Вызывает GeometryCollection::Facades::FVertexBoneWeightsFacade(InCollection).AddBoneWeightsFromKinematicBindings()
103   Вызывает SetValue(Context, MoveTemp(InCollection), &Collection)
```

<a id="sym-221637"></a>

## FKinematicMuscleAttachmentsDataflowNode::Evaluate

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshKinematicMuscleAttachmentsNode.cpp, строка 15 · function

```
void FKinematicMuscleAttachmentsDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 15–141

```
17 Если (Out->IsA<DataType>(&Collection))
19   Объявляет — DataType InCollection = GetValue<DataType>(Context, &Collection);
21   Если (TManagedArray<FVector3f>* Vertices = InCollection.FindAttribute<FVector3f>("Vertex", FGeometryCollection::VerticesGroup))
23     Если (FindInput(&OriginVertexIndicesIn) && FindInput(&OriginVertexIndicesIn)->GetConnection() && FindInput(&InsertionVertexIndicesIn) && FindInput(&InsertionVertexIndicesIn)->GetConnection())
25       Объявляет — TArray<int32> BoundVerts;
27       Перебор — for (int32 SelectionIndex : GetValue<TArray<int32>>(Context, &OriginVertexIndicesIn))
29         Если (0 <= SelectionIndex && SelectionIndex < Vertices->Num())
31           Вызывает BoundVerts.AddUnique(SelectionIndex)
34       Перебор — for (int32 SelectionIndex : GetValue<TArray<int32>>(Context, &InsertionVertexIndicesIn))
36         Если (0 <= SelectionIndex && SelectionIndex < Vertices->Num())
38           Вызывает BoundVerts.AddUnique(SelectionIndex)
41       Если (TObjectPtr<USkeletalMesh> SkeletalMesh = GetValue<TObjectPtr<USkeletalMesh>>(Context, &SkeletalMeshIn))
43         Объявляет — FSkeletalMeshRenderData* RenderData = SkeletalMesh->GetResourceForRendering();
44         Если (RenderData->LODRenderData.Num())
47           Объявляет — FSkeletalMeshLODRenderData* LODRenderData = &RenderData->LODRenderData[0];
48           Объявляет — const FPositionVertexBuffer& PositionVertexBuffer = LODRenderData->StaticVertexBuffers.PositionVertexBuffer;
51           Объявляет — const FSkinWeightVertexBuffer* SkinWeightVertexBuffer = LODRenderData->GetSkinWeightVertexBuffer();
52           Объявляет — const int32 MaxBoneInfluences = SkinWeightVertexBuffer->GetMaxBoneInfluences();
53           Объявляет — TArray<FTransform> ComponentPose;
54           Вызывает UE::Dataflow::Animation::GlobalTransforms(SkeletalMesh->GetRefSkeleton(), ComponentPose)
55           Объявляет — TArray<TArray<int32>> BoneBoundVerts;
56           Объявляет — TArray<TArray<float>> BoneBoundWeights;
57           Вызывает BoneBoundVerts.SetNum(ComponentPose.Num())
58           Вызывает BoneBoundWeights.SetNum(ComponentPose.Num())
59           Если (!PositionVertexBuffer.GetNumVertices())
61             Завершает вызов без значения
63           Объявляет — GeometryCollection::Facades::FCollectionTransformFacade TransformFacade(InCollection);
64           Объявляет — const TMap<FString, int32> BoneNameToIndex = TransformFacade.BoneNameIndexMap();
65           Объявляет — auto DoubleVert = [](FVector3f V) { return FVector3d(V.X, V.Y, V.Z); };
67           Цикл — for (int32 i = 0; i < BoundVerts.Num(); i++)
69             Объявляет — int32 ClosestPointIndex = 0;
70             Объявляет — double MinDistance = DBL_MAX;
71             Цикл — for (uint32 j = 0; j < PositionVertexBuffer.GetNumVertices(); j++)
73               Объявляет — const FVector3f& Pos = PositionVertexBuffer.VertexPosition(j);
74               Объявляет — double Distance = FVector::Distance(DoubleVert((*Vertices)[BoundVerts[i]]), DoubleVert(Pos));
75               Если (Distance < MinDistance)
77                 Записывает в ClosestPointIndex значение j
78                 Записывает в MinDistance значение Distance
81             Объявляет — int32 SectionIndex;
82             Объявляет — int32 VertIndex;
83             Вызывает LODRenderData->GetSectionFromVertexIndex(ClosestPointIndex, SectionIndex, VertIndex)
85             Вызывает check(SectionIndex < LODRenderData->RenderSections.Num())
86             Объявляет — const FSkelMeshRenderSection& Section = LODRenderData->RenderSections[SectionIndex];
87             Объявляет — int32 BufferVertIndex = Section.GetVertexBufferIndex() + VertIndex;
88             Цикл — for (int32 InfluenceIndex = 0; InfluenceIndex < MaxBoneInfluences; InfluenceIndex++)
90               Объявляет — const int32 BoneIndex = Section.BoneMap[SkinWeightVertexBuffer->GetBoneIndex(BufferVertIndex, InfluenceIndex)];
91               Объявляет — const float Weight = (float)SkinWeightVertexBuffer->GetBoneWeight(BufferVertIndex, InfluenceIndex) * UE::AnimationCore::InvMaxRawBoneWeightFloat;
92               Если (Weight > float(0) && 0 <= BoneIndex && BoneIndex < ComponentPose.Num())
94                 Объявляет — FString BoneName = SkeletalMesh->GetRefSkeleton().GetBoneName(BoneIndex).ToString();
95                 Вызывает BoneBoundVerts[BoneIndex].Add(BoundVerts[i])
96                 Вызывает BoneBoundWeights[BoneIndex].Add(Weight)
100           Цикл — for (int32 BoneIndex = 0; BoneIndex < ComponentPose.Num(); ++BoneIndex)
102             Если (BoneBoundVerts[BoneIndex].Num())
104               Объявляет — FString BoneName = SkeletalMesh->GetRefSkeleton().GetBoneName(BoneIndex).ToString();
106               Операция — typedef GeometryCollection::Facades::FKinematicBindingFacade FKinematics;
107               Объявляет — FKinematics Kinematics(InCollection);
107               Вызывает Kinematics.DefineSchema()
108               Если (Kinematics.IsValid() && BoneNameToIndex.Contains(BoneName))
110                 Объявляет — FKinematics::FBindingKey Binding = Kinematics.SetBoneBindings(BoneNameToIndex[BoneName], BoneBoundVerts[BoneIndex], BoneBoundWeights[BoneIndex]);
111                 Объявляет — TManagedArray<TArray<FVector3f>>& LocalPos = InCollection.AddAttribute<TArray<FVector3f>>("LocalPosition", Binding.GroupName);
112                 Вызывает Kinematics.AddKinematicBinding(Binding)
114                 Объявляет — auto FloatVert = [](FVector3d V) { return FVector3f(V.X, V.Y, V.Z); };
115                 Вызывает LocalPos[Binding.Index].SetNum(BoneBoundVerts[BoneIndex].Num())
116                 Цикл — for (int32 i = 0; i < BoneBoundVerts[BoneIndex].Num(); i++)
118                   Объявляет — FVector3f Temp = (*Vertices)[BoneBoundVerts[BoneIndex][i]];
119                   Записывает в LocalPos[Binding.Index][i] значение FloatVert(ComponentPose[BoneIndex].InverseTransformPosition(DoubleVert(Temp)))
124           Вызывает GeometryCollection::Facades::FVertexBoneWeightsFacade(InCollection).AddBoneWeightsFromKinematicBindings()
127       Иначе
129         Если (BoundVerts.Num())
131           Объявляет — TArray<float> BoundWeights;
132           Вызывает BoundWeights.Init(1.0, BoundVerts.Num())
133           Объявляет — GeometryCollection::Facades::FKinematicBindingFacade Kinematics(InCollection);
134           Вызывает Kinematics.AddKinematicBinding(Kinematics.SetBoneBindings(INDEX_NONE, BoundVerts, BoundWeights))
139   Вызывает SetValue(Context, MoveTemp(InCollection), &Collection)
```

<a id="sym-221638"></a>

## FKinematicMuscleAttachmentsDataflowNode::Evaluate::__anon622df7660102

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshKinematicMuscleAttachmentsNode.cpp, строка 65 · function

```
FKinematicMuscleAttachmentsDataflowNode::Evaluate::__anon622df7660102(FVector3f V)
```

Лямбда AST · строки 65–65

```
65 Захват лямбды — []
65 Возвращает FVector3d(V.X, V.Y, V.Z)
```

<a id="sym-221639"></a>

## FKinematicMuscleAttachmentsDataflowNode::Evaluate::__anon622df7660202

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshKinematicMuscleAttachmentsNode.cpp, строка 114 · function

```
FKinematicMuscleAttachmentsDataflowNode::Evaluate::__anon622df7660202(FVector3d V)
```

Лямбда AST · строки 114–114

```
114 Захват лямбды — []
114 Возвращает FVector3f(V.X, V.Y, V.Z)
```

<a id="sym-221640"></a>

## FKinematicSkeletonConstraintDataflowNode::Evaluate

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshKinematicSkeletonConstraintNode.cpp, строка 15 · function

```
void FKinematicSkeletonConstraintDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 15–132

```
17 Если (Out->IsA<DataType>(&Collection))
19   Объявляет — TUniquePtr<FFleshCollection> InCollection(GetValue<DataType>(Context, &Collection).NewCopy<FFleshCollection>());
20   Объявляет — Chaos::FFleshCollectionFacade TetCollection(*InCollection.Get());
22   Объявляет — TObjectPtr<USkeleton> Skeleton = GetValue<TObjectPtr<USkeleton>>(Context, &SkeletonIn);
23   Если (Skeleton && TetCollection.IsTetrahedronValid() )
26     Объявляет — TArray<FString> StrArray;
27     Вызывает ExclusionList.ParseIntoArray(StrArray, *FString(" "))
28     Объявляет — int32 NumTets = TetCollection.Tetrahedron.Num();
30     Объявляет — TArray<FTransform> ComponentPose;
31     Вызывает UE::Dataflow::Animation::GlobalTransforms(Skeleton->GetReferenceSkeleton(), ComponentPose)
33     Объявляет — TArray<FVector3f> Vertex = TetCollection.Vertex.Get().GetConstArray();
34     Вызывает TetCollection.ComponentSpaceVertices(Vertex)
36     Объявляет — TArray<bool> VertAdded;
37     Вызывает VertAdded.Init(false, Vertex.Num())
38     Объявляет — auto DoSkipBoneIndex = [&StrArray, &Skeleton](int32 BoneIndex) { bool Skip = false; FString BoneName = Skeleton->GetReferenceSkeleton().GetBoneName(BoneIndex).ToString(); for (FString Elem : StrArray) { if (BoneName.Contains(Elem)) { Skip = true; break; } } return Skip; };
52     Объявляет — GeometryCollection::Facades::FCollectionTransformFacade TransformFacade(*InCollection);
53     Объявляет — const TMap<FString, int32> BoneNameMap = TransformFacade.BoneNameIndexMap();
55     Цикл — for (int32 b = 0; b < Skeleton->GetReferenceSkeleton().GetNum(); ++b)
57       Объявляет — FVector3f BonePosition(ComponentPose[b].GetTranslation());
58       Объявляет — int32 ParentIndex=Skeleton->GetReferenceSkeleton().GetParentIndex(b);
59       Если (!(ParentIndex == INDEX_NONE || DoSkipBoneIndex(b) || DoSkipBoneIndex(ParentIndex)))
61         Объявляет — FVector3f ParentPosition(ComponentPose[ParentIndex].GetTranslation());
62         Объявляет — FVector3f RayDir = ParentPosition - BonePosition;
63         Объявляет — Chaos::FReal Length = RayDir.Length();
64         Вызывает RayDir.Normalize()
66         Если (Length > Chaos::FReal(1e-8))
68           Объявляет — TSet<int32> BoneVertSet;
69           Цикл — for (int32 t = 0; t < NumTets; t++)
71             Объявляет — int32 i = TetCollection.Tetrahedron[t][0];
72             Объявляет — int32 j = TetCollection.Tetrahedron[t][1];
73             Объявляет — int32 k = TetCollection.Tetrahedron[t][2];
74             Объявляет — int32 l = TetCollection.Tetrahedron[t][3];
76             Объявляет — TArray<Chaos::TVec3<Chaos::FRealSingle>> InVertices;
77             Вызывает InVertices.SetNum(4)
78             Записывает в InVertices[0][0] значение Vertex[i].X
78             Записывает в InVertices[0][1] значение Vertex[i].Y
78             Записывает в InVertices[0][2] значение Vertex[i].Z
79             Записывает в InVertices[1][0] значение Vertex[j].X
79             Записывает в InVertices[1][1] значение Vertex[j].Y
79             Записывает в InVertices[1][2] значение Vertex[j].Z
80             Записывает в InVertices[2][0] значение Vertex[k].X
80             Записывает в InVertices[2][1] значение Vertex[k].Y
80             Записывает в InVertices[2][2] значение Vertex[k].Z
81             Записывает в InVertices[3][0] значение Vertex[l].X
81             Записывает в InVertices[3][1] значение Vertex[l].Y
81             Записывает в InVertices[3][2] значение Vertex[l].Z
82             Объявляет — Chaos::FConvex ConvexTet(InVertices, Chaos::FReal(0));
83             Объявляет — Chaos::FReal OutTime;
84             Объявляет — Chaos::FVec3 OutPosition, OutNormal;
85             Объявляет — int32 OutFaceIndex;
86             Объявляет — bool KeepTet = ConvexTet.Raycast(BonePosition, RayDir, Length, Chaos::FReal(0), OutTime, OutPosition, OutNormal, OutFaceIndex);
87             Если (KeepTet)
89               Цикл — for (int32 c = 0; c < 4; ++c)
91                 Если (!VertAdded[TetCollection.Tetrahedron[t][c]])
93                   Записывает в VertAdded[TetCollection.Tetrahedron[t][c]] значение true
94                   Вызывает BoneVertSet.Add(TetCollection.Tetrahedron[t][c])
100           Объявляет — TArray<int32> BoundVerts = BoneVertSet.Array();
101           Объявляет — TArray<float> BoundWeights;
102           Вызывает BoundWeights.Init(float(1), BoundVerts.Num())
103           Если (BoundVerts.Num())
106             Операция — typedef GeometryCollection::Facades::FKinematicBindingFacade FKinematics;
107             Объявляет — FKinematics Kinematics(*InCollection.Get());
107             Вызывает Kinematics.DefineSchema()
108             Объявляет — FString ParentBoneName = Skeleton->GetReferenceSkeleton().GetBoneName(ParentIndex).ToString();
109             Если (Kinematics.IsValid() && BoneNameMap.Contains(ParentBoneName))
111               Объявляет — FKinematics::FBindingKey Binding = Kinematics.SetBoneBindings(BoneNameMap[ParentBoneName], BoundVerts, BoundWeights);
112               Объявляет — TManagedArray<TArray<FVector3f>>& LocalPos = InCollection->AddAttribute<TArray<FVector3f>>("LocalPosition", Binding.GroupName);
113               Вызывает Kinematics.AddKinematicBinding(Binding)
114               Объявляет — auto DoubleVert = [](FVector3f V) { return FVector3d(V.X, V.Y, V.Z); };
115               Объявляет — auto FloatVert = [](FVector3d V) { return FVector3f(V.X, V.Y, V.Z); };
116               Вызывает LocalPos[Binding.Index].SetNum(BoundVerts.Num())
117               Цикл — for (int32 i = 0; i < BoundVerts.Num(); i++)
119                 Объявляет — FVector3f Temp = Vertex[BoundVerts[i]];
120                 Записывает в LocalPos[Binding.Index][i] значение FloatVert(ComponentPose[ParentIndex].InverseTransformPosition(DoubleVert(Temp)))
127     Вызывает GeometryCollection::Facades::FVertexBoneWeightsFacade(*InCollection.Get()).AddBoneWeightsFromKinematicBindings()
129   Объявляет — FManagedArrayCollection& InBaseCollection = *InCollection.Release();
130   Вызывает SetValue(Context, MoveTemp(InBaseCollection), &Collection)
```

<a id="sym-221641"></a>

## FKinematicSkeletonConstraintDataflowNode::Evaluate::__anon6b1f234b0102

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshKinematicSkeletonConstraintNode.cpp, строка 39 · function

```
FKinematicSkeletonConstraintDataflowNode::Evaluate::__anon6b1f234b0102(int32 BoneIndex)
```

Лямбда AST · строки 39–51

```
38 Захват лямбды — [&StrArray, &Skeleton]
40 Объявляет — bool Skip = false;
41 Объявляет — FString BoneName = Skeleton->GetReferenceSkeleton().GetBoneName(BoneIndex).ToString();
42 Перебор — for (FString Elem : StrArray)
44   Если (BoneName.Contains(Elem))
46     Записывает в Skip значение true
47     Выходит из ближайшего цикла или switch — break;
50 Возвращает Skip
```

<a id="sym-221642"></a>

## FKinematicSkeletonConstraintDataflowNode::Evaluate::__anon6b1f234b0202

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshKinematicSkeletonConstraintNode.cpp, строка 114 · function

```
FKinematicSkeletonConstraintDataflowNode::Evaluate::__anon6b1f234b0202(FVector3f V)
```

Лямбда AST · строки 114–114

```
114 Захват лямбды — []
114 Возвращает FVector3d(V.X, V.Y, V.Z)
```

<a id="sym-221643"></a>

## FKinematicSkeletonConstraintDataflowNode::Evaluate::__anon6b1f234b0302

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshKinematicSkeletonConstraintNode.cpp, строка 115 · function

```
FKinematicSkeletonConstraintDataflowNode::Evaluate::__anon6b1f234b0302(FVector3d V)
```

Лямбда AST · строки 115–115

```
115 Захват лямбды — []
115 Возвращает FVector3f(V.X, V.Y, V.Z)
```

<a id="sym-221644"></a>

## FMakeFleshAssetNode::FMakeFleshAssetNode

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshMakeFleshAssetNode.cpp, строка 12 · function

```
FMakeFleshAssetNode::FMakeFleshAssetNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 12–22

```
13 Инициализирует — : FDataflowNode(InParam, InGuid)
16 Цикл — for (int32 Index = 0; Index < NumInitialCollectionLods; ++Index)
18   Вызывает AddPins()
20 Вызывает check(GetNumInputs() == NumRequiredInputs + NumInitialCollectionLods)
21 Вызывает RegisterOutputConnection(&Asset)
```

<a id="sym-221645"></a>

## FMakeFleshAssetNode::Evaluate

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshMakeFleshAssetNode.cpp, строка 24 · function

```
void FMakeFleshAssetNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput *) const
```

AST · строки 24–37

```
26 Объявляет — TArray<TUniquePtr<FFleshCollection>> InClothCollections = GetCleanedCollectionLodValues(Context);
27 Объявляет — const int32 LODIndex = 0;
29 Объявляет — TObjectPtr<UFleshAsset> OutFleshAsset = NewObject<UFleshAsset>();
30 Если (InClothCollections.Num() > 0)
32   Вызывает OutFleshAsset->SetFleshCollection(MoveTemp(InClothCollections[LODIndex]))
33   Вызывает SetValue(Context, OutFleshAsset, &Asset)
34   Завершает вызов без значения
36 Вызывает SetValue(Context, OutFleshAsset, &Asset)
```

<a id="sym-221646"></a>

## FMakeFleshAssetNode::AddPins

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshMakeFleshAssetNode.cpp, строка 39 · function

```
TArray<UE::Dataflow::FPin> FMakeFleshAssetNode::AddPins()
```

AST · строки 39–44

```
41 Объявляет — const int32 Index = CollectionLods.AddDefaulted();
42 Объявляет — const FDataflowInput& Input = RegisterInputArrayConnection(GetConnectionReference(Index));
43 Возвращает { { UE::Dataflow::FPin::EDirection::INPUT, Input.GetType(), Input.GetName() } }
```

<a id="sym-221647"></a>

## FMakeFleshAssetNode::GetPinsToRemove

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshMakeFleshAssetNode.cpp, строка 46 · function

```
TArray<UE::Dataflow::FPin> FMakeFleshAssetNode::GetPinsToRemove() const
```

AST · строки 46–55

```
48 Объявляет — const int32 Index = CollectionLods.Num() - 1;
49 Вызывает check(CollectionLods.IsValidIndex(Index))
50 Если (const FDataflowInput* const Input = FindInput(GetConnectionReference(Index)))
52   Возвращает { { UE::Dataflow::FPin::EDirection::INPUT, Input->GetType(), Input->GetName() } }
54 Возвращает Super::GetPinsToRemove()
```

<a id="sym-221648"></a>

## FMakeFleshAssetNode::OnPinRemoved

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshMakeFleshAssetNode.cpp, строка 57 · function

```
void FMakeFleshAssetNode::OnPinRemoved(const UE::Dataflow::FPin & Pin)
```

AST · строки 57–70

```
59 Объявляет — const int32 Index = CollectionLods.Num() - 1;
60 Вызывает check(CollectionLods.IsValidIndex(Index))
61 Ветка препроцессора — #if DO_CHECK
62   Объявляет — const FDataflowInput* const Input = FindInput(GetConnectionReference(Index));
63   Вызывает check(Input)
64   Вызывает check(Input->GetName() == Pin.Name)
65   Вызывает check(Input->GetType() == Pin.Type)
67 Вызывает CollectionLods.SetNum(Index)
69 Возвращает Super::OnPinRemoved(Pin)
```

<a id="sym-221649"></a>

## FMakeFleshAssetNode::GetCleanedCollectionLodValues

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshMakeFleshAssetNode.cpp, строка 72 · function

```
TArray<TUniquePtr<FFleshCollection>> FMakeFleshAssetNode::GetCleanedCollectionLodValues(UE::Dataflow::FContext & Context) const
```

AST · строки 72–99

```
74 Объявляет — TArray<TUniquePtr<FFleshCollection>> CollectionLodValues;
75 Вызывает CollectionLodValues.Reserve(CollectionLods.Num())
77 Объявляет — int32 LastValidLodIndex = INDEX_NONE;
78 Цикл — for (int32 LodIndex = 0; LodIndex < CollectionLods.Num(); ++LodIndex)
80   Объявляет — TUniquePtr<FFleshCollection> FleshCollection(GetValue<FManagedArrayCollection>(Context, GetConnectionReference(LodIndex)).NewCopy<FFleshCollection>());
81   Объявляет — Chaos::FFleshCollectionFacade FleshFacade(*FleshCollection);
82   Если (FleshFacade.IsValid())
84     Записывает в LastValidLodIndex значение LodIndex
85     Вызывает CollectionLodValues.Emplace(MoveTemp(FleshCollection))
86     Возвращает CollectionLodValues
88   Иначе
88     Если (LastValidLodIndex >= 0)
90       Объявляет — TUniquePtr<FFleshCollection> FleshCollectionCopy(CollectionLodValues[LastValidLodIndex]->NewCopy<FFleshCollection>());
91       Вызывает CollectionLodValues.Emplace(MoveTemp(FleshCollectionCopy))
93     Иначе
95       Выходит из ближайшего цикла или switch — break;
98 Возвращает CollectionLodValues
```

<a id="sym-221650"></a>

## FMakeFleshAssetNode::GetConnectionReference

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshMakeFleshAssetNode.cpp, строка 101 · function

```
UE::Dataflow::TConnectionReference<FManagedArrayCollection> FMakeFleshAssetNode::GetConnectionReference(int32 Index) const
```

AST · строки 101–104

```
103 Возвращает { &CollectionLods[Index], Index, &CollectionLods }
```

<a id="sym-221651"></a>

## FMakeFleshAssetNode::PostSerialize

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshMakeFleshAssetNode.cpp, строка 106 · function

```
void FMakeFleshAssetNode::PostSerialize(const FArchive & Ar)
```

AST · строки 106–149

```
111 Если (Ar.IsLoading())
113   Если (CollectionLods.Num() < NumInitialCollectionLods)
115     Вызывает CollectionLods.SetNum(NumInitialCollectionLods)
117   Цикл — for (int32 Index = 0; Index < NumInitialCollectionLods; ++Index)
119     Вызывает check(FindInput(GetConnectionReference(Index)))
122   Цикл — for (int32 Index = NumInitialCollectionLods; Index < CollectionLods.Num(); ++Index)
124     Вызывает FindOrRegisterInputArrayConnection(GetConnectionReference(Index))
126   Если (Ar.IsTransacting())
128     Объявляет — const int32 OrigNumRegisteredInputs = GetNumInputs();
129     Вызывает check(OrigNumRegisteredInputs >= NumRequiredInputs + NumInitialCollectionLods)
130     Объявляет — const int32 OrigNumCollections = CollectionLods.Num();
131     Объявляет — const int32 OrigNumRegisteredCollections = (OrigNumRegisteredInputs - NumRequiredInputs);
132     Если (OrigNumRegisteredCollections > OrigNumCollections)
136       Вызывает CollectionLods.SetNum(OrigNumRegisteredCollections)
137       Цикл — for (int32 Index = OrigNumCollections; Index < CollectionLods.Num(); ++Index)
139         Вызывает UnregisterInputConnection(GetConnectionReference(Index))
141       Вызывает CollectionLods.SetNum(OrigNumCollections)
144   Иначе
146     Вызывает ensureAlways(CollectionLods.Num() + NumRequiredInputs == GetNumInputs())
```

<a id="sym-221652"></a>

## IChaosFleshNodesPlugin::StartupModule

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshNodesPlugin.cpp, строка 42 · function

```
void IChaosFleshNodesPlugin::StartupModule()
```

AST · строки 42–96

```
44 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FAddKinematicParticlesDataflowNode)
45 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FAppendTetrahedralCollectionDataflowNode_v2)
46 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FAppendToCollectionTransformAttributeDataflowNode)
47 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FAuthorSceneCollisionCandidates)
48 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FCalculateTetMetrics)
49 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FComputeFiberFieldNode)
50 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FComputeFiberStreamlineNode)
51 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FComputeIslandsNode)
52 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FComputeMuscleActivationDataNode_v2)
53 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FCreateAirTetrahedralConstraintDataflowNode)
54 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FCreateAirVolumeConstraintDataflowNode)
55 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FCreateTetrahedronDataflowNode)
56 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FCurveSamplingAnimationAssetTerminalNode)
57 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDeleteFleshVerticesDataflowNode)
58 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDeleteVertexTrianglePositionTargetBindingDataflowNode)
59 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FFleshAssetTerminalDataflowNode)
60 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FGenerateOriginInsertionNode)
61 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FGenerateSkeletalBindings)
62 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FGenerateSurfaceBindings)
63 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FGetFleshAssetDataflowNode)
64 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FGetSurfaceIndicesNode)
65 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FIsolateComponentNode)
66 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FKinematicBodySetupInitializationDataflowNode)
67 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FKinematicInitializationDataflowNode)
68 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FKinematicMuscleAttachmentsDataflowNode)
69 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FKinematicSkeletonConstraintDataflowNode)
70 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FKinematicSkeletalMeshInitializationDataflowNode)
71 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FMakeFleshAssetNode)
72 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FRadialTetrahedronDataflowNodes)
73 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FReadSkeletalMeshCurvesDataflowNode)
74 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FSetCollidableVerticesDataflowNode)
75 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FSetFleshBonePositionTargetBindingDataflowNode_v2)
76 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FSetFleshDefaultPropertiesNode)
77 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FSetMuscleActivationParameterNode)
78 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FSetVerticesKinematicDataflowNode)
79 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FSetVertexTetrahedraPositionTargetBindingDataflowNode)
80 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FSetVertexTrianglePositionTargetBindingDataflowNode)
81 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FSetVertexVertexPositionTargetBindingDataflowNode)
82 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FSkinSimulationPropertiesDataflowNodes)
83 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FTriangleMeshSimulationPropertiesDataflowNodes)
84 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FVisualizeFiberFieldNode)
85 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FVisualizePositionTargetsNode)
86 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FVisualizeKinematicFacesNode)
89 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FAppendTetrahedralCollectionDataflowNode)
90 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FComputeMuscleActivationDataNode)
91 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FSetFleshBonePositionTargetBindingDataflowNode)
94 Вызывает UE_DATAFLOW_REGISTER_CATEGORY_FORASSET_TYPE("Flesh", UFleshAsset)
95 Вызывает UE_DATAFLOW_REGISTER_CATEGORY_FORASSET_TYPE("GeometryCollection", UFleshAsset)
```

<a id="sym-221653"></a>

## IChaosFleshNodesPlugin::ShutdownModule

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshNodesPlugin.cpp, строка 98 · function

```
void IChaosFleshNodesPlugin::ShutdownModule()
```

AST · строки 98–100

```
99 Пустое тело функции.
```

<a id="sym-221654"></a>

## UE::Dataflow::GetSurfaceTriangles

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshNodesUtility.cpp, строка 12 · function

```
TArray<FIntVector3> UE::Dataflow::GetSurfaceTriangles(const TArray<FIntVector4> & Tets,const bool bKeepInterior)
```

AST · строки 12–50

```
15 Объявляет — auto RotVec = [](const FIntVector3& F) -> FIntVector3 { int32 MinIdx = F.X < F.Y ? (F.X < F.Z ? 0 : 2) : (F.Y < F.Z ? 1 : 2); return FIntVector3(F[MinIdx], F[(MinIdx + 1) % 3], F[(MinIdx + 2) % 3]); };
21 Объявляет — auto RevVec = [](const FIntVector3& F) -> FIntVector3 { return FIntVector3(F.X, F.Z, F.Y); };
26 Объявляет — TSet<FIntVector3> FacesSet;
27 Цикл — for (int32 TetIdx = 0; TetIdx < Tets.Num(); ++TetIdx)
29   Объявляет — FIntVector3 TetF[4];
30   Вызывает Chaos::Utilities::GetTetFaces(Tets[TetIdx], TetF[0], TetF[1], TetF[2], TetF[3], false)
31   Цикл — for (int32 SubIdx = 0; SubIdx < 4; ++SubIdx)
35     Объявляет — FIntVector3 Key = RotVec(TetF[SubIdx]);
36     Если (FacesSet.Contains(Key))
38       Если (!bKeepInterior)
40         Вызывает FacesSet.Remove(Key)
43     Иначе
45       Вызывает FacesSet.Add(RevVec(Key))
49 Возвращает FacesSet.Array()
```

<a id="sym-221655"></a>

## UE::Dataflow::GetSurfaceTriangles::__anon78f852730102

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshNodesUtility.cpp, строка 16 · function

```
FIntVector3 UE::Dataflow::GetSurfaceTriangles::__anon78f852730102(const FIntVector3& F)
```

Лямбда AST · строки 16–19

```
15 Захват лямбды — []
17 Объявляет — int32 MinIdx = F.X < F.Y ? (F.X < F.Z ? 0 : 2) : (F.Y < F.Z ? 1 : 2);
18 Возвращает FIntVector3(F[MinIdx], F[(MinIdx + 1) % 3], F[(MinIdx + 2) % 3])
```

<a id="sym-221656"></a>

## UE::Dataflow::GetSurfaceTriangles::__anon78f852730202

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshNodesUtility.cpp, строка 22 · function

```
FIntVector3 UE::Dataflow::GetSurfaceTriangles::__anon78f852730202(const FIntVector3& F)
```

Лямбда AST · строки 22–24

```
21 Захват лямбды — []
23 Возвращает FIntVector3(F.X, F.Z, F.Y)
```

<a id="sym-221657"></a>

## UE::Dataflow::GetMatchingMeshIndices

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshNodesUtility.cpp, строка 54 · function

```
TArray<int32> UE::Dataflow::GetMatchingMeshIndices(const TArray<FString> & MeshNames,const FManagedArrayCollection * InCollection)
```

AST · строки 54–85

```
56 Объявляет — TArray<int32> GeometryIndices;
59 Объявляет — int32 NumTransforms = InCollection->NumElements(FTransformCollection::TransformGroup);
60 Объявляет — const TManagedArray<FString>* TransformName = InCollection->FindAttribute<FString>("BoneName", FTransformCollection::TransformGroup);
61 Объявляет — const TManagedArray<int32>* TransformToGeometryIndex = InCollection->FindAttribute<int32>("TransformToGeometryIndex", FTransformCollection::TransformGroup);
64 Объявляет — int32 NumGeometry = InCollection->NumElements(FGeometryCollection::GeometryGroup);
66 Если (MeshNames.Num())
68   Цикл — for (int32 Tdx = 0; Tdx < NumTransforms; Tdx++)
70     Если (MeshNames.Contains((*TransformName)[Tdx]))
72       Если (0 <= (*TransformToGeometryIndex)[Tdx] && (*TransformToGeometryIndex)[Tdx] < NumGeometry)
74         Вызывает GeometryIndices.Add((*TransformToGeometryIndex)[Tdx])
79 Иначе
81   Вызывает GeometryCollectionAlgo::ContiguousArray(GeometryIndices, NumGeometry)
84 Возвращает GeometryIndices
```

<a id="sym-221658"></a>

## FRadialTetrahedronDataflowNodes::Evaluate

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshRadialTetrahedronNode.cpp, строка 30 · function

```
void FRadialTetrahedronDataflowNodes::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 30–44

```
32 Если (Out->IsA<DataType>(&Collection))
34   Объявляет — TUniquePtr<FFleshCollection> InCollection(GetValue<DataType>(Context, &Collection).NewCopy<FFleshCollection>());
35   Объявляет — TArray<FIntVector4> TetElements;
36   Объявляет — TArray<FVector> TetVertices;
37   Вызывает RadialTetMesh(InnerRadius, OuterRadius, Height, RadialSample, AngularSample, VerticalSample, BulgeRatio * (OuterRadius - InnerRadius) / (Chaos::FReal)2., TetElements, TetVertices)
38   Объявляет — TArray<FIntVector3> SurfaceElements = UE::Dataflow::GetSurfaceTriangles(TetElements, !bDiscardInteriorTriangles);
39   Объявляет — TUniquePtr<FTetrahedralCollection> RadialCollection(FTetrahedralCollection::NewTetrahedralCollection(TetVertices, SurfaceElements, TetElements));
40   Вызывает InCollection->AppendGeometry(*RadialCollection.Get())
42   Вызывает SetValue<const DataType&>(Context, *InCollection, &Collection)
```

<a id="sym-221659"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshSetFleshBonePositionTargetBindingNode.cpp, строка 23 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(ChaosFleshSetFleshBonePositionTargetBindingNodeLog,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-221660"></a>

## FSetFleshBonePositionTargetBindingDataflowNode::Evaluate

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshSetFleshBonePositionTargetBindingNode.cpp, строка 25 · function

```
void FSetFleshBonePositionTargetBindingDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 25–211

```
27 Если (Out->IsA(&Collection))
29   Объявляет — FManagedArrayCollection InCollection = GetValue(Context, &Collection);
30   Ветка препроцессора — #if WITH_EDITORONLY_DATA
31     Если (TObjectPtr<USkeletalMesh> BoneSkeletalMesh = GetValue<TObjectPtr<USkeletalMesh>>(Context, &SkeletalMeshIn))
33       Объявляет — const TManagedArray<FIntVector>* Indices = InCollection.FindAttribute<FIntVector>("Indices", FGeometryCollection::FacesGroup);
34       Объявляет — const TManagedArray<FVector3f>* Vertices = InCollection.FindAttribute<FVector3f>("Vertex", FGeometryCollection::VerticesGroup);
35       Объявляет — const TManagedArray<FTransform3f>* Transform = InCollection.FindAttribute<FTransform3f>("Transform", FTransformCollection::TransformGroup);
36       Объявляет — const TManagedArray<FString>* TransformBoneName = InCollection.FindAttribute<FString>("BoneName", FTransformCollection::TransformGroup);
37       Объявляет — GeometryCollection::Facades::FCollectionTransformFacade TransformFacade(InCollection);
38       Объявляет — const FReferenceSkeleton& ReferenceSkeleton = BoneSkeletalMesh->GetRefSkeleton();
39       Объявляет — const int32 LODIndex = 0;
40       Если (Indices && Vertices && Transform && TransformBoneName)
42         Объявляет — FSkeletalMeshRenderData* RenderData = BoneSkeletalMesh->GetResourceForRendering();
43         Объявляет — FMeshDescription MeshDescription;
44         Если (BoneSkeletalMesh->CloneMeshDescription(LODIndex, MeshDescription) && RenderData->LODRenderData.Num())
46           Объявляет — FSkeletalMeshLODRenderData* LODRenderData = &RenderData->LODRenderData[LODIndex];
47           Объявляет — FSkeletalMeshAttributes MeshAttribs(MeshDescription);
48           Объявляет — FSkinWeightsVertexAttributesRef VertexSkinWeights = MeshAttribs.GetVertexSkinWeights();
49           Объявляет — int32 NumSkeletonVertices = MeshDescription.Vertices().Num();
51           Объявляет — Chaos::FReal SphereRadius = (Chaos::FReal)0.;
53           Объявляет — Chaos::FVec3f CoordMaxs(-FLT_MAX);
54           Объявляет — Chaos::FVec3f CoordMins(FLT_MAX);
55           Цикл — for (int32 i = 0; i < NumSkeletonVertices; i++)
57             Записывает в CoordMaxs значение CoordMaxs.ComponentwiseMax(MeshDescription.GetVertexPosition(i))
58             Записывает в CoordMins значение CoordMins.ComponentwiseMin(MeshDescription.GetVertexPosition(i))
60           Объявляет — Chaos::FVec3f CoordDiff = (CoordMaxs - CoordMins) * VertexRadiusRatio;
61           Записывает в SphereRadius значение Chaos::FReal(FGenericPlatformMath::Max(CoordDiff[0], FGenericPlatformMath::Max(CoordDiff[1], CoordDiff[2])))
63           Объявляет — TArray<Chaos::FSphere*> VertexSpherePtrs;
64           Объявляет — TArray<Chaos::FSphere> VertexSpheres;
66           Вызывает VertexSpheres.Init(Chaos::FSphere(Chaos::TVec3<Chaos::FReal>(0), SphereRadius), NumSkeletonVertices)
67           Вызывает VertexSpherePtrs.SetNum(NumSkeletonVertices)
69           Цикл — for (int32 i = 0; i < int32(NumSkeletonVertices); i++)
71             Объявляет — Chaos::TVec3<Chaos::FReal> SphereCenter(MeshDescription.GetVertexPosition(i));
72             Объявляет — Chaos::FSphere VertexSphere(SphereCenter, SphereRadius);
73             Записывает в VertexSpheres[i] значение Chaos::FSphere(SphereCenter, SphereRadius)
74             Записывает в VertexSpherePtrs[i] значение &VertexSpheres[i]
76           Объявляет — Chaos::TBoundingVolumeHierarchy< TArray<Chaos::FSphere*>, TArray<int32>, Chaos::FReal, 3> VertexBVH(VertexSpherePtrs);
82           Объявляет — GeometryCollection::Facades::FVertexBoneWeightsFacade VertexBoneWeightsFacade(InCollection);
87           Объявляет — const TMap<FString, int32> BoneNameIndexMap = TransformFacade.BoneNameIndexMap();
88           Объявляет — TMap<int32, int32> SKMBoneIndexToCollectionBoneIndex;
89           Цикл — for (int32 BoneIndex = 0; BoneIndex < ReferenceSkeleton.GetNum(); ++BoneIndex)
91             Объявляет — FString SKMBoneName = ReferenceSkeleton.GetRefBoneInfo()[BoneIndex].Name.ToString();
92             Если (BoneNameIndexMap.Contains(SKMBoneName))
94               Вызывает SKMBoneIndexToCollectionBoneIndex.Add(BoneIndex, BoneNameIndexMap[SKMBoneName])
98           Если (SkeletalBindingMode == ESkeletalBindingMode::Dataflow_SkeletalBinding_Kinematic)
100             Цикл — for (int32 i = 0; i < Vertices->Num(); ++i)
103               Если (!VertexBoneWeightsFacade.IsKinematicVertex(i))
105                 Объявляет — TArray<int32> ParticleIntersection = VertexBVH.FindAllIntersections((*Vertices)[i]);
106                 Объявляет — int32 MinIndex = -1;
107                 Объявляет — float MinDis = SphereRadius;
108                 Цикл — for (int32 j = 0; j < ParticleIntersection.Num(); j++)
110                   Объявляет — Chaos::FRealSingle CurrentDistance = ((*Vertices)[i] - MeshDescription.GetVertexPosition(ParticleIntersection[j])).Size();
111                   Если (CurrentDistance < MinDis)
113                     Записывает в MinDis значение CurrentDistance
114                     Записывает в MinIndex значение ParticleIntersection[j]
118                 Если (MinIndex != -1)
120                   Объявляет — FVertexBoneWeights BoneWeights = VertexSkinWeights.Get(FVertexID(MinIndex));
121                   Объявляет — const int32 InfluenceCount = BoneWeights.Num();
122                   Объявляет — TArray<int32> VertexBoneIndex;
123                   Объявляет — TArray<float> VertexBoneWeight;
124                   Цикл — for (int32 InfluenceIndex = 0; InfluenceIndex < InfluenceCount; ++InfluenceIndex)
126                     Если (SKMBoneIndexToCollectionBoneIndex.Contains(BoneWeights[InfluenceIndex].GetBoneIndex()))
128                       Вызывает VertexBoneIndex.Add(SKMBoneIndexToCollectionBoneIndex[BoneWeights[InfluenceIndex].GetBoneIndex()])
129                       Вызывает VertexBoneWeight.Add(BoneWeights[InfluenceIndex].GetWeight())
132                   Вызывает VertexBoneWeightsFacade.ModifyBoneWeight(i, VertexBoneIndex, VertexBoneWeight)
133                   Вызывает VertexBoneWeightsFacade.SetVertexKinematic(i)
138           Иначе
140             Объявляет — GeometryCollection::Facades::FPositionTargetFacade PositionTargets(InCollection);
141             Вызывает PositionTargets.DefineSchema()
143             Цикл — for (int32 i = 0; i < Vertices->Num(); ++i)
146               Если (!VertexBoneWeightsFacade.IsKinematicVertex(i))
148                 Объявляет — TArray<int32> ParticleIntersection = VertexBVH.FindAllIntersections((*Vertices)[i]);
149                 Объявляет — int32 MinIndex = -1;
150                 Объявляет — float MinDis = SphereRadius;
151                 Цикл — for (int32 j = 0; j < ParticleIntersection.Num(); j++)
153                   Объявляет — Chaos::FRealSingle CurrentDistance = ((*Vertices)[i] - MeshDescription.GetVertexPosition(ParticleIntersection[j])).Size();
154                   Если (CurrentDistance < MinDis)
156                     Записывает в MinDis значение CurrentDistance
157                     Записывает в MinIndex значение ParticleIntersection[j]
161                 Если (MinIndex != -1)
164                   Объявляет — int32 ParticleIndex = InCollection.AddElements(1, FGeometryCollection::VerticesGroup);
165                   Объявляет — TManagedArray<FVector3f>& CurrentVertices = InCollection.ModifyAttribute<FVector3f>("Vertex", FGeometryCollection::VerticesGroup);
167                   Записывает в CurrentVertices[ParticleIndex] значение MeshDescription.GetVertexPosition(MinIndex)
169                   Объявляет — FVertexBoneWeights BoneWeights = VertexSkinWeights.Get(FVertexID(MinIndex));
170                   Объявляет — const int32 InfluenceCount = BoneWeights.Num();
171                   Объявляет — TArray<int32> VertexBoneIndex;
172                   Объявляет — TArray<float> VertexBoneWeight;
173                   Цикл — for (int32 InfluenceIndex = 0; InfluenceIndex < InfluenceCount; ++InfluenceIndex)
175                     Если (SKMBoneIndexToCollectionBoneIndex.Contains(BoneWeights[InfluenceIndex].GetBoneIndex()))
177                       Вызывает VertexBoneIndex.Add(SKMBoneIndexToCollectionBoneIndex[BoneWeights[InfluenceIndex].GetBoneIndex()])
178                       Вызывает VertexBoneWeight.Add(BoneWeights[InfluenceIndex].GetWeight())
181                   Вызывает VertexBoneWeightsFacade.ModifyBoneWeight(ParticleIndex, VertexBoneIndex, VertexBoneWeight)
182                   Вызывает VertexBoneWeightsFacade.SetVertexKinematic(ParticleIndex)
184                   Объявляет — GeometryCollection::Facades::FPositionTargetsData DataPackage;
185                   Вызывает DataPackage.TargetIndex.Init(ParticleIndex, 1)
186                   Вызывает DataPackage.TargetWeights.Init(1.f, 1)
187                   Вызывает DataPackage.SourceWeights.Init(1.f, 1)
188                   Вызывает DataPackage.SourceIndex.Init(i, 1)
189                   Если (const TManagedArray<float>* Mass = InCollection.FindAttribute<float>("Mass", FGeometryCollection::VerticesGroup))
192                     Записывает в DataPackage.Stiffness значение PositionTargetStiffness * (*Mass)[i]
194                   Иначе
196                     Записывает в DataPackage.Stiffness значение PositionTargetStiffness
198                   Вызывает PositionTargets.AddPositionTarget(DataPackage)
206     Ветка препроцессора — #else
207       Вызывает ensureMsgf(false, TEXT("SetFleshBonePositionTargetBinding is an editor only node."))
209   Вызывает SetValue(Context, MoveTemp(InCollection), &Collection)
```

<a id="sym-221661"></a>

## FSetFleshBonePositionTargetBindingDataflowNode_v2::Evaluate

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshSetFleshBonePositionTargetBindingNode.cpp, строка 213 · function

```
void FSetFleshBonePositionTargetBindingDataflowNode_v2::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 213–396

```
215 Если (Out->IsA(&Collection))
217   Объявляет — FManagedArrayCollection InCollection = GetValue(Context, &Collection);
218   Ветка препроцессора — #if WITH_EDITORONLY_DATA
219     Если (TObjectPtr<USkeletalMesh> BoneSkeletalMesh = GetValue<TObjectPtr<USkeletalMesh>>(Context, &SkeletalMeshIn))
221       Объявляет — const TManagedArray<FVector3f>* Vertices = InCollection.FindAttribute<FVector3f>("Vertex", FGeometryCollection::VerticesGroup);
222       Объявляет — const TManagedArray<FTransform3f>* Transform = InCollection.FindAttribute<FTransform3f>("Transform", FTransformCollection::TransformGroup);
223       Объявляет — const TManagedArray<FString>* TransformBoneName = InCollection.FindAttribute<FString>("BoneName", FTransformCollection::TransformGroup);
224       Объявляет — GeometryCollection::Facades::FCollectionTransformFacade TransformFacade(InCollection);
225       Объявляет — const FReferenceSkeleton& ReferenceSkeleton = BoneSkeletalMesh->GetRefSkeleton();
226       Объявляет — static int32 LODIndex = 0;
227       Если (Vertices && Transform && TransformBoneName)
229         Объявляет — FMeshDescription MeshDescription;
230         Если (BoneSkeletalMesh->CloneMeshDescription(LODIndex, MeshDescription))
232           Объявляет — FSkeletalMeshAttributes MeshAttribs(MeshDescription);
233           Объявляет — const FSkinWeightsVertexAttributesRef VertexSkinWeights = MeshAttribs.GetVertexSkinWeights();
234           Объявляет — const int32 NumSkeletonVertices = MeshDescription.Vertices().Num();
235           Объявляет — const int32 NumSkeletonTriangles = MeshDescription.Triangles().Num();
237           Объявляет — TArray<Chaos::TVec3<Chaos::FReal>> SkeletonVerticesTVec3;
238           Вызывает SkeletonVerticesTVec3.SetNum(NumSkeletonVertices)
240           Перебор — for (const FVertexID& VertexID : MeshDescription.Vertices().GetElementIDs())
242             Объявляет — const int32 VertexIndex = VertexID.GetValue();
243             Записывает в SkeletonVerticesTVec3[VertexIndex] значение Chaos::TVec3<Chaos::FReal>(MeshDescription.GetVertexPosition(VertexID))
245           Объявляет — TConstArrayView<Chaos::TVec3<Chaos::FReal>> ConstSkeletonVerticesTVec3(SkeletonVerticesTVec3);
247           Объявляет — Chaos::FTriangleMesh TriangleMesh;
248           Объявляет — TArray<Chaos::TVec3<int32>> TriangleElements;
249           Вызывает TriangleElements.SetNum(NumSkeletonTriangles)
250           Перебор — for (const FTriangleID& TriangleID : MeshDescription.Triangles().GetElementIDs())
252             Объявляет — const int32 TriangleIndex = TriangleID.GetValue();
253             Объявляет — const TArrayView<const FVertexID>& Triangle = MeshDescription.GetTriangleVertices(TriangleID);
254             Записывает в TriangleElements[TriangleIndex] значение Chaos::TVec3<int32>(Triangle[0], Triangle[1], Triangle[2])
256           Вызывает TriangleMesh.Init(TriangleElements)
257           Объявляет — Chaos::FTriangleMesh::TSpatialHashType<Chaos::FReal> SpatialHash;
258           Объявляет — Chaos::FReal SphereRadius = (Chaos::FReal)SearchRadius;
259           Вызывает TriangleMesh.BuildSpatialHash(ConstSkeletonVerticesTVec3, SpatialHash, SphereRadius)
261           Объявляет — GeometryCollection::Facades::FVertexBoneWeightsFacade VertexBoneWeightsFacade(InCollection);
262           Объявляет — GeometryCollection::Facades::FPositionTargetFacade PositionTargets(InCollection);
265           Объявляет — const TMap<FString, int32> BoneNameIndexMap = TransformFacade.BoneNameIndexMap();
266           Объявляет — TMap<int32, int32> SKMBoneIndexToCollectionBoneIndex;
267           Цикл — for (int32 BoneIndex = 0; BoneIndex < ReferenceSkeleton.GetNum(); ++BoneIndex)
269             Объявляет — FString SKMBoneName = ReferenceSkeleton.GetRefBoneInfo()[BoneIndex].Name.ToString();
270             Если (BoneNameIndexMap.Contains(SKMBoneName))
272               Вызывает SKMBoneIndexToCollectionBoneIndex.Add(BoneIndex, BoneNameIndexMap[SKMBoneName])
277           Объявляет — TArray<int32> SelectedVertices;
278           Если (IsConnected(&VertexSelection))
280             Объявляет — FDataflowVertexSelection InDataflowVertexSelection = GetValue<FDataflowVertexSelection>(Context, &VertexSelection);
281             Если (InDataflowVertexSelection.Num() != Vertices->Num())
283               Вызывает Context.Error(FString::Printf( TEXT("VertexSelection size [%d] is not equal to the collection's vertex count [%d]"), InDataflowVertexSelection.Num(), Vertices->Num()), this, Out)
287               Завершает вызов без значения
289             Записывает в SelectedVertices значение InDataflowVertexSelection.AsArray()
291           Иначе
293             Вызывает SelectedVertices.SetNum(Vertices->Num())
294             Цикл — for (int32 VertIdx = 0; VertIdx < Vertices->Num(); ++VertIdx)
296               Записывает в SelectedVertices[VertIdx] значение VertIdx
301           Объявляет — TSet<int32> MissingSourceBones;
302           Перебор — for (int32 VertIdx : SelectedVertices)
305             Если (!VertexBoneWeightsFacade.IsKinematicVertex(VertIdx))
307               Объявляет — TArray<Chaos::TTriangleCollisionPoint<Chaos::FReal>> Result;
308               Если (TriangleMesh.PointClosestTriangleQuery(SpatialHash, ConstSkeletonVerticesTVec3, VertIdx, Chaos::TVec3<Chaos::FReal>((*Vertices)[VertIdx]), SphereRadius / 2.f, SphereRadius / 2.f, [](const int32 PointIndex, const int32 TriangleIndex)->bool { return true; }, Result))
312                 Если (Result.Num() > 0)
314                   Объявляет — const Chaos::TTriangleCollisionPoint<Chaos::FReal>& CollisionPoint = Result[0];
315                   Объявляет — TMap<int32, float> BoneWeightBucket;
316                   Объявляет — FVector3f InterpSkeletonVertexPosition = FVector3f(0);
317                   Цикл — for (int32 LocalTriIdx = 0; LocalTriIdx < 3; ++LocalTriIdx)
319                     Объявляет — const int32 TriVertexIndex = TriangleElements[CollisionPoint.Indices[1]][LocalTriIdx];
320                     Объявляет — const float TriInterpWeight = CollisionPoint.Bary[LocalTriIdx + 1];
321                     Обновляет InterpSkeletonVertexPosition операцией += с TriInterpWeight * MeshDescription.GetVertexPosition(TriVertexIndex)
322                     Объявляет — FVertexBoneWeights BoneWeights = VertexSkinWeights.Get(FVertexID(TriVertexIndex));
323                     Объявляет — const int32 InfluenceCount = BoneWeights.Num();
324                     Цикл — for (int32 InfluenceIndex = 0; InfluenceIndex < InfluenceCount; ++InfluenceIndex)
326                       Объявляет — const int32 SKMBoneIndex = BoneWeights[InfluenceIndex].GetBoneIndex();
327                       Если (SKMBoneIndexToCollectionBoneIndex.Contains(SKMBoneIndex))
329                         Объявляет — const int32 CollectionBoneIndex = SKMBoneIndexToCollectionBoneIndex[SKMBoneIndex];
330                         Объявляет — const float InterpBoneWeight = TriInterpWeight * BoneWeights[InfluenceIndex].GetWeight();
331                         Если (BoneWeightBucket.Contains(CollectionBoneIndex))
333                           Обновляет BoneWeightBucket[CollectionBoneIndex] операцией += с InterpBoneWeight
335                         Иначе
337                           Вызывает BoneWeightBucket.Add(CollectionBoneIndex, InterpBoneWeight)
340                       Иначе
340                         Если (!MissingSourceBones.Contains(SKMBoneIndex))
342                           Вызывает MissingSourceBones.Add(SKMBoneIndex)
343                           Вызывает UE_LOGF(ChaosFleshSetFleshBonePositionTargetBindingNodeLog, Error, "Collection does not contain bone[%ls].", *BoneSkeletalMesh->GetRefSkeleton().GetBoneName(SKMBoneIndex).ToString())
347                   Объявляет — TArray<int32> VertexBoneIndex;
348                   Объявляет — TArray<float> VertexBoneWeight;
349                   Перебор — for (const TPair<int32, float>& Pair : BoneWeightBucket)
351                     Вызывает VertexBoneIndex.Add(Pair.Key)
352                     Вызывает VertexBoneWeight.Add(Pair.Value)
354                   Если (SkeletalBindingMode == ESkeletalBindingMode::Dataflow_SkeletalBinding_Kinematic)
356                     Вызывает VertexBoneWeightsFacade.ModifyBoneWeight(VertIdx, VertexBoneIndex, VertexBoneWeight)
357                     Вызывает VertexBoneWeightsFacade.SetVertexKinematic(VertIdx)
359                   Иначе
361                     Объявляет — const int32 ParticleIndex = InCollection.AddElements(1, FGeometryCollection::VerticesGroup);
362                     Объявляет — TManagedArray<FVector3f>& CurrentVertices = InCollection.ModifyAttribute<FVector3f>("Vertex", FGeometryCollection::VerticesGroup);
363                     Записывает в CurrentVertices[ParticleIndex] значение InterpSkeletonVertexPosition
365                     Вызывает VertexBoneWeightsFacade.ModifyBoneWeight(ParticleIndex, VertexBoneIndex, VertexBoneWeight)
366                     Вызывает VertexBoneWeightsFacade.SetVertexKinematic(ParticleIndex)
368                     Объявляет — GeometryCollection::Facades::FPositionTargetsData DataPackage;
369                     Вызывает DataPackage.TargetIndex.Init(ParticleIndex, 1)
370                     Вызывает DataPackage.TargetWeights.Init(1.f, 1)
371                     Вызывает DataPackage.SourceWeights.Init(1.f, 1)
372                     Вызывает DataPackage.SourceIndex.Init(VertIdx, 1)
373                     Если (const TManagedArray<float>* Mass = InCollection.FindAttribute<float>("Mass", FGeometryCollection::VerticesGroup))
376                       Записывает в DataPackage.Stiffness значение PositionTargetStiffness * (*Mass)[VertIdx]
378                     Иначе
380                       Записывает в DataPackage.Stiffness значение PositionTargetStiffness
382                     Вызывает PositionTargets.AddPositionTarget(DataPackage)
391     Ветка препроцессора — #else
392       Вызывает ensureMsgf(false, TEXT("SetFleshBonePositionTargetBinding is an editor only node."))
394   Вызывает SetValue(Context, MoveTemp(InCollection), &Collection)
```

<a id="sym-221662"></a>

## FSetFleshBonePositionTargetBindingDataflowNode_v2::Evaluate::__anonb53308650102

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshSetFleshBonePositionTargetBindingNode.cpp, строка 310 · function

```
bool FSetFleshBonePositionTargetBindingDataflowNode_v2::Evaluate::__anonb53308650102(const int32 PointIndex, const int32 TriangleIndex)
```

Лямбда AST · строки 310–310

```
310 Захват лямбды — []
310 Возвращает true
```

<a id="sym-221663"></a>

## FSetFleshDefaultPropertiesNode::Evaluate

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshSetFleshDefaultPropertiesNode.cpp, строка 26 · function

```
void FSetFleshDefaultPropertiesNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 26–214

```
28 Если (Out->IsA<FManagedArrayCollection>(&Collection))
30   Объявляет — FManagedArrayCollection InCollection = GetValue<FManagedArrayCollection>(Context, &Collection);
32   Объявляет — TManagedArray<float>& ParticleStiffness = InCollection.AddAttribute<float>("Stiffness", FGeometryCollection::VerticesGroup);
33   Объявляет — TManagedArray<float>& ParticleDamping = InCollection.AddAttribute<float>("Damping", FGeometryCollection::VerticesGroup);
34   Объявляет — TManagedArray<float>& ParticleIncompressibility = InCollection.AddAttribute<float>("Incompressibility", FGeometryCollection::VerticesGroup);
35   Объявляет — TManagedArray<float>& ParticleInflation = InCollection.AddAttribute<float>("Inflation", FGeometryCollection::VerticesGroup);
39   Если (InCollection.HasAttributes({ MType< float >("Mass", FGeometryCollection::VerticesGroup), MType< float >("Stiffness", FGeometryCollection::VerticesGroup), MType< float >("Damping", FGeometryCollection::VerticesGroup), MType< float >("Incompressibility", FGeometryCollection::VerticesGroup), MType< float >("Inflation", FGeometryCollection::VerticesGroup), MType< FIntVector4 >(FTetrahedralCollection::TetrahedronAttribute, FTetrahedralCollection::TetrahedralGroup), MType< FVector3f >("Vertex", "Vertices"), MType< TArray<int32> >(FTetrahedralCollection::IncidentElementsAttribute, FGeometryCollection::VerticesGroup), MType< TArray<int32> >(FTetrahedralCollection::IncidentElementsLocalIndexAttribute, FGeometryCollection::VerticesGroup) }))
51     Объявляет — int32 VertsNum = InCollection.NumElements(FGeometryCollection::VerticesGroup);
52     Объявляет — int32 TetsNum = InCollection.NumElements(FTetrahedralCollection::TetrahedralGroup);
53     Если (VertsNum)
55       Объявляет — TManagedArray<float>& Mass = InCollection.ModifyAttribute<float>("Mass", FGeometryCollection::VerticesGroup);
56       Объявляет — TManagedArray<float>& Stiffness = InCollection.ModifyAttribute<float>("Stiffness", FGeometryCollection::VerticesGroup);
57       Объявляет — TManagedArray<float>& Damping = InCollection.ModifyAttribute<float>("Damping", FGeometryCollection::VerticesGroup);
58       Объявляет — TManagedArray<float>& Incompressibility = InCollection.ModifyAttribute<float>("Incompressibility", FGeometryCollection::VerticesGroup);
59       Объявляет — TManagedArray<float>& Inflation = InCollection.ModifyAttribute<float>("Inflation", FGeometryCollection::VerticesGroup);
60       Объявляет — const TManagedArray<FIntVector4>& Tetrahedron = InCollection.GetAttribute<FIntVector4>(FTetrahedralCollection::TetrahedronAttribute, FTetrahedralCollection::TetrahedralGroup);
61       Объявляет — const TManagedArray<FVector3f>& Vertex = InCollection.GetAttribute<FVector3f>("Vertex", "Vertices");
62       Объявляет — const TManagedArray<TArray<int32>>& IncidentElements = InCollection.GetAttribute<TArray<int32>>(FTetrahedralCollection::IncidentElementsAttribute, FGeometryCollection::VerticesGroup);
63       Объявляет — const TManagedArray<TArray<int32>>& IncidentElementsLocalIndex = InCollection.GetAttribute<TArray<int32>>(FTetrahedralCollection::IncidentElementsLocalIndexAttribute, FGeometryCollection::VerticesGroup);
65       Вызывает Mass.Fill(0.f)
66       Объявляет — float MinV = TNumericLimits<float>::Max();
67       Объявляет — float MaxV = -TNumericLimits<float>::Max();
68       Объявляет — int32 NegativeElementVolumeCount = 0;
69       Объявляет — int32 SmallElementVolumeCount = 0;
70       Объявляет — double AvgV = 0.0;
71       Объявляет — TSet<int32> Visited;
72       Объявляет — int32 NumSet = 0;
73       Если (TetsNum)
75         Объявляет — double TotalVolume = 0.0;
76         Объявляет — TArray<float> ElementMass;
77         Объявляет — TArray<float> ElementVolume;
78         Вызывает ElementMass.Init(0.f, TetsNum)
79         Вызывает ElementVolume.Init(0.f, TetsNum)
80         Цикл — for (int e = 0; e < TetsNum; e++)
82           Объявляет — FVector3f X0 = Vertex[Tetrahedron[e][0]];
83           Объявляет — FVector3f X1 = Vertex[Tetrahedron[e][1]];
84           Объявляет — FVector3f X2 = Vertex[Tetrahedron[e][2]];
85           Объявляет — FVector3f X3 = Vertex[Tetrahedron[e][3]];
86           Записывает в ElementVolume[e] значение ((X3 - X0).Dot(FVector3f::CrossProduct(X1 - X0, X2 - X0))) / 6.f
87           Если (ElementVolume[e] < 0.f)
89             Записывает в ElementVolume[e] значение -ElementVolume[e]
90             Операция — NegativeElementVolumeCount++
92           Если (FMath::Abs(ElementVolume[e]) < UE_SMALL_NUMBER)
94             Операция — SmallElementVolumeCount++
95             Если (SmallElementVolumeCount == 1)
97               Вызывает UE_LOGF(LogChaosFlesh, Error, "'%ls' - Example: tetrahedron %d has volume %f < %e.", *GetName().ToString(), e, ElementVolume[e], UE_SMALL_NUMBER)
102           Обновляет TotalVolume операцией += с ElementVolume[e]
104         Если (NegativeElementVolumeCount)
106           Вызывает UE_LOGF(LogChaosFlesh, Warning, "'%ls' - Flipped negative volume for %d tetrahedra.", *GetName().ToString(), NegativeElementVolumeCount)
110         Если (SmallElementVolumeCount)
112           Вызывает UE_LOGF(LogChaosFlesh, Error, "'%ls' - %d tetrahedra have volume < %e.", *GetName().ToString(), SmallElementVolumeCount, UE_SMALL_NUMBER)
116         Цикл — for (int32 e = 0; e < TetsNum; e++)
118           Записывает в ElementMass[e] значение Density * ElementVolume[e]
125         Цикл — for (int32 i = 0; i < IncidentElements.Num(); i++)
127           Объявляет — const TArray<int32>& IncidentElems = IncidentElements[i];
128           Цикл — for (int32 j = 0; j < IncidentElems.Num(); j++)
130             Объявляет — const int32 TetIndex = IncidentElems[j];
131             Если (Tetrahedron.GetConstArray().IsValidIndex(TetIndex))
133               Цикл — for (int32 k = 0; k < 4; k++)
135                 Объявляет — const int32 MassIndex = Tetrahedron[TetIndex][k];
136                 Если (Mass.GetConstArray().IsValidIndex(MassIndex))
138                   Обновляет Mass[MassIndex] операцией += с ElementMass[TetIndex] / 4
139                   Вызывает Visited.Add(MassIndex)
146         Если (Visited.Num())
148           Записывает в NumSet значение Visited.Num()
149           Цикл — for (TSet<int32>::TConstIterator It = Visited.CreateConstIterator(); It; ++It)
151             Объявляет — const int32 MassIndex = *It;
152             Обновляет AvgV операцией += с Mass[MassIndex]
153             Записывает в MinV значение MinV < Mass[MassIndex] ? MinV : Mass[MassIndex]
154             Записывает в MaxV значение MaxV > Mass[MassIndex] ? MaxV : Mass[MassIndex]
156           Обновляет AvgV операцией /= с NumSet
158         Иначе
160           Записывает в MinV значение MaxV = 0.0
162         Если (!Visited.Num() && Vertex.Num())
164           Вызывает Mass.Fill(Density * TotalVolume / Vertex.Num())
165           Записывает в NumSet значение Mass.Num()
166           Вызывает Chaos::Utilities::GetMinAvgMax(Mass.GetConstArray(), MinV, AvgV, MaxV)
171       Если (const TManagedArray<int32>* TriangleMeshIndices = InCollection.FindAttribute<int32>("ObjectIndices", "TriangleMesh"))
174         Если (const TManagedArray<int32>* VertexStarts = InCollection.FindAttribute<int32>("VertexStart", FGeometryCollection::GeometryGroup))
176           Если (const TManagedArray<int32>* VertexCounts = InCollection.FindAttribute<int32>("VertexCount", FGeometryCollection::GeometryGroup))
178             Цикл — for (int32 i = 0; i < VertexStarts->Num(); i++)
180               Если (!TriangleMeshIndices->Contains(i))
182                 Объявляет — const int32 VertexStartIndex = (*VertexStarts)[i];
183                 Объявляет — const int32 VertexNum = (*VertexCounts)[i];
184                 Цикл — for (int32 ParticleIndex = VertexStartIndex; ParticleIndex < VertexStartIndex + VertexNum; ParticleIndex++)
186                   Записывает в Stiffness[ParticleIndex] значение VertexStiffness
187                   Записывает в Damping[ParticleIndex] значение VertexDamping
194       Иначе
196         Вызывает Stiffness.Fill(VertexStiffness)
197         Вызывает Damping.Fill(VertexDamping)
200       Вызывает Incompressibility.Fill(.5f * VertexIncompressibility)
201       Вызывает Inflation.Fill(VertexInflation * 2.f)
203       Вызывает UE_LOGF(LogChaosFlesh, Display, "'%ls' - Set mass on %d nodes:\n" "    method: %ls\n" "    min, avg, max: %f, %f, %f", *GetName().ToString(), NumSet, (Visited.Num() > 0 ? TEXT("connected tet volume") : TEXT("uniform")), MinV, AvgV, MaxV)
212   Вызывает SetValue(Context, MoveTemp(InCollection), &Collection)
```

<a id="sym-221664"></a>

## FSetVertexTetrahedraPositionTargetBindingDataflowNode::Evaluate

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshSetVertexTetrahedraPositionTargetBindingNode.cpp, строка 15 · function

```
void FSetVertexTetrahedraPositionTargetBindingDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 15–130

```
17 Если (Out->IsA<DataType>(&Collection))
19   Объявляет — DataType InCollection = GetValue<DataType>(Context, &Collection);
20   Если (FindInput(&TargetIndicesIn) && FindInput(&TargetIndicesIn)->GetConnection())
22     Если (TManagedArray<FVector3f>* Vertices = InCollection.FindAttribute<FVector3f>("Vertex", FGeometryCollection::VerticesGroup))
24       Если (TManagedArray<FIntVector4>* Tetrahedron = InCollection.FindAttribute<FIntVector4>(FTetrahedralCollection::TetrahedronAttribute, FTetrahedralCollection::TetrahedralGroup))
26         Объявляет — TManagedArray<int32>* TetrahedronStart = InCollection.FindAttribute<int32>(FTetrahedralCollection::TetrahedronStartAttribute, FGeometryCollection::GeometryGroup);
27         Объявляет — TManagedArray<int32>* TetrahedronCount = InCollection.FindAttribute<int32>(FTetrahedralCollection::TetrahedronCountAttribute, FGeometryCollection::GeometryGroup);
28         Если (TetrahedronStart && TetrahedronCount)
30           Объявляет — TArray<FString> GeometryGroupGuidsLocal;
31           Если (FindInput(&GeometryGroupGuidsIn) && FindInput(&GeometryGroupGuidsIn)->GetConnection())
33             Записывает в GeometryGroupGuidsLocal значение GetValue<TArray<FString>>(Context, &GeometryGroupGuidsIn)
35           Объявляет — TManagedArray<FString>* Guids = InCollection.FindAttribute<FString>("Guid", FGeometryCollection::GeometryGroup);
36           Цикл — for (int32 TetMeshIdx = 0; TetMeshIdx < TetrahedronStart->Num(); TetMeshIdx++)
38             Если (GeometryGroupGuidsLocal.Num() && Guids)
40               Если (!GeometryGroupGuidsLocal.Contains((*Guids)[TetMeshIdx]))
42                 Переходит к следующей итерации — continue;
45             Объявляет — const int32 TetMeshStart = (*TetrahedronStart)[TetMeshIdx];
46             Объявляет — const int32 TetMeshCount = (*TetrahedronCount)[TetMeshIdx];
49             Объявляет — TArray<Chaos::TTetrahedron<Chaos::FReal>> Tets;
50             Объявляет — TArray<Chaos::TTetrahedron<Chaos::FReal>*> BVHTetPtrs;
51             Вызывает Tets.SetNumUninitialized(TetMeshCount)
52             Вызывает BVHTetPtrs.SetNumUninitialized(TetMeshCount)
53             Цикл — for (int32 i = 0; i < TetMeshCount; i++)
55               Объявляет — const int32 Idx = TetMeshStart + i;
56               Объявляет — const FIntVector4& Tet = (*Tetrahedron)[Idx];
57               Записывает в Tets[i] значение Chaos::TTetrahedron<Chaos::FReal>( (*Vertices)[Tet[0]], (*Vertices)[Tet[1]], (*Vertices)[Tet[2]], (*Vertices)[Tet[3]])
62               Записывает в BVHTetPtrs[i] значение &Tets[i]
65             Объявляет — Chaos::TBoundingVolumeHierarchy< TArray<Chaos::TTetrahedron<Chaos::FReal>*>, TArray<int32>, Chaos::FReal, 3> TetBVH(BVHTetPtrs);
71             Объявляет — TArray<int32> TargetIndicesLocal = GetValue<TArray<int32>>(Context, &TargetIndicesIn);
72             Объявляет — TArray<int32> SourceIndices;
73             Вызывает SourceIndices.Init(-1, TargetIndicesLocal.Num())
75             Объявляет — GeometryCollection::Facades::FPositionTargetFacade PositionTargets(InCollection);
76             Вызывает PositionTargets.DefineSchema()
78             Цикл — for (int32 i = 0; i < TargetIndicesLocal.Num(); i++)
80               Если (TargetIndicesLocal[i] > -1 && TargetIndicesLocal[i] < Vertices->Num())
82                 Объявляет — FVector3f ParticlePos = (*Vertices)[TargetIndicesLocal[i]];
83                 Объявляет — TArray<int32> TetIntersections = TetBVH.FindAllIntersections(ParticlePos);
84                 Цикл — for (int32 j = 0; j < TetIntersections.Num(); j++)
86                   Объявляет — const int32 TetIdx = TetIntersections[j];
87                   Если (!Tets[TetIdx].Outside(ParticlePos, 0))
89                     Объявляет — Chaos::TVector<Chaos::FReal, 4> WeightsD = Tets[TetIdx].GetBarycentricCoordinates(ParticlePos);
90                     Объявляет — GeometryCollection::Facades::FPositionTargetsData DataPackage;
91                     Вызывает DataPackage.TargetIndex.Init(TargetIndicesLocal[i], 1)
92                     Вызывает DataPackage.TargetWeights.Init(1.f, 1)
93                     Вызывает DataPackage.SourceWeights.Init(1.f, 4)
94                     Вызывает DataPackage.SourceIndex.Init(-1, 4)
95                     Записывает в DataPackage.SourceIndex[0] значение (*Tetrahedron)[TetIdx][0]
96                     Записывает в DataPackage.SourceIndex[1] значение (*Tetrahedron)[TetIdx][1]
97                     Записывает в DataPackage.SourceIndex[2] значение (*Tetrahedron)[TetIdx][2]
98                     Записывает в DataPackage.SourceIndex[3] значение (*Tetrahedron)[TetIdx][3]
99                     Записывает в DataPackage.SourceWeights[0] значение WeightsD[0]
100                     Записывает в DataPackage.SourceWeights[1] значение WeightsD[1]
101                     Записывает в DataPackage.SourceWeights[2] значение WeightsD[2]
102                     Записывает в DataPackage.SourceWeights[3] значение WeightsD[3]
103                     Если (TManagedArray<float>* Mass = InCollection.FindAttribute<float>("Mass", FGeometryCollection::VerticesGroup))
105                       Записывает в DataPackage.Stiffness значение 0.f
106                       Цикл — for (int32 k = 0; k < 4; k++)
108                         Обновляет DataPackage.Stiffness операцией += с DataPackage.SourceWeights[k] * PositionTargetStiffness * (*Mass)[DataPackage.SourceIndex[0]]
111                     Иначе
113                       Записывает в DataPackage.Stiffness значение PositionTargetStiffness
115                     Вызывает PositionTargets.AddPositionTarget(DataPackage)
116                     Выходит из ближайшего цикла или switch — break;
126   Вызывает SetValue(Context, MoveTemp(InCollection), &Collection)
```

<a id="sym-221665"></a>

## RemoveInvalidIndices

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshSetVertexTrianglePositionTargetBindingNode.cpp, строка 23 · function

```
TArray<Chaos::TVector<int32,3>> RemoveInvalidIndices(const TManagedArray<FIntVector> * Indices)
```

AST · строки 23–41

```
25 Объявляет — TArray<Chaos::TVector<int32, 3>> IndicesArray;
26 Цикл — for (int32 FaceIdx = 0; FaceIdx < Indices->Num(); ++FaceIdx)
28   Объявляет — Chaos::TVector<int32, 3> CurrentIndices(0);
29   Цикл — for (int32 LocalIdx = 0; LocalIdx < 3; ++LocalIdx)
31     Записывает в CurrentIndices[LocalIdx] значение (*Indices)[FaceIdx][LocalIdx]
33   Если (CurrentIndices[0] != INDEX_NONE && CurrentIndices[1] != INDEX_NONE && CurrentIndices[2] != INDEX_NONE)
37     Вызывает IndicesArray.Add(CurrentIndices)
40 Возвращает IndicesArray
```

<a id="sym-221666"></a>

## ComputeBoundaryVertices

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshSetVertexTrianglePositionTargetBindingNode.cpp, строка 43 · function

```
TArray<int32> ComputeBoundaryVertices(const TArray<Chaos::TVector<int32,3>> & IndicesArray)
```

AST · строки 43–57

```
45 Объявляет — TArray<TArray<int32>> LocalIndex;
46 Объявляет — TArray<TArray<int32>>* LocalIndexPtr = &LocalIndex;
47 Объявляет — TArray<TArray<int>> IncidentElements = Chaos::Utilities::ComputeIncidentElements(IndicesArray, LocalIndexPtr);
48 Объявляет — TArray<int32> BoundaryVertices;
49 Цикл — for (int32 VertIdx = 0; VertIdx < IncidentElements.Num(); ++VertIdx)
51   Если (IncidentElements[VertIdx].Num() > 0)
53     Вызывает BoundaryVertices.Add(VertIdx)
56 Возвращает BoundaryVertices
```

<a id="sym-221667"></a>

## FilterBoundaryVertices

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshSetVertexTrianglePositionTargetBindingNode.cpp, строка 59 · function

```
void FilterBoundaryVertices(TArray<int32> & OutBoundaryVertices,const FDataflowVertexSelection & InDataflowVertexSelection)
```

AST · строки 59–70

```
61 Объявляет — TArray<int32> BoundaryVerticesNew;
62 Перебор — for (int32 VertIdx : OutBoundaryVertices)
64   Если (InDataflowVertexSelection.IsSelected(VertIdx))
66     Вызывает BoundaryVerticesNew.Add(VertIdx)
69 Записывает в OutBoundaryVertices значение BoundaryVerticesNew
```

<a id="sym-221668"></a>

## FSetVertexTrianglePositionTargetBindingDataflowNode::Evaluate

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshSetVertexTrianglePositionTargetBindingNode.cpp, строка 72 · function

```
void FSetVertexTrianglePositionTargetBindingDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 72–187

```
74 Если (Out->IsA(&Collection))
76   Объявляет — FManagedArrayCollection InCollection = GetValue(Context, &Collection);
78   Объявляет — TUniquePtr<FFleshCollection> InFleshCollection(GetValue(Context, &Collection).NewCopy<FFleshCollection>());
80   Объявляет — Chaos::FFleshCollectionFacade TetCollection(*InFleshCollection);
81   Если (TManagedArray<FVector3f>* Vertices = InCollection.FindAttribute<FVector3f>("Vertex", FGeometryCollection::VerticesGroup))
83     Если (TManagedArray<FIntVector>* Indices = InCollection.FindAttribute<FIntVector>("Indices", FGeometryCollection::FacesGroup))
85       Если (TetCollection.IsTetrahedronValid())
87         Объявляет — TArray<FVector3f> Vertex = TetCollection.Vertex.Get().GetConstArray();
88         Вызывает TetCollection.ComponentSpaceVertices(Vertex)
89         Объявляет — GeometryCollection::Facades::FCollectionMeshFacade MeshFacade(InCollection);
90         Объявляет — const TArray<int32> ComponentIndex = MeshFacade.GetGeometryGroupIndexArray();
91         Объявляет — const TArray<Chaos::TVector<int32, 3>> IndicesArray = RemoveInvalidIndices(Indices);
92         Объявляет — TArray<int32> BoundaryVertices = ComputeBoundaryVertices(IndicesArray);
94         Если (IsConnected(&VertexSelection))
96           Объявляет — FDataflowVertexSelection InDataflowVertexSelection = GetValue<FDataflowVertexSelection>(Context, &VertexSelection);
97           Если (InDataflowVertexSelection.Num() != Vertices->Num())
99             Вызывает Context.Error(FString::Printf( TEXT("VertexSelection size [%d] is not equal to the collection's vertex count [%d]"), InDataflowVertexSelection.Num(), Vertices->Num()), this, Out)
103             Завершает вызов без значения
105           Вызывает FilterBoundaryVertices(BoundaryVertices, InDataflowVertexSelection)
108         Объявляет — GeometryCollection::Facades::FPositionTargetFacade PositionTargets(InCollection);
109         Вызывает PositionTargets.DefineSchema()
110         Ветка препроцессора — #if WITH_EDITOR
111           Объявляет — TArray<float> MassRatioArray;
113         Объявляет — TArray<Chaos::TVec3<Chaos::FReal>> VertexTVec3;
114         Вызывает VertexTVec3.SetNum(Vertex.Num())
115         Цикл — for (int32 VertexIdx = 0; VertexIdx < Vertex.Num(); VertexIdx++)
117           Записывает в VertexTVec3[VertexIdx] значение Chaos::TVec3<Chaos::FReal>(Vertex[VertexIdx])
119         Объявляет — Chaos::FTriangleMesh TriangleMesh;
120         Вызывает TriangleMesh.Init(IndicesArray)
121         Объявляет — Chaos::FTriangleMesh::TSpatialHashType<Chaos::FReal> SpatialHash;
122         Объявляет — TConstArrayView<Chaos::TVec3<Chaos::FReal>> ConstArrayViewVertex(VertexTVec3);
123         Вызывает TriangleMesh.BuildSpatialHash(ConstArrayViewVertex, SpatialHash, Chaos::FReal(SearchRadius))
124         Перебор — for (int32 PointIndex: BoundaryVertices)
126           Объявляет — TArray<Chaos::TTriangleCollisionPoint<Chaos::FReal>> Result;
127           Если (TriangleMesh.PointClosestTriangleQuery(SpatialHash, ConstArrayViewVertex, PointIndex, VertexTVec3[PointIndex], Chaos::FReal(SearchRadius) / 2.f, Chaos::FReal(SearchRadius) / 2.f, [this, &ComponentIndex, &IndicesArray](const int32 PointIndex, const int32 TriangleIndex)->bool { return ComponentIndex[PointIndex] != ComponentIndex[IndicesArray[TriangleIndex][0]]; }, Result))
135             Перебор — for (const Chaos::TTriangleCollisionPoint<Chaos::FReal>& CollisionPoint : Result)
137               Объявляет — GeometryCollection::Facades::FPositionTargetsData DataPackage;
138               Вызывает DataPackage.TargetIndex.Init(PointIndex, 1)
139               Вызывает DataPackage.TargetWeights.Init(1.f, 1)
140               Вызывает DataPackage.SourceWeights.Init(1.f, 3)
141               Вызывает DataPackage.SourceIndex.Init(-1, 3)
142               Записывает в DataPackage.SourceIndex[0] значение IndicesArray[CollisionPoint.Indices[1]][0]
143               Записывает в DataPackage.SourceIndex[1] значение IndicesArray[CollisionPoint.Indices[1]][1]
144               Записывает в DataPackage.SourceIndex[2] значение IndicesArray[CollisionPoint.Indices[1]][2]
145               Записывает в DataPackage.SourceWeights[0] значение CollisionPoint.Bary[1]
146               Записывает в DataPackage.SourceWeights[1] значение CollisionPoint.Bary[2]
147               Записывает в DataPackage.SourceWeights[2] значение CollisionPoint.Bary[3]
148               Если (TManagedArray<float>* Mass = InCollection.FindAttribute<float>("Mass", FGeometryCollection::VerticesGroup))
150                 Объявляет — float MinMass = (*Mass)[DataPackage.TargetIndex[0]];
151                 Объявляет — float MaxMass = (*Mass)[DataPackage.TargetIndex[0]];
152                 Записывает в DataPackage.Stiffness значение 0.f
153                 Цикл — for (int32 k = 0; k < 3; k++)
155                   Записывает в MinMass значение FGenericPlatformMath::Min(MinMass, (*Mass)[DataPackage.SourceIndex[k]])
156                   Записывает в MaxMass значение FGenericPlatformMath::Max(MaxMass, (*Mass)[DataPackage.SourceIndex[k]])
157                   Обновляет DataPackage.Stiffness операцией += с DataPackage.SourceWeights[k] * PositionTargetStiffness * (*Mass)[DataPackage.SourceIndex[k]]
159                 Ветка препроцессора — #if WITH_EDITOR
160                   Вызывает MassRatioArray.Add(MaxMass / MinMass)
162                 Обновляет DataPackage.Stiffness операцией += с DataPackage.TargetWeights[0] * PositionTargetStiffness * (*Mass)[DataPackage.TargetIndex[0]]
164               Иначе
166                 Записывает в DataPackage.Stiffness значение PositionTargetStiffness
168               Записывает в DataPackage.bIsAnisotropic значение bAllowSliding
169               Записывает в DataPackage.bIsZeroRestLength значение bUseZeroRestLengthSprings
170               Вызывает PositionTargets.AddPositionTarget(DataPackage)
174         Ветка препроцессора — #if WITH_EDITOR
175           Вызывает MassRatioArray.Sort()
176           Если (MassRatioArray.Num())
178             Вызывает UE_LOGF(LogChaosFlesh, Display, "SetVertexTrianglePositionTargetBinding: Max mass ratio = %f, median mass ratio = %f" , MassRatioArray[MassRatioArray.Num()-1], MassRatioArray[MassRatioArray.Num()/2])
185   Вызывает SetValue(Context, MoveTemp(InCollection), &Collection)
```

<a id="sym-221669"></a>

## FSetVertexTrianglePositionTargetBindingDataflowNode::Evaluate::__anon7ac8d5e30102

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshSetVertexTrianglePositionTargetBindingNode.cpp, строка 130 · function

```
bool FSetVertexTrianglePositionTargetBindingDataflowNode::Evaluate::__anon7ac8d5e30102(const int32 PointIndex, const int32 TriangleIndex)
```

Лямбда AST · строки 130–132

```
129 Захват лямбды — [this, &ComponentIndex, &IndicesArray]
131 Возвращает ComponentIndex[PointIndex] != ComponentIndex[IndicesArray[TriangleIndex][0]]
```

<a id="sym-221670"></a>

## FDeleteVertexTrianglePositionTargetBindingDataflowNode::Evaluate

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshSetVertexTrianglePositionTargetBindingNode.cpp, строка 189 · function

```
void FDeleteVertexTrianglePositionTargetBindingDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 189–225

```
191 Если (Out->IsA(&Collection))
193   Объявляет — FManagedArrayCollection InCollection = GetValue(Context, &Collection);
194   Если (IsConnected(&VertexSelection1) && IsConnected(&VertexSelection2))
196     Объявляет — const FDataflowVertexSelection& InVertexSelection1 = GetValue(Context, &VertexSelection1);
197     Объявляет — const FDataflowVertexSelection& InVertexSelection2 = GetValue(Context, &VertexSelection2);
198     Объявляет — const int32 VertexCount = InCollection.NumElements(FGeometryCollection::VerticesGroup);
199     Если (InVertexSelection1.Num() != VertexCount)
201       Вызывает Context.Error(FString::Printf( TEXT("VertexSelection1 size (%d) is not equal to the collection's vertex count (%d)"), InVertexSelection1.Num(), VertexCount), this, Out)
205       Завершает вызов без значения
207     Если (InVertexSelection2.Num() != VertexCount)
209       Вызывает Context.Error(FString::Printf( TEXT("VertexSelection2 size (%d) is not equal to the collection's vertex count (%d)"), InVertexSelection2.Num(), VertexCount), this, Out)
213       Завершает вызов без значения
215     Объявляет — GeometryCollection::Facades::FPositionTargetFacade PositionTargets(InCollection);
216     Объявляет — const int32 NumRemoved = PositionTargets.RemovePositionTargetBetween( [&InVertexSelection1](const int32 VertexIdx) { return InVertexSelection1.IsSelected(VertexIdx); }, [&InVertexSelection2](const int32 VertexIdx) { return InVertexSelection2.IsSelected(VertexIdx); });
219     Вызывает Context.Info(FString::Printf( TEXT("DeleteVertexTrianglePositionTargetBinding: removed %d springs between two VertexSelections"), NumRemoved), this, Out)
223   Вызывает SetValue(Context, MoveTemp(InCollection), &Collection)
```

<a id="sym-221671"></a>

## FDeleteVertexTrianglePositionTargetBindingDataflowNode::Evaluate::__anon7ac8d5e30202

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshSetVertexTrianglePositionTargetBindingNode.cpp, строка 217 · function

```
FDeleteVertexTrianglePositionTargetBindingDataflowNode::Evaluate::__anon7ac8d5e30202(const int32 VertexIdx)
```

Лямбда AST · строки 217–217

```
217 Захват лямбды — [&InVertexSelection1]
217 Возвращает InVertexSelection1.IsSelected(VertexIdx)
```

<a id="sym-221672"></a>

## FDeleteVertexTrianglePositionTargetBindingDataflowNode::Evaluate::__anon7ac8d5e30302

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshSetVertexTrianglePositionTargetBindingNode.cpp, строка 218 · function

```
FDeleteVertexTrianglePositionTargetBindingDataflowNode::Evaluate::__anon7ac8d5e30302(const int32 VertexIdx)
```

Лямбда AST · строки 218–218

```
218 Захват лямбды — [&InVertexSelection2]
218 Возвращает InVertexSelection2.IsSelected(VertexIdx)
```

<a id="sym-221673"></a>

## FSetCollidableVerticesDataflowNode::Evaluate

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshSetVertexTrianglePositionTargetBindingNode.cpp, строка 227 · function

```
void FSetCollidableVerticesDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 227–240

```
229 Если (Out->IsA(&Collection))
231   Объявляет — FManagedArrayCollection InCollection = GetValue(Context, &Collection);
232   Если (IsConnected(&VertexSelection))
234     Объявляет — GeometryCollection::Facades::FCollisionFacade CollisionFacade(InCollection);
235     Объявляет — const FDataflowVertexSelection& InDataflowVertexSelection = GetValue(Context, &VertexSelection);
236     Вызывает CollisionFacade.SetCollisionEnabled(InDataflowVertexSelection.AsArray())
238   Вызывает SetValue(Context, MoveTemp(InCollection), &Collection)
```

<a id="sym-221674"></a>

## FCreateAirTetrahedralConstraintDataflowNode::Evaluate

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshSetVertexTrianglePositionTargetBindingNode.cpp, строка 242 · function

```
void FCreateAirTetrahedralConstraintDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 242–375

```
244 Объявляет — using namespace UE::Geometry;
245 Если (Out->IsA(&Collection) || Out->IsA(&DynamicMesh))
247   Объявляет — TUniquePtr<FFleshCollection> InFleshCollection(GetValue(Context, &Collection).NewCopy<FFleshCollection>());
248   Объявляет — Chaos::FFleshCollectionFacade TetCollection(*InFleshCollection);
249   Объявляет — TObjectPtr<UDynamicMesh> OutDynamicMesh = NewObject<UDynamicMesh>();
250   Если (const TManagedArray<FVector3f>* Vertices = InFleshCollection->FindAttribute<FVector3f>("Vertex", FGeometryCollection::VerticesGroup))
252     Если (const TManagedArray<FIntVector>* Indices = InFleshCollection->FindAttribute<FIntVector>("Indices", FGeometryCollection::FacesGroup))
254       Объявляет — TManagedArray<FIntVector4>& Tetrahedron = InFleshCollection->AddAttribute<FIntVector4>(FTetrahedralCollection::TetrahedronAttribute, FTetrahedralCollection::TetrahedralGroup);
255       Объявляет — TArray<FVector3f> Vertex = Vertices->GetConstArray();
256       Вызывает TetCollection.ComponentSpaceVertices(Vertex)
257       Объявляет — GeometryCollection::Facades::FCollectionMeshFacade MeshFacade(*InFleshCollection);
258       Объявляет — const TArray<int32> ComponentIndex = MeshFacade.GetGeometryGroupIndexArray();
259       Объявляет — const TArray<Chaos::TVector<int32, 3>> IndicesArray = RemoveInvalidIndices(Indices);
260       Объявляет — TArray<int32> BoundaryVertices = ComputeBoundaryVertices(IndicesArray);
262       Если (IsConnected(&VertexSelection))
264         Объявляет — FDataflowVertexSelection InDataflowVertexSelection = GetValue<FDataflowVertexSelection>(Context, &VertexSelection);
265         Если (InDataflowVertexSelection.Num() != Vertices->Num())
267           Вызывает Context.Error(FString::Printf( TEXT("VertexSelection size [%d] is not equal to the collection's vertex count [%d]"), InDataflowVertexSelection.Num(), Vertices->Num()), this, Out)
271           Завершает вызов без значения
273         Вызывает FilterBoundaryVertices(BoundaryVertices, InDataflowVertexSelection)
276       Объявляет — TArray<Chaos::TVec3<Chaos::FReal>> VertexTVec3;
277       Вызывает VertexTVec3.SetNum(Vertex.Num())
278       Цикл — for (int32 VertexIdx = 0; VertexIdx < Vertex.Num(); VertexIdx++)
280         Записывает в VertexTVec3[VertexIdx] значение Chaos::TVec3<Chaos::FReal>(Vertex[VertexIdx])
282       Объявляет — Chaos::FTriangleMesh TriangleMesh;
283       Вызывает TriangleMesh.Init(IndicesArray)
284       Объявляет — Chaos::FTriangleMesh::TSpatialHashType<Chaos::FReal> SpatialHash;
285       Объявляет — TConstArrayView<Chaos::TVec3<Chaos::FReal>> ConstArrayViewVertex(VertexTVec3);
286       Вызывает TriangleMesh.BuildSpatialHash(ConstArrayViewVertex, SpatialHash, Chaos::FReal(SearchRadius))
287       Объявляет — TArray<FIntVector4> NewTetrahedra;
288       Объявляет — auto ComputeDihedralAngle = [](const FVector3f& A, const FVector3f& B, const FVector3f& C, const FVector3f& D) { FVector3f Normal1 = FVector3f::CrossProduct(B - A, C - A).GetSafeNormal(); FVector3f Normal2 = FVector3f::CrossProduct(B - A, D - A).GetSafeNormal(); float CosTheta = FVector3f::DotProduct(Normal1, Normal2); return FMath::RadiansToDegrees(FMath::Acos(CosTheta)); };
296       Объявляет — auto IfTetInverted = [](const FVector3f& A, const FVector3f& B, const FVector3f& C, const FVector3f& D) { return (D - A).Dot(FVector3f::CrossProduct(B - A, C - A)) < 0; };
300       Объявляет — int32 NumSkippedDihedral = 0;
301       Перебор — for (int32 PointIndex : BoundaryVertices)
303         Объявляет — TArray<Chaos::TTriangleCollisionPoint<Chaos::FReal>> Result;
304         Если (TriangleMesh.PointClosestTriangleQuery(SpatialHash, ConstArrayViewVertex, PointIndex, VertexTVec3[PointIndex], Chaos::FReal(SearchRadius) / 2.f, Chaos::FReal(SearchRadius) / 2.f, [this, &ComponentIndex, &IndicesArray](const int32 PointIndex, const int32 TriangleIndex)->bool { return ComponentIndex[PointIndex] != ComponentIndex[IndicesArray[TriangleIndex][0]]; }, Result))
312           Перебор — for (const Chaos::TTriangleCollisionPoint<Chaos::FReal>& CollisionPoint : Result)
314             Объявляет — int32 Tri0 = IndicesArray[CollisionPoint.Indices[1]][0];
315             Объявляет — int32 Tri1 = IndicesArray[CollisionPoint.Indices[1]][1];
316             Объявляет — int32 Tri2 = IndicesArray[CollisionPoint.Indices[1]][2];
317             Объявляет — float DihedralAngle = ComputeDihedralAngle(Vertex[PointIndex], Vertex[Tri0], Vertex[Tri1], Vertex[Tri2]);
318             Если (DihedralAngle < 10 || DihedralAngle > 170)
320               Операция — NumSkippedDihedral++
321               Переходит к следующей итерации — continue;
323             Если (IfTetInverted(Vertex[PointIndex], Vertex[Tri0], Vertex[Tri1], Vertex[Tri2]))
325               Вызывает Swap(Tri0, Tri1)
327             Вызывает NewTetrahedra.Add(FIntVector4(PointIndex, Tri0, Tri1, Tri2))
331             Выходит из ближайшего цикла или switch — break;
335       Объявляет — int32 StartSize = InFleshCollection->AddElements(NewTetrahedra.Num(), FTetrahedralCollection::TetrahedralGroup);
336       Цикл — for (int32 Idx = 0; Idx < NewTetrahedra.Num(); ++Idx)
338         Записывает в Tetrahedron[StartSize + Idx] значение NewTetrahedra[Idx]
340       Вызывает InFleshCollection->InitIncidentElements()
341       Вызывает UE_LOGF(LogChaosFlesh, Display, "CreateAirTetrahedralConstraint: Added %d volumetric constraints." , NewTetrahedra.Num())
343       Вызывает UE_LOGF(LogChaosFlesh, Display, "CreateAirTetrahedralConstraint: Skipped %d volumetric constraints due to extreme dihedral angles." , NumSkippedDihedral)
346       Объявляет — auto FloatVert = [](FVector3d V) { return FVector3f(V.X, V.Y, V.Z); };
347       Объявляет — auto DoubleVert = [](FVector3f V) { return FVector3d(V.X, V.Y, V.Z); };
348       Вызывает OutDynamicMesh->Reset()
349       Объявляет — FDynamicMesh3& OutDynamicMesh3 = OutDynamicMesh->GetMeshRef();
350       Вызывает OutDynamicMesh3.EnableAttributes()
353       Объявляет — const TArray<FIntVector3> SurfaceElements = UE::Dataflow::GetSurfaceTriangles(NewTetrahedra, /*bKeepInterior = */ false);
354       Цикл — for (int32 TriangleIndex = 0; TriangleIndex < SurfaceElements.Num(); ++TriangleIndex)
356         Объявляет — int v0 = OutDynamicMesh3.AppendVertex(DoubleVert(Vertex[SurfaceElements[TriangleIndex][0]]));
357         Объявляет — int v1 = OutDynamicMesh3.AppendVertex(DoubleVert(Vertex[SurfaceElements[TriangleIndex][1]]));
358         Объявляет — int v2 = OutDynamicMesh3.AppendVertex(DoubleVert(Vertex[SurfaceElements[TriangleIndex][2]]));
359         Вызывает OutDynamicMesh3.AppendTriangle(FIndex3i(v0, v1, v2))
363       Вызывает OutDynamicMesh3.EnableVertexNormals(FVector3f(1, 0, 0))
364       Объявляет — FMeshNormals MeshNormals(&OutDynamicMesh3);
365       Вызывает MeshNormals.ComputeVertexNormals()
366       Цикл — for (int32 VertexIndex = 0; VertexIndex < OutDynamicMesh3.VertexCount(); ++VertexIndex)
368         Вызывает OutDynamicMesh3.SetVertexNormal(VertexIndex, FloatVert(MeshNormals[VertexIndex]))
372   Вызывает SetValue(Context, MoveTemp(static_cast<FManagedArrayCollection&>(*InFleshCollection.Release())), &Collection)
373   Вызывает SetValue(Context, OutDynamicMesh, &DynamicMesh)
```

<a id="sym-221675"></a>

## FCreateAirTetrahedralConstraintDataflowNode::Evaluate::__anon7ac8d5e30402

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshSetVertexTrianglePositionTargetBindingNode.cpp, строка 289 · function

```
FCreateAirTetrahedralConstraintDataflowNode::Evaluate::__anon7ac8d5e30402(const FVector3f& A, const FVector3f& B, const FVector3f& C, const FVector3f& D)
```

Лямбда AST · строки 289–295

```
288 Захват лямбды — []
290 Объявляет — FVector3f Normal1 = FVector3f::CrossProduct(B - A, C - A).GetSafeNormal();
291 Объявляет — FVector3f Normal2 = FVector3f::CrossProduct(B - A, D - A).GetSafeNormal();
293 Объявляет — float CosTheta = FVector3f::DotProduct(Normal1, Normal2);
294 Возвращает FMath::RadiansToDegrees(FMath::Acos(CosTheta))
```

<a id="sym-221676"></a>

## FCreateAirTetrahedralConstraintDataflowNode::Evaluate::__anon7ac8d5e30502

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshSetVertexTrianglePositionTargetBindingNode.cpp, строка 297 · function

```
FCreateAirTetrahedralConstraintDataflowNode::Evaluate::__anon7ac8d5e30502(const FVector3f& A, const FVector3f& B, const FVector3f& C, const FVector3f& D)
```

Лямбда AST · строки 297–299

```
296 Захват лямбды — []
298 Возвращает (D - A).Dot(FVector3f::CrossProduct(B - A, C - A)) < 0
```

<a id="sym-221677"></a>

## FCreateAirTetrahedralConstraintDataflowNode::Evaluate::__anon7ac8d5e30602

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshSetVertexTrianglePositionTargetBindingNode.cpp, строка 307 · function

```
bool FCreateAirTetrahedralConstraintDataflowNode::Evaluate::__anon7ac8d5e30602(const int32 PointIndex, const int32 TriangleIndex)
```

Лямбда AST · строки 307–309

```
306 Захват лямбды — [this, &ComponentIndex, &IndicesArray]
308 Возвращает ComponentIndex[PointIndex] != ComponentIndex[IndicesArray[TriangleIndex][0]]
```

<a id="sym-221678"></a>

## FCreateAirTetrahedralConstraintDataflowNode::Evaluate::__anon7ac8d5e30702

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshSetVertexTrianglePositionTargetBindingNode.cpp, строка 346 · function

```
FCreateAirTetrahedralConstraintDataflowNode::Evaluate::__anon7ac8d5e30702(FVector3d V)
```

Лямбда AST · строки 346–346

```
346 Захват лямбды — []
346 Возвращает FVector3f(V.X, V.Y, V.Z)
```

<a id="sym-221679"></a>

## FCreateAirTetrahedralConstraintDataflowNode::Evaluate::__anon7ac8d5e30802

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshSetVertexTrianglePositionTargetBindingNode.cpp, строка 347 · function

```
FCreateAirTetrahedralConstraintDataflowNode::Evaluate::__anon7ac8d5e30802(FVector3f V)
```

Лямбда AST · строки 347–347

```
347 Захват лямбды — []
347 Возвращает FVector3d(V.X, V.Y, V.Z)
```

<a id="sym-221680"></a>

## FCreateAirVolumeConstraintDataflowNode::Evaluate

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshSetVertexTrianglePositionTargetBindingNode.cpp, строка 377 · function

```
void FCreateAirVolumeConstraintDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 377–510

```
379 Объявляет — using namespace UE::Geometry;
380 Если (Out->IsA(&Collection) || Out->IsA(&DynamicMesh))
382   Объявляет — TUniquePtr<FFleshCollection> InFleshCollection(GetValue(Context, &Collection).NewCopy<FFleshCollection>());
383   Объявляет — Chaos::FFleshCollectionFacade TetCollection(*InFleshCollection);
384   Объявляет — TObjectPtr<UDynamicMesh> OutDynamicMesh = NewObject<UDynamicMesh>();
385   Если (const TManagedArray<FVector3f>* Vertices = InFleshCollection->FindAttribute<FVector3f>("Vertex", FGeometryCollection::VerticesGroup))
387     Если (const TManagedArray<FIntVector>* Indices = InFleshCollection->FindAttribute<FIntVector>("Indices", FGeometryCollection::FacesGroup))
389       Объявляет — TArray<FVector3f> Vertex = Vertices->GetConstArray();
390       Вызывает TetCollection.ComponentSpaceVertices(Vertex)
391       Объявляет — GeometryCollection::Facades::FCollectionMeshFacade MeshFacade(*InFleshCollection);
392       Объявляет — const TArray<int32> ComponentIndex = MeshFacade.GetGeometryGroupIndexArray();
393       Объявляет — const TArray<Chaos::TVector<int32, 3>> IndicesArray = RemoveInvalidIndices(Indices);
394       Объявляет — TArray<int32> BoundaryVertices = ComputeBoundaryVertices(IndicesArray);
396       Если (IsConnected(&VertexSelection))
398         Объявляет — FDataflowVertexSelection InDataflowVertexSelection = GetValue<FDataflowVertexSelection>(Context, &VertexSelection);
399         Если (InDataflowVertexSelection.Num() != Vertices->Num())
401           Вызывает Context.Error(FString::Printf( TEXT("VertexSelection size [%d] is not equal to the collection's vertex count [%d]"), InDataflowVertexSelection.Num(), Vertices->Num()), this, Out)
405           Завершает вызов без значения
407         Вызывает FilterBoundaryVertices(BoundaryVertices, InDataflowVertexSelection)
410       Объявляет — TArray<Chaos::TVec3<Chaos::FReal>> VertexTVec3;
411       Вызывает VertexTVec3.SetNum(Vertex.Num())
412       Цикл — for (int32 VertexIdx = 0; VertexIdx < Vertex.Num(); VertexIdx++)
414         Записывает в VertexTVec3[VertexIdx] значение Chaos::TVec3<Chaos::FReal>(Vertex[VertexIdx])
416       Объявляет — Chaos::FTriangleMesh TriangleMesh;
417       Вызывает TriangleMesh.Init(IndicesArray)
418       Объявляет — Chaos::FTriangleMesh::TSpatialHashType<Chaos::FReal> SpatialHash;
419       Объявляет — TConstArrayView<Chaos::TVec3<Chaos::FReal>> ConstArrayViewVertex(VertexTVec3);
420       Вызывает TriangleMesh.BuildSpatialHash(ConstArrayViewVertex, SpatialHash, Chaos::FReal(SearchRadius))
421       Объявляет — TArray<FIntVector4> NewTetrahedra;
422       Объявляет — auto ComputeDihedralAngle = [](const FVector3f& A, const FVector3f& B, const FVector3f& C, const FVector3f& D) { FVector3f Normal1 = FVector3f::CrossProduct(B - A, C - A).GetSafeNormal(); FVector3f Normal2 = FVector3f::CrossProduct(B - A, D - A).GetSafeNormal(); float CosTheta = FVector3f::DotProduct(Normal1, Normal2); return FMath::RadiansToDegrees(FMath::Acos(CosTheta)); };
430       Объявляет — auto IfTetInverted = [](const FVector3f& A, const FVector3f& B, const FVector3f& C, const FVector3f& D) { return (D - A).Dot(FVector3f::CrossProduct(B - A, C - A)) < 0; };
434       Объявляет — int32 NumSkippedDihedral = 0;
435       Перебор — for (int32 PointIndex : BoundaryVertices)
437         Объявляет — TArray<Chaos::TTriangleCollisionPoint<Chaos::FReal>> Result;
438         Если (TriangleMesh.PointClosestTriangleQuery(SpatialHash, ConstArrayViewVertex, PointIndex, VertexTVec3[PointIndex], Chaos::FReal(SearchRadius) / 2.f, Chaos::FReal(SearchRadius) / 2.f, [this, &ComponentIndex, &IndicesArray](const int32 PointIndex, const int32 TriangleIndex)->bool { return ComponentIndex[PointIndex] != ComponentIndex[IndicesArray[TriangleIndex][0]]; }, Result))
446           Перебор — for (const Chaos::TTriangleCollisionPoint<Chaos::FReal>& CollisionPoint : Result)
448             Объявляет — int32 Tri0 = IndicesArray[CollisionPoint.Indices[1]][0];
449             Объявляет — int32 Tri1 = IndicesArray[CollisionPoint.Indices[1]][1];
450             Объявляет — int32 Tri2 = IndicesArray[CollisionPoint.Indices[1]][2];
451             Объявляет — float DihedralAngle = ComputeDihedralAngle(Vertex[PointIndex], Vertex[Tri0], Vertex[Tri1], Vertex[Tri2]);
452             Если (DihedralAngle < 10 || DihedralAngle > 170)
454               Операция — NumSkippedDihedral++
455               Переходит к следующей итерации — continue;
457             Если (IfTetInverted(Vertex[PointIndex], Vertex[Tri0], Vertex[Tri1], Vertex[Tri2]))
459               Вызывает Swap(Tri0, Tri1)
461             Вызывает NewTetrahedra.Add(FIntVector4(PointIndex, Tri0, Tri1, Tri2))
465             Выходит из ближайшего цикла или switch — break;
470       Объявляет — GeometryCollection::Facades::FVolumeConstraintFacade VolumeConstraint(*InFleshCollection);
471       Перебор — for (const FIntVector4& NewTetrahedron : NewTetrahedra)
473         Вызывает VolumeConstraint.AddVolumeConstraint(NewTetrahedron, Stiffness)
476       Вызывает UE_LOGF(LogChaosFlesh, Display, "CreateAirVolumeConstraint: Added %d volumetric constraints." , NewTetrahedra.Num())
478       Вызывает UE_LOGF(LogChaosFlesh, Display, "CreateAirVolumeConstraint: Skipped %d volumetric constraints due to extreme dihedral angles." , NumSkippedDihedral)
481       Объявляет — auto FloatVert = [](FVector3d V) { return FVector3f(V.X, V.Y, V.Z); };
482       Объявляет — auto DoubleVert = [](FVector3f V) { return FVector3d(V.X, V.Y, V.Z); };
483       Вызывает OutDynamicMesh->Reset()
484       Объявляет — FDynamicMesh3& OutDynamicMesh3 = OutDynamicMesh->GetMeshRef();
485       Вызывает OutDynamicMesh3.EnableAttributes()
488       Объявляет — const TArray<FIntVector3> SurfaceElements = UE::Dataflow::GetSurfaceTriangles(NewTetrahedra, /*bKeepInterior = */ false);
489       Цикл — for (int32 TriangleIndex = 0; TriangleIndex < SurfaceElements.Num(); ++TriangleIndex)
491         Объявляет — int v0 = OutDynamicMesh3.AppendVertex(DoubleVert(Vertex[SurfaceElements[TriangleIndex][0]]));
492         Объявляет — int v1 = OutDynamicMesh3.AppendVertex(DoubleVert(Vertex[SurfaceElements[TriangleIndex][1]]));
493         Объявляет — int v2 = OutDynamicMesh3.AppendVertex(DoubleVert(Vertex[SurfaceElements[TriangleIndex][2]]));
494         Вызывает OutDynamicMesh3.AppendTriangle(FIndex3i(v0, v1, v2))
498       Вызывает OutDynamicMesh3.EnableVertexNormals(FVector3f(1, 0, 0))
499       Объявляет — FMeshNormals MeshNormals(&OutDynamicMesh3);
500       Вызывает MeshNormals.ComputeVertexNormals()
501       Цикл — for (int32 VertexIndex = 0; VertexIndex < OutDynamicMesh3.VertexCount(); ++VertexIndex)
503         Вызывает OutDynamicMesh3.SetVertexNormal(VertexIndex, FloatVert(MeshNormals[VertexIndex]))
507   Вызывает SetValue(Context, MoveTemp(static_cast<FManagedArrayCollection&>(*InFleshCollection.Release())), &Collection)
508   Вызывает SetValue(Context, OutDynamicMesh, &DynamicMesh)
```

<a id="sym-221681"></a>

## FCreateAirVolumeConstraintDataflowNode::Evaluate::__anon7ac8d5e30902

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshSetVertexTrianglePositionTargetBindingNode.cpp, строка 423 · function

```
FCreateAirVolumeConstraintDataflowNode::Evaluate::__anon7ac8d5e30902(const FVector3f& A, const FVector3f& B, const FVector3f& C, const FVector3f& D)
```

Лямбда AST · строки 423–429

```
422 Захват лямбды — []
424 Объявляет — FVector3f Normal1 = FVector3f::CrossProduct(B - A, C - A).GetSafeNormal();
425 Объявляет — FVector3f Normal2 = FVector3f::CrossProduct(B - A, D - A).GetSafeNormal();
427 Объявляет — float CosTheta = FVector3f::DotProduct(Normal1, Normal2);
428 Возвращает FMath::RadiansToDegrees(FMath::Acos(CosTheta))
```

<a id="sym-221682"></a>

## FCreateAirVolumeConstraintDataflowNode::Evaluate::__anon7ac8d5e30a02

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshSetVertexTrianglePositionTargetBindingNode.cpp, строка 431 · function

```
FCreateAirVolumeConstraintDataflowNode::Evaluate::__anon7ac8d5e30a02(const FVector3f& A, const FVector3f& B, const FVector3f& C, const FVector3f& D)
```

Лямбда AST · строки 431–433

```
430 Захват лямбды — []
432 Возвращает (D - A).Dot(FVector3f::CrossProduct(B - A, C - A)) < 0
```

<a id="sym-221683"></a>

## FCreateAirVolumeConstraintDataflowNode::Evaluate::__anon7ac8d5e30b02

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshSetVertexTrianglePositionTargetBindingNode.cpp, строка 441 · function

```
bool FCreateAirVolumeConstraintDataflowNode::Evaluate::__anon7ac8d5e30b02(const int32 PointIndex, const int32 TriangleIndex)
```

Лямбда AST · строки 441–443

```
440 Захват лямбды — [this, &ComponentIndex, &IndicesArray]
442 Возвращает ComponentIndex[PointIndex] != ComponentIndex[IndicesArray[TriangleIndex][0]]
```

<a id="sym-221684"></a>

## FCreateAirVolumeConstraintDataflowNode::Evaluate::__anon7ac8d5e30c02

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshSetVertexTrianglePositionTargetBindingNode.cpp, строка 481 · function

```
FCreateAirVolumeConstraintDataflowNode::Evaluate::__anon7ac8d5e30c02(FVector3d V)
```

Лямбда AST · строки 481–481

```
481 Захват лямбды — []
481 Возвращает FVector3f(V.X, V.Y, V.Z)
```

<a id="sym-221685"></a>

## FCreateAirVolumeConstraintDataflowNode::Evaluate::__anon7ac8d5e30d02

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshSetVertexTrianglePositionTargetBindingNode.cpp, строка 482 · function

```
FCreateAirVolumeConstraintDataflowNode::Evaluate::__anon7ac8d5e30d02(FVector3f V)
```

Лямбда AST · строки 482–482

```
482 Захват лямбды — []
482 Возвращает FVector3d(V.X, V.Y, V.Z)
```

<a id="sym-221686"></a>

## FSetVertexVertexPositionTargetBindingDataflowNode::Evaluate

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshSetVertexVertexPositionTargetBindingNode.cpp, строка 14 · function

```
void FSetVertexVertexPositionTargetBindingDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 14–128

```
16 Если (Out->IsA<DataType>(&Collection))
18   Объявляет — DataType InCollection = GetValue<DataType>(Context, &Collection);
20   Если (TManagedArray<FVector3f>* Vertices = InCollection.FindAttribute<FVector3f>("Vertex", FGeometryCollection::VerticesGroup))
22     Если (FindInput(&TargetIndicesIn) && FindInput(&TargetIndicesIn)->GetConnection())
24       Объявляет — Chaos::FReal SphereRadius = (Chaos::FReal)0.;
26       Объявляет — Chaos::TVec3<float> CoordMaxs(-FLT_MAX);
27       Объявляет — Chaos::TVec3<float> CoordMins(FLT_MAX);
28       Цикл — for (int32 i = 0; i < Vertices->Num(); i++)
30         Цикл — for (int32 j = 0; j < 3; j++)
32           Если ((*Vertices)[i][j] > CoordMaxs[j])
34             Записывает в CoordMaxs[j] значение (*Vertices)[i][j]
36           Если ((*Vertices)[i][j] < CoordMins[j])
38             Записывает в CoordMins[j] значение (*Vertices)[i][j]
43       Объявляет — Chaos::TVec3<float> CoordDiff = (CoordMaxs - CoordMins) * RadiusRatio;
45       Записывает в SphereRadius значение Chaos::FReal(FGenericPlatformMath::Min(CoordDiff[0], FGenericPlatformMath::Min(CoordDiff[1], CoordDiff[2])))
47       Объявляет — TArray<Chaos::FSphere*> VertexSpherePtrs;
48       Объявляет — TArray<Chaos::FSphere> VertexSpheres;
50       Вызывает VertexSpheres.Init(Chaos::FSphere(Chaos::TVec3<Chaos::FReal>(0), SphereRadius), Vertices->Num())
51       Вызывает VertexSpherePtrs.SetNum(Vertices->Num())
53       Цикл — for (int32 i = 0; i < Vertices->Num(); i++)
55         Объявляет — Chaos::TVec3<Chaos::FReal> SphereCenter((*Vertices)[i]);
56         Объявляет — Chaos::FSphere VertexSphere(SphereCenter, SphereRadius);
57         Записывает в VertexSpheres[i] значение Chaos::FSphere(SphereCenter, SphereRadius)
58         Записывает в VertexSpherePtrs[i] значение &VertexSpheres[i]
60       Объявляет — Chaos::TBoundingVolumeHierarchy< TArray<Chaos::FSphere*>, TArray<int32>, Chaos::FReal, 3> VertexBVH(VertexSpherePtrs);
67       Объявляет — TArray<int32> TargetIndicesLocal = GetValue<TArray<int32>>(Context, &TargetIndicesIn);
68       Объявляет — TSet<int32> TargetIndicesSet = TSet<int32>(TargetIndicesLocal);
69       Объявляет — TArray<int32> SourceIndices;
70       Вызывает SourceIndices.Init(-1, TargetIndicesLocal.Num())
72       Цикл — for (int32 i = 0; i < TargetIndicesLocal.Num(); i++)
74         Если (TargetIndicesLocal[i] > -1 && TargetIndicesLocal[i] < Vertices->Num())
76           Объявляет — FVector3f ParticlePos = (*Vertices)[TargetIndicesLocal[i]];
77           Объявляет — TArray<int32> VertexIntersections = VertexBVH.FindAllIntersections(ParticlePos);
78           Объявляет — float MinDistance = 10.f * (float)SphereRadius;
79           Объявляет — int32 MinIndex = -1;
80           Цикл — for (int32 k = 0; k < VertexIntersections.Num(); k++)
82             Если ((ParticlePos - (*Vertices)[VertexIntersections[k]]).Size() < MinDistance && VertexIntersections[k] != TargetIndicesLocal[i] && !TargetIndicesSet.Contains(VertexIntersections[k]))
85               Записывает в MinIndex значение VertexIntersections[k]
86               Записывает в MinDistance значение (ParticlePos - (*Vertices)[VertexIntersections[k]]).Size()
89           Вызывает ensure(MinIndex != -1)
90           Записывает в SourceIndices[i] значение MinIndex
93       Объявляет — GeometryCollection::Facades::FPositionTargetFacade PositionTargets(InCollection);
94       Вызывает PositionTargets.DefineSchema()
95       Цикл — for (int32 i = 0; i < TargetIndicesLocal.Num(); i++)
97         Если (SourceIndices[i] != -1)
99           Объявляет — GeometryCollection::Facades::FPositionTargetsData DataPackage;
100           Вызывает DataPackage.TargetIndex.Init(TargetIndicesLocal[i], 1)
101           Вызывает DataPackage.TargetWeights.Init(1.f, 1)
102           Вызывает DataPackage.SourceWeights.Init(1.f, 1)
103           Вызывает DataPackage.SourceIndex.Init(SourceIndices[i], 1)
104           Если (TManagedArray<float>* Mass = InCollection.FindAttribute<float>("Mass", FGeometryCollection::VerticesGroup))
106             Если ((*Mass)[SourceIndices[i]] > 0.f)
108               Записывает в DataPackage.Stiffness значение PositionTargetStiffness * (*Mass)[SourceIndices[i]]
110             Иначе
112               Записывает в DataPackage.Stiffness значение PositionTargetStiffness
115           Иначе
117             Записывает в DataPackage.Stiffness значение PositionTargetStiffness
120           Вызывает PositionTargets.AddPositionTarget(DataPackage)
126   Вызывает SetValue(Context, MoveTemp(InCollection), &Collection)
```

<a id="sym-221687"></a>

## FKinematicSkeletalMeshInitializationDataflowNode::Evaluate

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshSkeletalMeshConstraintNode.cpp, строка 14 · function

```
void FKinematicSkeletalMeshInitializationDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 14–99

```
16 Если (Out->IsA<DataType>(&Collection) || Out->IsA<TArray<int32>>(&IndicesOut))
18   Объявляет — DataType InCollection = GetValue<DataType>(Context, &Collection);
19   Объявляет — TArray<int32> Indices;
20   Если (TObjectPtr<USkeletalMesh> SkeletalMesh = GetValue<TObjectPtr<USkeletalMesh>>(Context, &SkeletalMeshIn))
22     Объявляет — FSkeletalMeshRenderData* RenderData = SkeletalMesh->GetResourceForRendering();
23     Если (RenderData->LODRenderData.Num())
26       Объявляет — FSkeletalMeshLODRenderData* LODRenderData = &RenderData->LODRenderData[0];
27       Объявляет — const FPositionVertexBuffer& PositionVertexBuffer = LODRenderData->StaticVertexBuffers.PositionVertexBuffer;
29       Объявляет — TManagedArray<FVector3f>& Vertices = InCollection.AddAttribute<FVector3f>("Vertex", FGeometryCollection::VerticesGroup);
30       Объявляет — int32 index = InCollection.AddElements(PositionVertexBuffer.GetNumVertices(), FGeometryCollection::VerticesGroup);
31       Цикл — for (uint32 j = 0; j < PositionVertexBuffer.GetNumVertices(); j++)
33         Объявляет — const FVector3f& Pos = PositionVertexBuffer.VertexPosition(j);
34         Записывает в Vertices[index+j] значение Pos
35         Вызывает Indices.Add(index+j)
38       Объявляет — const FSkinWeightVertexBuffer* SkinWeightVertexBuffer = LODRenderData->GetSkinWeightVertexBuffer();
39       Объявляет — const int32 MaxBoneInfluences = SkinWeightVertexBuffer->GetMaxBoneInfluences();
40       Объявляет — TArray<FTransform> ComponentPose;
41       Вызывает UE::Dataflow::Animation::GlobalTransforms(SkeletalMesh->GetRefSkeleton(), ComponentPose)
42       Объявляет — TArray<TArray<int32>> BoundVerts;
43       Объявляет — TArray<TArray<float>> BoundWeights;
44       Вызывает BoundVerts.SetNum(ComponentPose.Num())
45       Вызывает BoundWeights.SetNum(ComponentPose.Num())
46       Цикл — for (uint32 j = 0; j < PositionVertexBuffer.GetNumVertices(); j++)
49         Объявляет — int32 SectionIndex;
50         Объявляет — int32 VertIndex;
51         Вызывает LODRenderData->GetSectionFromVertexIndex(j, SectionIndex, VertIndex)
53         Вызывает check(SectionIndex < LODRenderData->RenderSections.Num())
54         Объявляет — const FSkelMeshRenderSection& Section = LODRenderData->RenderSections[SectionIndex];
55         Объявляет — int32 BufferVertIndex = Section.GetVertexBufferIndex() + VertIndex;
56         Цикл — for (int32 InfluenceIndex = 0; InfluenceIndex < MaxBoneInfluences; InfluenceIndex++)
58           Объявляет — const int32 BoneIndex = Section.BoneMap[SkinWeightVertexBuffer->GetBoneIndex(BufferVertIndex, InfluenceIndex)];
59           Объявляет — const float Weight = (float)SkinWeightVertexBuffer->GetBoneWeight(BufferVertIndex, InfluenceIndex) * UE::AnimationCore::InvMaxRawBoneWeightFloat;
60           Если (Weight > float(0) && 0 <= BoneIndex && BoneIndex < ComponentPose.Num())
62             Объявляет — FString BoneName = SkeletalMesh->GetRefSkeleton().GetBoneName(BoneIndex).ToString();
63             Вызывает BoundVerts[BoneIndex].Add(index+j)
64             Вызывает BoundWeights[BoneIndex].Add(Weight)
68       Цикл — for (int32 BoneIndex = 0; BoneIndex < ComponentPose.Num(); ++BoneIndex)
70         Если (BoundVerts[BoneIndex].Num())
72           Объявляет — FString BoneName = SkeletalMesh->GetRefSkeleton().GetBoneName(BoneIndex).ToString();
74           Операция — typedef GeometryCollection::Facades::FKinematicBindingFacade FKinematics;
75           Объявляет — FKinematics Kinematics(InCollection);
75           Вызывает Kinematics.DefineSchema()
76           Если (Kinematics.IsValid())
78             Объявляет — FKinematics::FBindingKey Binding = Kinematics.SetBoneBindings(BoneIndex, BoundVerts[BoneIndex], BoundWeights[BoneIndex]);
79             Объявляет — TManagedArray<TArray<FVector3f>>& LocalPos = InCollection.AddAttribute<TArray<FVector3f>>("LocalPosition", Binding.GroupName);
80             Вызывает Kinematics.AddKinematicBinding(Binding)
82             Объявляет — auto FloatVert = [](FVector3d V) { return FVector3f(V.X, V.Y, V.Z); };
83             Объявляет — auto DoubleVert = [](FVector3f V) { return FVector3d(V.X, V.Y, V.Z); };
84             Вызывает LocalPos[Binding.Index].SetNum(BoundVerts[BoneIndex].Num())
85             Цикл — for (int32 i = 0; i < BoundVerts[BoneIndex].Num(); i++)
87               Объявляет — FVector3f Temp = Vertices[BoundVerts[BoneIndex][i]];
88               Записывает в LocalPos[Binding.Index][i] значение FloatVert(ComponentPose[BoneIndex].InverseTransformPosition(DoubleVert(Temp)))
93       Вызывает GeometryCollection::Facades::FVertexBoneWeightsFacade(InCollection).AddBoneWeightsFromKinematicBindings()
96   Вызывает SetValue(Context, MoveTemp(InCollection), &Collection)
97   Вызывает SetValue(Context, MoveTemp(Indices), &IndicesOut)
```

<a id="sym-221688"></a>

## FKinematicSkeletalMeshInitializationDataflowNode::Evaluate::__anonc46cecd30102

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshSkeletalMeshConstraintNode.cpp, строка 82 · function

```
FKinematicSkeletalMeshInitializationDataflowNode::Evaluate::__anonc46cecd30102(FVector3d V)
```

Лямбда AST · строки 82–82

```
82 Захват лямбды — []
82 Возвращает FVector3f(V.X, V.Y, V.Z)
```

<a id="sym-221689"></a>

## FKinematicSkeletalMeshInitializationDataflowNode::Evaluate::__anonc46cecd30202

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshSkeletalMeshConstraintNode.cpp, строка 83 · function

```
FKinematicSkeletalMeshInitializationDataflowNode::Evaluate::__anonc46cecd30202(FVector3f V)
```

Лямбда AST · строки 83–83

```
83 Захват лямбды — []
83 Возвращает FVector3d(V.X, V.Y, V.Z)
```

<a id="sym-221690"></a>

## FSkinSimulationPropertiesDataflowNodes::Evaluate

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshSkinSimulationPropertiesNode.cpp, строка 33 · function

```
void FSkinSimulationPropertiesDataflowNodes::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 33–52

```
35 Объявляет — TUniquePtr<FFleshCollection> InCollection(GetValue<DataType>(Context, &Collection).NewCopy<FFleshCollection>());
36 Если (Out->IsA<DataType>(&Collection))
38   Объявляет — const FName TriangleMeshGroup = "TriangleMesh";
39   Если (const TManagedArray<int32>* TriangleMeshIndices = InCollection->FindAttribute<int32>("ObjectIndices", "TriangleMesh"))
41     Если (bSkinConstraints)
43       Объявляет — TManagedArray<bool>& IsSkinConstraint = InCollection->AddAttribute<bool>("SkinConstraints", TriangleMeshGroup);
44       Цикл — for (int32 i = 0; i < IsSkinConstraint.Num(); i++)
46         Записывает в IsSkinConstraint[i] значение true
50   Вызывает SetValue<const DataType&>(Context, *InCollection, &Collection)
```

<a id="sym-221691"></a>

## FTriangleMeshSimulationPropertiesDataflowNodes::Evaluate

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshTriangleMeshSimulationPropertiesNode.cpp, строка 34 · function

```
void FTriangleMeshSimulationPropertiesDataflowNodes::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 34–140

```
36 Объявляет — TUniquePtr<FFleshCollection> InCollection(GetValue<DataType>(Context, &Collection).NewCopy<FFleshCollection>());
37 Если (Out->IsA<DataType>(&Collection))
40   Объявляет — TManagedArray<FString>* GroupNames = InCollection->FindAttribute<FString>("BoneName", FGeometryCollection::TransformGroup);
41   Объявляет — TManagedArray<int32>* TransformIndex = InCollection->FindAttribute<int32>("TransformIndex", FGeometryCollection::GeometryGroup);
42   Объявляет — TManagedArray<float>& ParticleStiffness = InCollection->AddAttribute<float>("Stiffness", FGeometryCollection::VerticesGroup);
43   Объявляет — TManagedArray<float>& ParticleDamping = InCollection->AddAttribute<float>("Damping", FGeometryCollection::VerticesGroup);
44   Если (GroupNames && TransformIndex)
46     Объявляет — TSet<FString> TriangleMeshNameSet = TSet(MeshNames);
47     Объявляет — TArray<int32> TriangleMeshIndices;
49     Цикл — for (int32 i = 0; i < TransformIndex->Num(); i++)
51       Если (TriangleMeshNameSet.Contains((*GroupNames)[(*TransformIndex)[i]]))
53         Вызывает TriangleMeshIndices.Add(i)
57     Если (TriangleMeshIndices.Num())
59       Объявляет — const FName TriangleMeshGroup = "TriangleMesh";
60       Объявляет — int32 TriMeshIndex = InCollection->AddElements(TriangleMeshIndices.Num(), TriangleMeshGroup);
61       Если (TriMeshIndex == 0)
63         Объявляет — TManagedArray<int32>& TriangleMeshIndex = InCollection->AddAttribute<int32>("ObjectIndices", TriangleMeshGroup);
65       Если (InCollection->HasAttributes({MType<int32>("ObjectIndices", TriangleMeshGroup) }))
67         Объявляет — TManagedArray<int32>* TriangleMeshIndexPtr = InCollection->FindAttribute<int32>("ObjectIndices", TriangleMeshGroup);
68         Цикл — for (int32 i = 0; i < TriangleMeshIndices.Num(); i++)
70           Записывает в (*TriangleMeshIndexPtr)[i + TriMeshIndex] значение TriangleMeshIndices[i]
76   Если (const TManagedArray<int32>* TriangleMeshIndices = InCollection->FindAttribute<int32>("ObjectIndices", "TriangleMesh"))
78     Если (const TManagedArray<FIntVector>* Indices = InCollection->FindAttribute<FIntVector>("Indices", FGeometryCollection::FacesGroup))
80       Если (const TManagedArray<int32>* FaceStarts = InCollection->FindAttribute<int32>("FaceStart", FGeometryCollection::GeometryGroup))
82         Если (const TManagedArray<int32>* FaceCounts = InCollection->FindAttribute<int32>("FaceCount", FGeometryCollection::GeometryGroup))
84           Если (const TManagedArray<FVector3f>* Vertex = InCollection->FindAttribute<FVector3f>("Vertex", "Vertices"))
86             Если (TManagedArray<float>* Mass = InCollection->FindAttribute<float>("Mass", "Vertices"))
88               Цикл — for (int32 i = 0; i < TriangleMeshIndices->Num(); i++)
90                 Объявляет — const int32 ObjectIndex = (*TriangleMeshIndices)[i];
92                 Объявляет — const int32 FaceStartIndex = (*FaceStarts)[ObjectIndex];
93                 Объявляет — const int32 FaceNum = (*FaceCounts)[ObjectIndex];
94                 Цикл — for (int32 e = FaceStartIndex; e < FaceStartIndex + FaceNum; e++)
96                   Объявляет — const FVector3f X0 = (*Vertex)[(*Indices)[e][0]];
97                   Объявляет — const FVector3f X1 = (*Vertex)[(*Indices)[e][1]];
98                   Объявляет — const FVector3f X2 = (*Vertex)[(*Indices)[e][2]];
99                   Объявляет — float SingleElementMass = FVector3f::CrossProduct(X1 - X0, X2 - X0).Size() * TriangleMeshDensity/ 2.f;
100                   Если (SingleElementMass < 0.f)
102                     Записывает в SingleElementMass значение -SingleElementMass
104                   Цикл — for (int32 k = 0; k < 3; k++)
106                     Объявляет — const int32 MassIndex = (*Indices)[e][k];
107                     Обновляет (*Mass)[MassIndex] операцией += с SingleElementMass/3.f
118     Если (const TManagedArray<int32>* VertexStarts = InCollection->FindAttribute<int32>("VertexStart", FGeometryCollection::GeometryGroup))
120       Если (const TManagedArray<int32>* VertexCounts = InCollection->FindAttribute<int32>("VertexCount", FGeometryCollection::GeometryGroup))
122         Цикл — for (int32 i = 0; i < TriangleMeshIndices->Num(); i++)
124           Объявляет — const int32 ObjectIndex = (*TriangleMeshIndices)[i];
126           Объявляет — const int32 VertexStartIndex = (*VertexStarts)[ObjectIndex];
127           Объявляет — const int32 VertexNum = (*VertexCounts)[ObjectIndex];
128           Цикл — for (int32 ParticleIndex = VertexStartIndex; ParticleIndex < VertexStartIndex + VertexNum; ParticleIndex++)
130             Записывает в ParticleStiffness[ParticleIndex] значение VertexTriangleMeshStiffness
131             Записывает в ParticleDamping[ParticleIndex] значение VertexTriangleMeshDamping
138   Вызывает SetValue<const DataType&>(Context, *InCollection, &Collection)
```

<a id="sym-221692"></a>

## FSetVerticesKinematicDataflowNode::Evaluate

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshVertexConstraintNode.cpp, строка 9 · function

```
void FSetVerticesKinematicDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 9–39

```
11 Если (Out->IsA<DataType>(&Collection))
13   Объявляет — DataType InCollection = GetValue<DataType>(Context, &Collection);
14   Объявляет — TArray<int32> BoundVerts;
15   Объявляет — TArray<float> BoundWeights;
16   Если (FindInput(&VertexIndicesIn) && FindInput(&VertexIndicesIn)->GetConnection())
18     Если (TManagedArray<FVector3f>* Vertices = InCollection.FindAttribute<FVector3f>("Vertex", FGeometryCollection::VerticesGroup))
21       Перебор — for (int32 SelectionIndex : GetValue<TArray<int32>>(Context, &VertexIndicesIn))
23         Если (0 <= SelectionIndex && SelectionIndex < Vertices->Num())
25           Вызывает BoundVerts.Add(SelectionIndex)
28       Вызывает BoundWeights.Init(1.0, BoundVerts.Num())
32   Если (BoundVerts.Num() > 0)
34     Объявляет — GeometryCollection::Facades::FKinematicBindingFacade Kinematics(InCollection);
35     Вызывает Kinematics.AddKinematicBinding(Kinematics.SetBoneBindings(INDEX_NONE, BoundVerts, BoundWeights))
37   Вызывает SetValue(Context, MoveTemp(InCollection), &Collection)
```

<a id="sym-221693"></a>

## FVisualizeFiberFieldNode::Evaluate

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshVisualizeFiberFieldNode.cpp, строка 11 · function

```
void FVisualizeFiberFieldNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 11–53

```
13 Если (Out->IsA<FFieldCollection>(&VectorField))
15   Объявляет — FManagedArrayCollection InCollection = GetValue<FManagedArrayCollection>(Context, &Collection);
16   Объявляет — FFieldCollection OutVectorField = VectorField;
18   Если (TManagedArray<FVector3f>* Vertex = InCollection.FindAttribute<FVector3f>("Vertex", "Vertices"))
20     Если (TManagedArray<FLinearColor>* Color = InCollection.FindAttribute<FLinearColor>("Color", "Vertices"))
22       Если (TManagedArray<FIntVector4>* Elements = InCollection.FindAttribute<FIntVector4>(FTetrahedralCollection::TetrahedronAttribute, FTetrahedralCollection::TetrahedralGroup))
24         Если (TManagedArray<FVector3f>* FiberDirections = InCollection.FindAttribute<FVector3f>("FiberDirection", FTetrahedralCollection::TetrahedralGroup))
26           Вызывает ensureMsgf(Elements->Num() == FiberDirections->Num(), TEXT("Fiber direction has different size than elements"))
27           Цикл — for (int32 ElemIndex = 0; ElemIndex < Elements->Num(); ElemIndex++)
29             Если ((*FiberDirections)[ElemIndex].Length() > UE_KINDA_SMALL_NUMBER)
31               Объявляет — FVector3f VectorStart = { 0,0,0 };
32               Объявляет — FLinearColor VectorColor(EForceInit::ForceInitToZero);
34               Цикл — for (int32 LocalIndex = 0; LocalIndex < 4; LocalIndex++)
36                 Обновляет VectorStart операцией += с (*Vertex)[(*Elements)[ElemIndex][LocalIndex]]
37                 Обновляет VectorColor операцией += с (*Color)[(*Elements)[ElemIndex][LocalIndex]]
39               Обновляет VectorStart операцией /= с float(4)
40               Обновляет VectorColor операцией /= с float(4)
41               Объявляет — FVector3f VectorEnd = VectorStart + (*FiberDirections)[ElemIndex] * VectorScale;
42               Объявляет — int32 VectorIndex = OutVectorField.AddVectorToField(VectorStart, VectorEnd);
43               Вызывает OutVectorField.SetColorOnVector(VectorIndex, VectorColor)
51   Вызывает Out->SetValue(MoveTemp(OutVectorField), Context)
```

<a id="sym-221694"></a>

## FVisualizePositionTargetsNode::Evaluate

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshVisualizeFiberFieldNode.cpp, строка 55 · function

```
void FVisualizePositionTargetsNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 55–86

```
57 Если (Out->IsA<FFieldCollection>(&VectorField))
59   Объявляет — FManagedArrayCollection InCollection = GetValue<FManagedArrayCollection>(Context, &Collection);
60   Объявляет — FFieldCollection OutVectorField = VectorField;
62   Если (TManagedArray<FVector3f>* Vertex = InCollection.FindAttribute<FVector3f>("Vertex", "Vertices"))
64     Объявляет — GeometryCollection::Facades::FPositionTargetFacade PositionTargets(InCollection);
67     Цикл — for (int i = 0; i < PositionTargets.NumPositionTargets(); i++)
69       Объявляет — GeometryCollection::Facades::FPositionTargetsData DataPackage = PositionTargets.GetPositionTarget(i);
70       Объявляет — FVector3f VectorStart = { 0,0,0 };
71       Цикл — for (int32 LocalIndex = 0; LocalIndex < DataPackage.SourceIndex.Num(); LocalIndex++)
73         Обновляет VectorStart операцией += с DataPackage.SourceWeights[LocalIndex] * (*Vertex)[DataPackage.SourceIndex[LocalIndex]]
75       Объявляет — FVector3f VectorEnd = { 0,0,0 };
76       Цикл — for (int32 LocalIndex = 0; LocalIndex < DataPackage.TargetIndex.Num(); LocalIndex++)
78         Обновляет VectorEnd операцией += с DataPackage.TargetWeights[LocalIndex] * (*Vertex)[DataPackage.TargetIndex[LocalIndex]]
80       Вызывает OutVectorField.AddVectorToField(VectorStart, VectorEnd)
84   Вызывает Out->SetValue(MoveTemp(OutVectorField), Context)
```

<a id="sym-221695"></a>

## FVisualizeKinematicFacesNode::Evaluate

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/ChaosFleshVisualizeFiberFieldNode.cpp, строка 88 · function

```
void FVisualizeKinematicFacesNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 88–119

```
90 Если (Out->IsA<FManagedArrayCollection>(&Collection))
92   Объявляет — FManagedArrayCollection InCollection = GetValue<FManagedArrayCollection>(Context, &Collection);
93   Объявляет — TManagedArray<FIntVector>* Indices = InCollection.FindAttribute<FIntVector>("Indices", FGeometryCollection::FacesGroup);
94   Объявляет — TManagedArray<bool>* FaceVisibility = InCollection.FindAttribute<bool>("Visible", FGeometryCollection::FacesGroup);
95   Объявляет — TManagedArray<FVector3f>* Vertices = InCollection.FindAttribute<FVector3f>("Vertex", FGeometryCollection::VerticesGroup);
96   Объявляет — GeometryCollection::Facades::FVertexBoneWeightsFacade VertexBoneWeightsFacade(InCollection);
97   Если (Indices && FaceVisibility && Vertices && VertexBoneWeightsFacade.IsValid())
99     Вызывает FaceVisibility->Fill(false)
100     Цикл — for (int32 FaceIdx = 0; FaceIdx < Indices->Num(); ++FaceIdx)
102       Объявляет — bool IsElementKinematic = true;
103       Цикл — for (int32 j = 0; j < 3; j++)
105         Если (!VertexBoneWeightsFacade.IsKinematicVertex((*Indices)[FaceIdx][j]))
107           Записывает в IsElementKinematic значение false
108           Выходит из ближайшего цикла или switch — break;
111       Если (IsElementKinematic)
113         Записывает в (*FaceVisibility)[FaceIdx] значение true
117   Вызывает SetValue(Context, MoveTemp(InCollection), &Collection)
```

<a id="sym-221696"></a>

## FAppendToCollectionTransformAttributeDataflowNode::Evaluate

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Private/Dataflow/GeometryCollectionAppendCollectionTransformNode.cpp, строка 8 · function

```
void FAppendToCollectionTransformAttributeDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 8–29

```
10 Если (Out->IsA<DataType>(&Collection))
12   Объявляет — const FTransform& Transform = GetValue<FTransform>(Context, &TransformIn);
13   Объявляет — FManagedArrayCollection CollectionValue = GetValue<FManagedArrayCollection>(Context, &Collection);
14   Объявляет — const TManagedArray<FTransform>* ConstTransformsPtr = CollectionValue.FindAttributeTyped<FTransform>(FName(AttributeName), FName(GroupName));
15   Если (!ConstTransformsPtr)
17     Вызывает CollectionValue.AddAttribute<FTransform>(FName(AttributeName), FName(GroupName))
18     Записывает в ConstTransformsPtr значение CollectionValue.FindAttributeTyped<FTransform>(FName(AttributeName), FName(GroupName))
21   Если (ConstTransformsPtr)
23     Объявляет — int32 Index = CollectionValue.AddElements(1, FName(GroupName));
24     Объявляет — TManagedArray<FTransform>& Transforms = CollectionValue.ModifyAttribute<FTransform>(FName(AttributeName), FName(GroupName));
25     Записывает в Transforms[Index] значение Transform
27   Вызывает SetValue(Context, MoveTemp(CollectionValue), &Collection)
```

<a id="sym-221697"></a>

## FAddKinematicParticlesDataflowNode::FAddKinematicParticlesDataflowNode

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/ChaosFleshAddKinematicParticlesNode.h, строка 46 · function

```
FAddKinematicParticlesDataflowNode::FAddKinematicParticlesDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 46–55

```
47 Инициализирует — : FDataflowNode(InParam, InGuid)
49 Вызывает RegisterInputConnection(&Collection)
50 Вызывает RegisterOutputConnection(&Collection, &Collection)
51 Вызывает RegisterInputConnection(&SkeletalMeshIn)
52 Вызывает RegisterInputConnection(&VertexIndicesIn)
53 Вызывает RegisterInputConnection(&BoneIndexIn)
54 Вызывает RegisterOutputConnection(&TargetIndicesOut)
```

<a id="sym-221698"></a>

## FAddKinematicParticlesDataflowNode::Evaluate

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/ChaosFleshAddKinematicParticlesNode.h, строка 57 · prototype

```
void FAddKinematicParticlesDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0222.md#sym-221568)

<a id="sym-221699"></a>

## FAppendTetrahedralCollectionDataflowNode_v2::Evaluate

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/ChaosFleshAppendTetrahedralCollectionNode.h, строка 50 · prototype

```
void FAppendTetrahedralCollectionDataflowNode_v2::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0222.md#sym-221570)

<a id="sym-221700"></a>

## FAppendTetrahedralCollectionDataflowNode::FAppendTetrahedralCollectionDataflowNode

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/ChaosFleshAppendTetrahedralCollectionNode.h, строка 85 · function

```
FAppendTetrahedralCollectionDataflowNode::FAppendTetrahedralCollectionDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 85–95

```
86 Инициализирует — : FDataflowNode(InParam, InGuid)
88 Вызывает RegisterInputConnection(&Collection1)
89 Вызывает RegisterInputConnection(&Collection2)
90 Вызывает RegisterOutputConnection(&Collection1, &Collection1)
91 Вызывает RegisterOutputConnection(&GeometryGroupGuidsOut1)
92 Вызывает RegisterOutputConnection(&GeometryGroupGuidsOut2)
93 Вызывает RegisterOutputConnection(&GeometrySelection1)
94 Вызывает RegisterOutputConnection(&GeometrySelection2)
```

<a id="sym-221701"></a>

## FAppendTetrahedralCollectionDataflowNode::Evaluate

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/ChaosFleshAppendTetrahedralCollectionNode.h, строка 97 · prototype

```
void FAppendTetrahedralCollectionDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0222.md#sym-221571)

<a id="sym-221702"></a>

## FDeleteFleshVerticesDataflowNode::FDeleteFleshVerticesDataflowNode

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/ChaosFleshAppendTetrahedralCollectionNode.h, строка 116 · function

```
FDeleteFleshVerticesDataflowNode::FDeleteFleshVerticesDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 116–122

```
117 Инициализирует — : FDataflowNode(InParam, InGuid)
119 Вызывает RegisterInputConnection(&Collection)
120 Вызывает RegisterInputConnection(&VertexSelection)
121 Вызывает RegisterOutputConnection(&Collection, &Collection)
```

<a id="sym-221703"></a>

## FDeleteFleshVerticesDataflowNode::Evaluate

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/ChaosFleshAppendTetrahedralCollectionNode.h, строка 124 · prototype

```
void FDeleteFleshVerticesDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0222.md#sym-221572)

<a id="sym-221704"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/ChaosFleshAuthorSceneCollisionCandidatesNode.h, строка 10 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAuthorSceneCollisionCandidates,Verbose,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-221705"></a>

## FAuthorSceneCollisionCandidates::FAuthorSceneCollisionCandidates

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/ChaosFleshAuthorSceneCollisionCandidatesNode.h, строка 42 · function

```
FAuthorSceneCollisionCandidates::FAuthorSceneCollisionCandidates(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 42–49

```
43 Инициализирует — : FDataflowNode(InParam, InGuid)
45 Вызывает RegisterInputConnection(&Collection)
46 Вызывает RegisterOutputConnection(&Collection, &Collection)
47 Вызывает RegisterInputConnection(&VertexIndices)
48 Вызывает RegisterInputConnection(&OriginBoneIndex)
```

<a id="sym-221706"></a>

## FAuthorSceneCollisionCandidates::Evaluate

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/ChaosFleshAuthorSceneCollisionCandidatesNode.h, строка 51 · prototype

```
void FAuthorSceneCollisionCandidates::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0222.md#sym-221574)

<a id="sym-221707"></a>

## FCalculateTetMetrics::FCalculateTetMetrics

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/ChaosFleshCalculateTetrehedralMetricsNode.h, строка 26 · function

```
FCalculateTetMetrics::FCalculateTetMetrics(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 26–31

```
27 Инициализирует — : FDataflowNode(InParam, InGuid)
29 Вызывает RegisterInputConnection(&Collection)
30 Вызывает RegisterOutputConnection(&Collection, &Collection)
```

<a id="sym-221708"></a>

## FCalculateTetMetrics::Evaluate

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/ChaosFleshCalculateTetrehedralMetricsNode.h, строка 33 · prototype

```
void FCalculateTetMetrics::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0222.md#sym-221575)

<a id="sym-221709"></a>

## FKinematicBodySetupInitializationDataflowNode::FKinematicBodySetupInitializationDataflowNode

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/ChaosFleshCollisionBodyConstraintNode.h, строка 32 · function

```
FKinematicBodySetupInitializationDataflowNode::FKinematicBodySetupInitializationDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 32–38

```
33 Инициализирует — : FDataflowNode(InParam, InGuid)
35 Вызывает RegisterInputConnection(&Collection)
36 Вызывает RegisterOutputConnection(&Collection, &Collection)
37 Вызывает RegisterInputConnection(&SkeletalMeshIn)
```

<a id="sym-221710"></a>

## FKinematicBodySetupInitializationDataflowNode::Evaluate

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/ChaosFleshCollisionBodyConstraintNode.h, строка 40 · prototype

```
void FKinematicBodySetupInitializationDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0222.md#sym-221576)

<a id="sym-221711"></a>

## FComputeFiberFieldNode::FComputeFiberFieldNode

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/ChaosFleshComputeFiberFieldNode.h, строка 56 · function

```
FComputeFiberFieldNode::FComputeFiberFieldNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 56–63

```
57 Инициализирует — : FDataflowNode(InParam, InGuid)
59 Вызывает RegisterInputConnection(&Collection)
60 Вызывает RegisterInputConnection(&OriginIndices)
61 Вызывает RegisterInputConnection(&InsertionIndices)
62 Вызывает RegisterOutputConnection(&Collection, &Collection)
```

<a id="sym-221712"></a>

## FComputeFiberFieldNode::Evaluate

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/ChaosFleshComputeFiberFieldNode.h, строка 65 · prototype

```
void FComputeFiberFieldNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0222.md#sym-221579)

<a id="sym-221713"></a>

## FComputeFiberFieldNode::GetNonZeroIndices

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/ChaosFleshComputeFiberFieldNode.h, строка 67 · prototype

```
TArray<int32> FComputeFiberFieldNode::GetNonZeroIndices(const TArray<uint8> & Map) const
```

[Разбор связанной реализации](symbols-0222.md#sym-221580)

<a id="sym-221714"></a>

## FComputeFiberFieldNode::ComputeFiberField

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/ChaosFleshComputeFiberFieldNode.h, строка 69 · prototype

```
void FComputeFiberFieldNode::ComputeFiberField(const TManagedArray<FIntVector4> & Elements,const TManagedArray<FVector3f> & Vertex,const TManagedArray<TArray<int32>> & IncidentElements,const TManagedArray<TArray<int32>> & IncidentElementsLocalIndex,const TArray<int32> & Origin,const TArray<int32> & Insertion,TArray<FVector3f> & Directions,TArray<float> & ScalarField) const
```

Реализация для этой записи пока не установлена.

<a id="sym-221715"></a>

## FComputeFiberStreamlineNode::FComputeFiberStreamlineNode

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/ChaosFleshComputeFiberFieldNode.h, строка 122 · function

```
FComputeFiberStreamlineNode::FComputeFiberStreamlineNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 122–130

```
123 Инициализирует — : FDataflowNode(InParam, InGuid)
125 Вызывает RegisterInputConnection(&Collection)
126 Вызывает RegisterInputConnection(&OriginIndices)
127 Вызывает RegisterInputConnection(&InsertionIndices)
128 Вызывает RegisterOutputConnection(&Collection, &Collection)
129 Вызывает RegisterOutputConnection(&VectorField)
```

<a id="sym-221716"></a>

## FComputeFiberStreamlineNode::Evaluate

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/ChaosFleshComputeFiberFieldNode.h, строка 132 · prototype

```
void FComputeFiberStreamlineNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0222.md#sym-221581)

<a id="sym-221717"></a>

## FComputeIslandsNode::FComputeIslandsNode

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/ChaosFleshComputeIslandsNode.h, строка 23 · function

```
FComputeIslandsNode::FComputeIslandsNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 23–28

```
24 Инициализирует — : FDataflowNode(InParam, InGuid)
26 Вызывает RegisterInputConnection(&Collection)
27 Вызывает RegisterOutputConnection(&Collection, &Collection)
```

<a id="sym-221718"></a>

## FComputeIslandsNode::Evaluate

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/ChaosFleshComputeIslandsNode.h, строка 30 · prototype

```
void FComputeIslandsNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0222.md#sym-221582)

<a id="sym-221719"></a>

## FComputeMuscleActivationDataNode::FComputeMuscleActivationDataNode

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/ChaosFleshComputeMuscleActivationNode.h, строка 39 · function

```
FComputeMuscleActivationDataNode::FComputeMuscleActivationDataNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 39–46

```
40 Инициализирует — : FDataflowNode(InParam, InGuid)
42 Вызывает RegisterInputConnection(&Collection)
43 Вызывает RegisterInputConnection(&OriginIndicesIn)
44 Вызывает RegisterInputConnection(&InsertionIndicesIn)
45 Вызывает RegisterOutputConnection(&Collection, &Collection)
```

<a id="sym-221720"></a>

## FComputeMuscleActivationDataNode::Evaluate

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/ChaosFleshComputeMuscleActivationNode.h, строка 48 · prototype

```
void FComputeMuscleActivationDataNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0222.md#sym-221583)

<a id="sym-221721"></a>

## FComputeMuscleActivationDataNode_v2::FComputeMuscleActivationDataNode_v2

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/ChaosFleshComputeMuscleActivationNode.h, строка 70 · function

```
FComputeMuscleActivationDataNode_v2::FComputeMuscleActivationDataNode_v2(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 70–77

```
71 Инициализирует — : FDataflowNode(InParam, InGuid)
73 Вызывает RegisterInputConnection(&Collection)
74 Вызывает RegisterInputConnection(&OriginIndicesIn)
75 Вызывает RegisterInputConnection(&InsertionIndicesIn)
76 Вызывает RegisterOutputConnection(&Collection, &Collection)
```

<a id="sym-221722"></a>

## FComputeMuscleActivationDataNode_v2::Evaluate

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/ChaosFleshComputeMuscleActivationNode.h, строка 79 · prototype

```
void FComputeMuscleActivationDataNode_v2::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0222.md#sym-221584)

<a id="sym-221723"></a>

## FLengthActivationUtils::SetDefaultLengthActivationCurve

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/ChaosFleshComputeMuscleActivationNode.h, строка 86 · function

```
void FLengthActivationUtils::SetDefaultLengthActivationCurve(FRuntimeFloatCurve & OutCurve)
```

AST · строки 86–95

```
88 Объявляет — FRichCurve* RichCurve = OutCurve.GetRichCurve();
89 Если (RichCurve)
91   Вызывает RichCurve->Reset()
92   Вызывает RichCurve->AddKey(0.0f, 0.0f)
93   Вызывает RichCurve->AddKey(1.0f, 1.0f)
```

<a id="sym-221724"></a>

## FPerMuscleParameter::GENERATED_USTRUCT_BODY

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/ChaosFleshComputeMuscleActivationNode.h, строка 104 · prototype

```
FPerMuscleParameter::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-221725"></a>

## FPerMuscleParameter::FPerMuscleParameter

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/ChaosFleshComputeMuscleActivationNode.h, строка 122 · function

```
FPerMuscleParameter::FPerMuscleParameter()
```

Передаёт управление FLengthActivationUtils::SetDefaultLengthActivationCurve с аргументами LengthActivationCurve. Сам вызов записан как отдельная инструкция.

AST · строки 122–125

```
124 Вызывает FLengthActivationUtils::SetDefaultLengthActivationCurve(LengthActivationCurve)
```

<a id="sym-221726"></a>

## FSetMuscleActivationParameterNode::FSetMuscleActivationParameterNode

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/ChaosFleshComputeMuscleActivationNode.h, строка 215 · prototype

```
FSetMuscleActivationParameterNode::FSetMuscleActivationParameterNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0222.md#sym-221595)

<a id="sym-221727"></a>

## FSetMuscleActivationParameterNode::Evaluate

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/ChaosFleshComputeMuscleActivationNode.h, строка 217 · prototype

```
void FSetMuscleActivationParameterNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0222.md#sym-221596)

<a id="sym-221728"></a>

## FSetMuscleActivationParameterNode::ShouldInvalidateOnPropertyChanged

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/ChaosFleshComputeMuscleActivationNode.h, строка 218 · prototype

```
bool FSetMuscleActivationParameterNode::ShouldInvalidateOnPropertyChanged(const FPropertyChangedEvent & InPropertyChangedEvent) const
```

[Разбор связанной реализации](symbols-0222.md#sym-221597)

<a id="sym-221729"></a>

## FCurveMuscleName::GENERATED_USTRUCT_BODY

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/ChaosFleshComputeMuscleActivationNode.h, строка 227 · prototype

```
FCurveMuscleName::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-221730"></a>

## FCurveMuscleName::FCurveMuscleName

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/ChaosFleshComputeMuscleActivationNode.h, строка 233 · prototype

```
FCurveMuscleName::FCurveMuscleName()
```

Явное объявление · строки 233–233

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-221731"></a>

## FCurveMuscleName::FCurveMuscleName

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/ChaosFleshComputeMuscleActivationNode.h, строка 234 · function

```
FCurveMuscleName::FCurveMuscleName(const FString & InCurveName,const FString & InMuscleName)
```

AST · строки 234–235

```
235 Инициализирует — : CurveName(InCurveName), MuscleName(InMuscleName)
235 Пустое тело функции.
```

<a id="sym-221732"></a>

## FReadSkeletalMeshCurvesDataflowNode::FReadSkeletalMeshCurvesDataflowNode

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/ChaosFleshComputeMuscleActivationNode.h, строка 245 · prototype

```
FReadSkeletalMeshCurvesDataflowNode::FReadSkeletalMeshCurvesDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0222.md#sym-221601)

<a id="sym-221733"></a>

## FReadSkeletalMeshCurvesDataflowNode::Evaluate

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/ChaosFleshComputeMuscleActivationNode.h, строка 268 · prototype

```
void FReadSkeletalMeshCurvesDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0222.md#sym-221602)

<a id="sym-221734"></a>

## FReadSkeletalMeshCurvesDataflowNode::ShouldInvalidateOnPropertyChanged

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/ChaosFleshComputeMuscleActivationNode.h, строка 269 · prototype

```
bool FReadSkeletalMeshCurvesDataflowNode::ShouldInvalidateOnPropertyChanged(const FPropertyChangedEvent & InPropertyChangedEvent) const
```

[Разбор связанной реализации](symbols-0222.md#sym-221603)

<a id="sym-221735"></a>

## FCreateTetrahedronDataflowNode::FCreateTetrahedronDataflowNode

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/ChaosFleshCreateTetrahedronNode.h, строка 108 · function

```
FCreateTetrahedronDataflowNode::FCreateTetrahedronDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 108–114

```
109 Инициализирует — : FDataflowNode(InParam, InGuid)
111 Вызывает RegisterInputConnection(&Collection)
112 Вызывает RegisterOutputConnection(&Collection)
113 Вызывает RegisterInputConnection(&SourceCollection)
```

<a id="sym-221736"></a>

## FCreateTetrahedronDataflowNode::Evaluate

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/ChaosFleshCreateTetrahedronNode.h, строка 116 · prototype

```
void FCreateTetrahedronDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0222.md#sym-221604)

<a id="sym-221737"></a>

## FCreateTetrahedronDataflowNode::EvaluateIsoStuffing

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/ChaosFleshCreateTetrahedronNode.h, строка 119 · prototype

```
void FCreateTetrahedronDataflowNode::EvaluateIsoStuffing(UE::Dataflow::FContext & Context,FFleshCollection & InCollection,const UE::Geometry::FDynamicMesh3 & DynamicMesh) const
```

[Разбор связанной реализации](symbols-0222.md#sym-221609)

<a id="sym-221738"></a>

## FCreateTetrahedronDataflowNode::EvaluateTetWild

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/ChaosFleshCreateTetrahedronNode.h, строка 120 · prototype

```
void FCreateTetrahedronDataflowNode::EvaluateTetWild(UE::Dataflow::FContext & Context,FFleshCollection & InCollection,const UE::Geometry::FDynamicMesh3 & DynamicMesh) const
```

[Разбор связанной реализации](symbols-0222.md#sym-221611)

<a id="sym-221739"></a>

## FFleshAssetTerminalDataflowNode::FFleshAssetTerminalDataflowNode

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/ChaosFleshFleshAssetTerminalNode.h, строка 27 · function

```
FFleshAssetTerminalDataflowNode::FFleshAssetTerminalDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 27–32

```
28 Инициализирует — : FDataflowTerminalNode(InParam, InGuid)
30 Вызывает RegisterInputConnection(&Collection)
31 Вызывает RegisterOutputConnection(&Collection, &Collection)
```

<a id="sym-221740"></a>

## FFleshAssetTerminalDataflowNode::GetTerminalAsset

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/ChaosFleshFleshAssetTerminalNode.h, строка 38 · function

```
TObjectPtr<UObject> FFleshAssetTerminalDataflowNode::GetTerminalAsset() const
```

AST · строки 38–38

```
38 Возвращает FleshAsset
```

<a id="sym-221741"></a>

## FFleshAssetTerminalDataflowNode::SetAssetValue

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/ChaosFleshFleshAssetTerminalNode.h, строка 40 · prototype

```
void FFleshAssetTerminalDataflowNode::SetAssetValue(TObjectPtr<UObject> Asset,UE::Dataflow::FContext & Context) const
```

[Разбор связанной реализации](symbols-0222.md#sym-221612)

<a id="sym-221742"></a>

## FFleshAssetTerminalDataflowNode::Evaluate

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/ChaosFleshFleshAssetTerminalNode.h, строка 41 · prototype

```
void FFleshAssetTerminalDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0222.md#sym-221613)

<a id="sym-221743"></a>

## FCurveSamplingAnimationAssetTerminalNode::Evaluate

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/ChaosFleshFleshAssetTerminalNode.h, строка 71 · prototype

```
void FCurveSamplingAnimationAssetTerminalNode::Evaluate(UE::Dataflow::FContext & Context) const
```

[Разбор связанной реализации](symbols-0222.md#sym-221614)

<a id="sym-221744"></a>

## FCurveSamplingAnimationAssetTerminalNode::SetAssetValue

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/ChaosFleshFleshAssetTerminalNode.h, строка 72 · prototype

```
void FCurveSamplingAnimationAssetTerminalNode::SetAssetValue(TObjectPtr<UObject> Asset,UE::Dataflow::FContext & Context) const
```

[Разбор связанной реализации](symbols-0222.md#sym-221615)

<a id="sym-221745"></a>

## FCurveSamplingAnimationAssetTerminalNode::FCurveSamplingAnimationAssetTerminalNode

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/ChaosFleshFleshAssetTerminalNode.h, строка 75 · function

```
FCurveSamplingAnimationAssetTerminalNode::FCurveSamplingAnimationAssetTerminalNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 75–80

```
76 Инициализирует — : FDataflowTerminalNode(InParam, InGuid)
78 Вызывает RegisterInputConnection(&SkeletalMeshAsset)
79 Вызывает RegisterInputConnection(&AnimationAsset)
```

<a id="sym-221746"></a>

## FGenerateOriginInsertionNode::FGenerateOriginInsertionNode

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/ChaosFleshGenerateOriginInsertionNode.h, строка 39 · function

```
FGenerateOriginInsertionNode::FGenerateOriginInsertionNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 39–48

```
40 Инициализирует — : FDataflowNode(InParam, InGuid)
42 Вызывает RegisterInputConnection(&Collection)
43 Вызывает RegisterInputConnection(&OriginIndicesIn)
44 Вызывает RegisterInputConnection(&InsertionIndicesIn)
45 Вызывает RegisterOutputConnection(&Collection, &Collection)
46 Вызывает RegisterOutputConnection(&OriginIndicesOut)
47 Вызывает RegisterOutputConnection(&InsertionIndicesOut)
```

<a id="sym-221747"></a>

## FGenerateOriginInsertionNode::Evaluate

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/ChaosFleshGenerateOriginInsertionNode.h, строка 50 · prototype

```
void FGenerateOriginInsertionNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0222.md#sym-221616)

<a id="sym-221748"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/ChaosFleshGenerateSkeletalBindingsNode.h, строка 14 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogSkeletalBindings,Verbose,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-221749"></a>

## FGenerateSkeletalBindings::FGenerateSkeletalBindings

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/ChaosFleshGenerateSkeletalBindingsNode.h, строка 37 · function

```
FGenerateSkeletalBindings::FGenerateSkeletalBindings(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 37–44

```
38 Инициализирует — : FDataflowNode(InParam, InGuid)
40 Вызывает RegisterInputConnection(&Collection)
41 Вызывает RegisterOutputConnection(&Collection, &Collection)
42 Вызывает RegisterInputConnection(&BoneIndexIn)
43 Вызывает RegisterInputConnection(&SkeletalMeshIn)
```

<a id="sym-221750"></a>

## FGenerateSkeletalBindings::Evaluate

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/ChaosFleshGenerateSkeletalBindingsNode.h, строка 46 · prototype

```
void FGenerateSkeletalBindings::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0222.md#sym-221620)

<a id="sym-221751"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/ChaosFleshGenerateSurfaceBindingsNode.h, строка 17 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogMeshBindings,Verbose,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-221752"></a>

## FGenerateSurfaceBindings::SetCanHidePin

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/ChaosFleshGenerateSurfaceBindingsNode.h, строка 41 · prototype

```
RegisterInputConnection (& TransformSelection). FGenerateSurfaceBindings::SetCanHidePin(true)
```

Реализация для этой записи пока не установлена.

<a id="sym-221753"></a>

## FGenerateSurfaceBindings::SetCanHidePin

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/ChaosFleshGenerateSurfaceBindingsNode.h, строка 44 · prototype

```
RegisterInputConnection (& GeometryGroupGuidsIn). FGenerateSurfaceBindings::SetCanHidePin(true)
```

Реализация для этой записи пока не установлена.

<a id="sym-221754"></a>

## FGenerateSurfaceBindings::SetCanHidePin

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/ChaosFleshGenerateSurfaceBindingsNode.h, строка 47 · prototype

```
RegisterOutputConnection (& SKMDynamicMesh). FGenerateSurfaceBindings::SetCanHidePin(true)
```

Реализация для этой записи пока не установлена.

<a id="sym-221755"></a>

## FGenerateSurfaceBindings::Evaluate

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/ChaosFleshGenerateSurfaceBindingsNode.h, строка 95 · prototype

```
void FGenerateSurfaceBindings::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0222.md#sym-221628)

<a id="sym-221756"></a>

## FGetFleshAssetDataflowNode::FGetFleshAssetDataflowNode

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/ChaosFleshGetFleshAssetNode.h, строка 26 · function

```
FGetFleshAssetDataflowNode::FGetFleshAssetDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 26–30

```
27 Инициализирует — : FDataflowNode(InParam, InGuid)
29 Вызывает RegisterOutputConnection(&Output)
```

<a id="sym-221757"></a>

## FGetFleshAssetDataflowNode::Evaluate

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/ChaosFleshGetFleshAssetNode.h, строка 32 · prototype

```
void FGetFleshAssetDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0222.md#sym-221633)

<a id="sym-221758"></a>

## FGetSurfaceIndicesNode::FGetSurfaceIndicesNode

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/ChaosFleshGetSurfaceIndicesNode.h, строка 27 · function

```
FGetSurfaceIndicesNode::FGetSurfaceIndicesNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 27–33

```
28 Инициализирует — : FDataflowNode(InParam, InGuid)
30 Вызывает RegisterInputConnection(&Collection)
31 Вызывает RegisterInputConnection(&GeometryGroupGuidsIn)
32 Вызывает RegisterOutputConnection(&SurfaceVertexSelection)
```

<a id="sym-221759"></a>

## FGetSurfaceIndicesNode::Evaluate

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/ChaosFleshGetSurfaceIndicesNode.h, строка 35 · prototype

```
void FGetSurfaceIndicesNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0222.md#sym-221634)

<a id="sym-221760"></a>

## UE::Dataflow::RegisterChaosFleshEngineAssetNodes

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/ChaosFleshGetSurfaceIndicesNode.h, строка 40 · prototype

```
void UE::Dataflow::RegisterChaosFleshEngineAssetNodes()
```

Реализация для этой записи пока не установлена.

<a id="sym-221761"></a>

## FIsolateComponentNode::FIsolateComponentNode

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/ChaosFleshIsolateComponentNode.h, строка 30 · function

```
FIsolateComponentNode::FIsolateComponentNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 30–35

```
31 Инициализирует — : FDataflowNode(InParam, InGuid)
33 Вызывает RegisterInputConnection(&Collection)
34 Вызывает RegisterOutputConnection(&Collection, &Collection)
```

<a id="sym-221762"></a>

## FIsolateComponentNode::Evaluate

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/ChaosFleshIsolateComponentNode.h, строка 37 · prototype

```
void FIsolateComponentNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0222.md#sym-221635)

<a id="sym-221763"></a>

## FKinematicInitializationDataflowNode::FKinematicInitializationDataflowNode

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/ChaosFleshKinematicConstraintNode.h, строка 42 · function

```
FKinematicInitializationDataflowNode::FKinematicInitializationDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 42–50

```
43 Инициализирует — : FDataflowNode(InParam, InGuid)
45 Вызывает RegisterInputConnection(&Collection)
46 Вызывает RegisterOutputConnection(&Collection, &Collection)
47 Вызывает RegisterInputConnection(&SkeletalMeshIn)
48 Вызывает RegisterInputConnection(&VertexIndicesIn)
49 Вызывает RegisterInputConnection(&BoneIndexIn)
```

<a id="sym-221764"></a>

## FKinematicInitializationDataflowNode::Evaluate

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/ChaosFleshKinematicConstraintNode.h, строка 52 · prototype

```
void FKinematicInitializationDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0222.md#sym-221636)

<a id="sym-221765"></a>

## FKinematicMuscleAttachmentsDataflowNode::FKinematicMuscleAttachmentsDataflowNode

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/ChaosFleshKinematicMuscleAttachmentsNode.h, строка 34 · function

```
FKinematicMuscleAttachmentsDataflowNode::FKinematicMuscleAttachmentsDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 34–42

```
35 Инициализирует — : FDataflowNode(InParam, InGuid)
37 Вызывает RegisterInputConnection(&Collection)
38 Вызывает RegisterOutputConnection(&Collection, &Collection)
39 Вызывает RegisterInputConnection(&OriginVertexIndicesIn)
40 Вызывает RegisterInputConnection(&InsertionVertexIndicesIn)
41 Вызывает RegisterInputConnection(&SkeletalMeshIn)
```

<a id="sym-221766"></a>

## FKinematicMuscleAttachmentsDataflowNode::Evaluate

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/ChaosFleshKinematicMuscleAttachmentsNode.h, строка 44 · prototype

```
void FKinematicMuscleAttachmentsDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0222.md#sym-221637)

<a id="sym-221767"></a>

## FKinematicSkeletonConstraintDataflowNode::FKinematicSkeletonConstraintDataflowNode

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/ChaosFleshKinematicSkeletonConstraintNode.h, строка 34 · function

```
FKinematicSkeletonConstraintDataflowNode::FKinematicSkeletonConstraintDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 34–40

```
35 Инициализирует — : FDataflowNode(InParam, InGuid)
37 Вызывает RegisterInputConnection(&Collection)
38 Вызывает RegisterOutputConnection(&Collection, &Collection)
39 Вызывает RegisterInputConnection(&SkeletonIn)
```

<a id="sym-221768"></a>

## FKinematicSkeletonConstraintDataflowNode::Evaluate

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/ChaosFleshKinematicSkeletonConstraintNode.h, строка 42 · prototype

```
void FKinematicSkeletonConstraintDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0222.md#sym-221640)

<a id="sym-221769"></a>

## FMakeFleshAssetNode::Evaluate

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/ChaosFleshMakeFleshAssetNode.h, строка 23 · prototype

```
void FMakeFleshAssetNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput *) const
```

[Разбор связанной реализации](symbols-0222.md#sym-221645)

Комментарий исходника

```
~ Begin FDataflowNode interface
```

<a id="sym-221770"></a>

## FMakeFleshAssetNode::AddPins

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/ChaosFleshMakeFleshAssetNode.h, строка 24 · prototype

```
TArray<UE::Dataflow::FPin> FMakeFleshAssetNode::AddPins()
```

[Разбор связанной реализации](symbols-0222.md#sym-221646)

<a id="sym-221771"></a>

## FMakeFleshAssetNode::CanAddPin

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/ChaosFleshMakeFleshAssetNode.h, строка 25 · function

```
bool FMakeFleshAssetNode::CanAddPin() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 25–25

```
25 Возвращает true
```

<a id="sym-221772"></a>

## FMakeFleshAssetNode::CanRemovePin

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/ChaosFleshMakeFleshAssetNode.h, строка 26 · function

```
bool FMakeFleshAssetNode::CanRemovePin() const
```

AST · строки 26–26

```
26 Возвращает CollectionLods.Num() > NumInitialCollectionLods
```

<a id="sym-221773"></a>

## FMakeFleshAssetNode::GetPinsToRemove

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/ChaosFleshMakeFleshAssetNode.h, строка 27 · prototype

```
TArray<UE::Dataflow::FPin> FMakeFleshAssetNode::GetPinsToRemove() const
```

[Разбор связанной реализации](symbols-0222.md#sym-221647)

<a id="sym-221774"></a>

## FMakeFleshAssetNode::OnPinRemoved

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/ChaosFleshMakeFleshAssetNode.h, строка 28 · prototype

```
void FMakeFleshAssetNode::OnPinRemoved(const UE::Dataflow::FPin & Pin)
```

[Разбор связанной реализации](symbols-0222.md#sym-221648)

<a id="sym-221775"></a>

## FMakeFleshAssetNode::PostSerialize

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/ChaosFleshMakeFleshAssetNode.h, строка 29 · prototype

```
void FMakeFleshAssetNode::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-0222.md#sym-221651)

<a id="sym-221776"></a>

## FMakeFleshAssetNode::GetCleanedCollectionLodValues

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/ChaosFleshMakeFleshAssetNode.h, строка 32 · prototype

```
TArray<TUniquePtr<FFleshCollection>> FMakeFleshAssetNode::GetCleanedCollectionLodValues(UE::Dataflow::FContext & Context) const
```

[Разбор связанной реализации](symbols-0222.md#sym-221649)

<a id="sym-221777"></a>

## FMakeFleshAssetNode::GetConnectionReference

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/ChaosFleshMakeFleshAssetNode.h, строка 33 · prototype

```
UE::Dataflow::TConnectionReference<FManagedArrayCollection> FMakeFleshAssetNode::GetConnectionReference(int32 Index) const
```

[Разбор связанной реализации](symbols-0222.md#sym-221650)

<a id="sym-221778"></a>

## IChaosFleshNodesPlugin::StartupModule

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/ChaosFleshNodesPlugin.h, строка 15 · prototype

```
void IChaosFleshNodesPlugin::StartupModule()
```

[Разбор связанной реализации](symbols-0222.md#sym-221652)

<a id="sym-221779"></a>

## IChaosFleshNodesPlugin::ShutdownModule

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/ChaosFleshNodesPlugin.h, строка 16 · prototype

```
void IChaosFleshNodesPlugin::ShutdownModule()
```

[Разбор связанной реализации](symbols-0222.md#sym-221653)

<a id="sym-221780"></a>

## UE::Dataflow::GetSurfaceTriangles

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/ChaosFleshNodesUtility.h, строка 29 · prototype

```
TArray<FIntVector3> UE::Dataflow::GetSurfaceTriangles(const TArray<FIntVector4> & Tets,const bool bKeepInterior)
```

[Разбор связанной реализации](symbols-0222.md#sym-221654)

<a id="sym-221781"></a>

## UE::Dataflow::GetMatchingMeshIndices

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/ChaosFleshNodesUtility.h, строка 37 · prototype

```
TArray<int32> UE::Dataflow::GetMatchingMeshIndices(const TArray<FString> & MeshNames,const FManagedArrayCollection * InCollection)
```

[Разбор связанной реализации](symbols-0222.md#sym-221657)

Комментарий исходника

```
GetMatchingMeshIndices
Find matching geometry names in the collection. If MeshNames is empty return all the geometry indices. 
@param MeshNames	: List of name to match, or empty for all indices
@param Collection	: Collection to search
```

<a id="sym-221782"></a>

## FRadialTetrahedronDataflowNodes::FRadialTetrahedronDataflowNodes

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/ChaosFleshRadialTetrahedronNode.h, строка 51 · function

```
FRadialTetrahedronDataflowNodes::FRadialTetrahedronDataflowNodes(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 51–56

```
52 Инициализирует — : FDataflowNode(InParam, InGuid)
54 Вызывает RegisterInputConnection(&Collection)
55 Вызывает RegisterOutputConnection(&Collection)
```

<a id="sym-221783"></a>

## FRadialTetrahedronDataflowNodes::Evaluate

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/ChaosFleshRadialTetrahedronNode.h, строка 58 · prototype

```
void FRadialTetrahedronDataflowNodes::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0222.md#sym-221658)

<a id="sym-221784"></a>

## FSetFleshBonePositionTargetBindingDataflowNode::FSetFleshBonePositionTargetBindingDataflowNode

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/ChaosFleshSetFleshBonePositionTargetBindingNode.h, строка 48 · function

```
FSetFleshBonePositionTargetBindingDataflowNode::FSetFleshBonePositionTargetBindingDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 48–54

```
49 Инициализирует — : FDataflowNode(InParam, InGuid)
51 Вызывает RegisterInputConnection(&Collection)
52 Вызывает RegisterInputConnection(&SkeletalMeshIn)
53 Вызывает RegisterOutputConnection(&Collection, &Collection)
```

<a id="sym-221785"></a>

## FSetFleshBonePositionTargetBindingDataflowNode::Evaluate

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/ChaosFleshSetFleshBonePositionTargetBindingNode.h, строка 56 · prototype

```
void FSetFleshBonePositionTargetBindingDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0222.md#sym-221660)

<a id="sym-221786"></a>

## FSetFleshBonePositionTargetBindingDataflowNode_v2::Evaluate

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/ChaosFleshSetFleshBonePositionTargetBindingNode.h, строка 101 · prototype

```
void FSetFleshBonePositionTargetBindingDataflowNode_v2::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0222.md#sym-221661)

<a id="sym-221787"></a>

## UE::Dataflow::RegisterChaosFleshPositionTargetInitializationNodes

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/ChaosFleshSetFleshBonePositionTargetBindingNode.h, строка 106 · prototype

```
void UE::Dataflow::RegisterChaosFleshPositionTargetInitializationNodes()
```

Реализация для этой записи пока не установлена.

<a id="sym-221788"></a>

## FSetFleshDefaultPropertiesNode::FSetFleshDefaultPropertiesNode

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/ChaosFleshSetFleshDefaultPropertiesNode.h, строка 43 · function

```
FSetFleshDefaultPropertiesNode::FSetFleshDefaultPropertiesNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 43–48

```
44 Инициализирует — : FDataflowNode(InParam, InGuid)
46 Вызывает RegisterInputConnection(&Collection)
47 Вызывает RegisterOutputConnection(&Collection, &Collection)
```

<a id="sym-221789"></a>

## FSetFleshDefaultPropertiesNode::Evaluate

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/ChaosFleshSetFleshDefaultPropertiesNode.h, строка 50 · prototype

```
void FSetFleshDefaultPropertiesNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0222.md#sym-221663)

<a id="sym-221790"></a>

## FSetVertexTetrahedraPositionTargetBindingDataflowNode::FSetVertexTetrahedraPositionTargetBindingDataflowNode

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/ChaosFleshSetVertexTetrahedraPositionTargetBindingNode.h, строка 35 · function

```
FSetVertexTetrahedraPositionTargetBindingDataflowNode::FSetVertexTetrahedraPositionTargetBindingDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 35–42

```
36 Инициализирует — : FDataflowNode(InParam, InGuid)
38 Вызывает RegisterInputConnection(&Collection)
39 Вызывает RegisterOutputConnection(&Collection, &Collection)
40 Вызывает RegisterInputConnection(&TargetIndicesIn)
41 Вызывает RegisterInputConnection(&GeometryGroupGuidsIn)
```

<a id="sym-221791"></a>

## FSetVertexTetrahedraPositionTargetBindingDataflowNode::Evaluate

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/ChaosFleshSetVertexTetrahedraPositionTargetBindingNode.h, строка 44 · prototype

```
void FSetVertexTetrahedraPositionTargetBindingDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0222.md#sym-221664)

<a id="sym-221792"></a>

## FSetVertexTrianglePositionTargetBindingDataflowNode::FSetVertexTrianglePositionTargetBindingDataflowNode

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/ChaosFleshSetVertexTrianglePositionTargetBindingNode.h, строка 50 · function

```
FSetVertexTrianglePositionTargetBindingDataflowNode::FSetVertexTrianglePositionTargetBindingDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 50–56

```
51 Инициализирует — : FDataflowNode(InParam, InGuid)
53 Вызывает RegisterInputConnection(&Collection)
54 Вызывает RegisterInputConnection(&VertexSelection)
55 Вызывает RegisterOutputConnection(&Collection, &Collection)
```

<a id="sym-221793"></a>

## FSetVertexTrianglePositionTargetBindingDataflowNode::Evaluate

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/ChaosFleshSetVertexTrianglePositionTargetBindingNode.h, строка 58 · prototype

```
void FSetVertexTrianglePositionTargetBindingDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0222.md#sym-221668)

<a id="sym-221794"></a>

## FDeleteVertexTrianglePositionTargetBindingDataflowNode::Evaluate

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/ChaosFleshSetVertexTrianglePositionTargetBindingNode.h, строка 92 · prototype

```
void FDeleteVertexTrianglePositionTargetBindingDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0222.md#sym-221670)

<a id="sym-221795"></a>

## FSetCollidableVerticesDataflowNode::FSetCollidableVerticesDataflowNode

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/ChaosFleshSetVertexTrianglePositionTargetBindingNode.h, строка 106 · function

```
FSetCollidableVerticesDataflowNode::FSetCollidableVerticesDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 106–112

```
107 Инициализирует — : FDataflowNode(InParam, InGuid)
109 Вызывает RegisterInputConnection(&Collection)
110 Вызывает RegisterInputConnection(&VertexSelection)
111 Вызывает RegisterOutputConnection(&Collection, &Collection)
```

<a id="sym-221796"></a>

## FSetCollidableVerticesDataflowNode::Evaluate

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/ChaosFleshSetVertexTrianglePositionTargetBindingNode.h, строка 122 · prototype

```
void FSetCollidableVerticesDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0222.md#sym-221673)

<a id="sym-221797"></a>

## FCreateAirTetrahedralConstraintDataflowNode::FCreateAirTetrahedralConstraintDataflowNode

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/ChaosFleshSetVertexTrianglePositionTargetBindingNode.h, строка 137 · function

```
FCreateAirTetrahedralConstraintDataflowNode::FCreateAirTetrahedralConstraintDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 137–146

```
138 Инициализирует — : FDataflowNode(InParam, InGuid)
140 Вызывает RegisterInputConnection(&Collection)
141 Вызывает RegisterInputConnection(&VertexSelection)
142 Вызывает RegisterOutputConnection(&Collection, &Collection)
143 Вызывает RegisterOutputConnection(&DynamicMesh) .SetCanHidePin(true) .SetPinIsHidden(true)
```

<a id="sym-221798"></a>

## FCreateAirTetrahedralConstraintDataflowNode::Evaluate

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/ChaosFleshSetVertexTrianglePositionTargetBindingNode.h, строка 167 · prototype

```
void FCreateAirTetrahedralConstraintDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0222.md#sym-221674)

<a id="sym-221799"></a>

## FCreateAirVolumeConstraintDataflowNode::FCreateAirVolumeConstraintDataflowNode

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/ChaosFleshSetVertexTrianglePositionTargetBindingNode.h, строка 181 · function

```
FCreateAirVolumeConstraintDataflowNode::FCreateAirVolumeConstraintDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 181–190

```
182 Инициализирует — : FDataflowNode(InParam, InGuid)
184 Вызывает RegisterInputConnection(&Collection)
185 Вызывает RegisterInputConnection(&VertexSelection)
186 Вызывает RegisterOutputConnection(&Collection, &Collection)
187 Вызывает RegisterOutputConnection(&DynamicMesh) .SetCanHidePin(true) .SetPinIsHidden(true)
```

<a id="sym-221800"></a>

## FCreateAirVolumeConstraintDataflowNode::Evaluate

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/ChaosFleshSetVertexTrianglePositionTargetBindingNode.h, строка 214 · prototype

```
void FCreateAirVolumeConstraintDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0222.md#sym-221680)

<a id="sym-221801"></a>

## FSetVertexVertexPositionTargetBindingDataflowNode::FSetVertexVertexPositionTargetBindingDataflowNode

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/ChaosFleshSetVertexVertexPositionTargetBindingNode.h, строка 35 · function

```
FSetVertexVertexPositionTargetBindingDataflowNode::FSetVertexVertexPositionTargetBindingDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 35–41

```
36 Инициализирует — : FDataflowNode(InParam, InGuid)
38 Вызывает RegisterInputConnection(&Collection)
39 Вызывает RegisterOutputConnection(&Collection, &Collection)
40 Вызывает RegisterInputConnection(&TargetIndicesIn)
```

<a id="sym-221802"></a>

## FSetVertexVertexPositionTargetBindingDataflowNode::Evaluate

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/ChaosFleshSetVertexVertexPositionTargetBindingNode.h, строка 43 · prototype

```
void FSetVertexVertexPositionTargetBindingDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0222.md#sym-221686)

<a id="sym-221803"></a>

## FKinematicSkeletalMeshInitializationDataflowNode::FKinematicSkeletalMeshInitializationDataflowNode

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/ChaosFleshSkeletalMeshConstraintNode.h, строка 31 · function

```
FKinematicSkeletalMeshInitializationDataflowNode::FKinematicSkeletalMeshInitializationDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 31–38

```
32 Инициализирует — : FDataflowNode(InParam, InGuid)
34 Вызывает RegisterInputConnection(&Collection)
35 Вызывает RegisterInputConnection(&SkeletalMeshIn)
36 Вызывает RegisterOutputConnection(&Collection)
37 Вызывает RegisterOutputConnection(&IndicesOut)
```

<a id="sym-221804"></a>

## FKinematicSkeletalMeshInitializationDataflowNode::Evaluate

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/ChaosFleshSkeletalMeshConstraintNode.h, строка 40 · prototype

```
void FKinematicSkeletalMeshInitializationDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0222.md#sym-221687)

<a id="sym-221805"></a>

## FSkinSimulationPropertiesDataflowNodes::FSkinSimulationPropertiesDataflowNodes

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/ChaosFleshSkinSimulationPropertiesNode.h, строка 32 · function

```
FSkinSimulationPropertiesDataflowNodes::FSkinSimulationPropertiesDataflowNodes(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 32–37

```
33 Инициализирует — : FDataflowNode(InParam, InGuid)
35 Вызывает RegisterInputConnection(&Collection)
36 Вызывает RegisterOutputConnection(&Collection)
```

<a id="sym-221806"></a>

## FSkinSimulationPropertiesDataflowNodes::Evaluate

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/ChaosFleshSkinSimulationPropertiesNode.h, строка 39 · prototype

```
void FSkinSimulationPropertiesDataflowNodes::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0222.md#sym-221690)

<a id="sym-221807"></a>

## FTriangleMeshSimulationPropertiesDataflowNodes::FTriangleMeshSimulationPropertiesDataflowNodes

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/ChaosFleshTriangleMeshSimulationPropertiesNode.h, строка 42 · function

```
FTriangleMeshSimulationPropertiesDataflowNodes::FTriangleMeshSimulationPropertiesDataflowNodes(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 42–47

```
43 Инициализирует — : FDataflowNode(InParam, InGuid)
45 Вызывает RegisterInputConnection(&Collection)
46 Вызывает RegisterOutputConnection(&Collection)
```

<a id="sym-221808"></a>

## FTriangleMeshSimulationPropertiesDataflowNodes::Evaluate

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/ChaosFleshTriangleMeshSimulationPropertiesNode.h, строка 49 · prototype

```
void FTriangleMeshSimulationPropertiesDataflowNodes::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0222.md#sym-221691)

<a id="sym-221809"></a>

## FSetVerticesKinematicDataflowNode::FSetVerticesKinematicDataflowNode

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/ChaosFleshVertexConstraintNode.h, строка 28 · function

```
FSetVerticesKinematicDataflowNode::FSetVerticesKinematicDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 28–34

```
29 Инициализирует — : FDataflowNode(InParam, InGuid)
31 Вызывает RegisterInputConnection(&Collection)
32 Вызывает RegisterOutputConnection(&Collection, &Collection)
33 Вызывает RegisterInputConnection(&VertexIndicesIn)
```

<a id="sym-221810"></a>

## FSetVerticesKinematicDataflowNode::Evaluate

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/ChaosFleshVertexConstraintNode.h, строка 36 · prototype

```
void FSetVerticesKinematicDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0222.md#sym-221692)

<a id="sym-221811"></a>

## FVisualizeFiberFieldNode::FVisualizeFiberFieldNode

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/ChaosFleshVisualizeFiberFieldNode.h, строка 31 · function

```
FVisualizeFiberFieldNode::FVisualizeFiberFieldNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 31–36

```
32 Инициализирует — : FDataflowNode(InParam, InGuid)
34 Вызывает RegisterInputConnection(&Collection)
35 Вызывает RegisterOutputConnection(&VectorField)
```

<a id="sym-221812"></a>

## FVisualizeFiberFieldNode::Evaluate

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/ChaosFleshVisualizeFiberFieldNode.h, строка 38 · prototype

```
void FVisualizeFiberFieldNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0222.md#sym-221693)

<a id="sym-221813"></a>

## FVisualizePositionTargetsNode::FVisualizePositionTargetsNode

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/ChaosFleshVisualizeFiberFieldNode.h, строка 57 · function

```
FVisualizePositionTargetsNode::FVisualizePositionTargetsNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 57–62

```
58 Инициализирует — : FDataflowNode(InParam, InGuid)
60 Вызывает RegisterInputConnection(&Collection)
61 Вызывает RegisterOutputConnection(&VectorField)
```

<a id="sym-221814"></a>

## FVisualizePositionTargetsNode::Evaluate

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/ChaosFleshVisualizeFiberFieldNode.h, строка 64 · prototype

```
void FVisualizePositionTargetsNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0222.md#sym-221694)

<a id="sym-221815"></a>

## FVisualizeKinematicFacesNode::FVisualizeKinematicFacesNode

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/ChaosFleshVisualizeFiberFieldNode.h, строка 80 · function

```
FVisualizeKinematicFacesNode::FVisualizeKinematicFacesNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 80–85

```
81 Инициализирует — : FDataflowNode(InParam, InGuid)
83 Вызывает RegisterInputConnection(&Collection)
84 Вызывает RegisterOutputConnection(&Collection, &Collection)
```

<a id="sym-221816"></a>

## FVisualizeKinematicFacesNode::Evaluate

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/ChaosFleshVisualizeFiberFieldNode.h, строка 87 · prototype

```
void FVisualizeKinematicFacesNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0222.md#sym-221695)

<a id="sym-221817"></a>

## FAppendToCollectionTransformAttributeDataflowNode::FAppendToCollectionTransformAttributeDataflowNode

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/GeometryCollectionAppendCollectionTransformNode.h, строка 33 · function

```
FAppendToCollectionTransformAttributeDataflowNode::FAppendToCollectionTransformAttributeDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 33–39

```
34 Инициализирует — : FDataflowNode(InParam, InGuid)
36 Вызывает RegisterInputConnection(&TransformIn)
37 Вызывает RegisterInputConnection(&Collection)
38 Вызывает RegisterOutputConnection(&Collection, &Collection)
```

<a id="sym-221818"></a>

## FAppendToCollectionTransformAttributeDataflowNode::Evaluate

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/GeometryCollectionAppendCollectionTransformNode.h, строка 41 · prototype

```
void FAppendToCollectionTransformAttributeDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0222.md#sym-221696)

<a id="sym-221819"></a>

## UE::Dataflow::RegisterChaosFleshKinematicInitializationNodes

Plugins/Experimental/ChaosFlesh/Source/ChaosFleshNodes/Public/Dataflow/GeometryCollectionAppendCollectionTransformNode.h, строка 46 · prototype

```
void UE::Dataflow::RegisterChaosFleshKinematicInitializationNodes()
```

Реализация для этой записи пока не установлена.

<a id="sym-221820"></a>

## FChaosModularVehiclePlugin::StartupModule

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicle/Private/ChaosModularVehicle/ChaosModularVehiclePlugin.cpp, строка 12 · function

```
void FChaosModularVehiclePlugin::StartupModule()
```

AST · строки 12–17

```
13 Пустое тело функции.
```

<a id="sym-221821"></a>

## FChaosModularVehiclePlugin::ShutdownModule

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicle/Private/ChaosModularVehicle/ChaosModularVehiclePlugin.cpp, строка 19 · function

```
void FChaosModularVehiclePlugin::ShutdownModule()
```

AST · строки 19–23

```
20 Пустое тело функции.
```

<a id="sym-221822"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicle/Private/ChaosModularVehicle/ChaosModularVehiclePlugin.cpp, строка 50 · prototype

```
IMPLEMENT_MODULE(FChaosModularVehiclePlugin,ChaosModularVehicle)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-221823"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicle/Private/ChaosModularVehicle/ModularSimCollection.cpp, строка 9 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(FModularSimCollectionLogging,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-221824"></a>

## FModularSimCollection::FModularSimCollection

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicle/Private/ChaosModularVehicle/ModularSimCollection.cpp, строка 15 · function

```
FModularSimCollection::FModularSimCollection()
```

AST · строки 15–19

```
16 Инициализирует — : FGeometryCollection()
18 Вызывает Construct()
```

<a id="sym-221825"></a>

## FModularSimCollection::Construct

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicle/Private/ChaosModularVehicle/ModularSimCollection.cpp, строка 22 · function

```
void FModularSimCollection::Construct()
```

AST · строки 22–24

```
23 Пустое тело функции.
```

<a id="sym-221826"></a>

## FModularSimCollection::NewModularSimulationCollection

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicle/Private/ChaosModularVehicle/ModularSimCollection.cpp, строка 27 · function

```
FModularSimCollection * FModularSimCollection::NewModularSimulationCollection()
```

AST · строки 27–33

```
30 Объявляет — FModularSimCollection* Collection = new FModularSimCollection();
31 Вызывает FModularSimCollection::Init(Collection)
32 Возвращает Collection
```

<a id="sym-221827"></a>

## FModularSimCollection::NewModularSimulationCollection

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicle/Private/ChaosModularVehicle/ModularSimCollection.cpp, строка 34 · function

```
FModularSimCollection * FModularSimCollection::NewModularSimulationCollection(const FTransformCollection & Base)
```

AST · строки 34–39

```
36 Объявляет — FModularSimCollection* Collection = new FModularSimCollection();
37 Вызывает Collection->CopyMatchingAttributesFrom(Base)
38 Возвращает Collection
```

<a id="sym-221828"></a>

## FModularSimCollection::Init

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicle/Private/ChaosModularVehicle/ModularSimCollection.cpp, строка 41 · function

```
void FModularSimCollection::Init(FModularSimCollection * Collection)
```

AST · строки 41–46

```
43 Если (Collection)
```

<a id="sym-221829"></a>

## FModularSimCollection::GenerateSimTree

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicle/Private/ChaosModularVehicle/ModularSimCollection.cpp, строка 48 · function

```
void FModularSimCollection::GenerateSimTree()
```

AST · строки 48–51

```
49 Пустое тело функции.
```

<a id="sym-221830"></a>

## IChaosModularVehiclePlugin::Get

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicle/Public/ChaosModularVehicle/ChaosModularVehiclePlugin.h, строка 24 · function

```
IChaosModularVehiclePlugin & IChaosModularVehiclePlugin::Get()
```

Границы Ctags · строки 24–27

```
26 Возвращает FModuleManager::LoadModuleChecked< IChaosModularVehiclePlugin >("ChaosModularVehicle")
```

<a id="sym-221831"></a>

## IChaosModularVehiclePlugin::IsAvailable

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicle/Public/ChaosModularVehicle/ChaosModularVehiclePlugin.h, строка 34 · function

```
bool IChaosModularVehiclePlugin::IsAvailable()
```

AST · строки 34–37

```
36 Возвращает FModuleManager::Get().IsModuleLoaded("ChaosModularVehicle")
```

<a id="sym-221832"></a>

## FModularSimCollection::FModularSimCollection

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicle/Public/ChaosModularVehicle/ModularSimCollection.h, строка 25 · prototype

```
UE_API FModularSimCollection::FModularSimCollection()
```

[Разбор связанной реализации](symbols-0222.md#sym-221824)

<a id="sym-221833"></a>

## FModularSimCollection::FModularSimCollection

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicle/Public/ChaosModularVehicle/ModularSimCollection.h, строка 26 · prototype

```
FModularSimCollection::FModularSimCollection(FModularSimCollection &)
```

Явное объявление · строки 26–26

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-221834"></a>

## FModularSimCollection::operator =

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicle/Public/ChaosModularVehicle/ModularSimCollection.h, строка 27 · prototype

```
FModularSimCollection & FModularSimCollection::operator =(const FModularSimCollection &)
```

Явное объявление · строки 27–27

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-221835"></a>

## FModularSimCollection::FModularSimCollection

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicle/Public/ChaosModularVehicle/ModularSimCollection.h, строка 28 · prototype

```
FModularSimCollection::FModularSimCollection(FModularSimCollection &&)
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-221836"></a>

## FModularSimCollection::operator =

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicle/Public/ChaosModularVehicle/ModularSimCollection.h, строка 29 · prototype

```
FModularSimCollection & FModularSimCollection::operator =(FModularSimCollection &&)
```

Явное объявление · строки 29–29

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-221837"></a>

## FModularSimCollection::NewModularSimulationCollection

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicle/Public/ChaosModularVehicle/ModularSimCollection.h, строка 34 · prototype

```
UE_API FModularSimCollection * FModularSimCollection::NewModularSimulationCollection(const FTransformCollection & Base)
```

[Разбор связанной реализации](symbols-0222.md#sym-221827)

Комментарий исходника

```
Create a GeometryCollection from Vertex and Indices arrays
```

<a id="sym-221838"></a>

## FModularSimCollection::NewModularSimulationCollection

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicle/Public/ChaosModularVehicle/ModularSimCollection.h, строка 35 · prototype

```
UE_API FModularSimCollection * FModularSimCollection::NewModularSimulationCollection()
```

[Разбор связанной реализации](symbols-0222.md#sym-221826)

<a id="sym-221839"></a>

## FModularSimCollection::Init

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicle/Public/ChaosModularVehicle/ModularSimCollection.h, строка 36 · prototype

```
UE_API void FModularSimCollection::Init(FModularSimCollection * Collection)
```

[Разбор связанной реализации](symbols-0222.md#sym-221828)

<a id="sym-221840"></a>

## FModularSimCollection::GenerateSimTree

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicle/Public/ChaosModularVehicle/ModularSimCollection.h, строка 46 · prototype

```
UE_API void FModularSimCollection::GenerateSimTree()
```

[Разбор связанной реализации](symbols-0222.md#sym-221829)

Комментарий исходника

```
TODO: need to do this conversion somewhere - putting here for now
```

<a id="sym-221841"></a>

## FModularSimCollection::Construct

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicle/Public/ChaosModularVehicle/ModularSimCollection.h, строка 49 · prototype

```
UE_API void FModularSimCollection::Construct()
```

[Разбор связанной реализации](symbols-0222.md#sym-221825)

<a id="sym-221842"></a>

## operator <<

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicle/Public/ChaosModularVehicle/ModularSimCollection.h, строка 53 · function

```
Chaos::FChaosArchive & operator <<(Chaos::FChaosArchive & Ar,FModularSimCollection & Value)
```

Границы Ctags · строки 53–57

```
55 Вызывает Value.Serialize(Ar)
56 Возвращает Ar
```

<a id="sym-221843"></a>

## UAnimGraphNode_ModularVehicleController::UAnimGraphNode_ModularVehicleController

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEditor/Private/ChaosModularVehicle/AnimGraphNode_ModularVehicleController.cpp, строка 14 · function

```
UAnimGraphNode_ModularVehicleController::UAnimGraphNode_ModularVehicleController(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–17

```
15 Инициализирует — : Super(ObjectInitializer)
16 Пустое тело функции.
```

<a id="sym-221844"></a>

## UAnimGraphNode_ModularVehicleController::GetControllerDescription

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEditor/Private/ChaosModularVehicle/AnimGraphNode_ModularVehicleController.cpp, строка 19 · function

```
FText UAnimGraphNode_ModularVehicleController::GetControllerDescription() const
```

Возвращает результат LOCTEXT с аргументами "AnimGraphNode_ModularVehicleController", "Controller for ModularVehicle". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает LOCTEXT("AnimGraphNode_ModularVehicleController", "Controller for ModularVehicle")
```

<a id="sym-221845"></a>

## UAnimGraphNode_ModularVehicleController::GetTooltipText

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEditor/Private/ChaosModularVehicle/AnimGraphNode_ModularVehicleController.cpp, строка 24 · function

```
FText UAnimGraphNode_ModularVehicleController::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "AnimGraphNode_ModularVehicleController_Tooltip", "This alters the transform based on set up in Modular Vehicle. This only works when the owner is a modular vehicle.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает LOCTEXT("AnimGraphNode_ModularVehicleController_Tooltip", "This alters the transform based on set up in Modular Vehicle. This only works when the owner is a modular vehicle.")
```

<a id="sym-221846"></a>

## UAnimGraphNode_ModularVehicleController::GetNodeTitle

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEditor/Private/ChaosModularVehicle/AnimGraphNode_ModularVehicleController.cpp, строка 29 · function

```
FText UAnimGraphNode_ModularVehicleController::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 29–44

```
31 Объявляет — FText NodeTitle;
32 Если (TitleType == ENodeTitleType::ListView || TitleType == ENodeTitleType::MenuTitle)
34   Записывает в NodeTitle значение GetControllerDescription()
36 Иначе
41   Записывает в NodeTitle значение FText(LOCTEXT("AnimGraphNode_ModularVehicleController_Title", "Modular Vehicle Controller"))
43 Возвращает NodeTitle
```

<a id="sym-221847"></a>

## UAnimGraphNode_ModularVehicleController::ValidateAnimNodePostCompile

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEditor/Private/ChaosModularVehicle/AnimGraphNode_ModularVehicleController.cpp, строка 46 · function

```
void UAnimGraphNode_ModularVehicleController::ValidateAnimNodePostCompile(class FCompilerResultsLog & MessageLog,class UAnimBlueprintGeneratedClass * CompiledClass,int32 CompiledNodeIndex)
```

AST · строки 46–53

```
49 Если ( CompiledClass->IsChildOf(UModularVehicleAnimationInstance::StaticClass()) == false )
51   Вызывает MessageLog.Error(TEXT("@@ is only allowed in ModularVehicleAnimInstance. If this is for vehicle, please change parent to be ModularVehicleAnimInstance (Reparent Class)."), this)
```

<a id="sym-221848"></a>

## UAnimGraphNode_ModularVehicleController::IsCompatibleWithGraph

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEditor/Private/ChaosModularVehicle/AnimGraphNode_ModularVehicleController.cpp, строка 55 · function

```
bool UAnimGraphNode_ModularVehicleController::IsCompatibleWithGraph(const UEdGraph * TargetGraph) const
```

AST · строки 55–59

```
57 Объявляет — UBlueprint* Blueprint = FBlueprintEditorUtils::FindBlueprintForGraph(TargetGraph);
58 Возвращает (Blueprint != nullptr) && Blueprint->ParentClass->IsChildOf<UModularVehicleAnimationInstance>() && Super::IsCompatibleWithGraph(TargetGraph)
```

<a id="sym-221849"></a>

## FChaosModularVehicleEditorPlugin::StartupModule

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEditor/Private/ChaosModularVehicle/ChaosModularVehicleEditorPlugin.cpp, строка 14 · function

```
void FChaosModularVehicleEditorPlugin::StartupModule()
```

AST · строки 14–16

```
15 Пустое тело функции.
```

<a id="sym-221850"></a>

## FChaosModularVehicleEditorPlugin::ShutdownModule

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEditor/Private/ChaosModularVehicle/ChaosModularVehicleEditorPlugin.cpp, строка 18 · function

```
void FChaosModularVehicleEditorPlugin::ShutdownModule()
```

AST · строки 18–20

```
19 Пустое тело функции.
```

<a id="sym-221851"></a>

## UAnimGraphNode_ModularVehicleController::GetNodeTitle

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEditor/Public/ChaosModularVehicle/AnimGraphNode_ModularVehicleController.h, строка 23 · prototype

```
FText UAnimGraphNode_ModularVehicleController::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0222.md#sym-221846)

Комментарий исходника

```
UEdGraphNode interface
```

<a id="sym-221852"></a>

## UAnimGraphNode_ModularVehicleController::GetTooltipText

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEditor/Public/ChaosModularVehicle/AnimGraphNode_ModularVehicleController.h, строка 24 · prototype

```
FText UAnimGraphNode_ModularVehicleController::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0222.md#sym-221845)

<a id="sym-221853"></a>

## UAnimGraphNode_ModularVehicleController::ValidateAnimNodePostCompile

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEditor/Public/ChaosModularVehicle/AnimGraphNode_ModularVehicleController.h, строка 26 · prototype

```
void UAnimGraphNode_ModularVehicleController::ValidateAnimNodePostCompile(class FCompilerResultsLog & MessageLog,class UAnimBlueprintGeneratedClass * CompiledClass,int32 CompiledNodeIndex)
```

[Разбор связанной реализации](symbols-0222.md#sym-221847)

Комментарий исходника

```
validate if this is within VehicleAnimInstance
```

<a id="sym-221854"></a>

## UAnimGraphNode_ModularVehicleController::IsCompatibleWithGraph

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEditor/Public/ChaosModularVehicle/AnimGraphNode_ModularVehicleController.h, строка 27 · prototype

```
bool UAnimGraphNode_ModularVehicleController::IsCompatibleWithGraph(const UEdGraph * TargetGraph) const
```

[Разбор связанной реализации](symbols-0222.md#sym-221848)

<a id="sym-221855"></a>

## UAnimGraphNode_ModularVehicleController::GetControllerDescription

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEditor/Public/ChaosModularVehicle/AnimGraphNode_ModularVehicleController.h, строка 32 · prototype

```
FText UAnimGraphNode_ModularVehicleController::GetControllerDescription() const
```

[Разбор связанной реализации](symbols-0222.md#sym-221844)

Комментарий исходника

```
UAnimGraphNode_SkeletalControlBase interface
```

<a id="sym-221856"></a>

## UAnimGraphNode_ModularVehicleController::GetNode

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEditor/Public/ChaosModularVehicle/AnimGraphNode_ModularVehicleController.h, строка 33 · function

```
const FAnimNode_SkeletalControlBase * UAnimGraphNode_ModularVehicleController::GetNode() const
```

Применяет унарный оператор & к Node и возвращает результат.

AST · строки 33–33

```
33 Возвращает &Node
```

<a id="sym-221857"></a>

## IChaosModularVehicleEditorPlugin::Get

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEditor/Public/ChaosModularVehicle/ChaosModularVehicleEditorPlugin.h, строка 24 · function

```
IChaosModularVehicleEditorPlugin & IChaosModularVehicleEditorPlugin::Get()
```

Границы Ctags · строки 24–27

```
26 Возвращает FModuleManager::LoadModuleChecked< IChaosModularVehicleEditorPlugin >( "ChaosModularVehicleEditor" )
```

<a id="sym-221858"></a>

## IChaosModularVehicleEditorPlugin::IsAvailable

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEditor/Public/ChaosModularVehicle/ChaosModularVehicleEditorPlugin.h, строка 34 · function

```
bool IChaosModularVehicleEditorPlugin::IsAvailable()
```

AST · строки 34–37

```
36 Возвращает FModuleManager::Get().IsModuleLoaded( "ChaosModularVehicleEditor" )
```

<a id="sym-221859"></a>

## FAnimNode_ModularVehicleController::FAnimNode_ModularVehicleController

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/AnimNode_ModularVehicleController.cpp, строка 12 · function

```
FAnimNode_ModularVehicleController::FAnimNode_ModularVehicleController()
```

Выполняет присваивание AnimInstanceProxy из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 12–15

```
14 Записывает в AnimInstanceProxy значение nullptr
```

<a id="sym-221860"></a>

## FAnimNode_ModularVehicleController::GatherDebugData

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/AnimNode_ModularVehicleController.cpp, строка 17 · function

```
void FAnimNode_ModularVehicleController::GatherDebugData(FNodeDebugData & DebugData)
```

AST · строки 17–45

```
19 Объявляет — FString DebugLine = DebugData.GetNodeName(this);
21 Обновляет DebugLine операцией += с "("
22 Вызывает AddDebugNodeData(DebugLine)
23 Обновляет DebugLine операцией += с ")"
25 Вызывает DebugData.AddDebugItem(DebugLine)
27 Объявляет — const TArray<FModuleAnimationData>& AnimData = AnimInstanceProxy->GetModuleAnimData();
28 Перебор — for (const FModuleLookupData& Module : Modules)
30   Если (Module.BoneReference.BoneIndex != INDEX_NONE)
32     Записывает в DebugLine значение FString::Printf(TEXT(" [Module Index : %d] Bone: %s , Rotation Offset : %s, Location Offset : %s"), Module.ModuleIndex, *Module.BoneReference.BoneName.ToString(), *AnimData[Module.ModuleIndex].RotOffset.ToString(), *AnimData[Module.ModuleIndex].LocOffset.ToString())
35   Иначе
37     Записывает в DebugLine значение FString::Printf(TEXT(" [Module Index : %d] Bone: %s (invalid bone)"), Module.ModuleIndex, *Module.BoneReference.BoneName.ToString())
41   Вызывает DebugData.AddDebugItem(DebugLine)
44 Вызывает ComponentPose.GatherDebugData(DebugData)
```

<a id="sym-221861"></a>

## FAnimNode_ModularVehicleController::EvaluateSkeletalControl_AnyThread

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/AnimNode_ModularVehicleController.cpp, строка 47 · function

```
void FAnimNode_ModularVehicleController::EvaluateSkeletalControl_AnyThread(FComponentSpacePoseContext & Output,TArray<FBoneTransform> & OutBoneTransforms)
```

AST · строки 47–108

```
49 Вызывает check(OutBoneTransforms.Num() == 0)
51 Вызывает ANIM_MT_SCOPE_CYCLE_COUNTER_VERBOSE(ModularVehicleController, !IsInGameThread())
53 Объявляет — const TArray<FModuleAnimationData>& ModuleAnimData = AnimInstanceProxy->GetModuleAnimData();
55 Объявляет — const FBoneContainer& BoneContainer = Output.Pose.GetPose().GetBoneContainer();
56 Перебор — for(const FModuleLookupData& Module : Modules)
58   Если (Module.BoneReference.IsValidToEvaluate(BoneContainer))
60     Если (Module.ModuleIndex < ModuleAnimData.Num())
62       Объявляет — FCompactPoseBoneIndex ModuleSimBoneIndex = Module.BoneReference.GetCompactPoseIndex(BoneContainer);
67       Объявляет — FTransform NewBoneTM = Output.Pose.GetComponentSpaceTransform(ModuleSimBoneIndex);
69       Вызывает FAnimationRuntime::ConvertCSTransformToBoneSpace(Output.AnimInstanceProxy->GetComponentTransform(), Output.Pose, NewBoneTM, ModuleSimBoneIndex, BCS_ComponentSpace)
71       Если (ModuleAnimData[Module.ModuleIndex].Flags & Chaos::EAnimationFlags::AnimateRotation)
74         Объявляет — const FQuat BoneQuat(ModuleAnimData[Module.ModuleIndex].RotOffset);
75         Вызывает NewBoneTM.SetRotation(BoneQuat * NewBoneTM.GetRotation())
78       Если (ModuleAnimData[Module.ModuleIndex].Flags & Chaos::EAnimationFlags::AnimatePosition)
81         Вызывает NewBoneTM.AddToTranslation(ModuleAnimData[Module.ModuleIndex].LocOffset)
85       Вызывает FAnimationRuntime::ConvertBoneSpaceTransformToCS(Output.AnimInstanceProxy->GetComponentTransform(), Output.Pose, NewBoneTM, ModuleSimBoneIndex, BCS_ComponentSpace)
88       Вызывает OutBoneTransforms.Add(FBoneTransform(ModuleSimBoneIndex, NewBoneTM))
93 Ветка препроцессора — #if ANIM_TRACE_ENABLED
94   Перебор — for (const FModuleLookupData& Module : Modules)
96     Если ((Module.BoneReference.BoneIndex != INDEX_NONE) && (Module.ModuleIndex < ModuleAnimData.Num()))
98       Вызывает TRACE_ANIM_NODE_VALUE(Output, *FString::Printf(TEXT("Module %d Name"), Module.ModuleIndex), *Module.BoneReference.BoneName.ToString())
99       Вызывает TRACE_ANIM_NODE_VALUE(Output, *FString::Printf(TEXT("Module %d Rotation Offset"), Module.ModuleIndex), ModuleAnimData[Module.ModuleIndex].RotOffset)
100       Вызывает TRACE_ANIM_NODE_VALUE(Output, *FString::Printf(TEXT("Module %d Location Offset"), Module.ModuleIndex), ModuleAnimData[Module.ModuleIndex].LocOffset)
102     Иначе
104       Вызывает TRACE_ANIM_NODE_VALUE(Output, *FString::Printf(TEXT("Module %d Name"), Module.ModuleIndex), *FString::Printf(TEXT("%s (invalid)"), *Module.BoneReference.BoneName.ToString()))
```

<a id="sym-221862"></a>

## FAnimNode_ModularVehicleController::IsValidToEvaluate

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/AnimNode_ModularVehicleController.cpp, строка 110 · function

```
bool FAnimNode_ModularVehicleController::IsValidToEvaluate(const USkeleton * Skeleton,const FBoneContainer & RequiredBones)
```

AST · строки 110–133

```
112 Если (AnimInstanceProxy)
115   Объявляет — const TArray<FModuleAnimationData>& ModuleAnimData = AnimInstanceProxy->GetModuleAnimData();
116   Если (ModuleAnimData.Num() != Modules.Num())
118     Вызывает InitializeBoneReferences(RequiredBones)
123 Перебор — for (const FModuleLookupData& Module : Modules)
126   Если (Module.BoneReference.IsValidToEvaluate(RequiredBones) == true)
128     Возвращает true
132 Возвращает false
```

<a id="sym-221863"></a>

## FAnimNode_ModularVehicleController::InitializeBoneReferences

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/AnimNode_ModularVehicleController.cpp, строка 135 · function

```
void FAnimNode_ModularVehicleController::InitializeBoneReferences(const FBoneContainer & RequiredBones)
```

AST · строки 135–151

```
137 Объявляет — const TArray<FModuleAnimationData>& ModuleAnimData = AnimInstanceProxy->GetModuleAnimData();
138 Объявляет — const int32 NumModules = ModuleAnimData.Num();
139 Вызывает Modules.Empty(NumModules)
141 Цикл — for (int32 ModuleIndex = 0; ModuleIndex < NumModules; ++ModuleIndex)
143   Объявляет — FModuleLookupData* Module = new(Modules)FModuleLookupData();
144   Записывает в Module->ModuleIndex значение ModuleIndex
145   Записывает в Module->BoneReference.BoneName значение ModuleAnimData[ModuleIndex].BoneName
146   Вызывает Module->BoneReference.Initialize(RequiredBones)
150 Вызывает Modules.Sort([](const FModuleLookupData& L, const FModuleLookupData& R) { return L.BoneReference.BoneIndex < R.BoneReference.BoneIndex; })
```

<a id="sym-221864"></a>

## FAnimNode_ModularVehicleController::InitializeBoneReferences::__anon9b22bab90102

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/AnimNode_ModularVehicleController.cpp, строка 150 · function

```
FAnimNode_ModularVehicleController::InitializeBoneReferences::__anon9b22bab90102(const FModuleLookupData& L, const FModuleLookupData& R)
```

Лямбда AST · строки 150–150

```
150 Захват лямбды — []
150 Возвращает L.BoneReference.BoneIndex < R.BoneReference.BoneIndex
```

<a id="sym-221865"></a>

## FAnimNode_ModularVehicleController::Initialize_AnyThread

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/AnimNode_ModularVehicleController.cpp, строка 153 · function

```
void FAnimNode_ModularVehicleController::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

AST · строки 153–158

```
155 Вызывает FAnimNode_SkeletalControlBase::Initialize_AnyThread(Context)
157 Записывает в AnimInstanceProxy значение (FModularVehicleAnimationInstanceProxy*)Context.AnimInstanceProxy
```

<a id="sym-221866"></a>

## FChaosModularVehicleEnginePlugin::StartupModule

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ChaosModularVehicleEnginePlugin.cpp, строка 14 · function

```
void FChaosModularVehicleEnginePlugin::StartupModule()
```

AST · строки 14–19

```
16 Вызывает check(GConfig)
17 Записывает в OnPhysSceneInitHandle значение FPhysicsDelegates::OnPhysSceneInit.AddRaw(this, &FChaosModularVehicleEnginePlugin::PhysSceneInit)
18 Записывает в OnPhysSceneTermHandle значение FPhysicsDelegates::OnPhysSceneTerm.AddRaw(this, &FChaosModularVehicleEnginePlugin::PhysSceneTerm)
```

<a id="sym-221867"></a>

## FChaosModularVehicleEnginePlugin::ShutdownModule

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ChaosModularVehicleEnginePlugin.cpp, строка 21 · function

```
void FChaosModularVehicleEnginePlugin::ShutdownModule()
```

AST · строки 21–25

```
23 Вызывает FPhysicsDelegates::OnPhysSceneInit.Remove(OnPhysSceneInitHandle)
24 Вызывает FPhysicsDelegates::OnPhysSceneTerm.Remove(OnPhysSceneTermHandle)
```

<a id="sym-221868"></a>

## FChaosModularVehicleEnginePlugin::PhysSceneInit

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ChaosModularVehicleEnginePlugin.cpp, строка 27 · function

```
void FChaosModularVehicleEnginePlugin::PhysSceneInit(FPhysScene * PhysScene)
```

AST · строки 27–30

```
29 Операция — new FChaosSimModuleManager(PhysScene)
```

<a id="sym-221869"></a>

## FChaosModularVehicleEnginePlugin::PhysSceneTerm

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ChaosModularVehicleEnginePlugin.cpp, строка 32 · function

```
void FChaosModularVehicleEnginePlugin::PhysSceneTerm(FPhysScene * PhysScene)
```

AST · строки 32–41

```
34 Объявляет — FChaosSimModuleManager* VehicleManager = FChaosSimModuleManager::GetManagerFromScene(PhysScene);
35 Если (VehicleManager != nullptr)
37   Вызывает VehicleManager->DetachFromPhysScene(PhysScene)
38   Операция — delete VehicleManager
39   Записывает в VehicleManager значение nullptr
```

<a id="sym-221870"></a>

## FChaosSimModuleManager::FChaosSimModuleManager

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ChaosSimModuleManager.cpp, строка 19 · function

```
FChaosSimModuleManager::FChaosSimModuleManager(FPhysScene * PhysScene)
```

AST · строки 19–46

```
20 Инициализирует — : Scene(*PhysScene) , AsyncCallback(nullptr) , Timestamp(0)
25 Вызывает check(PhysScene)
27 Если (!GInitialized)
29   Записывает в GInitialized значение true
33   Записывает в OnPostWorldInitializationHandle значение FWorldDelegates::OnPostWorldInitialization.AddStatic(&FChaosSimModuleManager::OnPostWorldInitialization)
34   Записывает в OnWorldCleanupHandle значение FWorldDelegates::OnWorldCleanup.AddStatic(&FChaosSimModuleManager::OnWorldCleanup)
36   Если (!IsRunningDedicatedServer())
38     Вызывает AHUD::OnShowDebugInfo.AddStatic(&FChaosSimModuleManager::OnShowDebugInfo)
42 Вызывает ensure(FChaosSimModuleManager::SceneToModuleManagerMap.Find(PhysScene) == nullptr)
45 Вызывает FChaosSimModuleManager::SceneToModuleManagerMap.Add(PhysScene, this)
```

<a id="sym-221871"></a>

## FChaosSimModuleManager::~FChaosSimModuleManager

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ChaosSimModuleManager.cpp, строка 48 · function

```
FChaosSimModuleManager::~FChaosSimModuleManager()
```

AST · строки 48–54

```
50 Цикл с условием — while (CUVehicles.Num() > 0)
52   Вызывает RemoveVehicle(CUVehicles.Last())
```

<a id="sym-221872"></a>

## FChaosSimModuleManager::OnPostWorldInitialization

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ChaosSimModuleManager.cpp, строка 56 · function

```
void FChaosSimModuleManager::OnPostWorldInitialization(UWorld * InWorld,const UWorld::InitializationValues)
```

AST · строки 56–63

```
58 Объявляет — FChaosSimModuleManager* Manager = FChaosSimModuleManager::GetManagerFromScene(InWorld->GetPhysicsScene());
59 Если (Manager)
61   Вызывает Manager->RegisterCallbacks(InWorld)
```

<a id="sym-221873"></a>

## FChaosSimModuleManager::OnWorldCleanup

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ChaosSimModuleManager.cpp, строка 65 · function

```
void FChaosSimModuleManager::OnWorldCleanup(UWorld * InWorld,bool bSessionEnded,bool bCleanupResources)
```

AST · строки 65–72

```
67 Объявляет — FChaosSimModuleManager* Manager = FChaosSimModuleManager::GetManagerFromScene(InWorld->GetPhysicsScene());
68 Если (Manager)
70   Вызывает Manager->UnregisterCallbacks()
```

<a id="sym-221874"></a>

## FChaosSimModuleManager::OnShowDebugInfo

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ChaosSimModuleManager.cpp, строка 74 · function

```
void FChaosSimModuleManager::OnShowDebugInfo(AHUD * HUD,UCanvas * Canvas,const FDebugDisplayInfo & DisplayInfo,float & YL,float & YPos)
```

AST · строки 74–92

```
76 Объявляет — static const FName NAME_ModularVehicle("ModularVehicle");
77 Если (Canvas && HUD->ShouldDisplayDebug(NAME_ModularVehicle))
79   Если (FChaosSimModuleManager* Manager = FChaosSimModuleManager::GetManagerFromScene(HUD->GetWorld()->GetPhysicsScene()))
81     Объявляет — int ShowVehicleIndex = 0;
82     Если (!Manager->CUVehicles.IsEmpty())
84       Объявляет — TStrongObjectPtr<UModularVehicleBaseComponent> StrongPtr = Manager->CUVehicles[ShowVehicleIndex].Pin();
85       Если (StrongPtr.IsValid())
87         Вызывает StrongPtr->ShowDebugInfo(HUD, Canvas, DisplayInfo, YL, YPos)
```

<a id="sym-221875"></a>

## FChaosSimModuleManager::DetachFromPhysScene

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ChaosSimModuleManager.cpp, строка 94 · function

```
void FChaosSimModuleManager::DetachFromPhysScene(FPhysScene * PhysScene)
```

AST · строки 94–102

```
96 Если (AsyncCallback)
98   Вызывает UnregisterCallbacks()
101 Вызывает FChaosSimModuleManager::SceneToModuleManagerMap.Remove(PhysScene)
```

<a id="sym-221876"></a>

## FChaosSimModuleManager::OnNetDriverCreated

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ChaosSimModuleManager.cpp, строка 104 · function

```
void FChaosSimModuleManager::OnNetDriverCreated(UWorld * InWorld,UNetDriver * InNetDriver)
```

AST · строки 104–117

```
106 Если (InNetDriver)
108   Если (UE::Net::FNetTokenStore* TokenStore = InNetDriver->GetNetTokenStore())
110     Вызывает RegisterNetTokenDataStores(InNetDriver)
112   Иначе
114     Вызывает InNetDriver->OnNetTokenStoreReady().AddRaw(this,&FChaosSimModuleManager::RegisterNetTokenDataStores)
```

<a id="sym-221877"></a>

## FChaosSimModuleManager::RegisterNetTokenDataStores

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ChaosSimModuleManager.cpp, строка 119 · function

```
void FChaosSimModuleManager::RegisterNetTokenDataStores(UNetDriver * InNetDriver)
```

AST · строки 119–137

```
121 Если (InNetDriver)
123   Если (UE::Net::FNetTokenStore* TokenStore = InNetDriver->GetNetTokenStore())
125     Операция — typedef UE::Net::TStructNetTokenDataStore<FModuleInputNetTokenData> FModuleInputNetTokenStore;
126     Операция — typedef UE::Net::TStructNetTokenDataStore<FNetworkModularVehicleStateNetTokenData> FNetworkModularVehicleStateNetTokenStore;
127     Если (!TokenStore->GetDataStore<FModuleInputNetTokenStore>())
129       Вызывает TokenStore->CreateAndRegisterDataStore<FModuleInputNetTokenStore>()
131     Если (!TokenStore->GetDataStore<FNetworkModularVehicleStateNetTokenStore>())
133       Вызывает TokenStore->CreateAndRegisterDataStore<FNetworkModularVehicleStateNetTokenStore>()
```

<a id="sym-221878"></a>

## FChaosSimModuleManager::RegisterCallbacks

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ChaosSimModuleManager.cpp, строка 139 · function

```
void FChaosSimModuleManager::RegisterCallbacks(UWorld * InWorld)
```

AST · строки 139–153

```
141 Записывает в OnNetDriverCreatedHandle значение FWorldDelegates::OnNetDriverCreated.AddRaw(this, &FChaosSimModuleManager::OnNetDriverCreated)
142 Записывает в OnPhysScenePreTickHandle значение Scene.OnPhysScenePreTick.AddRaw(this, &FChaosSimModuleManager::Update)
143 Записывает в OnPhysScenePostTickHandle значение Scene.OnPhysScenePostTick.AddRaw(this, &FChaosSimModuleManager::PostUpdate)
146 Вызывает check(AsyncCallback == nullptr)
147 Записывает в AsyncCallback значение Scene.GetSolver()->CreateAndRegisterSimCallbackObject_External<FChaosSimModuleManagerAsyncCallback>()
149 Если (FNetworkPhysicsCallback* SolverCallback = static_cast<FNetworkPhysicsCallback*>(Scene.GetSolver()->GetRewindCallback()))
151   Вызывает SolverCallback->InjectInputsExternal.AddRaw(this, &FChaosSimModuleManager::InjectInputs_External)
```

<a id="sym-221879"></a>

## FChaosSimModuleManager::UnregisterCallbacks

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ChaosSimModuleManager.cpp, строка 155 · function

```
void FChaosSimModuleManager::UnregisterCallbacks()
```

AST · строки 155–167

```
157 Вызывает Scene.OnPhysScenePreTick.Remove(OnPhysScenePreTickHandle)
158 Вызывает Scene.OnPhysScenePostTick.Remove(OnPhysScenePostTickHandle)
159 Вызывает FWorldDelegates::OnNetDriverCreated.Remove(OnNetDriverCreatedHandle)
161 Если (AsyncCallback)
163   Вызывает Scene.GetSolver()->UnregisterAndFreeSimCallbackObject_External(AsyncCallback)
164   Записывает в AsyncCallback значение nullptr
```

<a id="sym-221880"></a>

## FChaosSimModuleManager::GetManagerFromScene

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ChaosSimModuleManager.cpp, строка 169 · function

```
FChaosSimModuleManager * FChaosSimModuleManager::GetManagerFromScene(FPhysScene * PhysScene)
```

AST · строки 169–178

```
171 Объявляет — FChaosSimModuleManager* Manager = nullptr;
172 Объявляет — FChaosSimModuleManager** ManagerPtr = SceneToModuleManagerMap.Find(PhysScene);
173 Если (ManagerPtr != nullptr)
175   Записывает в Manager значение *ManagerPtr
177 Возвращает Manager
```

<a id="sym-221881"></a>

## FChaosSimModuleManager::AddVehicle

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ChaosSimModuleManager.cpp, строка 180 · function

```
void FChaosSimModuleManager::AddVehicle(TWeakObjectPtr<UModularVehicleBaseComponent> Vehicle)
```

AST · строки 180–185

```
182 Вызывает check(Vehicle != NULL)
183 Вызывает check(AsyncCallback)
184 Вызывает CUVehicles.Add(Vehicle)
```

<a id="sym-221882"></a>

## FChaosSimModuleManager::RemoveVehicle

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ChaosSimModuleManager.cpp, строка 187 · function

```
void FChaosSimModuleManager::RemoveVehicle(TWeakObjectPtr<UModularVehicleBaseComponent> Vehicle)
```

AST · строки 187–193

```
189 Если (Vehicle != nullptr)
191   Вызывает CUVehicles.Remove(Vehicle)
```

<a id="sym-221883"></a>

## FChaosSimModuleManager::ScenePreTick

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ChaosSimModuleManager.cpp, строка 195 · function

```
void FChaosSimModuleManager::ScenePreTick(FPhysScene * PhysScene,float DeltaTime)
```

AST · строки 195–205

```
197 Перебор — for (TWeakObjectPtr<UModularVehicleBaseComponent>& Vehicle : CUVehicles)
199   Объявляет — TStrongObjectPtr<UModularVehicleBaseComponent> StrongPtr = Vehicle.Pin();
200   Если (StrongPtr.IsValid())
202     Вызывает StrongPtr->PreTickGT(DeltaTime)
```

<a id="sym-221884"></a>

## FChaosSimModuleManager::Update

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ChaosSimModuleManager.cpp, строка 207 · function

```
void FChaosSimModuleManager::Update(FPhysScene * PhysScene,float DeltaTime)
```

AST · строки 207–229

```
209 Объявляет — UWorld* World = Scene.GetOwningWorld();
211 Записывает в SubStepCount значение 0
213 Вызывает ScenePreTick(PhysScene, DeltaTime)
215 Если (World)
217   Объявляет — FChaosSimModuleManagerAsyncInput* AsyncInput = AsyncCallback->GetProducerInputData_External();
219   Перебор — for (TWeakObjectPtr<UModularVehicleBaseComponent>& Vehicle : CUVehicles)
221     Объявляет — TStrongObjectPtr<UModularVehicleBaseComponent> StrongPtr = Vehicle.Pin();
222     Если (StrongPtr.IsValid())
224       Вызывает StrongPtr->Update(DeltaTime)
225       Вызывает StrongPtr->FinalizeSimCallbackData(*AsyncInput)
```

<a id="sym-221885"></a>

## FChaosSimModuleManager::PostUpdate

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ChaosSimModuleManager.cpp, строка 232 · function

```
void FChaosSimModuleManager::PostUpdate(FChaosScene * PhysScene)
```

AST · строки 232–244

```
234 Вызывает ParallelUpdateVehicles()
236 Перебор — for (TWeakObjectPtr<UModularVehicleBaseComponent>& Vehicle : CUVehicles)
238   Объявляет — TStrongObjectPtr<UModularVehicleBaseComponent> StrongPtr = Vehicle.Pin();
239   Если (StrongPtr.IsValid())
241     Вызывает StrongPtr->PostUpdate()
```

<a id="sym-221886"></a>

## FChaosSimModuleManager::InjectInputs_External

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ChaosSimModuleManager.cpp, строка 246 · function

```
void FChaosSimModuleManager::InjectInputs_External(int32 PhysicsStep,int32 NumSteps)
```

AST · строки 246–272

```
248 Объявляет — UWorld* World = Scene.GetOwningWorld();
249 Если (IsValid(World) == false)
251   Завершает вызов без значения
253 Объявляет — FChaosSimModuleManagerAsyncInput* AsyncInput = AsyncCallback->GetProducerInputData_External();
254 Вызывает check(AsyncInput)
256 Вызывает AsyncInput->Reset()
257 Вызывает AsyncInput->VehicleInputs.Reserve(CUVehicles.Num())
258 Записывает в AsyncInput->World значение World
259 Записывает в AsyncInput->Timestamp значение Timestamp
260 Операция — ++Timestamp
262 Перебор — for (TWeakObjectPtr<UModularVehicleBaseComponent>& Vehicle : CUVehicles)
264   Объявляет — TStrongObjectPtr<UModularVehicleBaseComponent> StrongPtr = Vehicle.Pin();
265   Если (StrongPtr.IsValid())
267     Объявляет — TUniquePtr<FModularVehicleAsyncInput> CurInput = MakeUnique<FModularVehicleAsyncInput>();
268     Вызывает AsyncInput->VehicleInputs.Add(MoveTemp(CurInput))
269     Вызывает StrongPtr->ProduceInput(PhysicsStep, NumSteps, AsyncInput->VehicleInputs.Last().Get())
```

<a id="sym-221887"></a>

## FSimModuleOutputRecord::ConsumeOutput

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ChaosSimModuleManager.cpp, строка 274 · function

```
void FSimModuleOutputRecord::ConsumeOutput(Chaos::TSimCallbackOutputHandle<FChaosSimModuleManagerAsyncOutput> && Output)
```

AST · строки 274–289

```
276 Если (!CachedOutput_0)
278   Записывает в CachedOutput_0 значение MoveTemp(Output)
280 Иначе
280   Если (!CachedOutput_1)
282     Записывает в CachedOutput_1 значение MoveTemp(Output)
284   Иначе
286     Записывает в (bPreviousOutputIs0 ? CachedOutput_0 : CachedOutput_1) значение MoveTemp(Output)
287     Записывает в bPreviousOutputIs0 значение !bPreviousOutputIs0
```

<a id="sym-221888"></a>

## FSimModuleOutputRecord::GetPreviousOutput

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ChaosSimModuleManager.cpp, строка 291 · function

```
FChaosSimModuleManagerAsyncOutput * FSimModuleOutputRecord::GetPreviousOutput()
```

AST · строки 291–302

```
293 Если (CachedOutput_0 && bPreviousOutputIs0)
295   Возвращает CachedOutput_0.Get()
297 Если (CachedOutput_1 && !bPreviousOutputIs0)
299   Возвращает CachedOutput_1.Get()
301 Возвращает nullptr
```

<a id="sym-221889"></a>

## FSimModuleOutputRecord::GetNextOutput

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ChaosSimModuleManager.cpp, строка 304 · function

```
FChaosSimModuleManagerAsyncOutput * FSimModuleOutputRecord::GetNextOutput()
```

AST · строки 304–315

```
306 Если (CachedOutput_1 && bPreviousOutputIs0)
308   Возвращает CachedOutput_1.Get()
310 Если (CachedOutput_0 && !bPreviousOutputIs0)
312   Возвращает CachedOutput_0.Get()
314 Возвращает nullptr
```

<a id="sym-221890"></a>

## FSimModuleOutputRecord::GetPreviousOutput

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ChaosSimModuleManager.cpp, строка 317 · function

```
const FChaosSimModuleManagerAsyncOutput * FSimModuleOutputRecord::GetPreviousOutput() const
```

AST · строки 317–328

```
319 Если (CachedOutput_0 && bPreviousOutputIs0)
321   Возвращает CachedOutput_0.Get()
323 Если (CachedOutput_1 && !bPreviousOutputIs0)
325   Возвращает CachedOutput_1.Get()
327 Возвращает nullptr
```

<a id="sym-221891"></a>

## FSimModuleOutputRecord::GetNextOutput

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ChaosSimModuleManager.cpp, строка 330 · function

```
const FChaosSimModuleManagerAsyncOutput * FSimModuleOutputRecord::GetNextOutput() const
```

AST · строки 330–341

```
332 Если (CachedOutput_1 && bPreviousOutputIs0)
334   Возвращает CachedOutput_1.Get()
336 Если (CachedOutput_0 && !bPreviousOutputIs0)
338   Возвращает CachedOutput_0.Get()
340 Возвращает nullptr
```

<a id="sym-221892"></a>

## FSimModuleOutputRecord::GetLatestOutputStartTime

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ChaosSimModuleManager.cpp, строка 343 · function

```
double FSimModuleOutputRecord::GetLatestOutputStartTime() const
```

AST · строки 343–355

```
345 Объявляет — double LatestOutputStartTime = -DBL_MAX;
346 Если (CachedOutput_0 && CachedOutput_1)
348   Записывает в LatestOutputStartTime значение (bPreviousOutputIs0 ? CachedOutput_1 : CachedOutput_0)->InternalTime
350 Иначе
350   Если (CachedOutput_0)
352     Записывает в LatestOutputStartTime значение CachedOutput_0->InternalTime
354 Возвращает LatestOutputStartTime
```

<a id="sym-221893"></a>

## FSimModuleOutputRecord::GetInterpolationFactor

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ChaosSimModuleManager.cpp, строка 357 · function

```
double FSimModuleOutputRecord::GetInterpolationFactor(double AtInternalTime) const
```

AST · строки 357–371

```
359 Объявляет — const FChaosSimModuleManagerAsyncOutput* PreviousOutput = GetPreviousOutput();
360 Объявляет — const FChaosSimModuleManagerAsyncOutput* NextOutput = GetNextOutput();
361 Объявляет — double Alpha = 0.f;
362 Если (NextOutput)
364   Объявляет — const double Denom = NextOutput->InternalTime - PreviousOutput->InternalTime;
365   Если (Denom > SMALL_NUMBER)
367     Записывает в Alpha значение FMath::Clamp((AtInternalTime - PreviousOutput->InternalTime) / Denom, 0.0f, 1.0f)
370 Возвращает Alpha
```

<a id="sym-221894"></a>

## FSimModuleOutputRecord::Clear

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ChaosSimModuleManager.cpp, строка 373 · function

```
void FSimModuleOutputRecord::Clear()
```

AST · строки 373–378

```
375 Записывает в CachedOutput_0 значение Chaos::TSimCallbackOutputHandle<FChaosSimModuleManagerAsyncOutput>()
376 Записывает в CachedOutput_1 значение Chaos::TSimCallbackOutputHandle<FChaosSimModuleManagerAsyncOutput>()
377 Записывает в bPreviousOutputIs0 значение true
```

<a id="sym-221895"></a>

## FChaosSimModuleManager::ParallelUpdateVehicles

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ChaosSimModuleManager.cpp, строка 380 · function

```
void FChaosSimModuleManager::ParallelUpdateVehicles()
```

AST · строки 380–461

```
382 Если (AsyncCallback == nullptr || AsyncCallback->GetSolver() == nullptr)
384   Вызывает UE_LOG(LogModularVehicleSim, Warning, TEXT("ParallelUpdateVehicles: skipping update because %s is null"), (AsyncCallback == nullptr) ? TEXT("AsyncCallback") : TEXT("AsyncCallback->GetSolver()"))
387   Завершает вызов без значения
391 Объявляет — const double ResultsTime = AsyncCallback->GetSolver()->GetPhysicsResultsTime_External();
392 Объявляет — const double AsyncDt = AsyncCallback->GetSolver()->GetAsyncDeltaTime();
394 Объявляет — TArray<Chaos::FCreatedModules> CombinedNewlyCreatedModuleGuids;
395 Объявляет — Chaos::FCreatedModules ModulesEventData;
396 Вызывает CombinedNewlyCreatedModuleGuids.Init(ModulesEventData, CUVehicles.Num())
401 Объявляет — const double LatestOutputResultsTime = OutputRecord.GetLatestOutputStartTime() + AsyncDt;
402 Если (ResultsTime > LatestOutputResultsTime)
404   Объявляет — Chaos::TSimCallbackOutputHandle<FChaosSimModuleManagerAsyncOutput> NextAsyncOutput;
405   Цикл с условием — while ((NextAsyncOutput = AsyncCallback->PopOutputData_External()))
408     Цикл — for (int32 VehicleIdx = 0; VehicleIdx < NextAsyncOutput->VehicleOutputs.Num(); ++VehicleIdx)
410       Если (NextAsyncOutput->VehicleOutputs[VehicleIdx] == nullptr)
412         Переходит к следующей итерации — continue;
414       Объявляет — TArray<Chaos::FCreatedModule>& NewlyCreatedModuleGuids = NextAsyncOutput->VehicleOutputs[VehicleIdx]->VehicleSimOutput.NewlyCreatedModuleGuids;
415       Если (NewlyCreatedModuleGuids.Num() > 0 && VehicleIdx < CombinedNewlyCreatedModuleGuids.Num())
417         Вызывает CombinedNewlyCreatedModuleGuids[VehicleIdx].ModuleEvents.Append(NewlyCreatedModuleGuids)
420     Вызывает OutputRecord.ConsumeOutput(MoveTemp(NextAsyncOutput))
424 Объявляет — FChaosSimModuleManagerAsyncOutput* PreviousOutput = OutputRecord.GetPreviousOutput();
425 Объявляет — FChaosSimModuleManagerAsyncOutput* NextOutput = OutputRecord.GetNextOutput();
426 Объявляет — UWorld* World = Scene.GetOwningWorld();
427 Объявляет — FChaosSimModuleManagerAsyncInput* AsyncInput = AsyncCallback->GetProducerInputData_External();
428 Если (World && PreviousOutput && AsyncInput)
432   Объявляет — const double InterpolationBaseTime = ResultsTime - AsyncDt;
433   Объявляет — float Alpha = OutputRecord.GetInterpolationFactor(InterpolationBaseTime);
435   Перебор — for (TWeakObjectPtr<UModularVehicleBaseComponent>& Vehicle : CUVehicles)
437     Объявляет — TStrongObjectPtr<UModularVehicleBaseComponent> StrongPtr = Vehicle.Pin();
438     Если (StrongPtr.IsValid())
440       Вызывает StrongPtr->SetCurrentAsyncData(PreviousOutput, NextOutput, Alpha, Timestamp)
445 Объявляет — bool ForceSingleThread = !GSimModuleDebugParams.EnableMultithreading;
447 Объявляет — const TArray<TWeakObjectPtr<UModularVehicleBaseComponent>>& AwakeVehiclesBatch = CUVehicles;
448 Объявляет — const TArray<Chaos::FCreatedModules>& ModuleEvents = CombinedNewlyCreatedModuleGuids;
449 Объявляет — auto LambdaParallelUpdate2 = [&AwakeVehiclesBatch, &ModuleEvents](int32 Idx) { TWeakObjectPtr<UModularVehicleBaseComponent> Vehicle = AwakeVehiclesBatch[Idx]; TStrongObjectPtr<UModularVehicleBaseComponent> StrongPtr = Vehicle.Pin(); if (StrongPtr.IsValid()) { StrongPtr->ParallelUpdate(ModuleEvents[Idx]); // gets output state from PT } };
459 Вызывает ParallelFor(AwakeVehiclesBatch.Num(), LambdaParallelUpdate2, ForceSingleThread)
```

<a id="sym-221896"></a>

## FChaosSimModuleManager::ParallelUpdateVehicles::__anon84b45b6f0102

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ChaosSimModuleManager.cpp, строка 450 · function

```
FChaosSimModuleManager::ParallelUpdateVehicles::__anon84b45b6f0102(int32 Idx)
```

Лямбда AST · строки 450–457

```
449 Захват лямбды — [&AwakeVehiclesBatch, &ModuleEvents]
451 Объявляет — TWeakObjectPtr<UModularVehicleBaseComponent> Vehicle = AwakeVehiclesBatch[Idx];
452 Объявляет — TStrongObjectPtr<UModularVehicleBaseComponent> StrongPtr = Vehicle.Pin();
453 Если (StrongPtr.IsValid())
455   Вызывает StrongPtr->ParallelUpdate(ModuleEvents[Idx])
```

<a id="sym-221897"></a>

## UE_NET_IMPLEMENT_NAMED_NETTOKEN_STRUCT_SERIALIZERS

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ChaosSimModuleManagerAsyncCallback.cpp, строка 36 · function

```
ModuleInputNetTokenData UE_NET_IMPLEMENT_NAMED_NETTOKEN_STRUCT_SERIALIZERS(NetworkModularVehicleStateNetTokenData)
```

Границы Ctags · строки 36–42

```
40 Объявляет — const static FLazyName StaticName("FChaosSimModuleManagerAsyncCallback");
41 Возвращает StaticName
```

<a id="sym-221898"></a>

## FChaosSimModuleManagerAsyncCallback::ProcessInputs_Internal

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ChaosSimModuleManagerAsyncCallback.cpp, строка 48 · function

```
void FChaosSimModuleManagerAsyncCallback::ProcessInputs_Internal(int32 PhysicsStep)
```

AST · строки 48–60

```
50 Объявляет — const FChaosSimModuleManagerAsyncInput* AsyncInput = GetConsumerInput_Internal();
51 Если (AsyncInput == nullptr)
53   Завершает вызов без значения
56 Перебор — for (const TUniquePtr<FModularVehicleAsyncInput>& VehicleInput : AsyncInput->VehicleInputs)
58   Вызывает VehicleInput->ProcessInputs()
```

<a id="sym-221899"></a>

## FChaosSimModuleManagerAsyncCallback::OnPreSimulate_Internal

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ChaosSimModuleManagerAsyncCallback.cpp, строка 65 · function

```
void FChaosSimModuleManagerAsyncCallback::OnPreSimulate_Internal()
```

AST · строки 65–129

```
67 Объявляет — using namespace Chaos;
69 Вызывает SCOPE_CYCLE_COUNTER(STAT_AsyncCallback_OnPreSimulate)
71 Объявляет — float DeltaTime = GetDeltaTime_Internal();
72 Объявляет — float SimTime = GetSimTime_Internal();
74 Объявляет — const FChaosSimModuleManagerAsyncInput* Input = GetConsumerInput_Internal();
75 Если (Input == nullptr)
77   Завершает вызов без значения
80 Объявляет — const int32 NumVehicles = Input->VehicleInputs.Num();
82 Объявляет — UWorld* World = Input->World.Get();
83 Если (World == nullptr || NumVehicles == 0)
86   Завершает вызов без значения
89 Объявляет — Chaos::FPhysicsSolver* PhysicsSolver = static_cast<Chaos::FPhysicsSolver*>(GetSolver());
90 Если (PhysicsSolver == nullptr)
92   Завершает вызов без значения
95 Объявляет — FChaosSimModuleManagerAsyncOutput& Output = GetProducerOutputData_Internal();
96 Вызывает Output.VehicleOutputs.AddDefaulted(NumVehicles)
97 Записывает в Output.Timestamp значение Input->Timestamp
99 Объявляет — const TArray<TUniquePtr<FModularVehicleAsyncInput>>& InputVehiclesBatch = Input->VehicleInputs;
100 Объявляет — TArray<TUniquePtr<FModularVehicleAsyncOutput>>& OutputVehiclesBatch = Output.VehicleOutputs;
103 Объявляет — auto LambdaParallelUpdate = [World, DeltaTime, SimTime, &InputVehiclesBatch, &OutputVehiclesBatch](int32 Idx) { QUICK_SCOPE_CYCLE_COUNTER(Stat_LambdaParallelUpdate); const FModularVehicleAsyncInput& VehicleInput = *InputVehiclesBatch[Idx]; if (VehicleInput.Proxy == nullptr) { return; } bool bWake = false; OutputVehiclesBatch[Idx] = VehicleInput.Simulate(World, DeltaTime, SimTime, bWake); OutputVehiclesBatch[Idx]->Vehicle = VehicleInput.GetVehicle(); };
118 Объявляет — bool ForceSingleThread = !GSimModuleDebugParams.EnableMultithreading;
119 Вызывает PhysicsParallelFor(OutputVehiclesBatch.Num(), LambdaParallelUpdate, ForceSingleThread)
122 Перебор — for (const TUniquePtr<FModularVehicleAsyncInput>& VehicleInput : InputVehiclesBatch)
124   Если (VehicleInput.IsValid())
126     Вызывает VehicleInput->ApplyDeferredForces()
```

<a id="sym-221900"></a>

## FChaosSimModuleManagerAsyncCallback::OnPreSimulate_Internal::__anon6c2fda9a0102

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ChaosSimModuleManagerAsyncCallback.cpp, строка 104 · function

```
FChaosSimModuleManagerAsyncCallback::OnPreSimulate_Internal::__anon6c2fda9a0102(int32 Idx)
```

Лямбда AST · строки 104–116

```
103 Захват лямбды — [World, DeltaTime, SimTime, &InputVehiclesBatch, &OutputVehiclesBatch]
105 Вызывает QUICK_SCOPE_CYCLE_COUNTER(Stat_LambdaParallelUpdate)
106 Объявляет — const FModularVehicleAsyncInput& VehicleInput = *InputVehiclesBatch[Idx];
108 Если (VehicleInput.Proxy == nullptr)
110   Завершает вызов без значения
113 Объявляет — bool bWake = false;
114 Записывает в OutputVehiclesBatch[Idx] значение VehicleInput.Simulate(World, DeltaTime, SimTime, bWake)
115 Записывает в OutputVehiclesBatch[Idx]->Vehicle значение VehicleInput.GetVehicle()
```

<a id="sym-221901"></a>

## FChaosSimModuleManagerAsyncCallback::OnContactModification_Internal

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ChaosSimModuleManagerAsyncCallback.cpp, строка 134 · function

```
void FChaosSimModuleManagerAsyncCallback::OnContactModification_Internal(Chaos::FCollisionContactModifier & Modifications)
```

AST · строки 134–183

```
136 Объявляет — using namespace Chaos;
138 Вызывает SCOPE_CYCLE_COUNTER(STAT_AsyncCallback_OnContactModification)
140 Объявляет — float DeltaTime = GetDeltaTime_Internal();
141 Объявляет — float SimTime = GetSimTime_Internal();
143 Объявляет — const FChaosSimModuleManagerAsyncInput* Input = GetConsumerInput_Internal();
144 Если (Input == nullptr)
146   Завершает вызов без значения
149 Объявляет — const int32 NumVehicles = Input->VehicleInputs.Num();
151 Объявляет — UWorld* World = Input->World.Get();
152 Если (World == nullptr || NumVehicles == 0)
155   Завершает вызов без значения
158 Объявляет — Chaos::FPhysicsSolver* PhysicsSolver = static_cast<Chaos::FPhysicsSolver*>(GetSolver());
159 Если (PhysicsSolver == nullptr)
161   Завершает вызов без значения
164 Объявляет — const TArray<TUniquePtr<FModularVehicleAsyncInput>>& InputVehiclesBatch = Input->VehicleInputs;
167 Объявляет — auto LambdaParallelUpdate = [&Modifications, &InputVehiclesBatch](int32 Idx) { const FModularVehicleAsyncInput& VehicleInput = *InputVehiclesBatch[Idx]; if (VehicleInput.Proxy == nullptr) { return; } bool bWake = false; VehicleInput.OnContactModification(Modifications); };
181 Объявляет — bool ForceSingleThread = !GSimModuleDebugParams.EnableMultithreading;
182 Вызывает PhysicsParallelFor(InputVehiclesBatch.Num(), LambdaParallelUpdate, ForceSingleThread)
```

<a id="sym-221902"></a>

## FChaosSimModuleManagerAsyncCallback::OnContactModification_Internal::__anon6c2fda9a0202

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ChaosSimModuleManagerAsyncCallback.cpp, строка 168 · function

```
FChaosSimModuleManagerAsyncCallback::OnContactModification_Internal::__anon6c2fda9a0202(int32 Idx)
```

Лямбда AST · строки 168–179

```
167 Захват лямбды — [&Modifications, &InputVehiclesBatch]
169 Объявляет — const FModularVehicleAsyncInput& VehicleInput = *InputVehiclesBatch[Idx];
171 Если (VehicleInput.Proxy == nullptr)
173   Завершает вызов без значения
176 Объявляет — bool bWake = false;
177 Вызывает VehicleInput.OnContactModification(Modifications)
```

<a id="sym-221903"></a>

## FModularVehicleAsyncInput::Simulate

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ChaosSimModuleManagerAsyncCallback.cpp, строка 186 · function

```
TUniquePtr<FModularVehicleAsyncOutput> FModularVehicleAsyncInput::Simulate(UWorld * World,const float DeltaSeconds,const float TotalSeconds,bool & bWakeOut) const
```

AST · строки 186–225

```
188 Вызывает QUICK_SCOPE_CYCLE_COUNTER(Stat_FModularVehicleAsyncInput_Simulate)
189 Объявляет — TUniquePtr<FModularVehicleAsyncOutput> Output = MakeUnique<FModularVehicleAsyncOutput>();
192 Если (Proxy == nullptr)
194   Возвращает Output
197 Если (Vehicle)
199   Если (FModularVehicleSimulation* Sim = Vehicle->VehicleSimulationPT.Get())
202     Вызывает Sim->Simulate(World, DeltaSeconds, *this, *Output.Get(), Proxy)
204     Объявляет — Chaos::FPhysicsSolver* Solver = Proxy->GetSolver<Chaos::FPhysicsSolver>();
205     Если (Solver && Solver->GetEvolution())
207       Если (!Solver->GetEvolution()->IsResimming())
209         Объявляет — FModularVehicleAsyncOutput& OutputData = *Output.Get();
210         Вызывает Sim->FillOutputState(OutputData)
213     Иначе
215       Объявляет — FModularVehicleAsyncOutput& OutputData = *Output.Get();
216       Вызывает Sim->FillOutputState(OutputData)
222 Записывает в Output->bValid значение true
224 Возвращает MoveTemp(Output)
```

<a id="sym-221904"></a>

## FModularVehicleAsyncInput::OnContactModification

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ChaosSimModuleManagerAsyncCallback.cpp, строка 227 · function

```
void FModularVehicleAsyncInput::OnContactModification(Chaos::FCollisionContactModifier & Modifications) const
```

AST · строки 227–233

```
229 Если (Vehicle && Vehicle->VehicleSimulationPT)
231   Вызывает Vehicle->VehicleSimulationPT->OnContactModification(Modifications, Proxy)
```

<a id="sym-221905"></a>

## FModularVehicleAsyncInput::ApplyDeferredForces

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ChaosSimModuleManagerAsyncCallback.cpp, строка 235 · function

```
void FModularVehicleAsyncInput::ApplyDeferredForces() const
```

AST · строки 235–242

```
237 Если (Vehicle && Proxy && Vehicle->VehicleSimulationPT)
239   Вызывает Vehicle->VehicleSimulationPT->ApplyDeferredForces(Proxy)
```

<a id="sym-221906"></a>

## FModularVehicleAsyncInput::ProcessInputs

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ChaosSimModuleManagerAsyncCallback.cpp, строка 244 · function

```
void FModularVehicleAsyncInput::ProcessInputs()
```

AST · строки 244–279

```
246 Если (!GetVehicle())
248   Завершает вызов без значения
251 Если (!GetVehicle()->VehicleSimulationPT)
253   Завершает вызов без значения
256 Объявляет — FModularVehicleSimulation* VehicleSim = GetVehicle()->VehicleSimulationPT.Get();
258 Если (VehicleSim == nullptr || !GetVehicle()->bUsingNetworkPhysicsPrediction || GetVehicle()->GetWorld() == nullptr)
260   Завершает вызов без значения
262 Объявляет — bool bIsResimming = false;
263 Если (FPhysScene* PhysScene = GetVehicle()->GetWorld()->GetPhysicsScene())
265   Если (Chaos::FPhysicsSolver* LocalSolver = PhysScene->GetSolver())
267     Записывает в bIsResimming значение LocalSolver->GetEvolution()->IsResimming()
271 Если (bIsLocallyControlled && !bIsResimming)
273   Записывает в VehicleSim->VehicleInputs значение PhysicsInputs.NetworkInputs.VehicleInputs
275 Иначе
277   Записывает в PhysicsInputs.NetworkInputs.VehicleInputs значение VehicleSim->VehicleInputs
```

<a id="sym-221907"></a>

## FNetworkModularVehicleInputs::NetSerialize

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ChaosSimModuleManagerAsyncCallback.cpp, строка 281 · function

```
bool FNetworkModularVehicleInputs::NetSerialize(FArchive & Ar,class UPackageMap * Map,bool & bOutSuccess)
```

AST · строки 281–348

```
283 Объявляет — static FNetworkModularVehicleInputs LocalDefaultDeltaSource;
284 Объявляет — EModuleInputQuantizationType InputQuantizationType = EModuleInputQuantizationType::Default_16Bits;
285 Если (const UModularVehicleBaseComponent* ModularVehicleBaseComponent = Cast<UModularVehicleBaseComponent>(ImplementationComponent.Get()))
287   Записывает в InputQuantizationType значение ModularVehicleBaseComponent->InputQuantizationType
291 Если (bIsUsingDeltaSerialization && !DeltaSourceData)
293   Записывает в DeltaSourceData значение &LocalDefaultDeltaSource
296 Вызывает FNetworkPhysicsData::SerializeFrames(Ar)
298 Вызывает Ar.SerializeBits(&VehicleInputs.Reverse, 1)
299 Вызывает Ar.SerializeBits(&VehicleInputs.KeepAwake, 1)
300 Записывает в bOutSuccess значение true
301 Объявляет — FNetworkModularVehicleInputs* DeltaSource = static_cast<FNetworkModularVehicleInputs*>(DeltaSourceData);
302 Если (ChaosModularVehicleCVars::bEnableInputReducedBandwidth && bIsUsingDeltaSerialization && DeltaSource)
304   Объявляет — using namespace UE::Net;
305   Записывает в bOutSuccess значение true
307   Объявляет — TArray<FModuleInputValue>& InputValues = VehicleInputs.Container.AccessInputValues();
308   Объявляет — const TArray<FModuleInputValue>& PreviousInputValues = DeltaSource->VehicleInputs.Container.AccessInputValues();
310   Объявляет — FModuleInputNetTokenData InputStateData;
311   Вызывает InputStateData.Init(InputValues)
312   Объявляет — const bool bNetTokenSuccess = TStructNetTokenDataStoreHelper<FModuleInputNetTokenData>::NetSerializeAndExportToken(Ar,Map,InputStateData);
313   Если (!bNetTokenSuccess)
315     Записывает в bOutSuccess значение false
316     Возвращает bOutSuccess
319   Объявляет — uint32 Number = InputStateData.Types.Num();
320   Если (Ar.IsLoading())
322     Вызывает InputValues.SetNum(Number)
325   Цикл — for (uint32 I = 0; I < Number; I++)
327     Вызывает InputValues[I].ConvertToType(static_cast<EModuleInputValueType>(InputStateData.Types[I]))
328     Вызывает InputValues[I].SetApplyInputDecay(InputStateData.DecayValues[I])
329     Если (PreviousInputValues.Num() == InputValues.Num())
331       Вызывает InputValues[I].DeltaNetSerialize(Ar, Map, bOutSuccess, PreviousInputValues[I], InputQuantizationType)
333     Иначе
335       Записывает в bOutSuccess значение false
337       Вызывает InputValues[I].DeltaNetSerialize(Ar, Map, bOutSuccess, InputValues[I], InputQuantizationType)
342 Иначе
344   Вызывает VehicleInputs.Container.Serialize(Ar, Map, bOutSuccess, InputQuantizationType)
347 Возвращает bOutSuccess
```

<a id="sym-221908"></a>

## FNetworkModularVehicleInputs::ApplyData

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ChaosSimModuleManagerAsyncCallback.cpp, строка 350 · function

```
void FNetworkModularVehicleInputs::ApplyData(UActorComponent * NetworkComponent) const
```

AST · строки 350–362

```
352 Если (GSimModuleDebugParams.EnableNetworkStateData)
354   Если (UModularVehicleBaseComponent* ModularBaseComponent = Cast<UModularVehicleBaseComponent>(NetworkComponent))
356     Если (FModularVehicleSimulation* VehicleSimulation = ModularBaseComponent->VehicleSimulationPT.Get())
358       Записывает в VehicleSimulation->VehicleInputs значение VehicleInputs
```

<a id="sym-221909"></a>

## FNetworkModularVehicleInputs::BuildData

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ChaosSimModuleManagerAsyncCallback.cpp, строка 364 · function

```
void FNetworkModularVehicleInputs::BuildData(const UActorComponent * NetworkComponent)
```

AST · строки 364–376

```
366 Если (GSimModuleDebugParams.EnableNetworkStateData)
368   Если (const UModularVehicleBaseComponent* ModularBaseComponent = Cast<const UModularVehicleBaseComponent>(NetworkComponent))
370     Если (const FModularVehicleSimulation* VehicleSimulation = ModularBaseComponent->VehicleSimulationPT.Get())
372       Записывает в VehicleInputs значение VehicleSimulation->VehicleInputs
```

<a id="sym-221910"></a>

## FNetworkModularVehicleInputs::InterpolateData

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ChaosSimModuleManagerAsyncCallback.cpp, строка 378 · function

```
void FNetworkModularVehicleInputs::InterpolateData(const FNetworkPhysicsData & MinData,const FNetworkPhysicsData & MaxData)
```

AST · строки 378–388

```
380 Объявляет — const FNetworkModularVehicleInputs& MinInput = static_cast<const FNetworkModularVehicleInputs&>(MinData);
381 Объявляет — const FNetworkModularVehicleInputs& MaxInput = static_cast<const FNetworkModularVehicleInputs&>(MaxData);
383 Объявляет — const float LerpFactor = (LocalFrame - MinInput.LocalFrame) / (MaxInput.LocalFrame - MinInput.LocalFrame);
385 Записывает в VehicleInputs.Reverse значение MinInput.VehicleInputs.Reverse
386 Записывает в VehicleInputs.KeepAwake значение MinInput.VehicleInputs.KeepAwake
387 Вызывает VehicleInputs.Container.Lerp(MinInput.VehicleInputs.Container, MaxInput.VehicleInputs.Container, LerpFactor)
```

<a id="sym-221911"></a>

## FNetworkModularVehicleInputs::MergeData

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ChaosSimModuleManagerAsyncCallback.cpp, строка 390 · function

```
void FNetworkModularVehicleInputs::MergeData(const FNetworkPhysicsData & FromData)
```

AST · строки 390–394

```
392 Объявляет — const FNetworkModularVehicleInputs& FromInput = static_cast<const FNetworkModularVehicleInputs&>(FromData);
393 Вызывает VehicleInputs.Container.Merge(FromInput.VehicleInputs.Container)
```

<a id="sym-221912"></a>

## FNetworkModularVehicleInputs::DecayData

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ChaosSimModuleManagerAsyncCallback.cpp, строка 396 · function

```
void FNetworkModularVehicleInputs::DecayData(float DecayAmount)
```

Передаёт управление VehicleInputs.Container.Decay с аргументами DecayAmount. Сам вызов записан как отдельная инструкция.

AST · строки 396–399

```
398 Вызывает VehicleInputs.Container.Decay(DecayAmount)
```

<a id="sym-221913"></a>

## FNetworkModularVehicleStateNetTokenData::GetUniqueKey

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ChaosSimModuleManagerAsyncCallback.cpp, строка 401 · function

```
uint64 FNetworkModularVehicleStateNetTokenData::GetUniqueKey() const
```

AST · строки 401–407

```
403 Объявляет — uint64 HashOfHashes = GetTypeHash(Hashes);
404 Объявляет — uint64 HashOfIndexes = GetTypeHash(Indexes);
405 Объявляет — uint64 HashOfShouldSerialize = GetTypeHash(ModuleShouldSerialize);
406 Возвращает (HashOfHashes<<32) ^ HashOfIndexes ^ HashOfShouldSerialize
```

<a id="sym-221914"></a>

## FNetworkModularVehicleStateNetTokenData::Init

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ChaosSimModuleManagerAsyncCallback.cpp, строка 409 · function

```
void FNetworkModularVehicleStateNetTokenData::Init(const Chaos::FModuleNetDataArray & ModuleData)
```

AST · строки 409–421

```
411 Вызывает Hashes.Reset(ModuleData.Num())
412 Вызывает Indexes.Reset(ModuleData.Num())
413 Вызывает ModuleShouldSerialize.Reset(ModuleData.Num())
414 Цикл — for (int32 Idx = 0; Idx < ModuleData.Num(); Idx++)
416   Объявляет — uint32 Hash = Chaos::FModuleFactoryRegister::GetModuleHash(ModuleData[Idx]->GetSimType());
417   Вызывает Hashes.Add(Hash)
418   Вызывает Indexes.Add(ModuleData[Idx]->SimArrayIndex)
419   Вызывает ModuleShouldSerialize.Add(!ModuleData[Idx]->IsDefaultState())
```

<a id="sym-221915"></a>

## FNetworkModularVehicleStates::NetSerialize

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ChaosSimModuleManagerAsyncCallback.cpp, строка 423 · function

```
bool FNetworkModularVehicleStates::NetSerialize(FArchive & Ar,class UPackageMap * Map,bool & bOutSuccess)
```

AST · строки 423–513

```
425 Если (ChaosModularVehicleCVars::bEnableStateReducedBandwidth && bIsUsingDeltaSerialization)
427   Возвращает DeltaNetSerialize(Ar, Map, bOutSuccess)
430 Объявляет — using namespace UE::Net;
432 Вызывает FNetworkPhysicsData::SerializeFrames(Ar)
434 Объявляет — uint32 NumNetModules = ModuleData.Num();
435 Вызывает Ar.SerializeIntPacked(NumNetModules)
438 Объявляет — FNetBitArray ModulesBitArray(NumNetModules);
440 Если (Ar.IsLoading() && NumNetModules != ModuleData.Num())
442   Вызывает ModuleData.Reserve(NumNetModules)
445 Если (Ar.IsLoading())
447   Вызывает Ar.SerializeBits(ModulesBitArray.GetData(), NumNetModules)
449   Если (NumNetModules != ModuleData.Num())
451     Вызывает ModuleData.SetNum(NumNetModules)
454   Цикл — for (uint32 I = 0; I < NumNetModules; I++)
456     Объявляет — uint32 ModuleTypeHash = 0;
457     Объявляет — uint32 SimArrayIndexUnsigned = 0;
459     Операция — Ar << ModuleTypeHash
460     Вызывает Ar.SerializeIntPacked(SimArrayIndexUnsigned)
462     Объявляет — const int32 SimArrayIndex = static_cast<int32>(SimArrayIndexUnsigned) - 1;
464     Если (TSharedPtr<Chaos::FModuleNetData> Data = Chaos::FModuleFactoryRegister::Get().GenerateNetData(ModuleTypeHash, SimArrayIndex))
466       Вызывает check(ModuleTypeHash == Chaos::FModuleFactoryRegister::GetModuleHash(Data->GetSimType()))
467       Записывает в ModuleData[I] значение Data
469       Объявляет — const bool bHasSerializedData = ModulesBitArray.IsBitSet(I);
470       Если (bHasSerializedData)
472         Вызывает ModuleData[I]->Serialize(Ar)
474       Иначе
476         Вызывает ModuleData[I]->ApplyDefaultState()
481 Иначе
484   Цикл — for (uint32 I = 0; I < NumNetModules; I++)
486     Если (ModuleData[I]->IsDefaultState() == false)
488       Вызывает ModulesBitArray.SetBit(I)
491   Вызывает Ar.SerializeBits(ModulesBitArray.GetData(), NumNetModules)
493   Цикл — for (uint32 I = 0; I < NumNetModules; I++)
495     Объявляет — uint32 ModuleTypeHash = Chaos::FModuleFactoryRegister::GetModuleHash(ModuleData[I]->GetSimType());
497     Вызывает check(ModuleData[I]->SimArrayIndex + 1 >= 0)
498     Объявляет — uint32 SimArrayIndexUnsigned = static_cast<uint32>(ModuleData[I]->SimArrayIndex + 1);
500     Операция — Ar << ModuleTypeHash
501     Вызывает Ar.SerializeIntPacked(SimArrayIndexUnsigned)
503     Объявляет — const bool bShouldSerializeData = ModulesBitArray.IsBitSet(I);
504     Если (bShouldSerializeData)
506       Вызывает ModuleData[I]->Serialize(Ar)
511 Записывает в bOutSuccess значение true
512 Возвращает true
```

<a id="sym-221916"></a>

## FNetworkModularVehicleStates::DeltaNetSerialize

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ChaosSimModuleManagerAsyncCallback.cpp, строка 515 · function

```
bool FNetworkModularVehicleStates::DeltaNetSerialize(FArchive & Ar,UPackageMap * Map,bool & bOutSuccess)
```

AST · строки 515–643

```
517 Объявляет — static FNetworkModularVehicleStates LocalDefaultDeltaSource;
518 Объявляет — const bool bPrintDebugInfo = ChaosModularVehicleCVars::bEnableStateNetSerializeDebugPrinting;
519 Объявляет — FBitReader* BitReader = (FBitReader*)&Ar;
520 Объявляет — FBitWriter* BitWriter = (FBitWriter*)&Ar;
521 Объявляет — using namespace UE::Net;
524 Если (!DeltaSourceData)
526   Записывает в DeltaSourceData значение &LocalDefaultDeltaSource
529 Вызывает FNetworkPhysicsData::SerializeFrames(Ar)
531 Объявляет — FNetworkModularVehicleStates* DeltaSource = static_cast<FNetworkModularVehicleStates*>(DeltaSourceData);
532 Вызывает UE_CLOGF(bPrintDebugInfo,LogModularVehicleSim, Warning, "====DeltaNetSerialize Saving: %d. ServerFrame: %d. DeltaSource_ServerFrame: %d Starting Bit: %lld", Ar.IsSaving(), ServerFrame, DeltaSource->ServerFrame, Ar.IsSaving()?BitWriter->GetNumBits():BitReader->GetPosBits())
534 Объявляет — FNetworkModularVehicleStateNetTokenData VehicleStateData;
535 Вызывает VehicleStateData.Init(ModuleData)
536 Объявляет — const bool bNetTokenSuccess = TStructNetTokenDataStoreHelper<FNetworkModularVehicleStateNetTokenData>::NetSerializeAndExportToken(Ar,Map,VehicleStateData);
537 Если (!bNetTokenSuccess)
539   Записывает в bOutSuccess значение false
540   Возвращает bOutSuccess
543 Объявляет — auto GetDeltaDataHelper = [&](int32 InIdx, uint32 InModuleTypeHash, int32 InSimArrayIndex) { TSharedPtr<Chaos::FModuleNetData> DeltaData = nullptr; if (DeltaSource->ModuleData.IsValidIndex(InIdx)) { const uint32 DeltaModuleHash = Chaos::FModuleFactoryRegister::GetModuleHash(DeltaSource->ModuleData[InIdx]->GetSimType()); if (DeltaModuleHash == InModuleTypeHash) { DeltaData = DeltaSource->ModuleData[InIdx]; } } if (DeltaData == nullptr) { UE_CLOGF(bPrintDebugInfo,LogModularVehicleSim, Warning, "==DeltaNetSerialize Generating Default Data for DeltaData Module %u", InModuleTypeHash); DeltaData = Chaos::FModuleFactoryRegister::Get().GenerateNetData(InModuleTypeHash, InSimArrayIndex); if (DeltaData == nullptr) { UE_LOGF(LogModularVehicleSim, Error, "Unable to generate net data for delta source when delta is invalid"); bOutSuccess = false; } else { DeltaData->ApplyDefaultState(); } } return DeltaData; };
571 Объявляет — const uint32 NumNetModules = VehicleStateData.Hashes.Num();
572 Записывает в bOutSuccess значение true
573 Объявляет — TMap<FName, uint32> SerializationStash;
574 Вызывает SerializationStash.Add(StashServerFrameKey, ServerFrame)
575 Если (Ar.IsLoading())
577   Если (NumNetModules != ModuleData.Num())
579     Вызывает ModuleData.SetNum(NumNetModules)
581   Если (bPrintDebugInfo)
583     Объявляет — FString BitString = "";
584     Цикл — for (uint32 NetModuleIdx = 0; NetModuleIdx < NumNetModules; ++NetModuleIdx)
586       Обновляет BitString операцией += с VehicleStateData.ModuleShouldSerialize[NetModuleIdx] ? "1" : "0"
588     Вызывает UE_CLOGF(bPrintDebugInfo,LogModularVehicleSim, Warning, "==DeltaNetSerialize LOADING. Using ModuleShouldSerialize: %ls",*BitString)
590   Цикл — for (uint32 I = 0; I < NumNetModules; I++)
592     Объявляет — const int32 SimArrayIndex = VehicleStateData.Indexes[I];
593     Объявляет — const uint32 ModuleTypeHash = VehicleStateData.Hashes[I];
595     Если (TSharedPtr<Chaos::FModuleNetData> Data = Chaos::FModuleFactoryRegister::Get().GenerateNetData(ModuleTypeHash, SimArrayIndex))
597       Объявляет — int32 StartBit = Ar.IsSaving()?BitWriter->GetNumBits():BitReader->GetPosBits();
598       Вызывает UE_CLOGF(bPrintDebugInfo,LogModularVehicleSim, Warning, "==DeltaNetSerialize LOADING. ModuleData: %d STA. Bit: %lld",I,Ar.IsSaving()?BitWriter->GetNumBits():BitReader->GetPosBits())
599       Записывает в ModuleData[I] значение Data
600       Вызывает check(ModuleTypeHash == Chaos::FModuleFactoryRegister::GetModuleHash(Data->GetSimType()))
601       Если (VehicleStateData.ModuleShouldSerialize[I])
603         Объявляет — TSharedPtr<Chaos::FModuleNetData> DeltaData = GetDeltaDataHelper(I, ModuleTypeHash, SimArrayIndex);
604         Вызывает ModuleData[I]->DeltaSerializeWithStash(Ar, DeltaData.Get(),SerializationStash)
606       Иначе
608         Вызывает ModuleData[I]->ApplyDefaultState()
610       Объявляет — int32 EndBit = Ar.IsSaving()?BitWriter->GetNumBits():BitReader->GetPosBits();
611       Вызывает UE_CLOGF(bPrintDebugInfo,LogModularVehicleSim, Warning, "==DeltaNetSerialize LOADING. ModuleData: %d END. Bit: %lld Total: %d Error: %d",I,Ar.IsSaving()?BitWriter->GetNumBits():BitReader->GetPosBits(), EndBit-StartBit,Ar.IsError())
615 Иначе
617   Если (bPrintDebugInfo)
619     Объявляет — FString BitString = "";
620     Цикл — for (uint32 I = 0; I < NumNetModules; I++)
622       Обновляет BitString операцией += с VehicleStateData.ModuleShouldSerialize[I] ? "1" : "0"
624     Вызывает UE_CLOGF(bPrintDebugInfo,LogModularVehicleSim, Warning, "==DeltaNetSerialize SAVING. Using ModuleShouldSerialize: %ls",*BitString)
626   Цикл — for (uint32 I = 0; I < NumNetModules; I++)
628     Объявляет — int32 StartBit = Ar.IsSaving()?BitWriter->GetNumBits():BitReader->GetPosBits();
629     Вызывает UE_CLOGF(bPrintDebugInfo,LogModularVehicleSim, Warning, "==DeltaNetSerialize SAVING. ModuleData: %d STA. Bit: %lld - %ls",I, Ar.IsSaving()?BitWriter->GetNumBits():BitReader->GetPosBits(), *ModuleData[I]->GetSimType().ToString())
630     Если (VehicleStateData.ModuleShouldSerialize[I])
632       Объявляет — const int32 SimArrayIndex = VehicleStateData.Indexes[I];
633       Объявляет — const uint32 ModuleTypeHash = VehicleStateData.Hashes[I];
634       Объявляет — TSharedPtr<Chaos::FModuleNetData> DeltaData = GetDeltaDataHelper(I, ModuleTypeHash, SimArrayIndex);
635       Вызывает ModuleData[I]->DeltaSerializeWithStash(Ar, DeltaData.Get(), SerializationStash)
637     Объявляет — int32 EndBit = Ar.IsSaving()?BitWriter->GetNumBits():BitReader->GetPosBits();
638     Вызывает UE_CLOGF(bPrintDebugInfo,LogModularVehicleSim, Warning, "==DeltaNetSerialize SAVING. ModuleData: %d END. Bit: %lld Size: %d - %ls",I, Ar.IsSaving()?BitWriter->GetNumBits():BitReader->GetPosBits(), EndBit-StartBit, *ModuleData[I]->GetSimType().ToString())
642 Возвращает bOutSuccess
```

<a id="sym-221917"></a>

## FNetworkModularVehicleStates::DeltaNetSerialize::__anon6c2fda9a0302

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ChaosSimModuleManagerAsyncCallback.cpp, строка 544 · function

```
FNetworkModularVehicleStates::DeltaNetSerialize::__anon6c2fda9a0302(int32 InIdx, uint32 InModuleTypeHash, int32 InSimArrayIndex)
```

Лямбда AST · строки 544–569

```
543 Захват лямбды — [&]
545 Объявляет — TSharedPtr<Chaos::FModuleNetData> DeltaData = nullptr;
546 Если (DeltaSource->ModuleData.IsValidIndex(InIdx))
548   Объявляет — const uint32 DeltaModuleHash = Chaos::FModuleFactoryRegister::GetModuleHash(DeltaSource->ModuleData[InIdx]->GetSimType());
549   Если (DeltaModuleHash == InModuleTypeHash)
551     Записывает в DeltaData значение DeltaSource->ModuleData[InIdx]
554 Если (DeltaData == nullptr)
556   Вызывает UE_CLOGF(bPrintDebugInfo,LogModularVehicleSim, Warning, "==DeltaNetSerialize Generating Default Data for DeltaData Module %u", InModuleTypeHash)
557   Записывает в DeltaData значение Chaos::FModuleFactoryRegister::Get().GenerateNetData(InModuleTypeHash, InSimArrayIndex)
558   Если (DeltaData == nullptr)
560     Вызывает UE_LOGF(LogModularVehicleSim, Error, "Unable to generate net data for delta source when delta is invalid")
561     Записывает в bOutSuccess значение false
563   Иначе
565     Вызывает DeltaData->ApplyDefaultState()
568 Возвращает DeltaData
```

<a id="sym-221918"></a>

## FNetworkModularVehicleStates::ApplyData

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ChaosSimModuleManagerAsyncCallback.cpp, строка 645 · function

```
void FNetworkModularVehicleStates::ApplyData(UActorComponent * NetworkComponent) const
```

AST · строки 645–654

```
647 Если (UModularVehicleBaseComponent* ModularBaseComponent = Cast<UModularVehicleBaseComponent>(NetworkComponent))
649   Если (FModularVehicleSimulation* VehicleSimulation = ModularBaseComponent->VehicleSimulationPT.Get())
651     Вызывает VehicleSimulation->AccessSimComponentTree()->SetSimState(ModuleData)
```

<a id="sym-221919"></a>

## FNetworkModularVehicleStates::BuildData

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ChaosSimModuleManagerAsyncCallback.cpp, строка 656 · function

```
void FNetworkModularVehicleStates::BuildData(const UActorComponent * NetworkComponent)
```

AST · строки 656–665

```
658 Если (NetworkComponent)
660   Если (const FModularVehicleSimulation* VehicleSimulation = Cast<const UModularVehicleBaseComponent>(NetworkComponent)->VehicleSimulationPT.Get())
662     Вызывает VehicleSimulation->GetSimComponentTree()->SetNetState(ModuleData)
```

<a id="sym-221920"></a>

## FNetworkModularVehicleStates::InterpolateData

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ChaosSimModuleManagerAsyncCallback.cpp, строка 667 · function

```
void FNetworkModularVehicleStates::InterpolateData(const FNetworkPhysicsData & MinData,const FNetworkPhysicsData & MaxData)
```

AST · строки 667–687

```
669 Объявляет — const FNetworkModularVehicleStates& MinState = static_cast<const FNetworkModularVehicleStates&>(MinData);
670 Объявляет — const FNetworkModularVehicleStates& MaxState = static_cast<const FNetworkModularVehicleStates&>(MaxData);
672 Объявляет — const float LerpFactor = (LocalFrame - MinState.LocalFrame) / (MaxState.LocalFrame - MinState.LocalFrame);
674 Если (ModuleData.Num() != MinState.ModuleData.Num() || ModuleData.Num() != MaxState.ModuleData.Num())
676   Вызывает UE_LOGF(LogModularVehicleSim, Error, "Mismatch in module data num when interpolating between min and max states!")
677   Завершает вызов без значения
679 Цикл — for (int I = 0; I < ModuleData.Num(); I++)
682   Вызывает check(ModuleData[I]->GetSimType() == MinState.ModuleData[I]->GetSimType())
683   Вызывает check(ModuleData[I]->GetSimType() == MaxState.ModuleData[I]->GetSimType())
685   Вызывает ModuleData[I]->Lerp(LerpFactor, *MinState.ModuleData[I].Get(), *MaxState.ModuleData[I].Get())
```

<a id="sym-221921"></a>

## UClusterUnionVehicleComponent::UClusterUnionVehicleComponent

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ClusterUnionVehicleComponent.cpp, строка 7 · function

```
UClusterUnionVehicleComponent::UClusterUnionVehicleComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–11

```
8 Инициализирует — : UClusterUnionComponent(ObjectInitializer)
9 Пустое тело функции.
```

<a id="sym-221922"></a>

## UClusterUnionVehicleComponent::HasAnySockets

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ClusterUnionVehicleComponent.cpp, строка 14 · function

```
bool UClusterUnionVehicleComponent::HasAnySockets() const
```

AST · строки 14–33

```
16 Если (!Sockets.IsEmpty())
18   Возвращает true
32 Возвращает Super::HasAnySockets()
```

<a id="sym-221923"></a>

## UClusterUnionVehicleComponent::DoesSocketExist

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ClusterUnionVehicleComponent.cpp, строка 35 · function

```
bool UClusterUnionVehicleComponent::DoesSocketExist(FName InSocketName) const
```

AST · строки 35–58

```
38 Перебор — for (const FModularVehicleSocket& Socket : Sockets)
40   Если (Socket.SocketName == InSocketName)
42     Возвращает true
57 Возвращает Super::DoesSocketExist(InSocketName)
```

<a id="sym-221924"></a>

## UClusterUnionVehicleComponent::GetSocketTransform

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ClusterUnionVehicleComponent.cpp, строка 60 · function

```
FTransform UClusterUnionVehicleComponent::GetSocketTransform(FName InSocketName,ERelativeTransformSpace TransformSpace) const
```

AST · строки 60–110

```
62 Перебор — for (const FModularVehicleSocket& Socket : Sockets)
64   Если (Socket.SocketName == InSocketName)
66     Объявляет — FTransform SocketComponentSpaceTransform = Socket.GetLocalTransform();
68     Выбор ветви — switch (TransformSpace)
70       Ветка RTS_World
71         Возвращает SocketComponentSpaceTransform * GetComponentTransform()
73       Ветка RTS_Actor
75         Если (const AActor* Actor = GetOwner())
77           Объявляет — const FTransform SocketWorldSpaceTransform = SocketComponentSpaceTransform * GetComponentTransform();
78           Возвращает SocketWorldSpaceTransform.GetRelativeTransform(Actor->GetTransform())
80         Выходит из ближайшего цикла или switch — break;
83       Ветка RTS_Component
85         Возвращает SocketComponentSpaceTransform
88       Ветка RTS_ParentBoneSpace
89       Ветка default
91         Вызывает check(false)
108 Возвращает Super::GetSocketTransform(InSocketName, TransformSpace)
```

<a id="sym-221925"></a>

## UClusterUnionVehicleComponent::QuerySupportedSockets

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ClusterUnionVehicleComponent.cpp, строка 112 · function

```
void UClusterUnionVehicleComponent::QuerySupportedSockets(TArray<FComponentSocketDescription> & OutSockets) const
```

AST · строки 112–129

```
114 Перебор — for (const FModularVehicleSocket& Socket : Sockets)
116   Объявляет — FComponentSocketDescription& Desc = OutSockets.AddZeroed_GetRef();
117   Записывает в Desc.Name значение Socket.SocketName
118   Записывает в Desc.Type значение EComponentSocketType::Type::Socket
```

<a id="sym-221926"></a>

## UInputModifier_ModularVehicleSmooth::ModifyRaw_Implementation

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/InputModifier_ModularVehicleSmooth.cpp, строка 7 · function

```
FInputActionValue UInputModifier_ModularVehicleSmooth::ModifyRaw_Implementation(const UEnhancedPlayerInput * PlayerInput,FInputActionValue CurrentValue,float DeltaTime)
```

AST · строки 7–31

```
13 Объявляет — float Current = CurrentValue.Get<float>();
16 Если (FMath::Abs(Current) < SMALL_NUMBER)
18   Записывает в PreviousValue значение 0.0f
19   Возвращает 0.0f
22 Объявляет — float DeltaValue = Current - PreviousValue;
24 Объявляет — const float MaxDeltaValue = DeltaTime * RiseRate;
25 Объявляет — const float ClampedDeltaValue = FMath::Clamp(DeltaValue, -MaxDeltaValue, MaxDeltaValue);
27 Объявляет — float SmoothedValue = PreviousValue + ClampedDeltaValue;
28 Записывает в PreviousValue значение SmoothedValue
30 Возвращает SmoothedValue
```

<a id="sym-221927"></a>

## UVehicleDefaultInputProducer::InitializeContainer

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/InputProducer.cpp, строка 9 · function

```
void UVehicleDefaultInputProducer::InitializeContainer(TArray<FModuleInputSetup> & SetupData,FInputNameMap & NameMapOut,EModuleInputQuantizationType InInputQuantizationType)
```

AST · строки 9–14

```
11 Вызывает Super::InitializeContainer(SetupData, NameMapOut, InInputQuantizationType)
13 Вызывает MergedInput.Initialize(SetupData, NameMapOut)
```

<a id="sym-221928"></a>

## UVehicleDefaultInputProducer::BufferInput

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/InputProducer.cpp, строка 16 · function

```
void UVehicleDefaultInputProducer::BufferInput(const FInputNameMap & InNameMap,const FName InName,const FModuleInputValue & InValue,EModuleInputBufferActionType BufferAction)
```

AST · строки 16–44

```
20 Выбор ветви — switch(BufferAction)
22   Ветка EModuleInputBufferActionType::Override
25     Объявляет — FInputInterface Inputs(InNameMap, MergedInput, InputQuantizationType);
26     Вызывает Inputs.MergeValue(InName, InValue)
27     Выходит из ближайшего цикла или switch — break;
29   Ветка EModuleInputBufferActionType::Combine
31     Объявляет — FInputInterface Inputs(InNameMap, MergedInput, InputQuantizationType);
32     Вызывает Inputs.CombineValue(InName, InValue)
33     Выходит из ближайшего цикла или switch — break;
35   Ветка EModuleInputBufferActionType::Average
37     Объявляет — FInputInterface Inputs(InNameMap, MergedInput, InputQuantizationType);
38     Вызывает Inputs.AverageValue(InName, InValue)
39     Выходит из ближайшего цикла или switch — break;
41   Ветка default
42     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-221929"></a>

## UVehicleDefaultInputProducer::ProduceInput

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/InputProducer.cpp, строка 46 · function

```
void UVehicleDefaultInputProducer::ProduceInput(int32 PhysicsStep,int32 NumSteps,const FInputNameMap & InNameMap,FModuleInputContainer & InOutContainer)
```

AST · строки 46–57

```
53 Записывает в InOutContainer значение MergedInput
56 Вызывает MergedInput.ZeroValues()
```

<a id="sym-221930"></a>

## UVehiclePlaybackInputProducer::InitializeContainer

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/InputProducer.cpp, строка 62 · function

```
void UVehiclePlaybackInputProducer::InitializeContainer(TArray<FModuleInputSetup> & SetupData,FInputNameMap & NameMapOut,EModuleInputQuantizationType InInputQuantizationType)
```

AST · строки 62–86

```
64 Вызывает Super::InitializeContainer(SetupData, NameMapOut, InInputQuantizationType)
66 Объявляет — int32 Seed = 123;
67 Объявляет — FRandomStream Random(Seed);
68 Записывает в StartStep значение 0
71 Объявляет — FModuleInputContainer InputsForFrame;
72 Вызывает InputsForFrame.Initialize(SetupData, NameMapOut)
74 Вызывает PlaybackBuffer.Reserve(BufferLength)
75 Цикл — for (int32 I = 0; I < BufferLength; I++)
78   Вызывает PlaybackBuffer.Emplace(InputsForFrame)
81   Объявляет — FInputInterface Inputs(NameMapOut, PlaybackBuffer[I], InputQuantizationType);
82   Вызывает Inputs.SetValue("Throttle", Random.FRand())
83   Вызывает Inputs.SetValue("Steering", 1.0f - 2.0f * Random.FRand())
```

<a id="sym-221931"></a>

## UVehiclePlaybackInputProducer::BufferInput

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/InputProducer.cpp, строка 88 · function

```
void UVehiclePlaybackInputProducer::BufferInput(const FInputNameMap & InNameMap,const FName InName,const FModuleInputValue & InValue,EModuleInputBufferActionType BufferAction)
```

AST · строки 88–91

```
89 Пустое тело функции.
```

<a id="sym-221932"></a>

## UVehiclePlaybackInputProducer::ProduceInput

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/InputProducer.cpp, строка 93 · function

```
void UVehiclePlaybackInputProducer::ProduceInput(int32 PhysicsStep,int32 NumSteps,const FInputNameMap & InNameMap,FModuleInputContainer & InOutContainer)
```

AST · строки 93–112

```
95 Если (StartStep == 0)
97   Записывает в StartStep значение PhysicsStep
100 Объявляет — int32 UseIndex = PhysicsStep - StartStep + NumSteps - 1;
101 Если (UseIndex >=0 && UseIndex < PlaybackBuffer.Num())
103   Объявляет — FModuleInputContainer& UseContainer = PlaybackBuffer[UseIndex];
104   Записывает в InOutContainer значение UseContainer
106 Иначе
108   Вызывает InOutContainer.ZeroValues()
109   Записывает в StartStep значение PhysicsStep
```

<a id="sym-221933"></a>

## UVehicleRandomInputProducer::InitializeContainer

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/InputProducer.cpp, строка 117 · function

```
void UVehicleRandomInputProducer::InitializeContainer(TArray<FModuleInputSetup> & SetupData,FInputNameMap & NameMapOut,EModuleInputQuantizationType InInputQuantizationType)
```

AST · строки 117–122

```
119 Вызывает Super::InitializeContainer(SetupData, NameMapOut, InInputQuantizationType)
121 Вызывает PlaybackContainer.Initialize(SetupData, NameMapOut)
```

<a id="sym-221934"></a>

## UVehicleRandomInputProducer::BufferInput

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/InputProducer.cpp, строка 124 · function

```
void UVehicleRandomInputProducer::BufferInput(const FInputNameMap & InNameMap,const FName InName,const FModuleInputValue & InValue,EModuleInputBufferActionType BufferAction)
```

AST · строки 124–127

```
125 Пустое тело функции.
```

<a id="sym-221935"></a>

## UVehicleRandomInputProducer::ProduceInput

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/InputProducer.cpp, строка 129 · function

```
void UVehicleRandomInputProducer::ProduceInput(int32 PhysicsStep,int32 NumSteps,const FInputNameMap & InNameMap,FModuleInputContainer & InOutContainer)
```

AST · строки 129–149

```
131 Объявляет — int32 Seed = 123;
132 Объявляет — static FRandomStream Random(Seed);
136 Если (PhysicsStep % ChangeInputFrequency == 0)
139   Вызывает PlaybackContainer.ZeroValues()
142   Объявляет — FInputInterface Inputs(InNameMap, PlaybackContainer, InputQuantizationType);
143   Вызывает Inputs.SetValue("Throttle", Random.FRand())
144   Вызывает Inputs.SetValue("Steering", 1.0f - 2.0f * Random.FRand())
147 Записывает в InOutContainer значение PlaybackContainer
```

<a id="sym-221936"></a>

## UModularVehicleAnimationInstance::UModularVehicleAnimationInstance

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleAnimationInstance.cpp, строка 19 · function

```
UModularVehicleAnimationInstance::UModularVehicleAnimationInstance(const FObjectInitializer & ObjectInitializer)
```

AST · строки 19–22

```
20 Инициализирует — : Super(ObjectInitializer)
21 Пустое тело функции.
```

<a id="sym-221937"></a>

## UModularVehicleAnimationInstance::GetVehicle

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleAnimationInstance.cpp, строка 24 · function

```
class:AModularVehicleClusterPawn * UModularVehicleAnimationInstance::GetVehicle()
```

AST · строки 24–27

```
26 Возвращает Cast<AModularVehicleClusterPawn>(GetOwningActor())
```

<a id="sym-221938"></a>

## UModularVehicleAnimationInstance::NativeInitializeAnimation

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleAnimationInstance.cpp, строка 29 · function

```
void UModularVehicleAnimationInstance::NativeInitializeAnimation()
```

AST · строки 29–39

```
32 Если (AActor* Actor = GetOwningActor())
34   Если (UModularVehicleBaseComponent* FoundModularVehicleComponent = Actor->FindComponentByClass<UModularVehicleBaseComponent>())
36     Вызывает SetModularVehicleComponent(FoundModularVehicleComponent)
```

<a id="sym-221939"></a>

## UModularVehicleAnimationInstance::CreateAnimInstanceProxy

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleAnimationInstance.cpp, строка 41 · function

```
FAnimInstanceProxy * UModularVehicleAnimationInstance::CreateAnimInstanceProxy()
```

Применяет унарный оператор & к AnimInstanceProxy и возвращает результат.

AST · строки 41–44

```
43 Возвращает &AnimInstanceProxy
```

<a id="sym-221940"></a>

## UModularVehicleAnimationInstance::DestroyAnimInstanceProxy

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleAnimationInstance.cpp, строка 46 · function

```
void UModularVehicleAnimationInstance::DestroyAnimInstanceProxy(FAnimInstanceProxy * InProxy)
```

AST · строки 46–48

```
47 Пустое тело функции.
```

<a id="sym-221941"></a>

## FModularVehicleAnimationInstanceProxy::SetModularVehicleComponent

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleAnimationInstance.cpp, строка 54 · function

```
void FModularVehicleAnimationInstanceProxy::SetModularVehicleComponent(const UModularVehicleBaseComponent * InWheeledVehicleComponent)
```

AST · строки 54–81

```
56 Объявляет — const UModularVehicleBaseComponent* ModularVehicleComponent = InWheeledVehicleComponent;
61 Объявляет — const TArray<FModuleAnimationSetup>& ModuleAnimationSetups = ModularVehicleComponent->GetModuleAnimationSetups();
63 Объявляет — const int32 NumOfModules = ModuleAnimationSetups.Num();
64 Вызывает ModuleInstances.Empty(NumOfModules)
65 Если (NumOfModules > 0)
67   Вызывает ModuleInstances.AddZeroed(NumOfModules)
70   Цикл — for (int32 ModuleIndex = 0; ModuleIndex < ModuleInstances.Num(); ++ModuleIndex)
72     Объявляет — FModuleAnimationData& ModuleInstance = ModuleInstances[ModuleIndex];
73     Объявляет — const FModuleAnimationSetup& ModuleSetup = ModuleAnimationSetups[ModuleIndex];
76     Записывает в ModuleInstance.BoneName значение ModuleSetup.BoneName
77     Записывает в ModuleInstance.LocOffset значение FVector::ZeroVector
78     Записывает в ModuleInstance.RotOffset значение FRotator::ZeroRotator
```

<a id="sym-221942"></a>

## FModularVehicleAnimationInstanceProxy::PreUpdate

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleAnimationInstance.cpp, строка 83 · function

```
void FModularVehicleAnimationInstanceProxy::PreUpdate(UAnimInstance * InAnimInstance,float DeltaSeconds)
```

AST · строки 83–125

```
85 Вызывает Super::PreUpdate(InAnimInstance, DeltaSeconds)
87 Если (const UModularVehicleAnimationInstance* VehicleAnimInstance = CastChecked<UModularVehicleAnimationInstance>(InAnimInstance))
90   Если (const UModularVehicleBaseComponent* ModularVehicleComponent = VehicleAnimInstance->GetModularVehicleComponent())
92     Если (ModuleInstances.Num() < ModularVehicleComponent->GetModuleAnimationSetups().Num())
94       Объявляет — int NumNew = ModularVehicleComponent->GetModuleAnimationSetups().Num() - ModuleInstances.Num();
95       Объявляет — int StartIdx = ModuleInstances.Num();
96       Цикл — for (int I = 0; I < NumNew; I++)
98         Объявляет — FModuleAnimationData ModuleInstance;
99         Записывает в ModuleInstance.BoneName значение ModularVehicleComponent->GetModuleAnimationSetups()[StartIdx + I].BoneName
100         Записывает в ModuleInstance.LocOffset значение FVector::ZeroVector
101         Записывает в ModuleInstance.RotOffset значение FRotator::ZeroRotator
103         Вызывает ModuleInstances.Add(ModuleInstance)
108   Если (const UModularVehicleBaseComponent* ModularVehicleComponent = VehicleAnimInstance->GetModularVehicleComponent())
110     Цикл — for (int32 ModuleIndex = 0; ModuleIndex < ModuleInstances.Num(); ++ModuleIndex)
112       Объявляет — FModuleAnimationData& ModuleInstance = ModuleInstances[ModuleIndex];
113       Если (ModularVehicleComponent->GetModuleAnimationSetups().IsValidIndex(ModuleIndex))
115         Объявляет — const FModuleAnimationSetup& ModuleAnim = ModularVehicleComponent->GetModuleAnimationSetups()[ModuleIndex];
117         Записывает в ModuleInstance.LocOffset значение ModuleAnim.LocOffset
118         Записывает в ModuleInstance.RotOffset значение ModuleAnim.RotOffset
119         Обновляет ModuleInstance.Flags операцией |= с ModuleAnim.AnimFlags
```

<a id="sym-221943"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleAsset.cpp, строка 12 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogModularVehicleAssetInternal,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-221944"></a>

## FModularVehicleAssetEdit::FModularVehicleAssetEdit

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleAsset.cpp, строка 14 · function

```
FModularVehicleAssetEdit::FModularVehicleAssetEdit(UModularVehicleAsset * InAsset)
```

AST · строки 14–17

```
15 Инициализирует — : Asset(InAsset)
16 Пустое тело функции.
```

<a id="sym-221945"></a>

## FModularVehicleAssetEdit::~FModularVehicleAssetEdit

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleAsset.cpp, строка 19 · function

```
FModularVehicleAssetEdit::~FModularVehicleAssetEdit()
```

AST · строки 19–21

```
20 Пустое тело функции.
```

<a id="sym-221946"></a>

## FModularVehicleAssetEdit::GetAsset

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleAsset.cpp, строка 23 · function

```
UModularVehicleAsset * FModularVehicleAssetEdit::GetAsset()
```

AST · строки 23–30

```
25 Если (Asset)
27   Возвращает Asset
29 Возвращает nullptr
```

<a id="sym-221947"></a>

## UModularVehicleAsset::UModularVehicleAsset

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleAsset.cpp, строка 32 · function

```
UModularVehicleAsset::UModularVehicleAsset(const FObjectInitializer & ObjectInitializer)
```

AST · строки 32–36

```
33 Инициализирует — : Super(ObjectInitializer) , ModularSimCollection(new FModularSimCollection())
35 Пустое тело функции.
```

<a id="sym-221948"></a>

## UModularVehicleAsset::Serialize

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleAsset.cpp, строка 40 · function

```
void UModularVehicleAsset::Serialize(FArchive & Ar)
```

AST · строки 40–47

```
42 Вызывает Super::Serialize(Ar)
44 Объявляет — bool bCreateSimulationData = false;
45 Объявляет — Chaos::FChaosArchive ChaosAr(Ar);
46 Вызывает ModularSimCollection->Serialize(ChaosAr)
```

<a id="sym-221949"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleBaseComponent.cpp, строка 33 · prototype

```
DEFINE_LOG_CATEGORY(LogModularBase)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-221950"></a>

## UModularVehicleBaseComponent::UModularVehicleBaseComponent

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleBaseComponent.cpp, строка 39 · function

```
UModularVehicleBaseComponent::UModularVehicleBaseComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 39–79

```
40 Инициализирует — : Super(ObjectInitializer)
42 Записывает в PrimaryComponentTick.bCanEverTick значение true
43 Записывает в bTickInEditor значение false
44 Записывает в bRequiresControllerForInputs значение true
46 Записывает в LinearDamping значение 0.01f
47 Записывает в AngularDamping значение 0.0f
49 Записывает в bAutoAddComponentsFromWorld значение false
50 Записывает в AutoAddOverlappingBoxSize значение FVector(500, 500, 500)
51 Записывает в ClusteringCount значение 0
52 Записывает в DelayClusteringCount значение 0
54 Вызывает SetIsReplicatedByDefault(true)
55 Записывает в bUsingNetworkPhysicsPrediction значение Chaos::FPhysicsSolverBase::IsNetworkPhysicsPredictionEnabled()
57 Записывает в SuspensionTraceCollisionResponses значение FCollisionResponseContainer::GetDefaultResponseContainer()
58 Записывает в SuspensionTraceCollisionResponses.Vehicle значение ECR_Ignore
59 Записывает в SuspensionCollisionChannel значение ECollisionChannel::ECC_WorldDynamic
60 Записывает в bSuspensionTraceComplex значение true
61 Записывает в bKeepVehicleAwake значение true
63 Записывает в CurrentGear значение 0
64 Записывает в EngineRPM значение 0.0f
65 Записывает в EngineTorque значение 0.0f
67 Если (bUsingNetworkPhysicsPrediction)
69   Объявляет — static const FName NetworkPhysicsComponentName(TEXT("PC_NetworkPhysicsComponent"));
71   Записывает в NetworkPhysicsComponent значение CreateDefaultSubobject<UNetworkPhysicsComponent, UNetworkPhysicsComponent>(NetworkPhysicsComponentName)
72   Вызывает NetworkPhysicsComponent->SetNetAddressable()
73   Вызывает NetworkPhysicsComponent->SetIsReplicated(true)
76 Записывает в bIsLocallyControlled значение false
78 Записывает в InputProducerClass значение UVehicleDefaultInputProducer::StaticClass()
```

<a id="sym-221951"></a>

## UModularVehicleBaseComponent::~UModularVehicleBaseComponent

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleBaseComponent.cpp, строка 81 · function

```
UModularVehicleBaseComponent::~UModularVehicleBaseComponent()
```

AST · строки 81–83

```
82 Пустое тело функции.
```

<a id="sym-221952"></a>

## UModularVehicleBaseComponent::GetPlayerController

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleBaseComponent.cpp, строка 85 · function

```
APlayerController * UModularVehicleBaseComponent::GetPlayerController() const
```

AST · строки 85–106

```
87 Если (AController* Controller = GetController())
89   Возвращает Cast<APlayerController>(Controller)
92 Если (APawn* Pawn = Cast<APawn>(GetOwner()))
94   Если (AController* Controller = Pawn->GetController())
96     Возвращает Cast<APlayerController>(Controller)
99   Если (APlayerController* PC = Cast<APlayerController>(Pawn->GetOwner()))
101     Возвращает PC
105 Возвращает nullptr
```

<a id="sym-221953"></a>

## UModularVehicleBaseComponent::IsLocallyControlled

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleBaseComponent.cpp, строка 109 · function

```
bool UModularVehicleBaseComponent::IsLocallyControlled() const
```

AST · строки 109–130

```
114 Если (bUsingNetworkPhysicsPrediction && NetworkPhysicsComponent)
116   Возвращает NetworkPhysicsComponent->IsLocallyControlled()
120 Если (bIsLocallyControlled)
122   Возвращает true
125 Если (APlayerController* PlayerController = GetPlayerController())
127   Возвращает PlayerController->IsLocalController()
129 Возвращает false
```

<a id="sym-221954"></a>

## UModularVehicleBaseComponent::ProduceInput

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleBaseComponent.cpp, строка 132 · function

```
void UModularVehicleBaseComponent::ProduceInput(int32 PhysicsStep,int32 NumSteps,FModularVehicleAsyncInput * AsyncInput)
```

AST · строки 132–171

```
134 Если (InputProducer)
136   Вызывает InputProducer->ProduceInput(PhysicsStep, NumSteps, InputNameMap, InputsContainer)
139 Если (AsyncInput && GetPhysicsProxy())
141   Вызывает AsyncInput->SetVehicle(this)
142   Записывает в AsyncInput->bIsLocallyControlled значение IsLocallyControlled()
143   Записывает в CurAsyncInput значение AsyncInput
144   Записывает в AsyncInput->Proxy значение GetPhysicsProxy()
145   Записывает в AsyncInput->PhysicsInputs.NetworkInputs.VehicleInputs.KeepAwake значение bKeepVehicleAwake
147   Записывает в AsyncInput->PhysicsInputs.CurrentTimeDilation значение 1.0f
148   Если (GetWorld())
150     Если (AWorldSettings* WorldSettings = GetWorld()->GetWorldSettings())
152       Записывает в AsyncInput->PhysicsInputs.CurrentTimeDilation значение FMath::Max(WorldSettings->GetEffectiveTimeDilation(), SMALL_NUMBER)
157   Записывает в AsyncInput->PhysicsInputs.NetworkInputs.VehicleInputs.Container значение InputsContainer
159   Объявляет — FCollisionQueryParams TraceParams(NAME_None, FCollisionQueryParams::GetUnknownStatId(), false, nullptr);
160   Записывает в TraceParams.bReturnPhysicalMaterial значение true
161   Вызывает TraceParams.AddIgnoredActors(ActorsToIgnore)
162   Записывает в TraceParams.bTraceComplex значение bSuspensionTraceComplex
163   Записывает в AsyncInput->PhysicsInputs.CollisionChannel значение SuspensionCollisionChannel
164   Записывает в AsyncInput->PhysicsInputs.TraceParams значение TraceParams
165   Записывает в AsyncInput->PhysicsInputs.TraceCollisionResponse значение SuspensionTraceCollisionResponses
166   Записывает в AsyncInput->PhysicsInputs.TraceType значение TraceType
169   Записывает в AsyncInput->PhysicsInputs.StateInputs.StateInputContainer значение StateInputContainer
```

<a id="sym-221955"></a>

## UModularVehicleBaseComponent::OnCreatePhysicsState

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleBaseComponent.cpp, строка 173 · function

```
void UModularVehicleBaseComponent::OnCreatePhysicsState()
```

AST · строки 173–223

```
175 Вызывает Super::OnCreatePhysicsState()
177 Если (ClusterUnionComponent)
180   Вызывает ClusterUnionComponent->OnComponentAddedNativeEvent.AddUObject(this, &UModularVehicleBaseComponent::AddComponentToSimulation)
181   Вызывает ClusterUnionComponent->OnComponentRemovedNativeEvent.AddUObject(this, &UModularVehicleBaseComponent::RemoveComponentFromSimulation)
185   Если (bKeepVehicleAwake && ClusterUnionComponent->GetPhysicsProxy())
187     Если (auto* Particle = ClusterUnionComponent->GetPhysicsProxy()->GetParticle_External())
189       Вызывает Particle->SetSleepType(Chaos::ESleepType::NeverSleep)
194 Вызывает OnModuleAddedNativeEvent.AddUObject(this, &UModularVehicleBaseComponent::OnModuleInitialized)
195 Вызывает OnModuleRemovedNativeEvent.AddUObject(this, &UModularVehicleBaseComponent::OnModuleRemoved)
198 Вызывает CreateVehicleSim()
200 Вызывает SetupInputConfiguration()
202 Если (bUsingNetworkPhysicsPrediction)
204   Если (NetworkPhysicsComponent)
208     Объявляет — FScopedModuleInputInitializer SetSetup(InputConfig);
209     Вызывает NetworkPhysicsComponent->CreateDataHistory<FPhysicsModularVehicleTraits>(this)
211     Если (bIsLocallyControlled)
213       Вызывает NetworkPhysicsComponent->SetIsRelayingLocalInputs(true)
219 Записывает в NextConstructionIndex значение 0
221 Вызывает ActorsToIgnore.Add(GetOwner())
```

<a id="sym-221956"></a>

## UModularVehicleBaseComponent::OnDestroyPhysicsState

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleBaseComponent.cpp, строка 225 · function

```
void UModularVehicleBaseComponent::OnDestroyPhysicsState()
```

AST · строки 225–246

```
227 Вызывает Super::OnDestroyPhysicsState()
229 Если (ClusterUnionComponent)
231   Вызывает ClusterUnionComponent->OnComponentAddedNativeEvent.RemoveAll(this)
232   Вызывает ClusterUnionComponent->OnComponentRemovedNativeEvent.RemoveAll(this)
235 Вызывает OnModuleAddedNativeEvent.RemoveAll(this)
236 Вызывает OnModuleRemovedNativeEvent.RemoveAll(this)
238 Вызывает DestroyVehicleSim()
240 Если (bUsingNetworkPhysicsPrediction && NetworkPhysicsComponent)
242   Вызывает NetworkPhysicsComponent->RemoveDataHistory()
245 Записывает в CachedPhysicsProxy значение nullptr
```

<a id="sym-221957"></a>

## UModularVehicleBaseComponent::GenerateNewGuid

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleBaseComponent.cpp, строка 248 · function

```
int UModularVehicleBaseComponent::GenerateNewGuid()
```

AST · строки 248–252

```
250 Объявляет — static int Val = 0;
251 Возвращает Val++
```

<a id="sym-221958"></a>

## UModularVehicleBaseComponent::CacheRootPhysicsObject

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleBaseComponent.cpp, строка 254 · function

```
void UModularVehicleBaseComponent::CacheRootPhysicsObject(IPhysicsProxyBase * Proxy)
```

AST · строки 254–291

```
256 Вызывает Chaos::EnsureIsInGameThreadContext()
257 Объявляет — using namespace Chaos;
258 Записывает в RootPhysicsObject значение nullptr
260 Если (Proxy == nullptr)
262   Завершает вызов без значения
265 Выбор ветви — switch (Proxy->GetType())
267   Ветка EPhysicsProxyType::ClusterUnionProxy
269     Если (FClusterUnionPhysicsProxy* CUProxy = static_cast<FClusterUnionPhysicsProxy*>(Proxy))
271       Записывает в RootPhysicsObject значение CUProxy->GetPhysicsObjectHandle()
274     Выходит из ближайшего цикла или switch — break;
276   Ветка EPhysicsProxyType::SingleParticleProxy
278     Если (FSingleParticlePhysicsProxy* ParticleProxy = static_cast<FSingleParticlePhysicsProxy*>(Proxy))
280       Записывает в RootPhysicsObject значение ParticleProxy->GetPhysicsObject()
283     Выходит из ближайшего цикла или switch — break;
285   Ветка default
287     Вызывает UE_LOGF(LogModularBase, Error, "Unsupported Particle type")
289     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-221959"></a>

## UModularVehicleBaseComponent::CreateAssociatedSimComponents

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleBaseComponent.cpp, строка 293 · function

```
void UModularVehicleBaseComponent::CreateAssociatedSimComponents(USceneComponent * ParentComponent,USceneComponent * AttachedComponent,int ParentIndex,int InTransformIndex,Chaos::FSimTreeUpdates & TreeUpdatesOut)
```

AST · строки 293–462

```
295 Объявляет — using namespace Chaos;
296 Если (AttachedComponent == nullptr || ClusterUnionComponent == nullptr)
298   Завершает вызов без значения
301 Вызывает UE_LOGF(LogModularBase, Log, "CreateAssociatedSimComponents Attaching %ls, TransformIndex %d", *AttachedComponent->GetName(), InTransformIndex)
303 Объявляет — TArray<Chaos::FClusterUnionChildData> ChildParticles = ClusterUnionComponent->GetPhysicsProxy()->GetSyncedData_External().ChildParticles;
305 Если (InTransformIndex >= ChildParticles.Num())
308   Вызывает ensureMsgf(false, TEXT("Unexpected state - likely due to adding and removing components on same frame leading to an array indexing issue") )
309   Завершает вызов без значения
312 Объявляет — int TransformIndex = InTransformIndex;
313 Если (RootPhysicsObject == nullptr)
315   Вызывает CacheRootPhysicsObject(GetPhysicsProxy())
319 Если (IVehicleSimBaseComponentInterface* ComponentInterface = Cast<IVehicleSimBaseComponentInterface>(AttachedComponent))
323   Если (ParentComponent)
325     Если (USkeletalMeshComponent* SKMComponent = Cast<USkeletalMeshComponent>(ParentComponent))
327       Объявляет — const FName BoneName = ComponentInterface->GetBoneName();
329       Объявляет — int32 BodyBoneIndex = INDEX_NONE;
331       Цикл — for (int32 ArrayIndex = 0; ArrayIndex < SKMComponent->Bodies.Num(); ArrayIndex++)
334         Если (SKMComponent->Bodies[ArrayIndex] && SKMComponent->Bodies[ArrayIndex]->IsValidBodyInstance())
336           Объявляет — const FName BodyName = SKMComponent->Bodies[ArrayIndex]->GetBodySetup()->BoneName;
338           Если (BodyName == BoneName)
340             Записывает в BodyBoneIndex значение ArrayIndex
341             Выходит из ближайшего цикла или switch — break;
347       Если (BodyBoneIndex != INDEX_NONE)
349         Записывает в TransformIndex значение InTransformIndex + BodyBoneIndex
353     Иначе
355       Записывает в TransformIndex значение InTransformIndex
360   Вызывает ensure(TransformIndex < ChildParticles.Num())
362   Если (Chaos::ISimulationModuleBase* NewModule = ComponentInterface->CreateNewCoreModule())
364     Объявляет — FTransform ClusterUnionComponentTransform = ClusterUnionComponent->GetComponentTransform();
365     Объявляет — FTransform ComponentTransform = AttachedComponent->GetComponentTransform().GetRelativeTransform(ClusterUnionComponentTransform);
366     Объявляет — int TreeIndex = INDEX_NONE;
368     Объявляет — TUniquePtr<Chaos::FSimModuleTree>& SimModuleTree = VehicleSimulationPT->AccessSimComponentTree();
370     Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
371       Объявляет — FString DebugString;
372       Вызывает NewModule->GetDebugString(DebugString)
373       Вызывает UE_LOGF(LogModularBase, Log, "CreateAssociatedSimComponents Found Sim Component %ls (%ls)", *NewModule->GetDebugName(), *DebugString)
376     Объявляет — FVector LocalOffset(0, 0, 0);
377     Объявляет — FVector LocalOffsetCOM(0, 0, 0);
378     Объявляет — FTransform PhysicsTransform = FTransform::Identity;
380     Объявляет — FTransform InitialTransform = ChildParticles[TransformIndex].ChildToParent;
381     Вызывает InitialTransform.SetLocation(InitialTransform.GetLocation())
382     Вызывает NewModule->SetSimModuleTree(SimModuleTree.Get())
383     Записывает в TreeIndex значение TreeUpdatesOut.AddNodeBelow(ParentIndex, NewModule)
384     Вызывает NewModule->SetTransformIndex(TransformIndex)
385     Вызывает NewModule->SetParticleIndex(ChildParticles[TransformIndex].ParticleIdx)
387     Вызывает NewModule->SetIntactTransform(FTransform::Identity)
388     Вызывает NewModule->SetClusteredTransform(InitialTransform)
389     Вызывает NewModule->SetClustered(true)
391     Объявляет — FVehicleComponentData& ComponentData = ComponentToPhysicsObjects.FindOrAdd(AttachedComponent);
392     Записывает в ComponentData.Guid значение GenerateNewGuid()
393     Вызывает NewModule->SetGuid(ComponentData.Guid)
395     Вызывает PhysicsGuidToComponent.Add(ComponentData.Guid, AttachedComponent)
397     Вызывает NewModule->SetInitialParticleTransform(InitialTransform)
398     Вызывает NewModule->SetComponentTransform(ComponentTransform)
400     Объявляет — FTransform ClusterredTransform(FQuat::Identity, InitialTransform.GetLocation());
401     Вызывает NewModule->SetClusteredTransform(ClusterredTransform)
403     Объявляет — const bool bIsAnimationEnabled = ComponentInterface->GetAnimationEnabled();
404     Объявляет — const FName ComponentBoneName = ComponentInterface->GetBoneName();
407     Если (bIsAnimationEnabled)
411       Объявляет — int FoundIndex = INDEX_NONE;
412       Если (ComponentBoneName != NAME_None)
414         Цикл — for (int I = 0; I < ModuleAnimationSetups.Num(); I++)
416           Если (ModuleAnimationSetups[I].BoneName == ComponentBoneName)
418             Записывает в FoundIndex значение I
419             Выходит из ближайшего цикла или switch — break;
424       Объявляет — const FVector& ComponentAnimationOffset = ComponentInterface->GetAnimationOffset();
425       Если (FoundIndex != INDEX_NONE)
427         Вызывает NewModule->SetAnimationData(ComponentBoneName, ComponentAnimationOffset, FoundIndex)
429       Иначе
431         Вызывает NewModule->SetAnimationData(ComponentBoneName, ComponentAnimationOffset, ModuleAnimationSetups.Num())
432         Объявляет — FModuleAnimationSetup AnimSetup(NewModule->GetBoneName(), TransformIndex);
433         Вызывает ModuleAnimationSetups.Add(AnimSetup)
438     Вызывает ComponentInterface->SetTreeIndex(TreeIndex)
439     Записывает в ParentIndex значение TreeIndex
441     Если (GetPhysicsProxy())
443       Вызывает NewModule->OnConstruction_External(RootPhysicsObject)
449 Объявляет — TArray<USceneComponent*> Children;
450 Вызывает AttachedComponent->GetChildrenComponents(false, Children)
453 Перебор — for (USceneComponent* Child : Children)
455   Если (IVehicleSimBaseComponentInterface* ChildSimComponent = Cast<IVehicleSimBaseComponentInterface>(Child))
457     Вызывает CreateAssociatedSimComponents(AttachedComponent, Child, ParentIndex, TransformIndex, TreeUpdatesOut)
461 Вызывает UpdatePhysicalProperties()
```

<a id="sym-221960"></a>

## FindVisualComponentToAnimate

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleBaseComponent.cpp, строка 473 · function

```
USceneComponent * FindVisualComponentToAnimate(USceneComponent * SimComponent)
```

AST · строки 473–508

```
475 Если (!SimComponent)
477   Возвращает nullptr
480 Объявляет — USceneComponent* Current = SimComponent->GetAttachParent();
482 Цикл с условием — while (Current)
487   Если (UStaticMeshComponent* StaticMesh = Cast<UStaticMeshComponent>(Current))
489     Возвращает StaticMesh
493   Если (USkeletalMeshComponent* SkeletalMesh = Cast<USkeletalMeshComponent>(Current))
496     Возвращает SkeletalMesh
504   Записывает в Current значение Current->GetAttachParent()
507 Возвращает nullptr
```

<a id="sym-221961"></a>

## UModularVehicleBaseComponent::CreateIndependentSimComponents

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleBaseComponent.cpp, строка 514 · function

```
void UModularVehicleBaseComponent::CreateIndependentSimComponents(USceneComponent * RootComponent,USceneComponent * AttachedComponent,int ParentIndex,int TransformIndex,Chaos::FSimTreeUpdates & TreeUpdatesOut)
```

AST · строки 514–692

```
516 Объявляет — using namespace Chaos;
517 Если (AttachedComponent == nullptr || RootComponent == nullptr)
519   Завершает вызов без значения
522 Если (RootPhysicsObject == nullptr)
524   Вызывает CacheRootPhysicsObject(GetPhysicsProxy())
527 Вызывает UE_LOGF(LogModularBase, Log, "CreateIndependentSimComponents Attaching %ls, TransformIndex %d", *AttachedComponent->GetName(), TransformIndex)
529 Если (IVehicleSimBaseComponentInterface* ComponentInterface = Cast<IVehicleSimBaseComponentInterface>(AttachedComponent))
531   Если (Chaos::ISimulationModuleBase* NewModule = ComponentInterface->CreateNewCoreModule())
533     Объявляет — FTransform RootComponentTransform = RootComponent->GetComponentTransform();
534     Объявляет — FTransform ComponentTransform = AttachedComponent->GetComponentTransform().GetRelativeTransform(RootComponentTransform);
537     Объявляет — USceneComponent* VisualComponent = FindVisualComponentToAnimate(AttachedComponent);
538     Если (VisualComponent && (VisualComponent != RootComponent))
540       Записывает в ComponentTransform значение VisualComponent->GetComponentTransform().GetRelativeTransform(RootComponentTransform)
543     Объявляет — const FName BoneName = ComponentInterface->GetBoneName();
547     Если (USkeletalMeshComponent* RootSKMComponent = Cast<USkeletalMeshComponent>(RootComponent))
549       Если (BoneName != NAME_None)
551         Цикл — for (int32 ArrayIndex = 0; ArrayIndex < RootSKMComponent->Bodies.Num(); ArrayIndex++)
553           Если (FBodyInstance* BodyInstance = RootSKMComponent->Bodies[ArrayIndex])
555             Если (UBodySetup* BodySetup = BodyInstance->GetBodySetup())
557               Объявляет — const FName BodyName = BodySetup->BoneName;
559               Если (BodyName == BoneName)
566                 Объявляет — const int32 BoneIndex = RootSKMComponent->GetBoneIndex(BoneName);
567                 Если (BoneIndex != INDEX_NONE)
569                   Записывает в ComponentTransform значение RootSKMComponent->GetBoneTransform(BoneIndex).GetRelativeTransform(RootComponentTransform)
572                 Записывает в BodyInstance->bSimulatePhysics значение false
573                 Записывает в RootSKMComponent->bBlendPhysics значение false
575                 Вызывает UE_LOGF(LogModularBase, Log, "  -> Found bone '%ls' in ROOT skeletal mesh '%ls'", *BoneName.ToString(), *RootSKMComponent->GetName())
576                 Выходит из ближайшего цикла или switch — break;
584     Объявляет — int TreeIndex = INDEX_NONE;
585     Объявляет — TUniquePtr<Chaos::FSimModuleTree>& SimModuleTree = VehicleSimulationPT->AccessSimComponentTree();
587     Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
588       Объявляет — FString DebugString;
589       Вызывает NewModule->GetDebugString(DebugString)
590       Вызывает UE_LOGF(LogModularBase, Log, "CreateIndependentSimComponents Found Sim Component %ls (%ls)", *NewModule->GetDebugName(), *DebugString)
593     Объявляет — FVector LocalOffset(0, 0, 0);
594     Объявляет — FVector LocalOffsetCOM(0, 0, 0);
595     Объявляет — FTransform PhysicsTransform = FTransform::Identity;
597     Объявляет — FTransform InitialTransform = ComponentTransform;
598     Вызывает InitialTransform.SetLocation(InitialTransform.GetLocation())
599     Вызывает NewModule->SetSimModuleTree(SimModuleTree.Get())
600     Записывает в TreeIndex значение TreeUpdatesOut.AddNodeBelow(ParentIndex, NewModule)
601     Вызывает NewModule->SetTransformIndex(TransformIndex)
602     Вызывает NewModule->SetParticleIndex(Chaos::FUniqueIdx())
604     Вызывает NewModule->SetIntactTransform(FTransform::Identity)
605     Вызывает NewModule->SetClusteredTransform(InitialTransform)
606     Вызывает NewModule->SetClustered(true)
608     Объявляет — FVehicleComponentData& ComponentData = ComponentToPhysicsObjects.FindOrAdd(AttachedComponent);
609     Записывает в ComponentData.Guid значение GenerateNewGuid()
610     Вызывает NewModule->SetGuid(ComponentData.Guid)
613     Если (VisualComponent != RootComponent)
615       Записывает в ComponentData.VisualComponentToAnimate значение VisualComponent
618     Вызывает PhysicsGuidToComponent.Add(ComponentData.Guid, AttachedComponent)
620     Вызывает NewModule->SetInitialParticleTransform(InitialTransform)
621     Вызывает NewModule->SetComponentTransform(ComponentTransform)
623     Объявляет — FTransform ClusterredTransform(FQuat::Identity, InitialTransform.GetLocation());
624     Вызывает NewModule->SetClusteredTransform(ClusterredTransform)
626     Объявляет — const bool bIsAnimationEnabled = ComponentInterface->GetAnimationEnabled();
627     Объявляет — const FName ComponentBoneName = ComponentInterface->GetBoneName();
630     Если (bIsAnimationEnabled)
634       Объявляет — int FoundIndex = INDEX_NONE;
635       Если (ComponentBoneName != NAME_None)
637         Цикл — for (int I = 0; I < ModuleAnimationSetups.Num(); I++)
639           Если (ModuleAnimationSetups[I].BoneName == ComponentBoneName)
641             Записывает в FoundIndex значение I
642             Выходит из ближайшего цикла или switch — break;
647       Объявляет — const FVector& ComponentAnimationOffset = ComponentInterface->GetAnimationOffset();
648       Если (FoundIndex != INDEX_NONE)
650         Вызывает NewModule->SetAnimationData(ComponentBoneName, ComponentAnimationOffset, FoundIndex)
652       Иначе
654         Вызывает NewModule->SetAnimationData(ComponentBoneName, ComponentAnimationOffset, ModuleAnimationSetups.Num())
655         Объявляет — FModuleAnimationSetup AnimSetup(NewModule->GetBoneName(), TransformIndex);
659         Записывает в AnimSetup.ModuleGUID значение ComponentData.Guid
660         Записывает в AnimSetup.InitialRotOffset значение ComponentTransform.GetRotation()
661         Записывает в AnimSetup.InitialLocOffset значение ComponentTransform.GetTranslation()
663         Вызывает ModuleAnimationSetups.Add(AnimSetup)
668     Вызывает ComponentInterface->SetTreeIndex(TreeIndex)
669     Записывает в ParentIndex значение TreeIndex
671     Если (GetPhysicsProxy())
673       Вызывает NewModule->OnConstruction_External(RootPhysicsObject)
679 Объявляет — TArray<USceneComponent*> Children;
680 Вызывает AttachedComponent->GetChildrenComponents(false, Children)
683 Перебор — for (USceneComponent* Child : Children)
685   Если (USceneComponent* ChildSimComponent = Cast<USceneComponent>(Child))
687     Вызывает CreateIndependentSimComponents(RootComponent, Child, ParentIndex, TransformIndex, TreeUpdatesOut)
691 Вызывает UpdatePhysicalProperties()
```

<a id="sym-221962"></a>

## UModularVehicleBaseComponent::AddSimModule

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleBaseComponent.cpp, строка 695 · function

```
int UModularVehicleBaseComponent::AddSimModule(Chaos::ISimulationModuleBase * NewModule,const FTransform & LocalTransform,int ParentIndex,int TransformIndex)
```

AST · строки 695–736

```
697 Если (VehicleSimulationPT == nullptr)
699   Вызывает ensureMsgf(false, TEXT("VehicleSimulationPT ptr is null, This is unexpected behaviour."))
700   Возвращает INDEX_NONE
703 Объявляет — TUniquePtr<Chaos::FSimModuleTree>& SimModuleTree = VehicleSimulationPT->AccessSimComponentTree();
705 Объявляет — FVector LocalOffset(0, 0, 0);
706 Объявляет — FVector LocalOffsetCOM(0, 0, 0);
707 Объявляет — FTransform PhysicsTransform = FTransform::Identity;
709 Объявляет — FTransform InitialTransform = LocalTransform;
710 Вызывает InitialTransform.SetLocation(InitialTransform.GetLocation())
711 Вызывает NewModule->SetSimModuleTree(SimModuleTree.Get())
712 Объявляет — int TreeIndex = StoredTreeUpdates.AddNodeBelow(ParentIndex, NewModule);
714 Вызывает NewModule->SetGuid(GenerateNewGuid())
716 Вызывает NewModule->SetTransformIndex(TransformIndex)
717 Вызывает NewModule->SetParticleIndex(Chaos::FUniqueIdx())
719 Вызывает NewModule->SetIntactTransform(FTransform::Identity)
720 Вызывает NewModule->SetClusteredTransform(InitialTransform)
721 Вызывает NewModule->SetClustered(true)
723 Вызывает NewModule->SetInitialParticleTransform(InitialTransform)
724 Вызывает NewModule->SetComponentTransform(LocalTransform)
726 Объявляет — FTransform ClusterredTransform(FQuat::Identity, InitialTransform.GetLocation());
727 Вызывает NewModule->SetClusteredTransform(ClusterredTransform)
729 Вызывает NewModule->SetAnimationData(NewModule->GetBoneName(), NewModule->GetAnimationOffset(), ModuleAnimationSetups.Num())
730 Объявляет — FModuleAnimationSetup AnimSetup(NewModule->GetBoneName(), TransformIndex, NewModule->GetGuid());
731 Записывает в AnimSetup.InitialRotOffset значение InitialTransform.GetRotation()
732 Записывает в AnimSetup.InitialLocOffset значение InitialTransform.GetTranslation()
733 Вызывает ModuleAnimationSetups.Add(AnimSetup)
735 Возвращает TreeIndex
```

<a id="sym-221963"></a>

## UModularVehicleBaseComponent::RemoveSimModule

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleBaseComponent.cpp, строка 738 · function

```
void UModularVehicleBaseComponent::RemoveSimModule(int ModuleGuid)
```

Передаёт управление StoredTreeUpdates.RemoveNode с аргументами ModuleGuid. Сам вызов записан как отдельная инструкция.

AST · строки 738–741

```
740 Вызывает StoredTreeUpdates.RemoveNode(ModuleGuid)
```

<a id="sym-221964"></a>

## UModularVehicleBaseComponent::FinalizeModuleUpdates

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleBaseComponent.cpp, строка 743 · function

```
void UModularVehicleBaseComponent::FinalizeModuleUpdates()
```

AST · строки 743–755

```
745 Вызывает ActionTreeUpdates(&StoredTreeUpdates)
746 Вызывает StoredTreeUpdates.ClearUpdates()
748 Если (RootPhysicsObject == nullptr)
750   Вызывает ensure(GetPhysicsProxy() != nullptr)
751   Вызывает CacheRootPhysicsObject(GetPhysicsProxy())
754 Вызывает UpdatePhysicalProperties()
```

<a id="sym-221965"></a>

## UModularVehicleBaseComponent::UpdatePhysicalProperties

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleBaseComponent.cpp, строка 758 · function

```
void UModularVehicleBaseComponent::UpdatePhysicalProperties()
```

AST · строки 758–780

```
760 Если (ClusterUnionComponent)
762   Если (Chaos::FClusterUnionPhysicsProxy* Proxy = ClusterUnionComponent->GetPhysicsProxy())
764     Объявляет — Chaos::FPBDRigidsSolver* Solver = Proxy->GetSolver<Chaos::FPBDRigidsSolver>();
765     Вызывает Solver->EnqueueCommandImmediate([Proxy, this]() mutable { Proxy->GetParticle_Internal()->SetLinearEtherDrag(LinearDamping); Proxy->GetParticle_Internal()->SetAngularEtherDrag(AngularDamping); })
773 Если (RootPhysicsObject)
775   Объявляет — TArray<Chaos::FPhysicsObjectHandle> PhysicsObjects{ RootPhysicsObject };
776   Объявляет — FLockedWritePhysicsObjectExternalInterface Interface = FPhysicsObjectExternalInterface::LockWrite(PhysicsObjects);
777   Вызывает Interface->SetLinearEtherDrag(PhysicsObjects, LinearDamping)
778   Вызывает Interface->SetAngularEtherDrag(PhysicsObjects, AngularDamping)
```

<a id="sym-221966"></a>

## UModularVehicleBaseComponent::UpdatePhysicalProperties::__anon088037d90102

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleBaseComponent.cpp, строка 766 · function

```
UModularVehicleBaseComponent::UpdatePhysicalProperties::__anon088037d90102()
```

Лямбда AST · строки 766–769

```
765 Захват лямбды — [Proxy, this]
767 Вызывает Proxy->GetParticle_Internal()->SetLinearEtherDrag(LinearDamping)
768 Вызывает Proxy->GetParticle_Internal()->SetAngularEtherDrag(AngularDamping)
```

<a id="sym-221967"></a>

## UModularVehicleBaseComponent::BeginPlay

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleBaseComponent.cpp, строка 782 · function

```
void UModularVehicleBaseComponent::BeginPlay()
```

AST · строки 782–832

```
784 Вызывает Super::BeginPlay()
787 Объявляет — const bool bHasAuthority = GetOwner()->HasAuthority();
788 Если (bHasAuthority)
790   Если (bAutoAddComponentsFromWorld && (DelayClusteringCount == 0))
792     Вызывает AddOverlappingComponentsToCluster()
794   Иначе
794     Если (ClusterUnionComponent)
797       Вызывает AddComponentsFromOwnedActor()
802 Если (!bAutoAddComponentsFromWorld && !ClusterUnionComponent)
804   Если (VehicleSimulationPT)
806     Если (AActor* Owner = GetOwner())
808       Если (USceneComponent* RootBodyComponent = Owner->GetRootComponent())
810         Если (UPrimitiveComponent* Prim = Cast<UPrimitiveComponent>(RootBodyComponent))
812           Если (FBodyInstance* BI = Prim->GetBodyInstance())
815             Объявляет — IPhysicsProxyBase* Proxy = BI->GetPhysicsActorHandle();
816             Вызывает CacheRootPhysicsObject(Proxy)
819           Объявляет — int ParentID = FindParentsLastSimComponent(RootBodyComponent);
821           Объявляет — Chaos::FSimTreeUpdates LatestTreeUpdates;
822           Вызывает CreateIndependentSimComponents(RootBodyComponent, RootBodyComponent, ParentID, NextTransformIndex, LatestTreeUpdates)
824           Объявляет — Chaos::FSimTreeUpdates* NextTreeUpdates = &LatestTreeUpdates;
825           Вызывает ActionTreeUpdates(NextTreeUpdates)
```

<a id="sym-221968"></a>

## UModularVehicleBaseComponent::SetupInputConfiguration

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleBaseComponent.cpp, строка 834 · function

```
void UModularVehicleBaseComponent::SetupInputConfiguration()
```

AST · строки 834–871

```
838 Объявляет — TArray<FModuleInputSetup> CombinedInputConfiguration;
839 Вызывает AssimilateComponentInputs(CombinedInputConfiguration)
841 Если (!InputProducer && InputProducerClass)
843   Записывает в InputProducer значение NewObject<UVehicleInputProducerBase>(this, InputProducerClass)
846 Если (InputProducer)
848   Вызывает InputProducer->InitializeContainer(CombinedInputConfiguration, InputNameMap, InputQuantizationType)
849   Если (InputProducer->GetTestInputBuffer())
852     Вызывает VehicleSimulationPT->SetTestInputBuffer(*InputProducer->GetTestInputBuffer(), InputProducer->IsLoopingTestInputBuffer(), InputProducer->GetTestInputStartFrame())
856 Вызывает InputsContainer.Initialize(CombinedInputConfiguration, InputNameMap)
857 Вызывает StateInputContainer.Initialize(StateInputConfiguration, StateNameMap)
859 Если (!bUsingNetworkPhysicsPrediction)
861   Записывает в ReplicatedState.Container значение InputsContainer
864 Если (VehicleSimulationPT)
866   Вызывает VehicleSimulationPT->SetInputQuantizationType(InputQuantizationType)
867   Вызывает VehicleSimulationPT->SetInputMappings(InputNameMap)
868   Вызывает VehicleSimulationPT->SetStateMappings(StateNameMap)
```

<a id="sym-221969"></a>

## UModularVehicleBaseComponent::TickComponent

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleBaseComponent.cpp, строка 873 · function

```
void UModularVehicleBaseComponent::TickComponent(float DeltaTime,ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

AST · строки 873–883

```
875 Вызывает Super::TickComponent(DeltaTime, TickType, ThisTickFunction)
877 Объявляет — const bool bHasAuthority = GetOwner()->HasAuthority();
878 Если (bAutoAddComponentsFromWorld && bHasAuthority && (++ClusteringCount == DelayClusteringCount))
880   Вызывает AddOverlappingComponentsToCluster()
```

<a id="sym-221970"></a>

## UModularVehicleBaseComponent::CreateOrUpdateComponentAddOrder

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleBaseComponent.cpp, строка 885 · function

```
void UModularVehicleBaseComponent::CreateOrUpdateComponentAddOrder(USceneComponent * InComponent,int32 InNextConstructionIndex)
```

AST · строки 885–903

```
887 Если (InComponent)
889   Перебор — for (FConstructionData& Data : ConstructionDatas)
891     Если (Data.Component == InComponent)
893       Записывает в Data.ConstructionIndex значение InNextConstructionIndex
894       Завершает вызов без значения
898   Объявляет — FConstructionData ConstructionData;
899   Записывает в ConstructionData.Component значение InComponent
900   Записывает в ConstructionData.ConstructionIndex значение InNextConstructionIndex
901   Вызывает ConstructionDatas.Add(ConstructionData)
```

<a id="sym-221971"></a>

## UModularVehicleBaseComponent::FindComponentAddOrder

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleBaseComponent.cpp, строка 905 · function

```
int32 UModularVehicleBaseComponent::FindComponentAddOrder(USceneComponent * InComponent)
```

AST · строки 905–927

```
907 Объявляет — int32 ComponentAddOrder = INDEX_NONE;
909 Если (InComponent)
911   Перебор — for (const FConstructionData& Data : ConstructionDatas)
913     Если (Data.Component == InComponent)
915       Записывает в ComponentAddOrder значение Data.ConstructionIndex
916       Выходит из ближайшего цикла или switch — break;
920   Если (ComponentAddOrder == INDEX_NONE)
922     Вызывает UE_LOGF(LogModularBase, Warning, "FindComponentAddOrder failed to find component %ls", *InComponent->GetName())
926 Возвращает ComponentAddOrder
```

<a id="sym-221972"></a>

## UModularVehicleBaseComponent::FindAndRemoveNextPendingUpdate

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleBaseComponent.cpp, строка 929 · function

```
bool UModularVehicleBaseComponent::FindAndRemoveNextPendingUpdate(int32 NextIndex,Chaos::FSimTreeUpdates * OutData)
```

AST · строки 929–951

```
931 Объявляет — bool bFound = false;
932 Перебор — for (const TPair<TObjectKey<USceneComponent>, Chaos::FSimTreeUpdates>& Kvp : PendingTreeUpdates)
934   Если (USceneComponent* Component = Kvp.Key.ResolveObjectPtr())
936     Если (FindComponentAddOrder(Component) == NextIndex)
938       Записывает в *OutData значение PendingTreeUpdates.FindAndRemoveChecked(Component)
939       Записывает в bFound значение true
940       Выходит из ближайшего цикла или switch — break;
945 Если (!bFound)
947   Вызывает UE_LOGF(LogModularBase, Warning, "FindAndRemoveNextPendingUpdate failed to find data for index %d", NextIndex)
950 Возвращает bFound
```

<a id="sym-221973"></a>

## UModularVehicleBaseComponent::AddActorsToIgnore

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleBaseComponent.cpp, строка 953 · function

```
void UModularVehicleBaseComponent::AddActorsToIgnore(TArray<AActor * > & ActorsIn)
```

AST · строки 953–959

```
955 Перебор — for (AActor* Actor : ActorsIn)
957   Вызывает ActorsToIgnore.AddUnique(Actor)
```

<a id="sym-221974"></a>

## UModularVehicleBaseComponent::RemoveActorsToIgnore

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleBaseComponent.cpp, строка 961 · function

```
void UModularVehicleBaseComponent::RemoveActorsToIgnore(TArray<AActor * > & ActorsIn)
```

AST · строки 961–967

```
963 Перебор — for (AActor* Actor : ActorsIn)
965   Вызывает ActorsToIgnore.Remove(Actor)
```

<a id="sym-221975"></a>

## UModularVehicleBaseComponent::PreTickGT

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleBaseComponent.cpp, строка 969 · function

```
void UModularVehicleBaseComponent::PreTickGT(float DeltaTime)
```

AST · строки 969–984

```
971 Если (PendingTreeUpdates.Num() > 0)
973   Объявляет — Chaos::FSimTreeUpdates Updates;
974   Цикл с условием — while (FindAndRemoveNextPendingUpdate(LastComponentAddIndex + 1, &Updates))
976     Вызывает ActionTreeUpdates(&Updates)
977     Операция — LastComponentAddIndex++
982 Вызывает UpdateState(DeltaTime)
```

<a id="sym-221976"></a>

## UModularVehicleBaseComponent::UpdateState

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleBaseComponent.cpp, строка 986 · function

```
void UModularVehicleBaseComponent::UpdateState(float DeltaTime)
```

AST · строки 986–1018

```
989 Объявляет — bool bProcessLocally = IsLocallyControlled();
993 Если (bProcessLocally && PVehicleOutput)
995   Если (!bUsingNetworkPhysicsPrediction)
998     Если (InputProducer)
1000       Объявляет — FModuleInputContainer ServerInputsContainer;
1001       Вызывает InputProducer->ProduceInput(0, 0, InputNameMap, ServerInputsContainer)
1002       Вызывает ServerUpdateState(ServerInputsContainer, bKeepVehicleAwake)
1006   Если (PawnOwner && PawnOwner->IsNetMode(NM_Client))
1008     Вызывает MarkForClientCameraUpdate()
1012 Если (!bUsingNetworkPhysicsPrediction)
1015   Записывает в InputsContainer значение ReplicatedState.Container
1016   Записывает в bKeepVehicleAwake значение ReplicatedState.KeepAwake
```

<a id="sym-221977"></a>

## UModularVehicleBaseComponent::ServerUpdateState_Validate

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleBaseComponent.cpp, строка 1020 · function

```
bool UModularVehicleBaseComponent::ServerUpdateState_Validate(const FModuleInputContainer & InputsIn,bool KeepAwake)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1020–1023

```
1022 Возвращает true
```

<a id="sym-221978"></a>

## UModularVehicleBaseComponent::ServerUpdateState_Implementation

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleBaseComponent.cpp, строка 1025 · function

```
void UModularVehicleBaseComponent::ServerUpdateState_Implementation(const FModuleInputContainer & InputsIn,bool KeepAwake)
```

AST · строки 1025–1035

```
1028 Записывает в ReplicatedState.KeepAwake значение KeepAwake
1029 Записывает в ReplicatedState.Container значение InputsIn
1031 Вызывает MARK_PROPERTY_DIRTY_FROM_NAME(UModularVehicleBaseComponent, ReplicatedState, this)
1034 Записывает в InputsContainer значение InputsIn
```

<a id="sym-221979"></a>

## UModularVehicleBaseComponent::SetCurrentAsyncData

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleBaseComponent.cpp, строка 1038 · function

```
void UModularVehicleBaseComponent::SetCurrentAsyncData(FChaosSimModuleManagerAsyncOutput * CurOutput,FChaosSimModuleManagerAsyncOutput * NextOutput,float Alpha,int32 VehicleManagerTimestamp)
```

Передаёт управление SetCurrentAsyncDataInternal с аргументами CurOutput, NextOutput, Alpha, VehicleManagerTimestamp. Сам вызов записан как отдельная инструкция.

AST · строки 1038–1041

```
1040 Вызывает SetCurrentAsyncDataInternal(CurOutput, NextOutput, Alpha, VehicleManagerTimestamp)
```

<a id="sym-221980"></a>

## UModularVehicleBaseComponent::SetCurrentAsyncDataInternal

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleBaseComponent.cpp, строка 1046 · function

```
void UModularVehicleBaseComponent::SetCurrentAsyncDataInternal(FChaosSimModuleManagerAsyncOutput * CurOutput,FChaosSimModuleManagerAsyncOutput * NextOutput,float Alpha,int32 VehicleManagerTimestamp)
```

AST · строки 1046–1088

```
1048 Вызывает ensure(CurAsyncOutput == nullptr)
1050 Записывает в NextAsyncOutput значение nullptr
1051 Записывает в OutputInterpAlpha значение 0.f
1054 Если (CurOutput)
1056   Цикл — for (int32 CurOutputIdx = 0; CurOutputIdx < CurOutput->VehicleOutputs.Num(); ++CurOutputIdx)
1058     Объявляет — FModularVehicleAsyncOutput* VehicleOutput = CurOutput->VehicleOutputs[CurOutputIdx].Get();
1059     Если (VehicleOutput && VehicleOutput->bValid && VehicleOutput->Type == CurAsyncType)
1061       Если (VehicleOutput->Vehicle == this)
1064         Записывает в CurAsyncOutput значение VehicleOutput
1065         Выходит из ближайшего цикла или switch — break;
1072 Если (NextOutput)
1074   Цикл — for (int32 NextOutputIdx = 0; NextOutputIdx < NextOutput->VehicleOutputs.Num(); ++NextOutputIdx)
1076     Объявляет — FModularVehicleAsyncOutput* VehicleNextOutput = NextOutput->VehicleOutputs[NextOutputIdx].Get();
1077     Если (VehicleNextOutput && VehicleNextOutput->bValid && VehicleNextOutput->Type == CurAsyncType)
1079       Если (VehicleNextOutput->Vehicle == this)
1081         Записывает в NextAsyncOutput значение VehicleNextOutput
1082         Записывает в OutputInterpAlpha значение Alpha
1083         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-221981"></a>

## UModularVehicleBaseComponent::GetPhysicsProxy

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleBaseComponent.cpp, строка 1090 · function

```
IPhysicsProxyBase * UModularVehicleBaseComponent::GetPhysicsProxy() const
```

AST · строки 1090–1110

```
1092 Если (CachedPhysicsProxy)
1094   Возвращает CachedPhysicsProxy
1098 Если (ClusterUnionComponent)
1100   Возвращает CachedPhysicsProxy = ClusterUnionComponent->GetPhysicsProxy()
1104 Если (const FBodyInstance* BodyInstance = UpdatedPrimitive ? UpdatedPrimitive->GetBodyInstance() : nullptr)
1106   Возвращает CachedPhysicsProxy = BodyInstance->GetPhysicsActor()
1109 Возвращает nullptr
```

<a id="sym-221982"></a>

## UModularVehicleBaseComponent::FindModuleOutputFromGuid

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleBaseComponent.cpp, строка 1112 · function

```
Chaos::FSimOutputData * UModularVehicleBaseComponent::FindModuleOutputFromGuid(const FPhysicsVehicleOutput & OutputContainer,int Guid) const
```

AST · строки 1112–1123

```
1114 Перебор — for (Chaos::FSimOutputData* DataPtr : OutputContainer.SimTreeOutputData)
1116   Если (DataPtr && (DataPtr->ModuleGuid == Guid))
1118     Возвращает DataPtr
1122 Возвращает nullptr
```

<a id="sym-221983"></a>

## UModularVehicleBaseComponent::SetClusterComponent

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleBaseComponent.cpp, строка 1125 · function

```
void UModularVehicleBaseComponent::SetClusterComponent(UClusterUnionComponent * InPhysicalComponent)
```

Выполняет присваивание ClusterUnionComponent из InPhysicalComponent. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1125–1128

```
1127 Записывает в ClusterUnionComponent значение InPhysicalComponent
```

<a id="sym-221984"></a>

## UModularVehicleBaseComponent::ParallelUpdate

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleBaseComponent.cpp, строка 1133 · function

```
void UModularVehicleBaseComponent::ParallelUpdate(const Chaos::FCreatedModules & ModuleEvents)
```

AST · строки 1133–1260

```
1135 Если (FModularVehicleAsyncOutput* CurrentOutput = static_cast<FModularVehicleAsyncOutput*>(CurAsyncOutput))
1137   Если (CurrentOutput->bValid && PVehicleOutput)
1139     Вызывает PVehicleOutput->Clean()
1141     Записывает в PVehicleOutput->NewlyCreatedModuleGuids значение ModuleEvents.ModuleEvents
1143     Объявляет — int NumItems = CurrentOutput->VehicleSimOutput.SimTreeOutputData.Num();
1144     Вызывает PVehicleOutput->SimTreeOutputData.Reserve(NumItems)
1146     Если (const FModularVehicleAsyncOutput* NextOutput = static_cast<FModularVehicleAsyncOutput*>(NextAsyncOutput))
1148       Цикл — for (int I = 0; I < NumItems; I++)
1150         Объявляет — Chaos::FSimOutputData* CurrentSimData = CurrentOutput->VehicleSimOutput.SimTreeOutputData[I];
1151         Если (Chaos::FSimOutputData* NextSimData = FindModuleOutputFromGuid(NextOutput->VehicleSimOutput, CurrentSimData->ModuleGuid))
1153           Вызывает PVehicleOutput->SimTreeOutputData.EmplaceAt(I, CurrentSimData->MakeNewData())
1154           Вызывает PVehicleOutput->SimTreeOutputData[I]->Lerp(*CurrentSimData, *NextSimData, OutputInterpAlpha)
1156         Иначе
1158           Вызывает PVehicleOutput->SimTreeOutputData.EmplaceAt(I, CurrentSimData->MakeNewData())
1159           Вызывает PVehicleOutput->SimTreeOutputData[I]->Lerp(*CurrentSimData, *CurrentSimData, 0)
1163     Иначе
1165       Цикл — for (int I = 0; I < NumItems; I++)
1167         Объявляет — Chaos::FSimOutputData* CurrentSimData = CurrentOutput->VehicleSimOutput.SimTreeOutputData[I];
1168         Вызывает PVehicleOutput->SimTreeOutputData.EmplaceAt(I, CurrentSimData->MakeNewData())
1169         Вызывает PVehicleOutput->SimTreeOutputData[I]->Lerp(*CurrentSimData, *CurrentSimData, 0)
1174     Цикл — for (int I = 0; I < NumItems; I++)
1176       Если (PVehicleOutput->SimTreeOutputData[I])
1180         Объявляет — int32 Guid = PVehicleOutput->SimTreeOutputData[I]->ModuleGuid;
1182         Вызывает ensureMsgf(Guid != INDEX_NONE, TEXT("Output Module Guid is invalid, have you forgotten to call the base Chaos::FSimOutputData::Lerp in your module's Lerp function"))
1185         Если (const TWeakObjectPtr<USceneComponent>* Component = PhysicsGuidToComponent.Find(Guid))
1187           Если (Component->IsValid())
1189             Если (UVehicleSimBaseSceneComponent* BaseSceneComponent = Cast<UVehicleSimBaseSceneComponent>(Component->Get()))
1191               Вызывает BaseSceneComponent->OnOutputReady(PVehicleOutput->SimTreeOutputData[I])
1193             Иначе
1193               Если (UVehicleSimBaseComponent* BaseComponent = Cast<UVehicleSimBaseComponent>(Component->Get()))
1195                 Вызывает BaseComponent->OnOutputReady(PVehicleOutput->SimTreeOutputData[I])
1202         Если (PVehicleOutput->SimTreeOutputData[I]->IsSimType<Chaos::FTransmissionSimModule>())
1205           Записывает в CurrentGear значение static_cast<Chaos::FTransmissionOutputData*>(PVehicleOutput->SimTreeOutputData[I])->CurrentGear
1207         Иначе
1207           Если (PVehicleOutput->SimTreeOutputData[I]->IsSimType<Chaos::FEngineSimModule>())
1210             Объявляет — Chaos::FEngineOutputData* Engine = static_cast<Chaos::FEngineOutputData*>(PVehicleOutput->SimTreeOutputData[I]);
1212             Записывает в EngineRPM значение Engine->RPM
1213             Записывает в EngineTorque значение Engine->Torque
1218       Если (Chaos::FSimOutputData* ModuleOutput = PVehicleOutput->SimTreeOutputData[I])
1220         Объявляет — FTransform NewTransform = FTransform::Identity;
1221         Если ( GetOwner() && GetOwner()->GetRootComponent())
1223           Записывает в NewTransform значение GetOwner()->GetRootComponent()->GetComponentToWorld()
1226         Объявляет — Chaos::FSimModuleAnimationData AnimData;
1227         Вызывает ModuleOutput->GetFinalAnimDataGameThread(NewTransform, AnimData)
1229         Объявляет — int Index = AnimData.AnimationSetupIndex;
1230         Если ((Index >= 0) && (Index < ModuleAnimationSetups.Num()))
1232           Обновляет ModuleAnimationSetups[Index].AnimFlags операцией |= с AnimData.AnimFlags
1233           Записывает в ModuleAnimationSetups[Index].CombinedRotation значение AnimData.CombinedRotation
1235           Если (AnimData.AnimFlags & Chaos::EAnimationFlags::AnimateRotation)
1237             Записывает в ModuleAnimationSetups[Index].RotOffset значение AnimData.AnimationRotOffset
1240           Если (AnimData.AnimFlags & Chaos::EAnimationFlags::AnimatePosition)
1242             Записывает в ModuleAnimationSetups[Index].LocOffset значение AnimData.AnimationLocOffset
1247       Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
1248         Если (PVehicleOutput && !PVehicleOutput->SimTreeOutputData.IsEmpty() && PVehicleOutput->SimTreeOutputData[I])
1250           Записывает в PVehicleOutput->SimTreeOutputData[I]->DebugString значение CurrentOutput->VehicleSimOutput.SimTreeOutputData[I]->DebugString
1256     Вызывает UpdateNonSkeletalAnimations()
```

<a id="sym-221985"></a>

## UModularVehicleBaseComponent::Update

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleBaseComponent.cpp, строка 1263 · function

```
void UModularVehicleBaseComponent::Update(float DeltaTime)
```

AST · строки 1263–1265

```
1264 Пустое тело функции.
```

<a id="sym-221986"></a>

## UModularVehicleBaseComponent::PostUpdate

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleBaseComponent.cpp, строка 1268 · function

```
void UModularVehicleBaseComponent::PostUpdate()
```

AST · строки 1268–1298

```
1270 Вызывает ensure(PVehicleOutput)
1272 Если (PVehicleOutput)
1275   Перебор — for (Chaos::FCreatedModule AddedModule : PVehicleOutput->NewlyCreatedModuleGuids)
1277     Вызывает BroadcastModuleAddedEvent(AddedModule.SimType, AddedModule.Guid, AddedModule.TreeIndex)
1281   Если (!PVehicleOutput->NewlyCreatedModuleGuids.IsEmpty())
1283     Если (NetworkPhysicsComponent)
1285       Объявляет — TSharedPtr<Chaos::FBaseRewindHistory>& History = NetworkPhysicsComponent->GetStateHistory_Internal();
1286       Объявляет — Chaos::TDataRewindHistory<FNetworkModularVehicleStates>* StateHistory = static_cast<Chaos::TDataRewindHistory<FNetworkModularVehicleStates>*>(History.Get());
1287       Если (StateHistory)
1289         Цикл — for (int I = 0; I < StateHistory->GetDataHistory().Num(); I++)
1291           Объявляет — FNetworkModularVehicleStates& State = StateHistory->GetDataHistory()[I];
1292           Вызывает VehicleSimulationPT->GenerateReplicationStructure(State)
```

<a id="sym-221987"></a>

## UModularVehicleBaseComponent::FinalizeSimCallbackData

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleBaseComponent.cpp, строка 1300 · function

```
void UModularVehicleBaseComponent::FinalizeSimCallbackData(FChaosSimModuleManagerAsyncInput & Input)
```

AST · строки 1300–1304

```
1302 Записывает в CurAsyncInput значение nullptr
1303 Записывает в CurAsyncOutput значение nullptr
```

<a id="sym-221988"></a>

## UModularVehicleBaseComponent::GetComponentTransform

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleBaseComponent.cpp, строка 1306 · function

```
const FTransform & UModularVehicleBaseComponent::GetComponentTransform() const
```

Возвращает результат MyComponent->GetComponentTransform без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1306–1309

```
1308 Возвращает MyComponent->GetComponentTransform()
```

<a id="sym-221989"></a>

## UModularVehicleBaseComponent::UpdateNonSkeletalAnimations

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleBaseComponent.cpp, строка 1317 · function

```
void UModularVehicleBaseComponent::UpdateNonSkeletalAnimations()
```

AST · строки 1317–1363

```
1319 Цикл — for (int32 AnimIndex = 0; AnimIndex < ModuleAnimationSetups.Num(); AnimIndex++)
1321   Объявляет — const FModuleAnimationSetup& AnimSetup = ModuleAnimationSetups[AnimIndex];
1322   Объявляет — int32 ModuleGuid = AnimSetup.ModuleGUID;
1324   Если (ModuleGuid == INDEX_NONE)
1326     Переходит к следующей итерации — continue;
1330   Перебор — for (TPair<TObjectPtr<USceneComponent>, FVehicleComponentData>& Pair : ComponentToPhysicsObjects)
1332     Если (Pair.Value.Guid == ModuleGuid)
1335       Объявляет — USceneComponent* ComponentToAnimate = Pair.Value.VisualComponentToAnimate;
1337       Если (!ComponentToAnimate || !ComponentToAnimate->IsValidLowLevel())
1339         Переходит к следующей итерации — continue;
1343       Объявляет — FTransform NewRelativeTransform = ComponentToAnimate->GetRelativeTransform();
1345       Если (AnimSetup.AnimFlags & Chaos::EAnimationFlags::AnimateRotation)
1347         Вызывает NewRelativeTransform.SetRotation(AnimSetup.InitialRotOffset * AnimSetup.CombinedRotation)
1351       Если (AnimSetup.AnimFlags & Chaos::EAnimationFlags::AnimatePosition)
1353         Вызывает NewRelativeTransform.SetLocation(AnimSetup.InitialLocOffset + AnimSetup.LocOffset)
1357       Вызывает ComponentToAnimate->SetRelativeTransform(NewRelativeTransform, false, nullptr, ETeleportType::TeleportPhysics)
1359       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-221990"></a>

## UModularVehicleBaseComponent::ActionTreeUpdates

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleBaseComponent.cpp, строка 1366 · function

```
void UModularVehicleBaseComponent::ActionTreeUpdates(Chaos::FSimTreeUpdates * NextTreeUpdates)
```

AST · строки 1366–1372

```
1368 Если (VehicleSimulationPT)
1370   Вызывает VehicleSimulationPT->AppendTreeUpdates(NextTreeUpdates)
```

<a id="sym-221991"></a>

## UModularVehicleBaseComponent::FindParentsLastSimComponent

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleBaseComponent.cpp, строка 1374 · function

```
int32 UModularVehicleBaseComponent::FindParentsLastSimComponent(const USceneComponent * AttachedComponent)
```

AST · строки 1374–1391

```
1376 Если (USceneComponent* AttachParent = AttachedComponent->GetAttachParent())
1378   Объявляет — TArray<USceneComponent*> Children;
1379   Вызывает AttachParent->GetChildrenComponents(false, Children)
1381   Цикл — for (int32 ChildIndex = Children.Num() - 1; ChildIndex >= 0; --ChildIndex)
1383     Если (IVehicleSimBaseComponentInterface* ChildSimComponent = Cast<IVehicleSimBaseComponentInterface>(Children[ChildIndex]))
1385       Возвращает ChildSimComponent->GetTreeIndex()
1390 Возвращает INDEX_NONE
```

<a id="sym-221992"></a>

## UModularVehicleBaseComponent::OnModuleInitialized

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleBaseComponent.cpp, строка 1394 · function

```
void UModularVehicleBaseComponent::OnModuleInitialized(const FName & SimType,int Guid,int TreeIndex)
```

AST · строки 1394–1410

```
1396 Если (const TWeakObjectPtr<USceneComponent>* Component = PhysicsGuidToComponent.Find(Guid))
1398   Если (Component->IsValid())
1400     Если (UVehicleSimBaseSceneComponent* BaseSceneComponent = Cast<UVehicleSimBaseSceneComponent>(Component->Get()))
1402       Вызывает BaseSceneComponent->OnAdded()
1404     Иначе
1404       Если (UVehicleSimBaseComponent* BaseComponent = Cast<UVehicleSimBaseComponent>(Component->Get()))
1406         Вызывает BaseComponent->OnAdded()
```

<a id="sym-221993"></a>

## UModularVehicleBaseComponent::OnModuleRemoved

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleBaseComponent.cpp, строка 1412 · function

```
void UModularVehicleBaseComponent::OnModuleRemoved(const FName & SimType,int Guid,int TreeIndex)
```

AST · строки 1412–1428

```
1414 Если (const TWeakObjectPtr<USceneComponent>* Component = PhysicsGuidToComponent.Find(Guid))
1416   Если (Component->IsValid())
1418     Если (UVehicleSimBaseSceneComponent* BaseSceneComponent = Cast<UVehicleSimBaseSceneComponent>(Component->Get()))
1420       Вызывает BaseSceneComponent->OnRemoved()
1422     Иначе
1422       Если (UVehicleSimBaseComponent* BaseComponent = Cast<UVehicleSimBaseComponent>(Component->Get()))
1424         Вызывает BaseComponent->OnRemoved()
```

<a id="sym-221994"></a>

## UModularVehicleBaseComponent::GetOutputData

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleBaseComponent.cpp, строка 1430 · function

```
const Chaos::FSimOutputData * UModularVehicleBaseComponent::GetOutputData(int ModuleGuid)
```

AST · строки 1430–1438

```
1432 Если (PVehicleOutput)
1434   Возвращает PVehicleOutput->GetOutputData(ModuleGuid)
1437 Возвращает nullptr
```

<a id="sym-221995"></a>

## UModularVehicleBaseComponent::AddComponentToSimulation

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleBaseComponent.cpp, строка 1441 · function

```
void UModularVehicleBaseComponent::AddComponentToSimulation(UPrimitiveComponent * InComponent,const TArray<FClusterUnionBoneData> & BonesData,const TArray<FClusterUnionBoneData> & RemovedBoneIDs,bool bIsNew)
```

Передаёт управление AddComponentToSimulationImpl с аргументами InComponent, BonesData, RemovedBoneIDs, bIsNew. Сам вызов записан как отдельная инструкция.

AST · строки 1441–1444

```
1443 Вызывает AddComponentToSimulationImpl(InComponent, BonesData, RemovedBoneIDs, bIsNew)
```

<a id="sym-221996"></a>

## UModularVehicleBaseComponent::AddComponentToSimulationImpl

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleBaseComponent.cpp, строка 1446 · function

```
void UModularVehicleBaseComponent::AddComponentToSimulationImpl(UPrimitiveComponent * InComponent,const TArray<FClusterUnionBoneData> & BonesData,const TArray<FClusterUnionBoneData> & RemovedBoneIDs,bool bIsNew)
```

AST · строки 1446–1493

```
1448 Вызывает check(ClusterUnionComponent)
1450 Объявляет — int32 ComponentAddOrder = INDEX_NONE;
1451 Если (InComponent && bIsNew)
1453   Вызывает UE_LOGF(LogModularBase, Log, "AddComponentToSimulation %ls, NetMode %d", *InComponent->GetName(), InComponent->GetNetMode())
1455   Если (ClusterUnionComponent->IsAuthority())
1458     Вызывает CreateOrUpdateComponentAddOrder(InComponent, NextConstructionIndex)
1459     Записывает в ComponentAddOrder значение NextConstructionIndex++
1461   Иначе
1463     Записывает в ComponentAddOrder значение FindComponentAddOrder(InComponent)
1466   Объявляет — int ParentID = FindParentsLastSimComponent(InComponent);
1468   Объявляет — Chaos::FSimTreeUpdates LatestTreeUpdates;
1469   Вызывает CreateAssociatedSimComponents(nullptr, InComponent, ParentID, NextTransformIndex, LatestTreeUpdates)
1471   Объявляет — Chaos::FSimTreeUpdates* NextTreeUpdates = nullptr;
1472   Если (LastComponentAddIndex + 1 == ComponentAddOrder)
1475     Записывает в NextTreeUpdates значение &LatestTreeUpdates
1476     Записывает в LastComponentAddIndex значение ComponentAddOrder
1477     Вызывает ActionTreeUpdates(NextTreeUpdates)
1479   Иначе
1482     Вызывает PendingTreeUpdates.Add(InComponent, MoveTemp(LatestTreeUpdates))
1485   Объявляет — int Size = 1;
1486   Если (USkeletalMeshComponent* SKMComponent = Cast<USkeletalMeshComponent>(InComponent))
1488     Записывает в Size значение SKMComponent->Bodies.Num()
1491   Обновляет NextTransformIndex операцией += с Size
```

<a id="sym-221997"></a>

## UModularVehicleBaseComponent::RemoveComponentFromSimulation

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleBaseComponent.cpp, строка 1495 · function

```
void UModularVehicleBaseComponent::RemoveComponentFromSimulation(UPrimitiveComponent * InComponent,const TArray<FClusterUnionBoneData> & RemovedBonesData)
```

Передаёт управление RemoveComponentFromSimulationImpl с аргументами InComponent, RemovedBonesData. Сам вызов записан как отдельная инструкция.

AST · строки 1495–1498

```
1497 Вызывает RemoveComponentFromSimulationImpl(InComponent, RemovedBonesData)
```

<a id="sym-221998"></a>

## UModularVehicleBaseComponent::RemoveComponentFromSimulationImpl

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleBaseComponent.cpp, строка 1500 · function

```
void UModularVehicleBaseComponent::RemoveComponentFromSimulationImpl(UPrimitiveComponent * InComponent,const TArray<FClusterUnionBoneData> & RemovedBonesData)
```

AST · строки 1500–1561

```
1502 Если (InComponent && VehicleSimulationPT)
1504   Вызывает UE_LOGF(LogModularBase, Log, "UModularVehicleBaseComponent::RemoveComponentFromSimulation: %ls, NetMode %d", *InComponent->GetFullName(), InComponent->GetNetMode())
1506   Объявляет — Chaos::FSimTreeUpdates LatestTreeUpdates;
1508   Объявляет — TArray<USceneComponent*> Components;
1509   Вызывает InComponent->GetChildrenComponents(true, Components)
1511   Перебор — for (USceneComponent* ComponentPart : Components)
1513     Если (IVehicleSimBaseComponentInterface* ChangedComponent = Cast<IVehicleSimBaseComponentInterface>(ComponentPart))
1515       Если (FVehicleComponentData* ComponentData = ComponentToPhysicsObjects.Find(ComponentPart))
1517         Вызывает LatestTreeUpdates.RemoveNode(ComponentData->Guid)
1518         Вызывает ComponentToPhysicsObjects.Remove(ComponentPart)
1523   Объявляет — TUniquePtr<Chaos::FSimModuleTree>& SimModuleTree = VehicleSimulationPT->AccessSimComponentTree();
1524   Если (SimModuleTree.IsValid())
1526     Перебор — for (const Chaos::FPendingModuleDeletions& TreeUpdate : LatestTreeUpdates.GetDeletedModules())
1528       Цикл — for (int Index = 0; Index < SimModuleTree->GetNumNodes(); Index++)
1530         Если (Chaos::ISimulationModuleBase* SimModule = SimModuleTree->GetNode(Index).SimModule)
1532           Если (SimModule->GetGuid() == TreeUpdate.Guid)
1534             Вызывает BroadcastModuleRemovedEvent(SimModule->GetSimType(), SimModule->GetGuid(), SimModule->GetTreeIndex())
1535             Вызывает PhysicsGuidToComponent.Remove(SimModule->GetGuid())
1537             Вызывает SimModule->SetAnimationEnabled(false)
1538             Вызывает SimModule->SetStateFlags(Chaos::eSimModuleState::Disabled)
1539             Вызывает SimModule->OnTermination_External()
1540             Выходит из ближайшего цикла или switch — break;
1547   Если (ClusterUnionComponent->IsAuthority())
1549     Объявляет — int32 Index = ConstructionDatas.IndexOfByPredicate([InComponent](const FConstructionData& InData) { return InData.Component == InComponent; });
1550     Если (Index != INDEX_NONE)
1552       Вызывает ConstructionDatas.RemoveAtSwap(Index)
1556   Вызывает ActionTreeUpdates(&LatestTreeUpdates)
1558   Операция — NextTransformIndex--
```

<a id="sym-221999"></a>

## UModularVehicleBaseComponent::RemoveComponentFromSimulationImpl::__anon088037d90202

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleBaseComponent.cpp, строка 1549 · function

```
UModularVehicleBaseComponent::RemoveComponentFromSimulationImpl::__anon088037d90202(const FConstructionData& InData)
```

Лямбда AST · строки 1549–1549

```
1549 Захват лямбды — [InComponent]
1549 Возвращает InData.Component == InComponent
```

<a id="sym-222000"></a>

## UModularVehicleBaseComponent::SetLocallyControlled

Plugins/Experimental/ChaosModularVehicle/Source/ChaosModularVehicleEngine/Private/ChaosModularVehicle/ModularVehicleBaseComponent.cpp, строка 1563 · function

```
void UModularVehicleBaseComponent::SetLocallyControlled(bool bLocallyControlledIn)
```

AST · строки 1563–1588

```
1565 Если (bUsingNetworkPhysicsPrediction && NetworkPhysicsComponent)
1568   Если (GetOwner() && GetOwner()->GetLocalRole() != ENetRole::ROLE_SimulatedProxy)
1570     Вызывает NetworkPhysicsComponent->SetIsRelayingLocalInputs(bLocallyControlledIn)
1572   Иначе
1574     Вызывает NetworkPhysicsComponent->SetIsRelayingLocalInputs(false)
1576   Завершает вызов без значения
1580 Записывает в bIsLocallyControlled значение false
1581 Если (UWorld* World = GetWorld())
1583   Если (GetOwner() && GetOwner()->GetLocalRole() != ENetRole::ROLE_SimulatedProxy)
1585     Записывает в bIsLocallyControlled значение bLocallyControlledIn
```

